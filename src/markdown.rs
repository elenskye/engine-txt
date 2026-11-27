//! Markdown：按块切单元，位置是标题路径 + 本节第几段 + 起止行（`docs/design.md` §3.2）。
//!
//! 用 pulldown-cmark 带原文偏移的迭代器，只看最外层的块：标题、段落、代码块、表格、引用、HTML 块、脚注各一个单元，
//! 列表拆成每个最外层的项。单元的文字是原文里那一段（Markdown 原样，只统一了换行）。
//! front matter（`---` YAML 或 `+++` TOML）不进单元，放 `meta.front_matter`。

use std::ops::Range;

use pulldown_cmark::{Event, Options as MdOptions, Parser, Tag, TagEnd};

use crate::text::line_count;
use crate::{
    Document, Error, Field, Format, FrontMatter, Loc, Meta, Options, OutlineItem, Unit, UnitKind,
    encoding,
};

pub(crate) fn read(bytes: &[u8], opts: &Options) -> Result<Document, Error> {
    opts.cancel.check()?;
    let d = encoding::decode(bytes, opts.encoding.as_deref())?;
    opts.cancel.check()?;
    let parsed = parse(&d.text, opts)?;
    let title = parsed
        .front_matter
        .as_ref()
        .and_then(|f| field(f, &["title"]))
        .or_else(|| {
            parsed
                .headings
                .iter()
                .find(|h| h.level == 1)
                .map(|h| h.title.clone())
        });
    let fm = parsed.front_matter.as_ref();
    let meta = Meta {
        title,
        creators: fm
            .and_then(|f| field(f, &["author", "authors", "creator"]))
            .into_iter()
            .collect(),
        language: fm.and_then(|f| field(f, &["lang", "language"])),
        date: fm.and_then(|f| field(f, &["date"])),
        encoding: Some(d.encoding),
        newline: d.newline,
        front_matter: parsed.front_matter,
        bytes: bytes.len() as u64,
        lines: line_count(&d.text),
        ..Meta::default()
    };
    Ok(Document {
        format: Format::Markdown,
        meta,
        outline: outline(&parsed.headings),
        units: parsed.units,
    })
}

struct Parsed {
    units: Vec<Unit>,
    headings: Vec<Heading>,
    front_matter: Option<FrontMatter>,
}

struct Heading {
    title: String,
    level: u8,
    loc: Loc,
}

/// 每行开头的字节位置，换算行号用。
struct Lines(Vec<usize>);

impl Lines {
    fn new(text: &str) -> Self {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        Self(starts)
    }

    /// 字节位置所在的行（从 1 起）。
    fn of(&self, byte: usize) -> u32 {
        self.0.partition_point(|s| *s <= byte) as u32
    }

    /// 一段原文的起止行：末尾的换行不算下一行。
    fn span(&self, text: &str, range: &Range<usize>) -> (u32, u32) {
        let slice = &text[range.clone()];
        let end = range.start + slice.trim_end_matches('\n').len();
        (
            self.of(range.start),
            self.of(end.saturating_sub(1).max(range.start)),
        )
    }
}

