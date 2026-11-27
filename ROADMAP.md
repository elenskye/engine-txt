# ROADMAP

现在：**v0.2.0 发版**（tag `v0.2.0`，2026-11-27，本机 Claude 直接做完 Phase 1–6）。下一步 v0.3.0 EPUB：先写 Phase 计划，站主看过再做。

分工见 `CLAUDE.md`「二」：Codex 在本机实施，本机 Claude 审核、commit、打 tag。云端 Claude 不做本引擎。1.0.0 = 引擎完成 + 用到它的 App（Pith、Pomelo、Peck）都接上并通过验收。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-txt | 完成（没打 tag） |
| v0.2.0 | txt（猜编码）、Markdown（标题路径、front matter、代码块、表格）、字幕 srt / vtt、RTF（Mac，借 `textutil`）；HTML 交给 engine-web；`txt_info`、`txt_outline`、`txt_read`、`txt_find`；工具包和命令行 | engine-txt | 完成（tag `v0.2.0`） |
| v0.3.0 | EPUB：从 Pith concept-engine 搬 `epub`、`markup`（目录、页码表、段落和段内分页点、注释引用），逐字对出不变；`txt_find`、`txt_outline` 覆盖 EPUB；有版权保护的报 `drm` | engine-txt | 大纲 |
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

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：在 engine-txt 目录里跑下面几条（先 `cargo build --release --bin engine-txt`），看中文读起来顺不顺、位置对不对；最好再换成自己的一份 GBK 小说和一份 Markdown 笔记：
  - `./target/release/engine-txt call txt_info '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt"}'`：编码是「GBK（猜的）」、换行 CRLF。
  - `./target/release/engine-txt call txt_read '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt","lines":"1058-1070"}'`：「（本章完）」和第 6 回的标题各占一段。
  - `./target/release/engine-txt call txt_find '{"file":"local/txt/novels/hongloumeng-gutenberg.big5.txt","query":"刘姥姥","max_hits":5}'`：简体找繁体，交回行号和前后文。
  - `./target/release/engine-txt call txt_outline '{"file":"local/md/vue-zh-reactivity.md"}'`，再挑一个目录序号用 `txt_read` 的 `section` 读。
- [ ] v0.3.0：读一本带页码表的中文 EPUB，`txt_find` 找一句话，交回的页码和纸书对得上。
