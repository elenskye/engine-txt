//! 字幕 srt、vtt：一条一个单元，位置是第几条 + 起止时间（`docs/design.md` §3.4）。
//!
//! 空行分块，每块里找含 `-->` 的时间行；前面的是 cue id（srt 的序号、vtt 的标识），后面的是文字。
//! 漏了空行、两条挤在一块里的也能拆开。文字去掉样式标记（`<i>`、`<c.xxx>`、`{\an8}`……），
//! `<v 说话人>` 写成「说话人：」，`<rt>` 注音去掉，常见的 HTML 实体换回字。

use crate::text::line_count;
use crate::{Anchor, Document, Error, Format, Loc, Meta, Options, Unit, UnitKind, encoding};

pub(crate) fn read(bytes: &[u8], opts: &Options) -> Result<Document, Error> {
    opts.cancel.check()?;
    let d = encoding::decode(bytes, opts.encoding.as_deref())?;
    opts.cancel.check()?;
    let text = &d.text;
    let vtt = text.trim_start().starts_with("WEBVTT");
    let mut title = None;
    let mut units = vec![];
    let mut index = 0u32;
    for (n, block) in blocks(text).into_iter().enumerate() {
        if n % 1024 == 0 {
            opts.cancel.check()?;
        }
        if vtt && n == 0 && block[0].trim_start().starts_with("WEBVTT") {
            let rest = block[0]
                .trim_start()
                .trim_start_matches("WEBVTT")
                .trim_start_matches([' ', '\t', '-'])
                .trim();
            title = (!rest.is_empty()).then(|| rest.to_string());
            continue;
        }
        if vtt
            && ["NOTE", "STYLE", "REGION"]
                .iter()
                .any(|k| keyword(block[0], k))
        {
            continue;
        }
        for cue in cues(&block) {
            index += 1;
            let body = clean(&cue.lines.join("\n"));
            if body.is_empty() {
                continue;
            }
            let mut unit = Unit::new(
                Loc::Cue {
                    index,
                    start_ms: cue.start,
                    end_ms: cue.end,
                },
                UnitKind::Cue,
                body,
            );
            if let Some(id) = cue.id {
                unit.ids.push(Anchor {
                    id: id.to_string(),
                    at: 0,
                });
            }
            units.push(unit);
        }
    }
    // srt 有文字却一条时间行都没有：不是字幕，或者坏了
    if index == 0 && !vtt && !text.trim().is_empty() {
        return Err(Error::Damaged);
    }
    let meta = Meta {
        title,
        encoding: Some(d.encoding),
        newline: d.newline,
        bytes: bytes.len() as u64,
        lines: line_count(text),
        ..Meta::default()
    };
    Ok(Document {
        format: Format::Subtitles,
        meta,
        outline: vec![],
        units,
    })
}

/// `NOTE`、`STYLE`、`REGION` 后面是空白或行尾才算。
fn keyword(line: &str, k: &str) -> bool {
    line.strip_prefix(k)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
}

/// 空行分块。
fn blocks(text: &str) -> Vec<Vec<&str>> {
    let mut out = vec![];
    let mut cur = vec![];
    for line in text.split('\n') {
        if line.trim().is_empty() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(line);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

struct Cue<'a> {
    id: Option<&'a str>,
    start: u64,
    end: u64,
    lines: Vec<&'a str>,
}

/// 一块里的字幕条：通常一条，漏了空行的会有几条。
fn cues<'a>(block: &[&'a str]) -> Vec<Cue<'a>> {
    let timing: Vec<(usize, (u64, u64))> = block
        .iter()
        .enumerate()
        .filter_map(|(i, l)| timing_line(l).map(|t| (i, t)))
        .collect();
    let mut out = vec![];
    for (k, &(i, (start, end))) in timing.iter().enumerate() {
        // 第一条时间行前面的一行是 id；后面几条的，只有纯数字（srt 序号）才算，别的是上一条的文字
        let id = (i > 0 && (k == 0 || (timing[k - 1].0 < i - 1 && is_id(block[i - 1]))))
            .then(|| block[i - 1].trim());
        let stop = match timing.get(k + 1) {
            // 下一条的时间行前面是它的 id
            Some(&(j, _)) if j > i + 1 && is_id(block[j - 1]) => j - 1,
            Some(&(j, _)) => j,
            None => block.len(),
        };
        out.push(Cue {
            id: id.filter(|s| !s.is_empty()),
            start,
            end,
            lines: block[i + 1..stop].to_vec(),
        });
    }
    out
}