fn parse(text: &str, opts: &Options) -> Result<Parsed, Error> {
    let md = MdOptions::ENABLE_TABLES
        | MdOptions::ENABLE_STRIKETHROUGH
        | MdOptions::ENABLE_TASKLISTS
        | MdOptions::ENABLE_FOOTNOTES
        | MdOptions::ENABLE_HEADING_ATTRIBUTES
        | MdOptions::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | MdOptions::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    let lines = Lines::new(text);
    let mut out = Parsed {
        units: vec![],
        headings: vec![],
        front_matter: None,
    };
    // 当前的标题路径（层级、标题）和本节已经有几段
    let mut path: Vec<(u8, String)> = vec![];
    let mut paragraph = 0u32;
    // 正在走的块：标签的嵌套深度，0 是最外层
    let mut depth = 0usize;
    // 最外层是列表时，列表项在深度 1
    let mut in_list = false;
    // 正在收的标题：层级、原文区间、标题文字
    // 正在收的标题：层级、原文区间、标题文字、`{#id}` 写的锚点
    let mut heading: Option<(u8, Range<usize>, String, Option<String>)> = None;
    let mut front: Option<Range<usize>> = None;
    for (n, (event, range)) in Parser::new_ext(text, md).into_offset_iter().enumerate() {
        if n % 4096 == 0 {
            opts.cancel.check()?;
        }
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    match &tag {
                        Tag::Heading { level, id, .. } => {
                            heading = Some((
                                *level as u8,
                                range.clone(),
                                String::new(),
                                id.as_ref().map(|i| i.to_string()),
                            ))
                        }
                        Tag::MetadataBlock(_) => front = Some(range.clone()),
                        Tag::List(_) => in_list = true,
                        _ => {
                            if let Some(kind) = block_kind(&tag) {
                                paragraph += 1;
                                push(&mut out.units, text, &lines, &range, kind, &path, paragraph);
                            }
                        }
                    }
                } else if depth == 1 && in_list && matches!(tag, Tag::Item) {
                    paragraph += 1;
                    push(
                        &mut out.units,
                        text,
                        &lines,
                        &range,
                        UnitKind::ListItem,
                        &path,
                        paragraph,
                    );
                }
                depth += 1;
            }
            Event::End(end) => {
                depth -= 1;
                if depth == 0 {
                    match end {
                        TagEnd::Heading(_) => {
                            if let Some((level, r, title, id)) = heading.take() {
                                while path.last().is_some_and(|(l, _)| *l >= level) {
                                    path.pop();
                                }
                                path.push((level, title.trim().to_string()));
                                paragraph = 0;
                                let titles: Vec<String> =
                                    path.iter().map(|(_, t)| t.clone()).collect();
                                let (first, last) = lines.span(text, &r);
                                let loc = Loc::Section {
                                    path: titles,
                                    paragraph: 0,
                                    first,
                                    last,
                                };
                                let mut unit = Unit::new(
                                    loc.clone(),
                                    UnitKind::Heading { level },
                                    slice(text, &r),
                                );
                                // `# 简介 {#introduction}`（VitePress、Hugo、pandoc 的写法）：锚点进 ids，不进标题
                                if let Some(id) = id {
                                    unit.ids.push(crate::Anchor { id, at: 0 });
                                }
                                out.units.push(unit);
                                out.headings.push(Heading {
                                    title: path.last().unwrap().1.clone(),
                                    level,
                                    loc,
                                });
                            }
                        }
                        TagEnd::MetadataBlock(_) => {
                            if let Some(r) = front.take() {
                                out.front_matter = Some(front_matter(text, &lines, &r));
                            }
                        }
                        TagEnd::List(_) => in_list = false,
                        _ => {}
                    }
                }
            }
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, _, title, _)) = heading.as_mut() {
                    title.push_str(&t);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some((_, _, title, _)) = heading.as_mut() {
                    title.push(' ');
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

fn block_kind(tag: &Tag) -> Option<UnitKind> {
    Some(match tag {
        Tag::Paragraph | Tag::HtmlBlock | Tag::FootnoteDefinition(_) => UnitKind::Paragraph,
        Tag::CodeBlock(_) => UnitKind::Code,
        Tag::Table(_) => UnitKind::Table,
        Tag::BlockQuote(_) => UnitKind::Quote,
        _ => return None,
    })
}

/// 原文里的一段，去掉末尾的换行。
fn slice<'a>(text: &'a str, r: &Range<usize>) -> &'a str {
    text[r.clone()].trim_end_matches('\n')
}

fn push(
    units: &mut Vec<Unit>,
    text: &str,
    lines: &Lines,
    r: &Range<usize>,
    kind: UnitKind,
    path: &[(u8, String)],
    paragraph: u32,
) {
    let body = slice(text, r);
    if body.trim().is_empty() {
        return;
    }
    let (first, last) = lines.span(text, r);
    let loc = Loc::Section {
        path: path.iter().map(|(_, t)| t.clone()).collect(),
        paragraph,
        first,
        last,
    };
    units.push(Unit::new(loc, kind, body));
}

