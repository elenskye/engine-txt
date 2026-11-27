//! 和 Pith、Pomelo 旧 `decode` 的对照（v0.2 Phase 2，`docs/compare-decode.md`）。
//!
//! 下面两个函数照抄自两个 App（只读），不改一个字；比的是统一换行、去掉 BOM 后的文字。
//! 生成样本每次都跑；真实文件设了 `ENGINE_TXT_LOCAL` 才跑：
//! `ENGINE_TXT_LOCAL=$PWD/local cargo test --features samples --test legacy -- --nocapture`

use engine_txt::samples;

/// Pith `src-tauri/src/research/content.rs::decode`（2026-11-27）。
fn pith_decode(bytes: &[u8], content_type: Option<&str>) -> String {
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(bytes) {
        return enc
            .decode_without_bom_handling(&bytes[bom..])
            .0
            .into_owned();
    }
    let label_in = |s: &str| -> Option<&'static encoding_rs::Encoding> {
        let lower = s.to_ascii_lowercase();
        let at = lower.find("charset")?;
        let rest = lower[at + 7..]
            .trim_start()
            .strip_prefix('=')?
            .trim_start()
            .trim_start_matches(['"', '\'']);
        let label: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        encoding_rs::Encoding::for_label(label.as_bytes())
    };
    let declared = content_type
        .and_then(label_in)
        .or_else(|| label_in(&String::from_utf8_lossy(&bytes[..bytes.len().min(4096)])));
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    let enc = declared
        .filter(|e| *e != encoding_rs::UTF_8)
        .unwrap_or(encoding_rs::GB18030);
    enc.decode_without_bom_handling(bytes).0.into_owned()
}

/// Pomelo `src-tauri/src/youzi/files.rs::decode`（2026-11-27）。
fn pomelo_decode(data: &[u8]) -> Result<String, String> {
    let bad = || "无法识别文件文字，请将文本另存为 UTF-8 后再添加".to_string();
    let text = if data.starts_with(&[0xFF, 0xFE]) || data.starts_with(&[0xFE, 0xFF]) {
        let le = data[0] == 0xFF;
        let units: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| {
                if le {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16(&units).map_err(|_| bad())?
    } else {
        String::from_utf8(data.to_vec()).map_err(|_| bad())?
    };
    if text.contains('\0') {
        return Err(bad());
    }
    Ok(text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim_start_matches('\u{feff}')
        .to_string())
}

fn tidy(s: &str) -> String {
    s.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim_start_matches('\u{feff}')
        .to_string()
}

#[derive(Debug, PartialEq)]
enum Verdict {
    Same,
    Differs,
    Refused,
}

fn compare(bytes: &[u8]) -> (String, Verdict, Verdict) {
    let ours = engine_txt::decode(bytes, None);
    let (label, text) = match &ours {
        Ok(d) => (d.encoding.label(), Some(d.text.clone())),
        Err(e) => (format!("报错：{}", e.kind()), None),
    };
    let pith = tidy(&pith_decode(bytes, None));
    let pith_v = match &text {
        Some(t) if *t == pith => Verdict::Same,
        _ => Verdict::Differs,
    };
    let pomelo_v = match pomelo_decode(bytes) {
        Err(_) => Verdict::Refused,
        Ok(p) if text.as_ref() == Some(&p) => Verdict::Same,
        Ok(_) => Verdict::Differs,
    };
    (label, pith_v, pomelo_v)
}

#[test]
fn generated_samples() {
    use Verdict::*;
    let mut rows = vec![];
    for s in samples::generate()
        .into_iter()
        .filter(|s| s.expect.encoding.is_some())
    {
        let (label, pith, pomelo) = compare(&s.bytes);
        rows.push(format!("| {} | {label} | {pith:?} | {pomelo:?} |", s.name));
        // 设计稿 §5：UTF-8、带 BOM 的、GBK 和 Pith 一致；UTF-8、带 BOM 的 UTF-16 和 Pomelo 一致。
        match s.name {
            "utf8.txt" | "utf8-bom.txt" | "crlf.txt" | "notes.md" => {
                assert_eq!((pith, pomelo), (Same, Same), "{}", s.name)
            }
            "gbk.txt" | "gb18030.txt" | "gbk.srt" => {
                assert_eq!((pith, pomelo), (Same, Refused), "{}", s.name)
            }
            "utf16le-bom.txt" | "utf16be-bom.txt" => {
                assert_eq!((pith, pomelo), (Same, Same), "{}", s.name)
            }
            // 改进：Pith 当 GB18030 解（乱码）、Pomelo 拒收。
            "big5.txt" | "shift_jis.txt" | "windows-1252.txt" | "utf16le.txt" | "utf16be.txt" => {
                assert_eq!((pith, pomelo), (Differs, Refused), "{}", s.name)
            }
            _ => {}
        }
    }
    eprintln!(
        "| 样本 | engine-txt | Pith | Pomelo |\n| --- | --- | --- | --- |\n{}",
        rows.join("\n")
    );
}

#[test]
fn real_files() {
    let Some(root) = std::env::var_os("ENGINE_TXT_LOCAL")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_dir())
    else {
        eprintln!("没设 ENGINE_TXT_LOCAL，跳过");
        return;
    };
    let dir = root.join("txt/chardet");
    let mut rows = vec![];
    for sub in std::fs::read_dir(&dir).unwrap().flatten() {
        for f in std::fs::read_dir(sub.path()).unwrap().flatten() {
            let bytes = std::fs::read(f.path()).unwrap();
            let (label, pith, pomelo) = compare(&bytes);
            rows.push(format!(
                "| {}/{} | {label} | {pith:?} | {pomelo:?} |",
                sub.file_name().to_string_lossy(),
                f.file_name().to_string_lossy()
            ));
        }
    }
    rows.sort();
    eprintln!(
        "| 文件 | engine-txt | Pith | Pomelo |\n| --- | --- | --- | --- |\n{}",
        rows.join("\n")
    );
}
