# HANDOFF

更新：2026-11-27 · v0.1.0 计划 · Claude Code

## 现在在哪

v0.1.0：只有计划和骨架，没有可用的接口。写了 `CLAUDE.md`（「一」到「五」照抄总仓库 `GUIDE.md`，用总仓库的 `scripts/compose-claude.py` 生成）、`README.md`、`ROADMAP.md`（版本表到 1.0、v0.2.0 的 Phase 计划）、`CHANGELOG.md`、`docs/design.md`、`docs/toolkit.md`、`docs/decisions/0001`、`THIRD_PARTY.md`、`Cargo.toml`、`src/lib.rs`（只有 `VERSION` 和版本测试）。

## 测试

- `./scripts/check.sh`：通过（`cargo fmt --check`、`cargo test` 1 个、`cargo clippy --all-targets -D warnings`）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets`：通过。

## 未完成与已知问题

- 全部功能都还没做，见 `ROADMAP.md` v0.2.0。
- v0.2.0 Phase 5（工具包和 `txt_find`）要等 engine-core 发出 v0.2.0 的 tag。

## 等站主

1. **GitHub 仓库**：建 `elenskye/engine-txt`，加远端并推：

   ```bash
   git -C ~/Documents/GitHub/personal-engine-studio/engine-txt remote add origin https://github.com/elenskye/engine-txt.git
   ```

   ```bash
   git -C ~/Documents/GitHub/personal-engine-studio/engine-txt push -u origin main
   ```

2. **看 v0.2.0 的计划**：`ROADMAP.md`「v0.2.0」和 `docs/design.md`，看过说一声就能开工。
3. **真实文件的副本**（v0.2 Phase 6 和 v0.3 用，放 `local/`，不进 Git）：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-txt/local/txt ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/md ~/Documents/GitHub/personal-engine-studio/engine-txt/local/subtitles
   ```

   ```bash
   cp ~/Documents/GitHub/pith/local/wealth-of-nations/*.epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub/
   ```

   再往这几个文件夹里放：GBK、Big5、UTF-16 的 txt 各几份（老网站下载的小说、旧文档都行）→ `local/txt/`；再一两本中文、英文 EPUB，最好有一本带纸书页码（出版社正版的常有）→ `local/epub/`；几份自己的 Markdown 笔记 → `local/md/`；几个 srt / vtt 字幕 → `local/subtitles/`。

## 下一轮

站主看过计划后 → 让 Codex 做 v0.2.0 Phase 1：「读 engine-txt 的 AGENTS.md、HANDOFF.md、ROADMAP.md『v0.2.0』、docs/design.md；做 Phase 1（类型、生成样本、真实文件骨架），做完写 HANDOFF」。Codex 做完回到本机 Claude 审核、commit。
