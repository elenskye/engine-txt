# HANDOFF

更新：2026-11-28 · v0.3.0 Phase 1 · 本机 Claude Code（站主让 Phase 1、2 一起做，做完 Phase 2 再停）

## 现在在哪

v0.3.0 Phase 1（类型与样本）做完，接着做 Phase 2（EPUB 读取）。Phase 2 做完会重写这一份。

- 版本 0.3.0；`rust-version` 1.85 → 1.88（`zip` 9 要 1.88；顺手按新 clippy 收了几处 `if` 和 `chunks_exact`）。
- 新类型（设计稿 §2 定稿）：`Unit.links`、`Unit.html`、`Meta.tags`、`Meta.warnings`、`Span::Pages`、`UnitKind::Callout { callout }`、`CalloutKind`、`Link`、`LinkKind`、`HtmlHints`。
- `src/markup.rs` 从 Pith 原样搬来（只排了版），带它的 3 个测试；Phase 2 接上前标 `allow(dead_code)`。
- 样本：`src/samples/epub.rs`（照 Pith `fixture.rs` 的三份 + 8 份小书）、`pomelo-note.md`；`samples/wealth/` 是从 Pith 复制的文字。
- 站主给的资料已拷进 `local/`：`local/md/pomelo/`（96 篇见字如面导出）、`local/epub/`（7 本 + 一本 Apple Books 存成文件夹的《全球通史》+ Pith 的两本《国富论》；桌面上那两本《国富论》和 Pith 的逐字节一样，没另存）。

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
