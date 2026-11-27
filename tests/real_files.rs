//! 站主给的真实副本（`local/`，不进 Git）的批量读取。环境变量 `ENGINE_TXT_LOCAL` 指向那个目录，没设就跳过：
//! `ENGINE_TXT_LOCAL=$PWD/local cargo test --test real_files -- --nocapture`

use std::path::{Path, PathBuf};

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

#[test]
fn lists_local_files() {
    let Some(root) = root() else {
        eprintln!("没设 ENGINE_TXT_LOCAL，跳过");
        return;
    };
    let mut files = vec![];
    walk(&root, &mut files);
    files.sort();
    for f in &files {
        eprintln!("{}", f.strip_prefix(&root).unwrap_or(f).display());
    }
}
