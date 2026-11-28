# ROADMAP

现在：**v0.3.0 进行中**（EPUB + Pomelo 的 Markdown 写法，`decisions/0006`）：Phase 1–4 完成（2026-11-28），等站主说「进入下一期」开 Phase 5。上一版 v0.2.0（tag `v0.2.0`，2026-11-27）。

分工见 `CLAUDE.md`「二」：Codex 在本机实施，本机 Claude 审核、commit、打 tag。云端 Claude 不做本引擎。1.0.0 = 引擎完成 + 用到它的 App（Pith、Pomelo、Peck）都接上并通过验收。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-txt | 完成（没打 tag） |
| v0.2.0 | txt（猜编码）、Markdown（标题路径、front matter、代码块、表格）、字幕 srt / vtt、RTF（Mac，借 `textutil`）；HTML 交给 engine-web；`txt_info`、`txt_outline`、`txt_read`、`txt_find`；工具包和命令行 | engine-txt | 完成（tag `v0.2.0`） |
| v0.3.0 | EPUB：从 Pith concept-engine 搬 `epub`、`markup`（目录、页码表、段落和段内分页点、注释引用、HTML 线索），和 Pith 逐字一致；按纸书页码读和找（`pages`）；`txt_*` 覆盖 EPUB；加密的报 `drm`。Markdown 以 Pomelo 见字如面的写法为基准：标签、柚子链接、高亮、提示框、公式，标签和链接单独交出来。站主给自己的笔记和电子书核对 | engine-txt | Phase 1–4 完成 |
| v0.4.0 | 接第一个 App（**先接哪家开 v0.4 前问站主**；建议 Pith：替掉 concept-engine 的 `epub`、`markup`，能逐字对出不变） | 那个 App 为主，引擎补接口 | 大纲 |
| v0.5.0 | 接第二个 App（建议 Pomelo：`youzi/files.rs` 的 `decode`、Markdown 切节；知识库收不收 EPUB、GBK txt 接入时问站主） | 同上 | 大纲 |
| v0.6.0 | 接第三个 App（建议 Peck：读文件工具的非 UTF-8 文字，要不要读 EPUB 接入时问站主） | 同上 | 大纲 |
| v1.0.0 | 完成体：冻结接口和工具清单，三家钉 v1.0.0 回归 | 全部 | 大纲 |

App 那边每次接入是它自己的一个版本，程度到时问站主；同一个 App 一次只接一个引擎。

## v0.2.0 txt、Markdown、字幕、RTF（完成）

设计见 `docs/design.md` §1–§4、§6。原定 Codex 照下表一个 Phase 一个 Phase 做、本机 Claude 审；2026-11-27 站主让本机 Claude 直接做 Phase 1、2。每个 Phase 做完写 `HANDOFF.md`。Phase 1–4 不依赖 engine-core；Phase 5 钉 engine-core 的 `v0.2.0`（工具清单格式、`Finder`，2026-11-27 已发，`Cancel`、`Source` 已经换成它的）。

| Phase | 做什么 | 做完的样子 | 状态 |
| --- | --- | --- | --- |
| 1 骨架与样本 | `Document`、`Unit`、`Loc`、`Error` 的类型；feature `samples` 现拼全部生成样本（design §6）；`local/` 真实文件的批量读取骨架（环境变量指路径，没有就跳过）；`check.sh` 加 `samples` 那一组 | 生成样本落到 `samples/out/`；类型过 Claude 审 | 完成 |
| 2 txt 与编码 | 编码识别（design §3.1 的五步）、二进制判定、换行统一、空行分段和超长行切段、行号；`open` / `from_bytes`；和 Pith、Pomelo 旧 `decode` 的对照记录 | 每种编码的样本解对；GBK、Big5 不乱码；二进制报 `not_text`；Big5、GBK 和旧实现的差别写进对照记录 | 完成 |
| 3 Markdown 与字幕 | `pulldown-cmark` 切单元（标题路径、本节第几段、起止行）、front matter、目录；srt、vtt 解析（去样式标记、按序号和时间取） | Markdown 节的边界和 Pomelo `split_text` 在样本上一致（Setext 标题的差别记下）；字幕时间点对 | 完成 |
| 4 RTF 与转交 | macOS 上 `textutil` 读 RTF，Linux 交 `unsupported`；`.html`、`.htm`、`.xhtml`、PDF、Office 文件交 `other_engine` 并指到对应引擎；读的范围（行、标题、序号、时间）和 `max_chars` 截在段边上 | RTF 样本在 Mac 上读对；Linux 编译过；转交的提示对 | 完成 |
| 5 工具包与 find（engine-core v0.2.0 已发） | `tools/` 下 `txt_info`、`txt_outline`、`txt_read`、`txt_find` 四份清单；`Toolkit` 实现；命令行 `engine-txt`（`src/bin/engine-txt.rs`）；`txt_find` 用 engine-core 的 `Finder` 扫单元、收窄位置；`docs/toolkit.md` 定稿 | 清单过 engine-core 的自检；每份清单的例子跑通；命令行 `tools`、`describe`、`call` 测试过；find 在 txt、Markdown、字幕上整句和按词都命中，位置对 | 完成 |
| 6 真实文件与收尾 | 站主给的真实副本批量读一遍（编码、单元数、目录）；README、`CHANGELOG.md`、`HANDOFF.md`；Linux 编译检查 | `./scripts/check.sh` 过；真实文件的结果人看过；打 tag `v0.2.0` | 完成 |

