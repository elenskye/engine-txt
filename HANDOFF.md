# HANDOFF

更新：2026-11-27 · v0.2.0 Phase 1 · 本机 Claude Code（站主让本机 Claude 直接做 Phase 1、2，不经 Codex）

## 现在在哪

v0.2.0 Phase 1 完成：类型、生成样本、`local/` 批量读取骨架。还没有 `open`（Phase 2）。

- 类型：`src/types.rs`（`Document`、`Meta`、`Encoding`、`DetectedBy`、`Newline`、`FrontMatter`、`OutlineItem`、`Unit`、`UnitKind`、`PageBreak`、`Anchor`、`NoteRef`、`Options`）、`src/loc.rs`（`Loc`、`label`、`Unit::locate` 用的收窄）、`src/error.rs`（`Error`、`OtherFormat`，带 `kind`、`hint`、`retry`）、`src/cancel.rs`（`Cancel`、`Source` 的占位，`decisions/0002`）。设计稿 §2 已按代码定稿。
- 样本：feature `samples` 的 `samples::generate()`，40 份（编码、换行、分段、扩展名、二进制、别的引擎、Markdown、字幕、RTF、EPUB 开头）；`cargo run --example samples --features samples` 写进 `samples/out/`。
- 真实文件骨架：`examples/probe.rs`（列 `local/` 下的文件）、`tests/real_files.rs`（`ENGINE_TXT_LOCAL` 指路径，没设就跳过）。
- `local/txt/chardet/`：站主同意后从 github.com/chardet/test-data 下的 26 个真实编码样本（Big5、GB18030、GBK、HZ、UTF-16、UTF-8、Shift_JIS、CP932），不进 Git。
- 决定：`decisions/0002`（Cancel、Source 占位）、`0003`（不在计划里的扩展名当 txt 读，CSV 交 excel）。

## 测试

- `./scripts/check.sh`：通过（加了 `--features samples` 那一组）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：通过。

## 下一轮

Phase 2：编码识别、二进制判定、换行统一、分段、`open` / `from_bytes`、和 Pith、Pomelo 旧 `decode` 的对照记录。
