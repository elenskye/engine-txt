# ROADMAP

现在：**v0.3.1 完成**（tag `v0.3.1`，2026-11-29）。下一步 v0.4.0 接第一个 App，**先接哪家开工前问站主**。引擎自己还缺什么、候选怎么排见 `docs/txt-capabilities.md`，做不做、哪一版做由站主定。

分工见 `CLAUDE.md`「二」：Codex 在本机实施，本机 Claude 审核、commit、打 tag。云端 Claude 不做本引擎。1.0.0 = 引擎完成 + 用到它的 App（Pith、Pomelo、Peck）都接上并通过验收。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-txt | 完成（没打 tag） |
| v0.2.0 | txt（猜编码）、Markdown（标题路径、front matter、代码块、表格）、字幕 srt / vtt、RTF（Mac，借 `textutil`）；HTML 交给 engine-web；`txt_info`、`txt_outline`、`txt_read`、`txt_find`；工具包和命令行 | engine-txt | 完成（tag `v0.2.0`） |
| v0.3.0 | EPUB（从 Pith concept-engine 搬，和 Pith 逐块一致）；按纸书页码读和找；加密的报 `drm`；Markdown 以 Pomelo 见字如面的写法为准，标签和链接单独交出来；编码识别搬进 engine-core | engine-txt | 完成（tag `v0.3.0`） |
| v0.3.1 | 整理文档；和别家 Harness、三家 App 比文字能力（`docs/txt-capabilities.md`） | engine-txt | 完成（tag `v0.3.1`） |
| v0.4.0 | 接第一个 App（建议 Pith：替掉 concept-engine 的 `epub`、`markup`，能逐块对出不变） | 那个 App 为主，引擎补接口 | 大纲 |
| v0.5.0 | 接第二个 App（建议 Pomelo：`youzi/files.rs` 的 `decode`、Markdown 切节、标签和柚子链接；知识库收不收 EPUB、GBK txt 接入时问站主） | 同上 | 大纲 |
| v0.6.0 | 接第三个 App（建议 Peck：读文件工具的非 UTF-8 文字，要不要读 EPUB 接入时问站主） | 同上 | 大纲 |
| v1.0.0 | 完成体：冻结接口和工具清单，三家钉 v1.0.0 回归 | 全部 | 大纲 |

App 那边每次接入是它自己的一个版本，程度到时问站主；同一个 App 一次只接一个引擎。

## 做完的版本

每版改了什么见 `CHANGELOG.md`，为什么这样做见 `docs/decisions/`，和三家旧实现的对照见 `docs/compare-*.md`。

- **v0.2.0**（2026-11-27，6 个 Phase）：骨架与样本 → txt 与编码 → Markdown 与字幕 → RTF 与转交 → 工具包与 find（钉 engine-core `v0.2.0`）→ 真实文件与收尾。
- **v0.3.0**（2026-11-28，6 个 Phase，`decisions/0006`）：
  1. 类型与样本（`d0e481b`）；
  2. EPUB 读取（`7c1d197`，`decisions/0007`）；中间把编码识别搬进 engine-core（`80ea2eb`，钉 `v0.4.1`）；
  3. 和 Pith 逐字对照（`8876bf8`，`docs/compare-epub.md`）；
  4. EPUB 的读和找（`9386766`，`decisions/0008`）；
  5. Pomelo 的 Markdown 写法（`9e6bd76`，`decisions/0009`，`docs/compare-markdown.md`）；
  6. 真实文件与收尾（`b8d5f8a`）：站主手头没有带纸书页码的中文书、带版权保护的书，照站主的建议自己造（两本加了页码表的中文书、几种 DRM 在 `META-INF/` 里的样子）。
- **v0.3.1**（2026-11-29，补丁）：只动文档。设计稿重排（三家旧读法并进 §0，接口写成现在的样子，样本改成表），依赖表、规则里过时的说法改掉；写了能力对比 `docs/txt-capabilities.md`。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发。在 engine-txt 目录里先 `cargo build --release --bin engine-txt`：

- [ ] v0.2.0：看中文读起来顺不顺、位置对不对；最好再换成自己的一份 GBK 小说：
  - `./target/release/engine-txt call txt_info '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt"}'`：编码是「GBK（猜的）」、换行 CRLF。
  - `./target/release/engine-txt call txt_read '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt","lines":"1058-1070"}'`：「（本章完）」和第 6 回的标题各占一段。
  - `./target/release/engine-txt call txt_find '{"file":"local/txt/novels/hongloumeng-gutenberg.big5.txt","query":"刘姥姥","max_hits":5}'`：简体找繁体，交回行号和前后文。
  - `./target/release/engine-txt call txt_outline '{"file":"local/md/vue-zh-reactivity.md"}'`，再挑一个目录序号用 `txt_read` 的 `section` 读。
- [ ] v0.3.0：
  - `./target/release/engine-txt call txt_read '{"file":"local/epub/动物农场（加了页码表）.epub","pages":"22-23"}'`：从第二章第 5 段的第 29 个字起（第 22 页在段中间开始），段中间换页的地方插「〔第 23 页〕」，读起来顺。页码是造的，看的是截得对不对、标记读得顺不顺。
  - `./target/release/engine-txt call txt_find '{"file":"local/epub/动物农场（加了页码表）.epub","query":"那么，我还可不可以在我的鬃毛上扎缎带"}'`：交回「第二章，第 6 段，第 22 页」。
  - `./target/release/engine-txt call txt_outline '{"file":"local/epub/一九八四.epub"}'`：和阅读器里的目录一样；挑一章用 `txt_read` 的 `section` 读，开头结尾对。
  - `./target/release/engine-txt call txt_info '{"file":"local/md/pomelo/NUS-ISS/asd/Agile Software Development.md"}'`：标签 `#NUS-ISS/asd` 和 Pomelo 里这篇的一样，柚子链接 18 个。
  - `./target/release/engine-txt call txt_outline '{"file":"local/md/pomelo/NUS-ISS/msd/android/Android Resource.md"}'`：标题里没有 `==🔴`、折叠记号（「R 类【考点】」）；用 `txt_find` 找「R 类【考点】」找得到。
  - 有带纸书页码的中文书、带版权保护的书时，拖进 `local/epub/` 再跑一遍上面的 `txt_info`、`txt_read`：页码和纸书对得上；加密的报「有版权保护，读不了」。
