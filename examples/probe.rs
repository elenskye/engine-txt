//! 把一个目录（默认 `local/`）下的真实文件逐个列一遍，给人看：
//! `cargo run --example probe -- [目录]`

use std::path::{Path, PathBuf};

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "local".into()));
    if !root.is_dir() {
        eprintln!("没有 {}，跳过", root.display());
        return;
    }
    let mut files = vec![];
    walk(&root, &mut files);
    files.sort();
    for f in files {
        let rel = f.strip_prefix(&root).unwrap_or(&f).display().to_string();
        let size = std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
        println!("{rel}\t{size} 字节");
    }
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