## v0.3.0 EPUB 和 Pomelo 的 Markdown 写法（计划）

依据 `decisions/0006`（站主 2026-11-27 定），设计见 `docs/design.md` §2、§3.3、§3.7。本机 Claude 直接做：每期做完（`./scripts/check.sh`、提交、写 `HANDOFF.md`）就停下，等站主说「进入下一期」。真实材料：站主给的 Markdown 笔记和 EPUB（见下面「站主给的资料」）、Pith 本机的两本《国富论》、v0.2 下的公开材料；都放 `local/`，不进 Git，不用脱敏。

| Phase | 做什么 | 做完的样子 | 状态 |
| --- | --- | --- | --- |
| 1 类型与样本 | 版本号改 0.3.0。公共类型加：`Unit.links`（`Link { at, kind, target, text }`，种类：双链、嵌入、链接、图片）、`Unit.html`（EPUB 的 HTML 线索：标签名、外层标签、`epub:type` / `role`、整块粗体或链接）、`Meta.tags`、`Meta.warnings`、`Span::Pages`、`UnitKind::Callout`。依赖 `zip`（读、deflate）。`markup.rs` 从 Pith 原样搬来，带它的测试。生成样本加 EPUB（照 Pith `fixture.rs` 现拼英文 EPUB 3 / EPUB 2、中文 EPUB 2，再加：EPUB 3 page-list、EPUB 2 page-map.xml、ncx pageList、正文分页锚点、calibre 拆分的文件、注释、字体混淆、加密正文、坏压缩包、空书脊）和见字如面写法的 Markdown（标签、柚子链接三种、高亮和色块、五种提示框、公式、Mermaid、折叠记号、`:pm-图标:`、附件相对路径） | 样本落到 `samples/out/`；类型写进设计稿 §2 定稿；`markup` 的测试照过 | 完成 |
| 2 EPUB 读取 | 从 Pith 搬 `epub.rs`（容器、OPF、目录、四种页码表、拆分文件名、块），换成本引擎的单元：`Loc::Epub`（书脊第几项、文件、所在章、章里第几段、页码）；段内分页点、id、注释引用的位置从按字改成按字节；HTML 线索；单元种类；目录建成 `outline`；元数据、`page_source`、提示。`drm`（`encryption.xml` 加密了正文；只混淆字体的照读）、`damaged`。解压上限（单个文件、总量）防压缩炸弹；逐份正文查取消 | 每份 EPUB 样本的章、段、页码、注释、目录、页码来源都对；加密的报 `drm`，混淆字体的照读，坏的报 `damaged` | 完成 |
| 3 和 Pith 逐字对照 | `local/compare/`（不进 Git）建一个小程序，按路径依赖本机 Pith 的 concept-engine（只读，不改 Pith），把它读 Pith 三份夹具和真书得到的 `Book` 存成 JSON；engine-txt 的测试读这些 JSON 比：块的文字、id、分页点、注释引用、HTML 线索、目录、页码表、页码来源、提示（按字和按字节换算后比）；JSON 不在就跳过。书：两本《国富论》+ 站主给的 EPUB | 三份夹具和所有真书逐字一致；不一致的每一处写进 `docs/compare-epub.md`，是 Pith 的错就记下、引擎不跟着错，接 Pith 那一版交站主定 | 完成 |
| 4 EPUB 的读和找 | `section` 按目录读（目录序号或标题路径；一节到下一个同级或上级目录项为止）；`pages` 范围（按页码表的顺序，两头的单元在段内分页点截开）；`txt_read` 的位置标记（「〔第二章，第 14 段，第 110 页〕」）和接着读的 `next`（书脊项 + 块，写法在这一期定）；`txt_find` 认 `section`、`pages`，命中的页码精确到命中处；`txt_info` 给书名、作者、出版者、章数、页码来源和页数；`txt_outline` 给目录；四份清单补 EPUB 的说明、参数和例子 | 清单的 EPUB 例子跑通；按页、按章顺着 `next` 读到底不重不漏；命中在段内分页点前后，页码都对 | 完成 |
| 5 Pomelo 的 Markdown 写法 | 解析开 GFM 提示框、公式、双链；`markdown::Plain`（find 比的字）去掉 `==`、色块、`~`、提示框记号、`[[ ]]`（有 `|` 的取后面的字）、`:pm-图标:`、折叠记号；`meta.tags` 照 Pomelo `tags.rs` 的规则（代码里的不算、多级、尾部 `/` 去掉、不超过 50 字）；`Unit.links` 收双链、`![[…]]` 嵌入、Markdown 链接、图片和附件的相对路径（位置、目标、显示的字）；提示框单元是 `UnitKind::Callout`。和 Pomelo 对照：照抄它取标签、认链接的函数，在样本和站主的笔记上比 | 见字如面样本的标签、链接、提示框、公式都认对；跨高亮、双链的整句 find 找得到；和 Pomelo 取出的标签、链接一致，差别写进 `docs/compare-markdown.md`；v0.2 的节边界对照不变；不是 Pomelo 写的 Markdown（v0.2 的样本、`local/md/` 的公开文档）读出来的单元、位置、目录和改之前逐字一样（先存一份改之前的结果再比） | |
| 另：编码识别换成 engine-core 的（2026-11-28，engine-excel v0.2 Phase 4 的会话做，站主同意） | `src/encoding.rs` 搬进 engine-core v0.3.0（feature `encoding`）；本仓库钉它，`decode` 只留换错误的一层，`Encoding`、`DetectedBy`、`Newline` 再导出，EPUB 用它的 `declared`；去掉 `chardetng`。engine-core 的 tag 推上去之前 `Cargo.toml` 指本机路径，收尾（Phase 6）前换回 git tag | `./scripts/check.sh`、`real_files` 照样过；JSON 不变 | 完成 |
| 6 真实文件与收尾 | 站主给的笔记和 EPUB 批量核对（读、目录、页码、随机截段去找、顺着 `next` 读到底），写进对照记录；README、`CHANGELOG.md`（写上编码换成 engine-core 的、钉 engine-core v0.3.0）、`docs/toolkit.md`、`HANDOFF.md`；确认 `Cargo.toml` 钉的是推上去的 engine-core tag（现在是 `v0.4.1`）；Linux 编译检查 | `./scripts/check.sh` 过；真实文件的结果站主看过；打 tag `v0.3.0` | |

