# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

## v0.2.0（2026-11-27）

首个可接入的版本：txt、Markdown、字幕、RTF，统一的 `txt_find`，给 Agent 的工具包和命令行。钉 engine-core `v0.2.0`。

### 公共接口

- 读：`open(path, &Options)`、`from_bytes(bytes, name, &Options)` → `Document { format, meta, outline, units }`。格式：纯文本（含 `.log`、`.json`、代码等文字文件）、Markdown、字幕（srt、vtt）、RTF（只在 macOS，别处 `Unsupported`）；EPUB 到 v0.3。
- 编码：`decode(bytes, encoding)` → `Decoded { text, encoding, newline }`：BOM、没有 BOM 的 UTF-16、UTF-8、ISO-2022-JP、HZ、XML 声明、GBK / Big5 / Shift_JIS 等（chardetng 猜）。
- 认格式：`detect(name, head)` → `Format` 或 `Error::OtherEngine(OtherFormat)`，App 据此把 HTML、PDF、Word、表格（含 CSV）、幻灯片、图片路由给别的引擎。
- 读一段：`Span::{Lines, Section, Cues, Time, Column}`（`lines`、`section`、`cues`、`time`、`from_column`；序列化成 `txt_read` 的参数）；`Document::select` → 单元下标；`Document::read(span, max_chars)` → `Excerpt { text, units, chars, next }`；`READ_CHARS`、`READ_CHARS_MAX`。
- find：`find(&doc, &query, span, &cancel)` → `Found<Loc>`；`Query`、`Found`、`Hit`、`Match` 是 engine-core 的，根上再导出。
- 工具包：`tools::{toolkit, manifest, call}`，清单 `tools/txt_info.json`、`txt_outline.json`、`txt_read.json`、`txt_find.json`；命令行 `engine-txt`（`src/bin/engine-txt.rs`）。
- 类型：`Meta`、`Encoding`（`name`、`by: DetectedBy`、`bom`、`replaced`）、`Newline`、`FrontMatter`、`Field`、`OutlineItem`、`Unit`（`loc`、`kind`、`text`、`source`、`breaks`、`ids`、`noterefs`；`locate`）、`UnitKind`、`Loc`（`Lines`、`Section`、`Epub`、`Cue`；`label`）、`Error`（`kind`、`hint`、`retry`）、`OtherFormat`、`Options`（`encoding`、`max_bytes`、`cancel`）。`Cancel`、`Cancelled`、`Source` 是 engine-core 的。
- feature `samples`：`samples::generate()`、`write_all(dir)`。

### App 怎么接

```toml
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.2.0" }
```

- 工具：`engine_txt::tools::toolkit()`，按工具名覆盖说明、默认值、上限；`Ctx.files` 交字节、管权限，`Ctx.cancel` 能停；不用密钥、不联网。细节见 `docs/toolkit.md`。
- 只要文字：`engine_txt::open` / `from_bytes` 的单元和目录；只要解码：`engine_txt::decode`。
- 先接哪家开 v0.4 前问站主（`ROADMAP.md`）。

## v0.1.0（未打 tag）

- 初始化仓库：`CLAUDE.md`、设计稿 `docs/design.md`、接线说明草案 `docs/toolkit.md`、`docs/decisions/0001`、`ROADMAP.md`（v0.2.0 的 Phase 计划）。
- 还没有可用的接口（只有 `VERSION`），App 不要引用这一版。
