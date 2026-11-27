# 工具包的接线说明（草案）

> v0.1.0 草案，v0.2.0 Phase 5 定稿。格式和骨架见 engine-core 的设计稿（工具清单、`Toolkit`、`Ctx`、`Output`、覆盖和导出、命令行）。

## 有哪些工具

| 工具 | 做什么 | 费用 | 确认 | 影响 | 哪一版 |
| --- | --- | --- | --- | --- | --- |
| `txt_info` | 格式、编码、大小、行数段数字数、元数据 | 本机 | 不问 | 只读 | v0.2 |
| `txt_outline` | 目录（Markdown 标题、EPUB 目录） | 本机 | 不问 | 只读 | v0.2（EPUB v0.3） |
| `txt_read` | 按行、标题、章、字幕序号或时间读一段，带位置 | 本机 | 不问 | 只读 | v0.2 |
| `txt_find` | 找一个词或一句话，交回每处位置和前后文 | 本机 | 不问 | 只读 | v0.2（EPUB v0.3） |

参数、结果、出错见 `docs/design.md` §1；清单本身在 `tools/*.json`（v0.2 Phase 5 写）。

## App 要交什么

- **`Ctx.files`**：按路径读文件的字节；App 在这里管哪些路径能读。
- **`Ctx.cancel`**：长文件读到一半能停。
- 不用密钥、不花钱、不联网，`Ctx.approve` 不会被调到。

## App 能覆盖什么

照 engine-core 的 `Overrides`，按工具名改：说明、默认值（比如 `txt_read.max_chars`）、上限（只能收紧）、关掉某个工具。结果的格式不改。

## 路由：哪些文件交给别的引擎

`txt_*` 遇到下面这些交 `other_engine`，`hint` 里写该用的工具。App 接线时最好直接按扩展名路由，省一次调用：

| 扩展名 | 交给 |
| --- | --- |
| `.html`、`.htm`、`.xhtml`（不在 EPUB 里的） | engine-web 的 `web_extract` |
| `.pdf` | engine-pdf 的 `pdf_read` |
| `.docx`、`.doc` | engine-word 的 `word_read` |
| `.xlsx`、`.xls`、`.csv` | engine-excel（建好以后） |
| `.pptx` | engine-ppt（建好以后） |

## 三家各自怎么接（接入那一版细化）

| App | 现在用的 | 换成 |
| --- | --- | --- |
| Pith | concept-engine 的 `epub`、`markup`；`research/content.rs` 的 `decode` 和纯文本 | `engine_txt::open` 的单元和目录；段落角色、段落号、中英对齐仍在 Pith |
| Pomelo | `youzi/files.rs` 的 `decode`、`split_text` | `engine_txt::open` 的单元；每段 6000 字的知识库分段仍在 Pomelo |
| Peck | `files.rs` 预览、`harness/tools/fs.rs` 读文件（只认 UTF-8） | 文字文件交 `txt_read`、`txt_find`；文件树和预览大小限制仍在 Peck |
