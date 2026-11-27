# Markdown 切节：和 Pomelo `split_text` 的对照（v0.2 Phase 3）

2026-11-27，本机 Claude。`tests/legacy.rs` 照抄 Pomelo `src-tauri/src/youzi/files.rs::split_text`（只读，不改一个字），比两边在哪些行开新节。Pomelo 按行看：去掉首尾空白后以 1–6 个 `#` 加空白开头、不在 ``` / ~~~ 围栏里的就是标题；engine-txt 用 pulldown-cmark（CommonMark + GFM 表格）。Pomelo 每节再按 6000 字切块，那是它知识库的事，留在 App。

```bash
cargo test --features samples --test legacy -- --nocapture markdown where
```

## 结果

| 文件 | 节数（engine-txt / Pomelo） | 只有 engine-txt 开新节的行 | 只有 Pomelo 开新节的行 |
| --- | --- | --- | --- |
| `notes.md`（生成样本） | 4 / 2 | 35、40（两个 Setext 标题） | 无 |
| 本仓库 `README.md`、`ROADMAP.md`、`HANDOFF.md`、`CHANGELOG.md`、`docs/design.md`、`docs/toolkit.md`、`docs/compare-decode.md` | 一样（3–16 节） | 无 | 无 |
| `local/md/`（v0.2 Phase 6 的公开文档）：Vue 中文文档两篇、Rust 中文书一章、Rust 博客一篇 | 一样（2–18 节） | 无 | 无 |
| `local/md/commonmark-readme.md`（整篇用 Setext 标题） | 6 / 0 | 6 个 Setext 标题 | 无 |

## 已知的差别（`where_pomelo_and_commonmark_differ` 每次都测）

| 写法 | engine-txt | Pomelo |
| --- | --- | --- |
| Setext 标题（下一行是 `===` / `---`） | 标题 | 正文 |
| 缩进四格的 `# …`（缩进代码块） | 代码 | 标题 |
| front matter 里的 `# 注释` | 不进正文 | 标题 |
| HTML 块里的 `# …` | HTML 块 | 标题 |

都是 engine-txt 照 CommonMark 对、Pomelo 的按行判断错。接入 Pomelo 时这几种写法的节会变，影响很小（真实笔记里少见），接入那一版写进它的对照。
