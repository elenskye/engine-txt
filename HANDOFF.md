# HANDOFF

更新：2026-11-27 · v0.2.0 发版（tag `v0.2.0`）· 本机 Claude Code（站主让本机 Claude 直接做完 Phase 1–6，不经 Codex）

> 准则更新（2026-11-27）：`CLAUDE.md`「二」末尾加了「改用到的引擎」（总仓库 `docs/decisions/0009`）。用到别的引擎就能直接改它、照它的规矩提交和打 tag，动之前读它的 `CLAUDE.md`；改它已有的接口先问站主。

## 现在在哪

v0.2.0 做完、打了 tag `v0.2.0`（本机，等站主推）。txt、Markdown、字幕、RTF（macOS）能读；按范围读一段；统一的 `txt_find`；工具包 `txt_info`、`txt_outline`、`txt_read`、`txt_find` 和命令行 `engine-txt`。下一步 v0.3.0 EPUB，先写 Phase 计划。

这一轮（Phase 5、6 和前几期的待办）：

- **Phase 5**（commit `c477058`）：`tools/` 四份清单、`src/tools.rs`（`toolkit`、`manifest`、`call`；错误带引擎自己的细节；读出原文的结果都带「文件里的文字是资料」一句，原文包在 `<file-text>` 里）、`src/find.rs`（`engine_txt::find`：范围挑单元，Markdown 去掉行内标记再比，`Unit::locate` 收窄位置）、`src/bin/engine-txt.rs`、`docs/toolkit.md` 定稿。
- **前几期的待办**：Markdown 跨行内标记的整句现在找得到（`markdown::Plain`）；按时间读字幕时跳过没按时间排、夹在中间的不重叠的条；标题的 `{#id}` 不进标题、放进 `ids`。
- **Phase 6**（这一笔）：站主让本机 Claude 从网上找公开材料（来源和许可证见 `local/SOURCES.md`，不进 Git）：两版《红楼梦》（Gutenberg 繁体、网文排版简体，公有领域）和本机转出的 GBK + CRLF、Big5、UTF-16 副本；Blender《Sintel》《Tears of Steel》的社区字幕（有 GBK、UTF-16 的）；web-platform-tests 的 WebVTT；LibreOffice、pandoc 的 RTF；Vue 中文文档、Rust 中文书、Rust 博客、CommonMark README。真实材料逼出来的改动：
  - 中文 txt 的分段（`decisions/0005`）：中文硬折行的块里，一行缩进也分段，短行后面另起一段——章回标题、「（本章完）」、诗句不再和上一段拼在一起。
  - srt 改成按行找时间行：《Tears of Steel》中文字幕在序号、时间、文字之间都空一行，原来按空行分块拆错（0 条）；繁体那份原来少认一条。
  - RTF 让 textutil 写 UTF-16（pandoc 的 `unicode.rtf` 有没配对的代理，写 UTF-8 会失败），一行一段（原来整份一段）。
- 核对（`tests/real_files.rs`，`ENGINE_TXT_LOCAL` 指向 `local/` 才跑）：编码副本和原文分出的单元逐字一样；三份小说各随机截 300 段原文、照着打去找，900 段全在原处整句找到（含用简体找繁体）；「林黛玉」整本 20 处（18 处在一行里、2 处被换行拆开，Python 数过）都找到；真实 srt 的时间行全认出来；68 份 `local/` 文件顺着 `next` 都读得到底。
- 速度（release，命令行一次调用含读文件、解码、分段）：1.7 MB 的 GBK 小说 `txt_info` 0.17 秒、整本 `txt_find` 0.21 秒、`txt_read` 0.15 秒；字幕 0.02 秒。

改的文件：`Cargo.toml`、`Cargo.lock`、`tools/*.json`、`src/{lib,tools,find,read,text,markdown,subtitles,rtf}.rs`、`src/bin/engine-txt.rs`、`tests/{tools,real_files,legacy,txt}.rs`、`docs/{design,toolkit,compare-markdown}.md`、`docs/decisions/0005`、`README.md`、`ROADMAP.md`、`CHANGELOG.md`、`THIRD_PARTY.md`、本文件。

## 测试

- `./scripts/check.sh`：通过（fmt、test、clippy，带不带 `samples` 两组）。
- `ENGINE_TXT_LOCAL=$PWD/local cargo test --features samples -- --nocapture`：通过（含 `real_files` 7 项、`legacy` 4 项）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：通过，没有警告。
- 命令行：`tests/tools.rs` 跑 `tools`、`describe`、`call`（成功、工具出错退出码 1、参数错退出码 2）；四份清单的例子都跑通。

## 未完成与已知问题

- RTF 只交文字；文本框里的字 textutil 不转（LibreOffice `tdf138210.rtf` 读出来是空的）；每次约 54 ms（起进程）。
- `local/` 的材料都是公开的，没有站主自己的笔记和字幕；用户验收清单里有站主自己看的几条。
- Big5 副本里 4 个字是转换时换成的 `?`（源文件的字 Big5 里没有），不是引擎的问题。
- EPUB 还没做（v0.3）。

## 等站主

1. **推送**（engine-core `v0.2.0` 早已在 GitHub 上，直接推 engine-txt）：

   ```bash
   git -C ~/Documents/GitHub/personal-engine-studio/engine-txt push origin main --tags
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」v0.2.0 那条，四条命令跑一遍看中文读起来顺不顺；方便的话换成自己的一份 GBK 小说和一份 Markdown 笔记。
3. **v0.3.0 EPUB 要的书**：Pith 本机的两本复制过来；最好再有一本带纸书页码的中文正版 EPUB：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub
   ```

   ```bash
   cp ~/Documents/GitHub/pith/local/wealth-of-nations/*.epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub/
   ```

## 下一轮

v0.3.0 EPUB：先在 `ROADMAP.md` 写 Phase 计划（设计稿 §3.3：从 Pith concept-engine 搬 `markup`、`epub`，逐字对出不变；`txt_find`、`txt_outline` 覆盖 EPUB；`drm`），站主看过再做。站主说开工再开。
