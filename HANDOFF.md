# HANDOFF

更新：2026-11-27 · v0.2.0 Phase 4 · 本机 Claude Code（站主让本机 Claude 直接做，不经 Codex）

> 准则更新（2026-11-27）：`CLAUDE.md`「二」末尾加了「改用到的引擎」（总仓库 `docs/decisions/0009`）。用到别的引擎就能直接改它、照它的规矩提交和打 tag，动之前读它的 `CLAUDE.md`；改它已有的接口先问站主。

## 现在在哪

v0.2.0 Phase 1–4 完成（没打 tag）。能读 txt、Markdown、字幕、RTF（macOS），能按范围读一段；下一步 Phase 5 工具包和 `txt_find`。

这一轮（Phase 1、2 遗留 + Phase 3、4）：

- **遗留**（commit `cab2359`）：钉 engine-core `v0.2.0`（GitHub 上的 tag），删掉 `src/cancel.rs`，`Cancel`、`Cancelled`、`Source` 改成它的再导出（`decisions/0002` 开头记了一笔）。补 HZ 编码（`src/encoding.rs`：7 位、带 `~{` 且每段都用 `~}` 关上才认；也能指定 `hz-gb-2312`），真实 HZ 文件和 Python 的 `hz` 解码逐字一样，26 份真实文件现在全对。没有空行、靠段首缩进的小说改成在缩进处分段（行首全角空格，或两个以上半角空格后接非 ASCII 的字；代码缩进不算）。
- **Phase 3**（commit `f3d90df`）：`src/markdown.rs`（pulldown-cmark：最外层的块各一个单元、列表按项；标题路径、本节第几段、起止行；front matter 进 `meta`；目录树）、`src/subtitles.rs`（srt、vtt：漏空行也能拆，去样式标记，`<v 说话人>` → 「说话人：」，`NOTE`/`STYLE`/`REGION` 跳过）。和 Pomelo `split_text` 的对照 `docs/compare-markdown.md`：本仓库 7 份真实文档节边界一样，只差 Setext 等 4 种 Pomelo 判错的写法。
- **Phase 4**（这一笔）：`src/rtf.rs`（macOS 上字节从标准输入交给 `textutil`，等的时候查取消、取消就杀；读坏文件 textutil 也退 0，看 stderr 报 `damaged`；实测选 textutil 不选 AppKit，`decisions/0004`）。`src/read.rs`：`Span`（行、节、字幕条、时间，外加从一行中间起的 `Column`）、`Document::select`、`Document::read` → `Excerpt { text, units, chars, next }`，太长截在单元边上，`next` 序列化后就是下一次 `txt_read` 的参数。
- 「转交」（HTML、PDF、Office、CSV、图片交 `other_engine`）Phase 2 就做了，这一轮补了提示的测试。

改的文件：`Cargo.toml`、`Cargo.lock`、`src/{lib,encoding,text,types,error,subtitles,markdown,rtf,read}.rs`（删 `src/cancel.rs`）、`tests/{txt,markdown,subtitles,read,legacy,real_files}.rs`、`docs/design.md`（§2、§3.1、§3.2、§3.4、§3.5、§8）、`docs/compare-decode.md`、`docs/compare-markdown.md`、`docs/decisions/0002`、`0004`、`README.md`、`ROADMAP.md`、`CHANGELOG.md`、`THIRD_PARTY.md`、本文件。

## 测试

- `./scripts/check.sh`：通过（fmt、test、clippy，带不带 `samples` 两组）。带 `samples` 时：单元测试 49，集成测试 `txt` 9、`markdown` 5、`subtitles` 3、`read` 4、`legacy` 4、`samples` 3、`real_files` 2，文档测试 1。
- `ENGINE_TXT_LOCAL=$PWD/local cargo test --features samples --test real_files --test legacy -- --nocapture`：通过，26 份真实编码样本全对（含 HZ）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：通过（RTF 在 Linux 上交 `unsupported`）。
- `tests/read.rs` 对每份能读的样本用 max_chars = 1、30、700、5000 顺着 `next` 读到底：每个字都读到、只读一次。

## 未完成与已知问题

- Markdown 单元的文字是原文，find 比原文时跨行内标记的整句（`有**粗体**和`）找不到，按词能找到；Phase 5 定要不要去掉行内标记再比。
- 段首缩进分段、2000 字切段的阈值只在生成样本上核对过，等真实网文（Phase 6）。
- RTF 只交文字；粗体、表格线不留。读成百上千个 RTF 时每个约 54 ms（起进程），到时再看要不要进程内读。
- 时间段读字幕时，文件里没按时间排的字幕会把夹在中间、不重叠的几条也带上（取第一条到最后一条重叠的之间）。
- 还没有工具清单、命令行、`txt_find`（Phase 5）。

## 等站主

1. **推送**：

   ```bash
   git -C ~/Documents/GitHub/personal-engine-studio/engine-txt push
   ```

   engine-txt 钉的 engine-core `v0.2.0` 已经在 GitHub 上了，不用先推别的。
2. **真实文件**（Phase 6、v0.3 用，放 `local/`，不进 Git）：几份 GBK、Big5 的长 txt（老网站下载的小说最好，核对段首缩进分段）→ `local/txt/`；几份自己的 Markdown 笔记 → `local/md/`；几个 srt / vtt → `local/subtitles/`；几个 RTF → `local/rtf/`；EPUB：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/md ~/Documents/GitHub/personal-engine-studio/engine-txt/local/subtitles ~/Documents/GitHub/personal-engine-studio/engine-txt/local/rtf
   ```

   ```bash
   cp ~/Documents/GitHub/pith/local/wealth-of-nations/*.epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub/
   ```

## 下一轮

Phase 5：照 engine-core `CHANGELOG.md`「各引擎怎么接」——`tools/` 下 `txt_info`、`txt_outline`、`txt_read`、`txt_find` 四份清单（`txt_read` 的参数就是 `Span` 的四种 + `column`、`max_chars`，`next` 直接用 `Excerpt.next`），`Toolkit::new` 注册，错误用 `Error::kind()` 映射成 `ToolError::of`，`txt_find` 用 `Document::select` 挑范围、逐单元交 `Finder`、`Unit::locate` 收窄位置；命令行 `src/bin/engine-txt.rs` 交回 `cli::run`；`docs/toolkit.md` 定稿。站主说「进入下一期」再开。
