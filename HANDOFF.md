# HANDOFF

更新：2026-11-28 · v0.3.0 发版（tag `v0.3.0`）· 本机 Claude Code（站主让 5、6 两期一起做）

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。`Cargo.toml` 钉 engine-core 的 git tag `v0.4.1`（已推，和 `Cargo.lock` 是同一个 commit，没有本机路径的 `[patch]`）。

## 现在在哪

v0.3.0 六期都做完了，打了 tag `v0.3.0`，**没推**。下一步 v0.4.0 接第一个 App，开工前问站主先接哪家（建议 Pith）。每期做了什么见 `ROADMAP.md`「做完的版本」，接口变化见 `CHANGELOG.md`。

### Phase 5：Pomelo 见字如面的写法（`9e6bd76`）

- `src/pomelo.rs` 照抄 Pomelo 的规则认标签（`tags.rs`）、柚子链接（`links.rs`）、Bear 的记号和提示框（`bear.ts`）；哪里是代码照 pulldown-cmark。`meta.tags`、`Unit.links`、`UnitKind::Callout`；find 比的字和标题去掉记号，柚子链接换成显示的字，公式留原文（`decisions/0009`）。
- 修了 v0.2 的错：pulldown-cmark 把文档中间两条 `---` 之间的正文当成 front matter，站主 6 篇笔记丢了 36 个单元。现在只认文件开头的那一块。
- 和 Pomelo 照抄的函数比：119 份文档、100 个标签、83 个柚子链接全部一样；96 篇笔记的切节和 `split_text` 一样；和开工前存的结果比，不该变的一处没变（`docs/compare-markdown.md`）。

### Phase 6：真实文件与收尾（本轮）

- **带页码的中文书**（站主没有，照站主的建议造）：`examples/paged_epub.rs` 往站主的《动物农场》（EPUB 2，塞进 `toc.ncx` 的 `pageList`）和《全球通史》（EPUB 3，加一份只有 `page-list` 的 nav）里插 16 个分页点（第 21–36 页，一半在段中间），存成 `local/epub/…（加了页码表）.epub`。
  - 两本和 Pith 逐块一致（`docs/compare-epub.md`），每一页单读、合起来不重不漏，段中间换页处前后截段去找，页码各是各的（16/16）。
- **版权保护**（站主没有，照站主的建议造）：生成样本照几种 DRM 在 `META-INF/` 里留下的样子拼：
  - Adobe ADEPT（原有的 `encrypted.epub`）、Readium LCP（`license.lcpl`，中文文件名百分号编码）、Apple FairPlay（`sinf.xml`）、Kobo（没有 `encryption.xml`，正文是密文），都报 `drm`；
  - 对照：只加密图片的照读、记一条提示；Apple 的显示设置、`iTunesMetadata.plist`、calibre 书签加混淆字体的照读。
  - 为 Kobo 这类加了一条：正文本身像密文（去掉 BOM 和空白后不是 `<` 起头，开头 1 KB 有 NUL 或不是 UTF-8）也报 `drm`（`decisions/0007`）。十一本书都没误报。
- **笔记批量核对**：101 份 Markdown 从 find 比的字里随机截 3030 段去找，全部找回原来那一节那一段。
- HANDOFF 留下的：
  - 提示框 find 比的字开头多出的换行去掉了；
  - 企鹅版的章路径长：它是上下两册的合订本，最外层分的是两册（各有自己的 Contents、Preface），去掉就分不清，照实留着；
  - `tests/real_files.rs`、`examples/probe.rs` 不再把 `local/compare/`、`local/baseline/` 当资料读。之前说的「432 份读到底」里混进了 `compare/target` 下的文件，真实资料是 175 份。
- 文档：README、CHANGELOG（v0.3.0）、`docs/toolkit.md`、`docs/design.md`（§1 的旧草案表、§3.6、§4 的过时说法精简掉）、ROADMAP（做完的两版压成摘要，验收清单换成本机就有的文件）、`local/SOURCES.md`。

## 测试

- `./scripts/check.sh`：**通过**（fmt、`cargo test`、clippy `-D warnings`，带不带 `samples` 两组）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets`，带不带 `--features samples`：**都通过**。
- 真实文件（先跑 `cd local/compare && cargo run --release -- "$PWD/.."`）：`ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test real_files --test baseline --test pomelo --test compare --test legacy -- --nocapture`：**全部通过**。
  - EPUB：十一本书（九本真书 + 两本加了页码表的）每本随机截 300 段找回原处（企鹅版 299/300，原来就这样，阈值 98%）；每一节（一共 1070 节）、每一页（企鹅版 566 页、两本中文各 16 页）单读不重不漏；段中间换页处前后：企鹅版 919/919、中文两本各 16/16。
  - Markdown：见上面 Phase 5、6。
  - 175 份真实资料顺着 `next` 读到底。
- 新加的测试：`tests/epub.rs` 的 `drm_in_its_several_shapes`；`src/epub.rs` 的 `encrypted_bytes_are_told_from_text`；`tests/real_files.rs` 的 `real_epub_page_breaks_are_found_on_both_sides`、`random_markdown_snippets_are_found_where_they_came_from`。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。站主以后有真书，拖进 `local/epub/` 跑真实文件那几组就行。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的（v0.2 起照旧）。

## 等站主

1. **push**：本仓库的 `main` 和 tag `v0.3.0`（engine-core 不用推，`v0.4.1` 已在 GitHub）：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.0
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」v0.3.0 那几条。
3. 开 v0.4.0 前定**先接哪家 App**。

## 下一轮

站主定了先接哪家，就在那个 App 的仓库开 v0.4.0（程度问站主），引擎这边按需补接口（补了就是 engine-txt 的补丁号）。建议 Pith：拿 `tests/compare.rs` 的对照办法证明替掉 concept-engine 的 `epub`、`markup` 后逐块不变。
