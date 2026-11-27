//! 站主给的真实副本（`local/`，不进 Git）的批量读取。环境变量 `ENGINE_TXT_LOCAL` 指向那个目录，没设就跳过：
//! `ENGINE_TXT_LOCAL=$PWD/local cargo test --test real_files -- --nocapture`
//!
//! `local/txt/chardet/<编码>-<语言>/`：chardet 测试集的真实文字（github.com/chardet/test-data，版权归原发布者）。
//! 目录名就是正确的编码：自己认出来的文字要和按目录名的编码强制解出来的逐字一样。

use std::path::{Path, PathBuf};

use engine_txt::{DetectedBy, Options};

fn root() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("ENGINE_TXT_LOCAL")?);
    dir.is_dir().then_some(dir)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        {
            continue;
        }
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// chardet 的目录名 → 正确的编码名（WHATWG 写法）。
fn label_of(dir: &str) -> Option<&'static str> {
    Some(match dir.rsplit_once('-')?.0 {
        "big5" => "big5",
        "gb18030" | "gb2312" => "gb18030",
        "utf-16le" => "utf-16le",
        "utf-16be" => "utf-16be",
        "utf-16" | "utf-8-sig" => return None, // 有 BOM，照 BOM
        "utf-8" => "utf-8",
        "shift_jis" | "cp932" => "shift_jis",
        "hz-gb-2312" => "hz-gb-2312", // encoding_rs 不支持，强制解会报错，落进 KNOWN_MISSES
        _ => return None,
    })
}

/// 已知认不出的，和原因。
const KNOWN_MISSES: &[(&str, &str)] = &[(
    "hz-gb-2312-zh/usenet_3be5ab074e86.txt",
    "HZ 是 7 位编码，encoding_rs 不支持，当 UTF-8 原样交回",
)];

#[test]
fn chardet_samples_decode_like_their_label() {
    let Some(root) = root() else {
        eprintln!("没设 ENGINE_TXT_LOCAL，跳过");
        return;
    };
    let dir = root.join("txt/chardet");
    let mut files = vec![];
    walk(&dir, &mut files);
    files.sort();
    let mut wrong = vec![];
    eprintln!("| 文件 | 认成 | 单元 | 行 | 对不对 |\n| --- | --- | --- | --- | --- |");
    for f in &files {
        let rel = f.strip_prefix(&dir).unwrap().display().to_string();
        let sub = rel.split('/').next().unwrap();
        let bytes = std::fs::read(f).unwrap();
        let ours = engine_txt::decode(&bytes, None);
        let expect = match label_of(sub) {
            Some(label) => engine_txt::decode(&bytes, Some(label)).map(|d| d.text),
            None => ours.clone().map(|d| d.text), // 有 BOM 的
        };
        let doc = engine_txt::from_bytes(
            &bytes,
            f.file_name().and_then(|n| n.to_str()),
            &Options::default(),
        );
        let (label, units, lines) = match (&ours, &doc) {
            (Ok(d), Ok(doc)) => (d.encoding.label(), doc.units.len(), doc.meta.lines),
            (Ok(d), Err(e)) => (format!("{}，读：{}", d.encoding.label(), e.kind()), 0, 0),
            (Err(e), _) => (format!("报错 {}", e.kind()), 0, 0),
        };
        let ok = matches!((&ours, &expect), (Ok(d), Ok(t)) if d.text == *t)
            && (!sub.starts_with("utf-16-")
                || ours
                    .as_ref()
                    .is_ok_and(|d| d.encoding.by == DetectedBy::Bom));
        let known = KNOWN_MISSES.iter().find(|(k, _)| *k == rel);
        let verdict = match (ok, known) {
            (true, _) => "对".to_string(),
            (false, Some((_, why))) => format!("已知：{why}"),
            (false, None) => {
                wrong.push(rel.clone());
                "**错**".to_string()
            }
        };
        eprintln!("| {rel} | {label} | {units} | {lines} | {verdict} |");
    }
    assert!(wrong.is_empty(), "认错了：{wrong:?}");
}

#[test]
fn every_local_file_reads_or_says_why() {
    let Some(root) = root() else {
        eprintln!("没设 ENGINE_TXT_LOCAL，跳过");
        return;
    };
    let mut files = vec![];
    walk(&root, &mut files);
    files.sort();
    for f in &files {
        // 读不了的要报一个明白的错误，不能 panic。
        match engine_txt::open(f, &Options::default()) {
            Ok(doc) => assert!(doc.meta.bytes > 0 || doc.units.is_empty()),
            Err(e) => assert!(!e.to_string().is_empty()),
        }
    }
}
