# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

## v0.2.0（在做，未打 tag）

到 Phase 4 为止的公共接口（发版前还可能改）：

- `open(path, &Options)`、`from_bytes(bytes, name, &Options)` → `Document { format, meta, outline, units }`：纯文本、Markdown、字幕（srt、vtt）、RTF（只在 macOS，别处 `Unsupported`）；EPUB 到 v0.3。
- `decode(bytes, encoding)` → `Decoded { text, encoding, newline }`：单独的编码识别和解码（含 ISO-2022-JP、HZ）。
- `detect(name, head)` → `Format` 或 `Error::OtherEngine(OtherFormat)`：App 可以据此把 HTML、PDF、Word、表格（含 CSV）、幻灯片、图片路由给别的引擎。
- 读一段：`Span::{Lines, Section, Cues, Time, Column}`（`Span::lines`、`section`、`cues`、`time`、`from_column`；序列化成 `txt_read` 的参数）；`Document::select(&span)` → 单元下标；`Document::read(span, max_chars)` → `Excerpt { text, units, chars, next }`；`READ_CHARS`、`READ_CHARS_MAX`。
- 类型：`Meta`、`Encoding`（`name`、`by: DetectedBy`、`bom`、`replaced`）、`Newline`、`FrontMatter`、`Field`、`OutlineItem`、`Unit`（`loc`、`kind`、`text`、`source`、`breaks`、`ids`、`noterefs`；`locate(range)`）、`UnitKind`、`Loc`（`Lines`、`Section`、`Epub`、`Cue`；`label()`）、`Error`（`kind()`、`hint()`、`retry()`）、`OtherFormat`、`Options`（`encoding`、`max_bytes`、`cancel`）。
- `Cancel`、`Cancelled`、`Source` 是 engine-core `v0.2.0` 的（本引擎根上再导出）。
- feature `samples`：`samples::generate()`、`write_all(dir)`。

## v0.1.0（未打 tag）

- 初始化仓库：`CLAUDE.md`、设计稿 `docs/design.md`、接线说明草案 `docs/toolkit.md`、`docs/decisions/0001`、`ROADMAP.md`（v0.2.0 的 Phase 计划）。
- 还没有可用的接口（只有 `VERSION`），App 不要引用这一版。
