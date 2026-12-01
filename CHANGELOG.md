# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

## v0.4.1（2026-12-01）

- 改钉 engine-core `v0.5.1`（统一钉最新版本，总仓库 `decisions/0017`）：`txt_find` 的查询开头、结尾是紧挨字母的横线时（「-MM」「self-」）也找得到，范围连横线交回（engine-word v0.4.0 收尾时发现，站主定当轮修、全部改钉）。别的接口和行为不变。
- **App 升级要改的**：改钉 `v0.4.1`，什么都不用改。

## v0.4.0（2026-11-30）

接 Pith（Pith 1.3.0「进知识库的路」第 3、4 期，计划在 Pith 的 `docs/decisions/0044`）。都是加的。

- **切块** `Document::chunks(最多几字) -> Vec<Chunk>`：单元按原文顺序拼成不超过 N 字（不算空白）的块；标题开一块（标题在块的开头），换一节（标题路径、EPUB 的章）也开一块；一个单元太长在句末切几截。`Chunk` 带起止单元（`units`，切开的另有 `part`）、拼好的字、`chars`、起止两点的位置（`start`、`end`）、`label()`、稳定编号 `key`（块里第一个有字的单元的 `key`，切开的第 2 截起加 `~2`）。
- `Meta::identifiers`：书的全部标识（EPUB 的每个 `dc:identifier`，原样、按出现顺序）。`identifier` 照旧是 `unique-identifier` 指的那一个。
- `Unit::page_span()`：这个单元占了哪几页（「110」「110–111」）。
- `Document::note_target(&NoteRef)`：注释引用指的是哪个单元（id 在空块上时往后取第一个有字的）。
- `Unit::images: Vec<ImageRef>`（`at`、`src` 压缩包里的完整路径、`alt`）：EPUB 的图；只有图的空块，图记在下一个单元的开头（常是图注），正文末尾的记在最后一个单元末尾；很短的 alt 照旧当字。`epub_entry(压缩包, 路径)` 取图的字节（大小写对不上不分大小写再找）。
- 和 Pith 的对照照旧逐块一致；对照测试多比了全部标识。

### App 升级要改什么

- 自己拼 `Unit { … }`、`Meta { … }` 的要加上 `images`、`identifiers`（一般用 `Unit::new`、`..Meta::default()`）。
- 别的不用改。Pith 用 `chunks` 给知识库切块、`images` 和 `epub_entry` 收书里的插图，概念研究读 EPUB 换成本引擎（Pith concept-engine 的 `epub`、`markup` 删了）。

```toml
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.4.0" }
```

## v0.3.3（2026-11-29）

段落的稳定编号（`docs/design.md` §4，engine-core 设计稿 §11）。

- `Unit::key`（新字段）：按这个单元自己的字算的 8 个字母数字，`open`、`from_bytes` 读完填上，所有格式都有。文件别处增、删、改、挪，这一段的编号不变；空白、全角半角、编码、换行符不影响；一份文件之内不重（同样的字照先后加 `-2`、`-3`）。
- 工具：`txt_read` 的 `data.keys`（读到的每个单元），`txt_find` 的 `data.hits[].key`；给模型的文字不变。
- 钉 engine-core `v0.5.0`（`stable_id`）。

### App 升级要改什么

- 自己拼 `Unit { … }` 的要加上 `key`（一般用 `Unit::new`，读出来的都填好了）。
- `Cargo.lock` 里的 engine-core 换成 v0.5.0（`cargo update -p engine-core`）。

```toml
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.3.3" }
```

## v0.3.2（2026-11-29）

纯文本小说的章回目录（`docs/design.md` §3.1）。

- txt 认单独一行的章回标题：「第X回」「第X章」（汉字数、逐位写的「一一九」、阿拉伯数字、全角数字）、卷节部篇、「卷一」、「Chapter N」「CHAPTER IV.」「Book the First」「Part II」、楔子和尾声这类；书前目录、行首像标题的正文、紧挨着重复的标题、编号接不上的不算。整份认出 3 个以上带编号的才算有目录。
- 认出来的：`Document::outline` 有了章回，标题是 `Heading` 单元，所有单元的位置从 `Lines` 换成 `Section`（章回路径、本节第几段、行号，和 Markdown 一样）；`Meta::outline_guessed` 为真。认不出的 txt 一点不变。
- `txt_outline` 列章回（写「按章回标题认的」，第一个章回前面几行另说一句）；`txt_read`、`txt_find` 的 `section` 也能写「第3回」「chapter 3」；`txt_find` 的位置带上章回；`txt_info` 写章回数，`data` 多了 `outline_guessed`。
- 核对：两版《红楼梦》五种编码都是 120 回、每一回都能按「第N回」读到；Gutenberg 的《白鲸》《双城记》《傲慢与偏见》《爱丽丝漫游奇境》章数都对，书前目录没混进来；chardet 的 26 份照旧没有目录。