/// front matter：`raw` 是上下分隔线之间的原文，`fields` 是顶层单行的 `键: 值`（TOML 是 `键 = 值`）。
fn front_matter(text: &str, lines: &Lines, r: &Range<usize>) -> FrontMatter {
    let block = slice(text, r);
    let mut body: Vec<&str> = block.split('\n').collect();
    let toml = body.first().is_some_and(|l| l.trim() == "+++");
    // 去掉上下的分隔线
    if !body.is_empty() {
        body.remove(0);
    }
    if body
        .last()
        .is_some_and(|l| matches!(l.trim(), "---" | "..." | "+++"))
    {
        body.pop();
    }
    let raw = body.join("\n");
    let mut fields = vec![];
    for line in &body {
        if line.starts_with([' ', '\t', '-', '#']) {
            continue;
        }
        let sep = if toml { '=' } else { ':' };
        let Some((k, v)) = line.split_once(sep) else {
            continue;
        };
        let (key, value) = (k.trim(), unquote(v.trim()));
        if key.is_empty() || value.is_empty() || key.contains(' ') {
            continue;
        }
        fields.push(Field {
            key: key.to_string(),
            value: value.to_string(),
        });
    }
    let (first, last) = lines.span(text, r);
    FrontMatter {
        raw,
        fields,
        first,
        last,
    }
}

fn unquote(v: &str) -> &str {
    for q in ['"', '\''] {
        if v.len() >= 2 && v.starts_with(q) && v.ends_with(q) {
            return &v[1..v.len() - 1];
        }
    }
    v
}

fn field(f: &FrontMatter, keys: &[&str]) -> Option<String> {
    f.fields
        .iter()
        .find(|x| keys.iter().any(|k| x.key.eq_ignore_ascii_case(k)))
        .map(|x| x.value.clone())
}

/// 标题按层级建成树；跳级的（`#` 下面直接 `###`）挂在最近的上一级下面。
fn outline(headings: &[Heading]) -> Vec<OutlineItem> {
    fn insert(items: &mut Vec<OutlineItem>, item: OutlineItem) {
        match items.last_mut() {
            Some(last) if last.level < item.level => insert(&mut last.children, item),
            _ => items.push(item),
        }
    }
    let mut out = vec![];
    for h in headings {
        insert(
            &mut out,
            OutlineItem {
                title: h.title.clone(),
                level: h.level,
                loc: h.loc.clone(),
                children: vec![],
            },
        );
    }
    out
}

/// find 用的文字：一个 Markdown 单元去掉行内标记（`**`、`` ` ``、`[文字](链接)`、标题的 `#`、列表和引用的记号）后的文字，
/// 外加每一小段在原文里的字节区间，命中后用 [`Plain::raw`] 换回原文的位置。
pub(crate) struct Plain {
    pub text: String,
    /// （在 `text` 里的起点，原文的区间）
    pieces: Vec<(usize, Range<usize>)>,
}

impl Plain {
    pub(crate) fn new(raw: &str) -> Self {
        let md = MdOptions::ENABLE_TABLES
            | MdOptions::ENABLE_STRIKETHROUGH
            | MdOptions::ENABLE_TASKLISTS
            | MdOptions::ENABLE_FOOTNOTES
            | MdOptions::ENABLE_HEADING_ATTRIBUTES;
        let mut p = Plain {
            text: String::new(),
            pieces: vec![],
        };
        let push = |p: &mut Plain, s: &str, r: Range<usize>| {
            p.pieces.push((p.text.len(), r));
            p.text.push_str(s);
        };
        for (event, r) in Parser::new_ext(raw, md).into_offset_iter() {
            match event {
                Event::Text(t) | Event::Code(t) | Event::Html(t) => push(&mut p, &t, r),
                Event::SoftBreak | Event::HardBreak => push(&mut p, "\n", r),
                // 块和格子之间留一个换行，免得两边的字连成一个词
                Event::End(
                    TagEnd::Paragraph
                    | TagEnd::Item
                    | TagEnd::TableCell
                    | TagEnd::TableRow
                    | TagEnd::TableHead
                    | TagEnd::Heading(_)
                    | TagEnd::CodeBlock,
                ) if !p.text.ends_with('\n') && !p.text.is_empty() => {
                    push(&mut p, "\n", r.end..r.end)
                }
                _ => {}
            }
        }
        p
    }