### 站主给的资料

| 放哪 | 要什么 | 哪一期用 |
| --- | --- | --- |
| `local/md/pomelo/` | 见字如面导出的 Markdown（几篇到几十篇，带附件文件夹；有标签、柚子链接、嵌入的笔记、高亮、提示框、公式的最好）。在 Pomelo 里：见字如面 → 选一个标签或「全部」→ 导出 → Markdown → 存到一个文件夹，再整个拷过来 | 5、6 |
| `local/epub/` | 自己的 EPUB：中文、英文各一两本；最好有一本出版社正版、带纸书页码的（核对 `pages`）；有版权保护的也可以放一本（核对 `drm` 报得对） | 2、3、4、6 |
| `local/epub/` | Pith 本机的两本《国富论》（命令见 `HANDOFF.md`） | 3 |

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：在 engine-txt 目录里跑下面几条（先 `cargo build --release --bin engine-txt`），看中文读起来顺不顺、位置对不对；最好再换成自己的一份 GBK 小说和一份 Markdown 笔记：
  - `./target/release/engine-txt call txt_info '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt"}'`：编码是「GBK（猜的）」、换行 CRLF。
  - `./target/release/engine-txt call txt_read '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt","lines":"1058-1070"}'`：「（本章完）」和第 6 回的标题各占一段。
  - `./target/release/engine-txt call txt_find '{"file":"local/txt/novels/hongloumeng-gutenberg.big5.txt","query":"刘姥姥","max_hits":5}'`：简体找繁体，交回行号和前后文。
  - `./target/release/engine-txt call txt_outline '{"file":"local/md/vue-zh-reactivity.md"}'`，再挑一个目录序号用 `txt_read` 的 `section` 读。
- [ ] v0.3.0：
  - 读一本带纸书页码的中文 EPUB：`txt_find` 找一句话，交回的页码和纸书对得上；`txt_read` 加 `pages` 读两页，开头结尾和纸书的那两页对得上。
  - `txt_outline` 列出的目录和阅读器里的目录一样；挑一章用 `section` 读，开头结尾对。
  - 读一篇自己的见字如面笔记：`txt_info` 列出的标签和 Pomelo 里这篇的标签一样；`txt_read` 读出来的柚子链接、高亮、提示框读得顺；`txt_find` 找一句跨了高亮或链接的话找得到。
