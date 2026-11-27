# HANDOFF

更新：2026-11-27 · v0.2.0 Phase 2 · 本机 Claude Code（站主让本机 Claude 直接做 Phase 1、2，不经 Codex）

> 准则更新（2026-11-27）：`CLAUDE.md`「二」末尾加了「改用到的引擎」（总仓库 `docs/decisions/0009`）。用到别的引擎就能直接改它、照它的规矩提交和打 tag，动之前读它的 `CLAUDE.md`；改它已有的接口先问站主。

## 现在在哪

v0.2.0 Phase 1、2 完成（没打 tag）。能读纯文本：认编码、统一换行、分段、行号；其余格式认得出、还读不了。

**Phase 1（commit `ddf3fa8`）**：类型（`src/types.rs`、`src/loc.rs`、`src/error.rs`、`src/cancel.rs`）、40 份生成样本（`src/samples.rs`，feature `samples`；`cargo run --example samples --features samples` 写进 `samples/out/`）、`local/` 批量读取骨架、`check.sh` 加 `samples` 那一组。设计稿 §2 按代码定稿。

**Phase 2（这一轮）**：

- `src/encoding.rs`：`decode(bytes, encoding)`。顺序：指定 → BOM → 没有 BOM 的 UTF-16 → 二进制 → 合法 UTF-8（含 ISO-2022-JP）→ XML 声明 → chardetng 猜。没有 BOM 的 UTF-16 改成看「锚点」（高字节为 0 的 ASCII 和，。、：？！；），因为纯中文的 UTF-16 几乎没有 0 字节、旧编码的字节按 UTF-16 读又大多像汉字（设计稿 §3.1 写了原因）。
- `src/detect.rs`：`detect(name, head)`，先看扩展名、再看开头（`decisions/0003`：不在计划里的扩展名是文字就当 txt，CSV 交 excel）。
- `src/text.rs`：空行分段；超过 2000 字先按整行装，单独一行太长按句末切，找不到才硬切；每块都是原文的连续一段，行号照原文。
- `src/lib.rs`：`open`、`from_bytes`（大小上限、取消、目录报 `not_text`）。Markdown、字幕、RTF 现在报 `Unsupported`，EPUB 到 v0.3。
- 对照记录 `docs/compare-decode.md`：Pith 一致的（UTF-8、带 BOM、GBK 系）仍一致；Big5、日文、没有 BOM 的 UTF-16 从乱码变对；Pomelo 拒收的 GBK、Big5 能读了。
- 真实文件：`local/txt/chardet/` 的 26 份（站主同意后从 github.com/chardet/test-data 下的，版权归原发布者，不进 Git），25 份和按目录名的编码强制解出来的逐字一样；HZ 那 1 份认不出（encoding_rs 不支持 HZ，按 UTF-8 原样交回），记为已知。
- 速度：20 MB 的 GBK 小说（23 万行）release 下 0.5 秒、内存约 126 MB。

改的文件：`Cargo.toml`、`src/{lib,encoding,detect,text,samples}.rs`、`tests/{txt,legacy,real_files}.rs`、`examples/probe.rs`、`docs/design.md`（§3.1、§6、§8）、`docs/compare-decode.md`、`README.md`、`ROADMAP.md`、`CHANGELOG.md`、本文件。

## 测试

- `./scripts/check.sh`：通过（fmt、test、clippy，带不带 `samples` 两组；单元测试 32 个，集成测试 `samples` 3、`txt` 7、`legacy` 2、`real_files` 2，文档测试 1）。
- `ENGINE_TXT_LOCAL=$PWD/local cargo test --features samples --test real_files --test legacy -- --nocapture`：通过（26 份真实文件，结果表打在输出里）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：通过。

## 未完成与已知问题

- 不支持 HZ 编码（Usenet 年代的 7 位编码）：按 UTF-8 原样交回 `~{…~}`。要支持时加在 `src/encoding.rs`。
- 没有空行、一行一段的小说按整行装成约 2000 字一块，不按行首的全角空格分段；阈值和这个做法等真实网文（Phase 6）再核对。
- 只有 25 份真实中文、日文样本，都不长（最大 270 KB）；真正的 GBK、Big5 小说 txt 还没核对。
- Phase 4 里的「转交」（HTML、PDF、Office 交 `other_engine`）已经在 Phase 2 做了，Phase 4 只剩 RTF 和读的范围、`max_chars`。
- `Cancel`、`Source` 是占位，Phase 5 换成 engine-core 的。

## 等站主

1. **推送**：远端 `origin` 已经加好，推这两笔 commit：

   ```bash
   git -C ~/Documents/GitHub/personal-engine-studio/engine-txt push
   ```

2. **真实文件**（Phase 6、v0.3 用，放 `local/`，不进 Git）：几份 GBK、Big5 的长 txt（老网站下载的小说最好，核对分段）→ `local/txt/`；几份自己的 Markdown 笔记 → `local/md/`；几个 srt / vtt → `local/subtitles/`；EPUB 照 v0.1.0 时说的：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/md ~/Documents/GitHub/personal-engine-studio/engine-txt/local/subtitles
   ```

   ```bash
   cp ~/Documents/GitHub/pith/local/wealth-of-nations/*.epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub/
   ```

## 下一轮

Phase 3：Markdown（`pulldown-cmark`，标题路径、本节第几段、起止行、front matter、目录；和 Pomelo `split_text` 的节边界对照）和字幕（srt、vtt，去样式标记，按序号和时间取）。样本已经在 `samples::generate()` 里（`notes.md`、`plain.md`、`movie.srt`、`talk.vtt`、`gbk.srt`），`tests/txt.rs` 里它们现在断言 `unsupported`，做完改成真的断言。站主说「进入下一期」再开。
