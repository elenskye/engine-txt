# HANDOFF

更新：2026-11-27 · v0.2.0 发版（tag `v0.2.0`）· 本机 Claude Code（站主让本机 Claude 直接做完 Phase 1–6，不经 Codex）

> 准则更新（2026-11-27）：`CLAUDE.md`「二」末尾加了「改用到的引擎」（总仓库 `docs/decisions/0009`）。用到别的引擎就能直接改它、照它的规矩提交和打 tag，动之前读它的 `CLAUDE.md`；改它已有的接口先问站主。

## 现在在哪

v0.2.0 已发版（tag `v0.2.0`，站主已推）。**这一轮：写了 v0.3.0 的计划，没动代码。**

- 站主用提问定了 v0.3.0（`docs/decisions/0006`）：本机 Claude 直接做；EPUB 加 `pages`（纸书页码）范围；EPUB 单元带 HTML 线索、角色判断留在 App；Markdown 以 Pomelo 见字如面的写法为基准；标签和链接单独交出来（`meta.tags`、`Unit.links`）；站主给自己的笔记和 EPUB，不用脱敏。
- 读了 Pith concept-engine（`epub.rs` 857 行、`markup.rs` 504 行、`fixture.rs`、`tests/real_books.rs`）和 Pomelo 见字如面的写法（`modules/tags.rs`、`modules/links.rs`、`modules/articles/export.rs`、`src/modules/articles/bear.ts`），都只读。pulldown-cmark 0.13 已经认双链、公式、GFM 提示框，要自己做的只有 `==高亮==` 和色块、`:pm-图标:`、标签。
- `ROADMAP.md`「v0.3.0」：六期（类型与样本 → EPUB 读取 → 和 Pith 逐字对照 → EPUB 的读和找 → Pomelo 的 Markdown 写法 → 真实文件与收尾），每期做完停下等「进入下一期」；「站主给的资料」一表；用户验收清单的 v0.3.0 一条。
- `docs/design.md`：§2 加了 v0.3.0 要加的接口（草案）、§3.3 EPUB 重写、新 §3.7 Pomelo 的 Markdown 写法、§1 和 §8 补了几条。

## 测试

这一轮只改文档，没跑 `./scripts/check.sh`（代码没动，v0.2.0 发版时通过）。

## 未完成与已知问题

- RTF 只交文字；文本框里的字 textutil 不转（LibreOffice `tdf138210.rtf` 读出来是空的）；每次约 54 ms（起进程）。
- `local/` 的材料都是公开的，没有站主自己的笔记和字幕；用户验收清单里有站主自己看的几条。
- Big5 副本里 4 个字是转换时换成的 `?`（源文件的字 Big5 里没有），不是引擎的问题。
- EPUB 还没做（v0.3）。

## 等站主

1. **看 v0.3.0 的计划**：`ROADMAP.md`「v0.3.0」和 `docs/design.md` §3.3、§3.7，看过说「开工」（或要改哪里）。
2. **放资料**（Phase 2 起用；放 `local/`，不进 Git）：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-txt/local/md/pomelo ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub
   ```

   ```bash
   cp ~/Documents/GitHub/pith/local/wealth-of-nations/*.epub ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub/
   ```

   - **笔记**：Pomelo → 见字如面 → 选一个标签或「全部」→ 导出 → Markdown，存到一个文件夹，把整个文件夹（带附件文件夹）拷进 `local/md/pomelo/`。有标签、柚子链接、嵌入的笔记、高亮、提示框、公式的最好。
   - **电子书**：自己的 EPUB 放进 `local/epub/`：中文、英文各一两本；最好有一本出版社正版、带纸书页码的；有一本带版权保护的也行（核对报 `drm`）。
3. **验收**（不挡开发）：v0.2.0 那条还在 `ROADMAP.md`「用户验收清单」。

## 下一轮

站主说开工后做 v0.3.0 Phase 1：类型与样本（版本号改 0.3.0；`Unit.links`、`Unit.html`、`Meta.tags`、`Meta.warnings`、`Span::Pages`、`UnitKind::Callout`；`zip` 依赖；`markup.rs` 原样搬来；EPUB 和见字如面写法的生成样本）。做完停下等「进入下一期」。