fn is_id(line: &str) -> bool {
    let t = line.trim();
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

/// `00:00:01,000 --> 00:00:04,000`（vtt 用 `.`、小时可省，后面可以跟 cue 设置）。
fn timing_line(line: &str) -> Option<(u64, u64)> {
    let (a, b) = line.split_once("-->")?;
    let start = time(a.trim())?;
    let end = time(b.split_whitespace().next()?)?;
    Some((start, end))
}

/// `HH:MM:SS,mmm`、`HH:MM:SS.mmm`、`MM:SS.mmm` → 毫秒。毫秒位不足三位的按小数补（`1,5` 是 1.5 秒）。
pub(crate) fn time(s: &str) -> Option<u64> {
    let (clock, frac) = match s.rsplit_once([',', '.']) {
        Some((c, f)) if !f.is_empty() && f.len() <= 3 && f.chars().all(|c| c.is_ascii_digit()) => {
            (c, f)
        }
        _ => (s, "0"),
    };
    let ms: u64 = format!("{frac:0<3}").parse().ok()?;
    let parts: Vec<&str> = clock.split(':').collect();
    if !(2..=3).contains(&parts.len())
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let nums: Vec<u64> = parts
        .iter()
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    let (h, m, sec) = if nums.len() == 3 {
        (nums[0], nums[1], nums[2])
    } else {
        (0, nums[0], nums[1])
    };
    if m >= 60 || sec >= 60 {
        return None;
    }
    Some(((h * 60 + m) * 60 + sec) * 1000 + ms)
}

/// 去掉样式标记，留下字和换行。
fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut skip_rt = false;
    while i < chars.len() {
        let c = chars[i];
        // ASS 的 `{\an8}`、`{\i1}`
        if c == '{' && chars.get(i + 1) == Some(&'\\') {
            if let Some(close) = chars[i..].iter().position(|c| *c == '}') {
                i += close + 1;
                continue;
            }
        }
        // `<i>`、`</i>`、`<c.yellow>`、`<v 说话人>`、`<00:01.000>`、`<font color=…>`
        if c == '<'
            && chars
                .get(i + 1)
                .is_some_and(|n| n.is_ascii_alphanumeric() || *n == '/')
        {
            if let Some(close) = chars[i..].iter().position(|c| *c == '>') {
                let tag: String = chars[i + 1..i + close].iter().collect();
                let name = tag
                    .trim_start_matches('/')
                    .split(|c: char| c == '.' || c.is_whitespace())
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if name == "rt" {
                    skip_rt = !tag.starts_with('/');
                } else if name == "v" && !tag.starts_with('/') {
                    let speaker = tag
                        .split_once(char::is_whitespace)
                        .map(|(_, s)| s.trim())
                        .unwrap_or("");
                    if !speaker.is_empty() {
                        out.push_str(speaker);
                        out.push('：');
                    }
                }
                i += close + 1;
                continue;
            }
        }
        if c == '&' {
            if let Some((ch, len)) = entity(&chars[i..]) {
                if !skip_rt {
                    out.extend(ch);
                }
                i += len;
                continue;
            }
        }
        if !skip_rt {
            out.push(c);
        }
        i += 1;
    }
    out.split('\n')
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// 常见的 HTML 实体：交回换成的字（`&lrm;` 这类方向标记换成空）和吃掉的字数。
fn entity(chars: &[char]) -> Option<(Option<char>, usize)> {
    let end = chars.iter().take(10).position(|c| *c == ';')?;
    let name: String = chars[1..end].iter().collect();
    let ch = match name.as_str() {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        "lrm" | "rlm" => None,
        n if n.starts_with("#x") || n.starts_with("#X") => {
            Some(char::from_u32(u32::from_str_radix(&n[2..], 16).ok()?)?)
        }
        n if n.starts_with('#') => Some(char::from_u32(n[1..].parse().ok()?)?),
        _ => return None,
    };
    Some((ch, end + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(s: &str) -> Document {
        read(s.as_bytes(), &Options::default()).unwrap()
    }

    fn cue(u: &Unit) -> (u32, u64, u64, &str) {
        match u.loc {
            Loc::Cue {
                index,
                start_ms,
                end_ms,
            } => (index, start_ms, end_ms, u.text.as_str()),
            _ => unreachable!(),
        }
    }

    #[test]
    fn times() {
        assert_eq!(time("00:12:03,400"), Some(723_400));
        assert_eq!(time("01:02:03.4"), Some(3_723_400));
        assert_eq!(time("02:03.040"), Some(123_040));
        assert_eq!(time("100:00:00,000"), Some(360_000_000));
        assert_eq!(time("00:61:00,000"), None);
        assert_eq!(time("abc"), None);
        assert_eq!(
            timing_line("00:00:01.000 --> 00:00:02.500 align:start"),
            Some((1000, 2500))
        );
    }

    #[test]
    fn srt_with_styles_and_missing_blank_line() {
        let d = doc(
            "1\n00:00:01,000 --> 00:00:02,000\n<i>你好</i>，<font color=\"red\">世界</font>\n2\n00:00:03,000 --> 00:00:04,000\n{\\an8}第二条\n第二行\n\n3\n00:00:05,000 --> 00:00:06,000\n&lt;3 &amp; more\n",
        );
        let got: Vec<_> = d.units.iter().map(cue).collect();
        assert_eq!(
            got,
            vec![
                (1, 1000, 2000, "你好，世界"),
                (2, 3000, 4000, "第二条\n第二行"),
                (3, 5000, 6000, "<3 & more")
            ]
        );
        assert_eq!(d.units[1].ids[0].id, "2");
    }

    #[test]
    fn vtt_header_notes_ids_and_voices() {
        let d = doc(
            "WEBVTT - 讲座\n\nNOTE 注释\n不算\n\nSTYLE\n::cue { color: red }\n\n00:01.000 --> 00:02.000\n<v.loud 主讲人>欢迎。</v>\n\nintro\n00:00:03.000 --> 00:00:04.000 line:0\n<c.yellow>编码</c><00:00:03.500>和<ruby>漢<rt>かん</rt></ruby>字\n",
        );
        assert_eq!(d.meta.title.as_deref(), Some("讲座"));
        let got: Vec<_> = d.units.iter().map(cue).collect();
        assert_eq!(
            got,
            vec![
                (1, 1000, 2000, "主讲人：欢迎。"),
                (2, 3000, 4000, "编码和漢字")
            ]
        );
        assert_eq!(d.units[1].ids[0].id, "intro");
        assert!(d.units[0].ids.is_empty());
    }

    #[test]
    fn not_subtitles() {
        assert_eq!(
            read("随便一段文字\n没有时间行".as_bytes(), &Options::default()).unwrap_err(),
            Error::Damaged
        );
        assert!(doc("WEBVTT\n").units.is_empty());
        assert!(doc("").units.is_empty());
    }
}