    /// `text` 里的字节区间 → 原文里的字节区间（原样照搬的小段精确到字，转义过的落在那一小段的起点）。
    /// 末尾的字节落在多字节字中间时，由 `Unit::locate` 收回字边。
    pub(crate) fn raw(&self, range: Range<usize>, raw: &str) -> Range<usize> {
        let map = |at: usize| -> usize {
            let k = self
                .pieces
                .partition_point(|(start, _)| *start <= at)
                .saturating_sub(1);
            let Some((start, r)) = self.pieces.get(k) else {
                return 0;
            };
            let end = self.pieces.get(k + 1).map_or(self.text.len(), |(s, _)| *s);
            let piece = &self.text[*start..end];
            // 原文里这一小段（行内代码的原文带着反引号）里找它从哪起；找不到（转义、实体）就落在起点
            match raw.get(r.clone()).and_then(|src| src.find(piece)) {
                Some(off) => (r.start + off + (at - start)).min(r.end),
                None => r.start,
            }
        };
        let start = map(range.start);
        let end = if range.end > range.start {
            map(range.end - 1) + 1
        } else {
            start
        };
        start..end.max(start).min(raw.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(s: &str) -> Document {
        read(s.as_bytes(), &Options::default()).unwrap()
    }

    fn sec(u: &Unit) -> (Vec<&str>, u32, u32, u32) {
        match &u.loc {
            Loc::Section {
                path,
                paragraph,
                first,
                last,
            } => (
                path.iter().map(String::as_str).collect(),
                *paragraph,
                *first,
                *last,
            ),
            _ => unreachable!(),
        }
    }

    #[test]
    fn sections_and_paragraphs() {
        let d = doc(
            "开头一段。\n\n# 一\n\n第一段\n两行。\n\n## 甲\n\n- a\n- b\n  - c\n\n# 二\n\n```\n# 不是标题\n```\n",
        );
        let got: Vec<_> = d
            .units
            .iter()
            .map(|u| (sec(u), u.kind, u.text.as_str()))
            .collect();
        assert_eq!(
            got,
            vec![
                ((vec![], 1, 1, 1), UnitKind::Paragraph, "开头一段。"),
                (
                    (vec!["一"], 0, 3, 3),
                    UnitKind::Heading { level: 1 },
                    "# 一"
                ),
                ((vec!["一"], 1, 5, 6), UnitKind::Paragraph, "第一段\n两行。"),
                (
                    (vec!["一", "甲"], 0, 8, 8),
                    UnitKind::Heading { level: 2 },
                    "## 甲"
                ),
                ((vec!["一", "甲"], 1, 10, 10), UnitKind::ListItem, "- a"),
                (
                    (vec!["一", "甲"], 2, 11, 12),
                    UnitKind::ListItem,
                    "- b\n  - c"
                ),
                (
                    (vec!["二"], 0, 14, 14),
                    UnitKind::Heading { level: 1 },
                    "# 二"
                ),
                (
                    (vec!["二"], 1, 16, 18),
                    UnitKind::Code,
                    "```\n# 不是标题\n```"
                ),
            ]
        );
        assert_eq!(d.meta.title.as_deref(), Some("一"));
        assert_eq!(d.outline.len(), 2);
        assert_eq!(d.outline[0].children[0].title, "甲");
        assert_eq!(d.units[4].loc.label(), "一 › 甲，第 1 段（第 10 行）");
    }

    #[test]
    fn setext_and_inline_markup_in_titles() {
        let d = doc("标题 *一*\n=====\n\n正文。\n\n小节 `二`\n----\n\n正文二。\n");
        assert_eq!(d.outline[0].title, "标题 一");
        assert_eq!(d.outline[0].children[0].title, "小节 二");
        assert_eq!(sec(&d.units[0]), (vec!["标题 一"], 0, 1, 2));
        assert_eq!(d.units[0].text, "标题 *一*\n=====");
        assert_eq!(sec(&d.units[3]), (vec!["标题 一", "小节 二"], 1, 9, 9));
    }

    #[test]
    fn front_matter_goes_to_meta() {
        let d = doc(
            "---\ntitle: \"笔记\"\nauthor: 某人\ntags:\n  - a\ndate: 2026-11-27\n---\n\n# 正文标题\n\n一段。\n",
        );
        let fm = d.meta.front_matter.as_ref().unwrap();
        assert_eq!((fm.first, fm.last), (1, 7));
        assert_eq!(
            fm.raw,
            "title: \"笔记\"\nauthor: 某人\ntags:\n  - a\ndate: 2026-11-27"
        );
        let keys: Vec<_> = fm
            .fields
            .iter()
            .map(|f| (f.key.as_str(), f.value.as_str()))
            .collect();
        assert_eq!(
            keys,
            vec![
                ("title", "笔记"),
                ("author", "某人"),
                ("date", "2026-11-27")
            ]
        );
        assert_eq!(d.meta.title.as_deref(), Some("笔记"));
        assert_eq!(d.meta.creators, vec!["某人".to_string()]);
        assert_eq!(d.units.len(), 2);
        assert_eq!(sec(&d.units[0]).2, 9);
        let toml = doc("+++\ntitle = 'T'\n+++\n\n正文\n");
        assert_eq!(toml.meta.title.as_deref(), Some("T"));
    }

    #[test]
    fn heading_anchors_go_to_ids() {
        let d = doc("# 简介 {#introduction}\n\n正文\n");
        assert_eq!(d.outline[0].title, "简介");
        assert_eq!(d.units[0].ids[0].id, "introduction");
        assert_eq!(d.units[0].text, "# 简介 {#introduction}");
        assert_eq!(Plain::new("# 简介 {#introduction}").text, "简介\n");
    }

    #[test]
    fn skipped_levels_hang_under_the_nearest() {
        let d = doc("# A\n\n### B\n\n## C\n\n# D\n");
        let a = &d.outline[0];
        assert_eq!(
            (a.children[0].title.as_str(), a.children[1].title.as_str()),
            ("B", "C")
        );
        assert_eq!(d.outline[1].title, "D");
    }

    #[test]
    fn plain_text_maps_back_to_the_source() {
        let raw = "背景的第二段，有**粗体**和`代码`，\n见[链接](https://x.y)。";
        let p = Plain::new(raw);
        assert_eq!(p.text, "背景的第二段，有粗体和代码，\n见链接。\n");
        let at = p.text.find("粗体和代码").unwrap();
        let r = p.raw(at..at + "粗体和代码".len(), raw);
        assert_eq!(&raw[r], "粗体**和`代码");
        let at = p.text.find("链接").unwrap();
        assert_eq!(&raw[p.raw(at..at + "链接".len(), raw)], "链接");
        assert_eq!(Plain::new("## 一、背景").text, "一、背景\n");
        assert_eq!(
            Plain::new("| a | b |\n| - | - |\n| 1 | 2 |").text,
            "a\nb\n1\n2\n"
        );
    }

    #[test]
    fn tables_and_quotes_are_one_unit_each() {
        let d = doc(
            "| a | b |\n| --- | --- |\n| 1 | 2 |\n\n> 引用\n> 两行\n\n---\n\n<div>html</div>\n",
        );
        let kinds: Vec<_> = d.units.iter().map(|u| u.kind).collect();
        assert_eq!(
            kinds,
            vec![UnitKind::Table, UnitKind::Quote, UnitKind::Paragraph]
        );
        assert_eq!(d.units[0].text, "| a | b |\n| --- | --- |\n| 1 | 2 |");
    }
}
