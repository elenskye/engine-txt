//! Markdown：生成样本 `notes.md` 的每个单元、目录、front matter（v0.2 Phase 3）。

use engine_txt::samples;
use engine_txt::{Format, Loc, Options, UnitKind};

fn notes() -> engine_txt::Document {
    let all = samples::generate();
    let s = all.iter().find(|s| s.name == "notes.md").unwrap();
    engine_txt::from_bytes(&s.bytes, Some(s.name), &Options::default()).unwrap()
}

#[test]
fn units_paths_and_lines() {
    let d = notes();
    assert_eq!(d.format, Format::Markdown);
    let got: Vec<(String, UnitKind)> = d.units.iter().map(|u| (u.loc.label(), u.kind)).collect();
    let h = |level| UnitKind::Heading { level };
    let want = vec![
        ("第一章 读书（标题，第 8 行）", h(1)),
        ("第一章 读书，第 1 段（第 10 行）", UnitKind::Paragraph),
        ("第一章 读书 › 一、背景（标题，第 12 行）", h(2)),
        (
            "第一章 读书 › 一、背景，第 1 段（第 14–15 行）",
            UnitKind::Paragraph,
        ),
        (
            "第一章 读书 › 一、背景，第 2 段（第 17 行）",
            UnitKind::Paragraph,
        ),
        (
            "第一章 读书 › 一、背景，第 3 段（第 19–22 行）",
            UnitKind::Code,
        ),
        (
            "第一章 读书 › 一、背景，第 4 段（第 24–27 行）",
            UnitKind::Table,
        ),
        (
            "第一章 读书 › 一、背景，第 5 段（第 29 行）",
            UnitKind::ListItem,
        ),
        (
            "第一章 读书 › 一、背景，第 6 段（第 30–31 行）",
            UnitKind::ListItem,
        ),
        (
            "第一章 读书 › 一、背景，第 7 段（第 33 行）",
            UnitKind::Quote,
        ),
        ("Setext 一级标题（标题，第 35–36 行）", h(1)),
        ("Setext 一级标题，第 1 段（第 38 行）", UnitKind::Paragraph),
        (
            "Setext 一级标题 › Setext 二级标题（标题，第 40–41 行）",
            h(2),
        ),
        (
            "Setext 一级标题 › Setext 二级标题，第 1 段（第 43 行）",
            UnitKind::Paragraph,
        ),
    ];
    let want: Vec<(String, UnitKind)> = want.into_iter().map(|(l, k)| (l.to_string(), k)).collect();
    assert_eq!(got, want);
    // 单元的文字是原文（Markdown 原样）
    assert_eq!(d.units[4].text, "背景的第二段，有**粗体**和`代码`。");
    assert_eq!(d.units[5].text, "```rust\n# 这不是标题\nfn main() {}\n```");
    assert_eq!(d.units[8].text, "- 第二项\n  - 嵌套的一项");
}

#[test]
fn outline_and_front_matter() {
    let d = notes();
    let tree: Vec<(String, Vec<String>)> = d
        .outline
        .iter()
        .map(|o| {
            (
                o.title.clone(),
                o.children.iter().map(|c| c.title.clone()).collect(),
            )
        })
        .collect();
    assert_eq!(
        tree,
        vec![
            ("第一章 读书".to_string(), vec!["一、背景".to_string()]),
            (
                "Setext 一级标题".to_string(),
                vec!["Setext 二级标题".to_string()]
            ),
        ]
    );
    assert!(matches!(d.outline[0].loc, Loc::Section { first: 8, .. }));
    let fm = d.meta.front_matter.as_ref().unwrap();
    assert_eq!((fm.first, fm.last), (1, 6));
    let fields: Vec<(&str, &str)> = fm
        .fields
        .iter()
        .map(|f| (f.key.as_str(), f.value.as_str()))
        .collect();
    assert_eq!(
        fields,
        vec![
            ("title", "读书笔记"),
            ("date", "2026-11-27"),
            ("tags", "[阅读, 笔记]"),
            ("author", "某人")
        ]
    );
    assert_eq!(d.meta.title.as_deref(), Some("读书笔记"));
    assert_eq!(d.meta.creators, vec!["某人".to_string()]);
    assert_eq!(d.meta.date.as_deref(), Some("2026-11-27"));
}

#[test]
fn markdown_without_headings() {
    let all = samples::generate();
    let s = all.iter().find(|s| s.name == "plain.md").unwrap();
    let d = engine_txt::from_bytes(&s.bytes, Some(s.name), &Options::default()).unwrap();
    assert!(d.outline.is_empty());
    assert_eq!(d.meta.title, None);
    let labels: Vec<String> = d.units.iter().map(|u| u.loc.label()).collect();
    assert_eq!(
        labels,
        vec![
            "（第一个标题之前），第 1 段（第 1 行）",
            "（第一个标题之前），第 2 段（第 3 行）"
        ]
    );
}

#[test]
fn locate_inside_a_block() {
    let d = notes();
    let u = &d.units[3]; // 背景的第一段。\n这一段有两行。
    let at = u.text.find("两行").unwrap();
    let Loc::Section {
        first,
        last,
        paragraph,
        ..
    } = u.locate(at..at + "两行".len())
    else {
        panic!()
    };
    assert_eq!((first, last, paragraph), (15, 15, 1));
}

#[test]
fn every_markdown_file_in_this_repo_reads() {
    // 本仓库自己的文档是真实的中文 Markdown（表格、代码、嵌套列表）
    for p in [
        "README.md",
        "ROADMAP.md",
        "HANDOFF.md",
        "CHANGELOG.md",
        "docs/design.md",
        "docs/toolkit.md",
    ] {
        let d = engine_txt::open(p, &Options::default()).unwrap();
        assert!(!d.outline.is_empty(), "{p} 没有目录");
        let mut prev = 0;
        for u in &d.units {
            let Loc::Section { first, last, .. } = u.loc else {
                panic!()
            };
            assert!(
                first > prev && first <= last,
                "{p} 的行号乱了：{}",
                u.loc.label()
            );
            prev = last;
        }
    }
}