### App 升级要改什么

- 新字段 `Meta::outline_guessed`：自己拼 `Meta { … }` 的要加上（一般用 `..Meta::default()`）。
- 认出章回的 txt，单元的 `loc` 是 `Loc::Section`，不再是 `Loc::Lines`；只按 `Lines` 取行号的要把 `Section` 的 `first`、`last` 也算上。

```toml
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.3.2" }
```

## v0.3.1（2026-11-29）

只整理文档，代码、公共接口、工具清单都没变（版本号以外）。

- `docs/design.md` 重排：三家原来的读法和搬法并进 §0，Rust 接口写成现在的样子，编码识别的顺序指到 engine-core，样本和真实文件改成表。
- 新加 `docs/txt-capabilities.md`：和别家 Harness、三家 App 的需求比，能做到什么、还缺什么、之后怎么开发。
- `THIRD_PARTY.md`、`CLAUDE.md`「六」、`docs/toolkit.md` 里过时的版本和说法改掉。

### App 升级要改什么

改 tag 就行，和 v0.3.0 的代码一样：

```toml
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.3.1" }
```

## v0.3.0（2026-11-28）

EPUB（从 Pith concept-engine 搬来，和 Pith 逐块一致），按纸书页码读和找；Markdown 以 Pomelo 见字如面的写法为准，标签和链接单独交出来。编码识别搬进 engine-core。钉 engine-core `v0.4.1`（feature `encoding`）。`rust-version` 1.88，加依赖 `zip` 9。

### 公共接口（都是加的）

- **EPUB**：`Format::Epub`；`open` 也认 Apple Books 存成文件夹的书。`Loc::Epub { spine, file, chapter, paragraph, page }`；单元带 `breaks`（段内分页点）、`ids`、`noterefs`（注释引用）、`html`（`HtmlHints`：标签、外层标签、`epub:type` / `role`、整块粗体）。`Meta` 的 `publisher`、`identifier`、`page_source`（`PageSource::{Nav, PageMap, Ncx, Anchors}`，`label()`）、`warnings`。加密的报 `Error::Drm`（`encryption.xml` 加密了正文、目录、OPF，或正文本身是密文；只混淆字体的照读），坏的报 `Damaged`；解压上限 `ENTRY_MAX`。
- **读一段**：`Span::Pages`（`Span::pages("110-115")`，纸书页码，两头在段中间截开）；`Span::Resume`（`Span::resume("4:5", 范围)`，EPUB 接着读，序列化成 `{"pages": "102", "from": "4:5", "column": 814}`）；`section` 也认 EPUB 的目录。
- **Markdown**：`Meta.tags`（照 Pomelo `tags.rs`）；`Unit.links`（`Link { at, kind, target, text }`，`LinkKind::{Wiki, Embed, Link, Image}`）；`UnitKind::Callout { callout: CalloutKind }`（`> [!NOTE]` 五种，`label()` 照 Pomelo 叫备注、提示、重要、注意、小心）。
- **编码**：识别在 engine-core（`Encoding`、`DetectedBy`、`Newline` 是它的，本引擎再导出，JSON 不变）；去掉 `chardetng`。
- **工具**：`txt_read`、`txt_find` 加 `pages`、`from`；`txt_info` 加 EPUB 的书名、作者、出版者、目录项数、纸书页码（`data.pages`、`page_source`、`warnings`），Markdown 的标签和链接数（`data.tags`、`data.links`）；`txt_outline` 给 EPUB 的起始页码。清单补了说明和例子。

### 行为变了的

- Markdown 的 front matter 只认文件开头那一块：v0.2 把文档中间两条 `---` 之间的正文也当成 front matter 丢掉（`decisions/0009`）。
- Markdown 的标题、find 比的字去掉 Bear 的记号（`==高亮==`、色块、`~下划线~`、`:pm-图标:`、折叠记号、`[!NOTE]`），柚子链接换成显示的字，公式留原文。带这些记号的标题，标题路径跟着变。单元的文字照旧是原文。

### App 升级要改什么

```toml
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.3.0" }
```

- Rust 要 1.88 以上。App 自己也用 engine-core 的，一起钉到 `v0.4.1`（同一份才不会编两次）。
- `UnitKind`、`LinkKind`、`CalloutKind`、`PageSource` 都是 `#[non_exhaustive]`，`match` 要留 `_`。
- 接 EPUB 的看 `docs/toolkit.md`「EPUB」：注释引用的 id 可能落在没有字的单元上，往后看一个单元。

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
