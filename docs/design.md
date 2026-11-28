# engine-txt 设计稿

> v0.1.0 计划。依据站主 2026-11-26、27 定的事（`decisions/0001`）和引擎开发准则（`CLAUDE.md`「一」）。工具清单、调用、命令行、find 的类型照 engine-core 的设计稿（`engine-core/docs/design.md`）。下面的接口是草案，v0.2.0、v0.3.0 的 Phase 里定稿，公共接口的变化由本机 Claude 审。

## 0. 现状

三家各读各的，能力不一样：

| | txt | Markdown | EPUB | 其他 |
| --- | --- | --- | --- | --- |
| **Pith** `research/content.rs` | `decode`：BOM → 声明的编码 → UTF-8 → 退到 GB18030；`tidy` 后整份交回，太长截断 | 当 txt | **concept-engine `epub.rs` + `markup.rs`**：容器 → OPF（元数据、清单、书脊）→ 目录（EPUB 3 nav / EPUB 2 ncx）→ 页码表（page-list / page-map.xml / ncx pageList / 正文里的分页锚点）→ 每份正文的块（文字、id、段内分页点、注释引用）；`fixture.rs` 现拼 EPUB；`tests/real_books.rs` 读 `local/wealth-of-nations/` 的两本真书 | HTML 用 scraper 自己走树（属 engine-web） |
| **Pomelo** `youzi/files.rs` | `decode`：UTF-8，或带 BOM 的 UTF-16；不认 GBK、Big5（报「另存为 UTF-8」）；`\r\n` 统一成 `\n` | `split_text`：代码块外的 `#` 标题开新节，每节每 6000 字切一段 | 不收 | RTF 不收；Word 的 .doc 用 `textutil`（`office.rs`） |
| **Peck** `files.rs`、`harness/tools/fs.rs` | 只认 UTF-8（预览 400 KB 以内），读文件工具用 `from_utf8_lossy`（GBK 会成乱码） | 当 txt | 不收 | — |

结论：EPUB 以 **Pith concept-engine 的 `epub` + `markup`** 为底（真书上跑过，容错读法是踩过坑的）；编码识别取 Pith 的顺序，再补上没声明编码时的猜测（Big5、GBK 都能认）；Markdown 的切节规则先对齐 Pomelo 的 `split_text`（代码块外的标题），再换成正经的解析器。字幕、RTF 三家都没有，新写。

## 1. 工具清单（v0.2 Phase 5 定稿，清单在 `tools/*.json`，接线见 `docs/toolkit.md`；下表是当初的草案，以清单为准）

全是本机、只读：`cost: local`、`confirm: never`、`effects: { network: false, writes: none }`。照 engine-core §1 的字段，一个工具一份 `tools/<名字>.json`。

| 工具 | 版本 | 参数 | 结果 | 主要出错 |
| --- | --- | --- | --- | --- |
| `txt_info` | v0.2 | `file`，可选 `encoding`（强制按某编码读） | 格式、编码和把握（`utf-8` / `gbk 猜的`）、大小、行数、段数、字数；Markdown 的 front matter；EPUB（v0.3）的书名、作者、语言、出版者、页码从哪来 | `not_text`、`unknown_encoding`、`other_engine`、`drm`、`damaged` |
| `txt_outline` | v0.2（Markdown）、v0.3（EPUB） | `file`、可选 `depth` | 目录树：每项标题、层级、位置（Markdown 起止行；EPUB 书脊项和段号、起始页码）；txt 和字幕没有目录，交一句说明 | 同上 |
| `txt_read` | v0.2 | `file`；范围四选一：`lines`（`"10-200"`，可加 `column` 从第一行的第几个字起）、`section`（标题路径或目录序号）、`cues`（`"1-50"`）、`time`（`"00:10:00-00:20:00"`）；`max_chars`（默认 20000，上限 100000）；`encoding` | Markdown 文字，带位置标记（「第 12–30 行」「## 第一章 › 一」「〔第 110 页〕」「#12 00:12:03,400 → 00:12:06,100」）；太长就截在段边上，`next` 给接着读的参数 | 同上 + `bad_range` |
| `txt_find` | v0.2（txt、Markdown、字幕、RTF）、v0.3（EPUB） | `file`、`query`；范围：`lines`、`section`、`chapters`、`cues`；`max_hits`（默认 20）、`context`（默认 40）；`encoding` | engine-core 的 `Found<Loc>`；`text` 里每处写成「第 120 行」「第一章 › 一，第 3 段」「第二章，第 14 段，第 110 页」「#12 00:12:03」 | 同上 |

- **说明**里写清：读 PDF、Word、Excel、PPT、网页要用别的引擎的工具（`pdf_read`、`word_read`、`web_extract`……）；EPUB 只读没加密的。
- v0.3.0：`txt_read`、`txt_find` 加 `pages`（EPUB 的纸书页码）和接着读的 `from`；`section` 也认 EPUB 的目录；`txt_info` 加 EPUB 的书名、作者、出版者、目录项数、页码来源和页数（Phase 4），Markdown 的标签和链接数（Phase 5）。
- **出错**（除 engine-core 的通用种类外）：

  | 种类 | 一句中文 | 给模型的下一步 | 重试 |
  | --- | --- | --- | --- |
  | `not_text` | 这不是文字文件。 | 换一个文件，或用对应格式的工具 | 否 |
  | `unknown_encoding` | 认不出这份文件的编码。 | 用 `encoding` 参数指定，如 `gbk`、`big5` | 是 |
  | `other_engine` | 这是 HTML / PDF / Word…… 文件。 | 用 `web_extract` / `pdf_read` / `word_read` | 否 |
  | `drm` | 这本 EPUB 有版权保护，读不了。 | 告诉用户换没加密的版本 | 否 |
  | `damaged` | 文件坏了，打不开。 | 告诉用户 | 否 |
  | `bad_range` | 没有这一段（行号、章节、时间超出）。 | 先用 `txt_outline` 或 `txt_info` 看范围 | 是 |

## 2. Rust 接口（v0.2 Phase 1 定稿）

全部同步，`Document` 读完就是普通数据（`Send + Sync`，可以跨线程）。代码在 `src/types.rs`、`src/loc.rs`、`src/error.rs`、`src/cancel.rs`。

```rust
let doc = engine_txt::open(path, &Options::default())?;   // 或 from_bytes(bytes, Some("名字.txt"), &opts)
doc.format;      // Format::{Text, Markdown, Subtitles, Rtf, Epub}
doc.meta;        // Meta { title, creators, language, publisher, date, identifier, encoding, newline, front_matter, page_source, bytes, lines }
doc.outline;     // Vec<OutlineItem { title, level, loc, children }>
doc.units;       // Vec<Unit>：按原文顺序
doc.chars();     // 字数（不算空白）

pub struct Options { pub encoding: Option<String>, pub max_bytes: u64 /* 默认 200 MB */, pub cancel: Cancel }

pub struct Encoding { pub name: String /* encoding_rs 的名字 */, pub by: DetectedBy, pub bom: bool, pub replaced: usize }
pub enum DetectedBy { Given, Bom, Valid, Declared, Pattern, Guess }   // guessed() = Pattern | Guess
pub enum Newline { Lf, Crlf, Cr, Mixed }                               // 读出来的文字一律是 \n

pub struct Unit {
    pub loc: Loc,
    pub kind: UnitKind,          // Paragraph | Heading { level } | Code | Table | ListItem | Quote | Cue
    pub text: String,            // 原样的文字（只统一换行）
    pub source: Source,          // 都是 Text
    pub breaks: Vec<PageBreak>,  // EPUB 段内分页点 { at: 字节位置, page }
    pub ids: Vec<Anchor>,        // EPUB 的 id、vtt 的 cue id { id, at }
    pub noterefs: Vec<NoteRef>,  // EPUB 注释引用 { at, marker, target }（不进正文）
}
unit.locate(byte_range) -> Loc;  // find 命中后收窄位置：行号按前面的换行数推，EPUB 页码取前面最近的分页点

pub enum Loc {                   // 序列化带 "kind"；label() 是给模型和人看的写法（§4）
    Lines { first: u32, last: u32 },                                        // txt、RTF
    Section { path: Vec<String>, paragraph: u32, first: u32, last: u32 },   // Markdown；标题本身 paragraph = 0
    Epub { spine: u32, file: String, chapter: String, paragraph: u32, page: Option<String> },
    Cue { index: u32, start_ms: u64, end_ms: u64 },
}
```

- **front matter** 不进单元，放 `meta.front_matter`（`raw`、顶层的 `fields`、起止行）。
- **`Cancel`、`Cancelled`、`Source`** 是 engine-core 的（钉 tag `v0.2.0`），从本引擎根上再导出（`decisions/0002`）。
- **读和 find 共用单元**：`txt_read` 按范围挑单元拼出文字；`txt_find` 把单元一个个交给 engine-core 的 `Finder`，命中后用 `Unit::locate` 收窄位置。
- **读一段**（v0.2 Phase 4，`src/read.rs`）：

  ```rust
  let span = Span::lines("10-200")?;            // 或 Span::section("第一章 › 一、背景" / "2.1")、Span::cues("1-50")?、Span::time("00:10:00-00:20:00")?
  let span = Span::lines("1-1")?.from_column(2001); // 从一行的第 2001 个字起（Span::Column）
  doc.select(&span)?;                           // -> Range<usize>：范围里的单元下标（txt_find 的范围也用它）
  let e = doc.read(Some(&span), READ_CHARS)?;   // -> Excerpt { text, units, chars, next }
  ```

  - `text`：每个单元前一行位置标记（「〔第 12–14 行〕」「〔第 1 行，第 2001 字起〕」「#12 00:12:03,400 → 00:12:06,100」），单元之间空一行；Markdown 从一节中间读起时，开头先写「〔第一章 › 一、背景〕」。按行读时两头的单元只取范围里的行。
  - 超过 `max_chars`（默认 `READ_CHARS` = 20000，上限 `READ_CHARS_MAX` = 100000）就截在单元边上；一个单元就超了的截在行边上；长行切开的块之间停下时 `next` 是 `Column`，接着读不重复、不漏（`tests/read.rs` 对每份样本顺着 `next` 读到底核对）。
  - `next` 序列化成 `txt_read` 的参数，直接交回给模型：`{"lines": "201-500"}`、`{"lines": "1-1", "column": 2001}`、`{"cues": "51-80"}`。
  - 范围不对报 `BadRange`，说明写清一共多少（「第 9 行，一共 6 行」「第 4 条，一共 3 条」「没有标题「三」」「字幕没有行号，用 cues 或 time」）。
  - 标题路径可以只写后几级（「一、背景」），先找完全一样的，再找结尾一样的；目录序号「2.1」是第 2 个一级标题下的第 1 个子标题。
- **长文件**：单元一次全读进来；读取、切单元时逐单元查 `Cancel`。文件上限默认 200 MB，超了报 `too_large`。
- **错误**：`Error::{NotText, UnknownEncoding, BadEncodingName, OtherEngine(OtherFormat), Drm, Damaged, BadRange, TooLarge, Unsupported, Cancelled, Io}`，`Display` 一句中文、不带路径；`kind()`、`hint()`、`retry()` 就是工具清单出错表里的三列，工具包那一 Phase 直接映射成 engine-core 的 `ToolError`。`OtherFormat::{Html, Pdf, Word, Sheet, Slides, Image}` 带 `engine()`、`tool()`（`web_extract`、`pdf_read`……）。
- **find**（v0.2 Phase 5，`src/find.rs`）：`engine_txt::find(&doc, &query, span, &cancel) -> Found<Loc>`，问法和答法是 engine-core 的（`Query`、`Found`、`Hit`、`Match` 从本引擎根上再导出）；范围用 `Document::select` 挑单元，按行的两头只看范围里的行。
- **工具包**（v0.2 Phase 5，`src/tools.rs`）：`engine_txt::tools::{toolkit, manifest, call}`，命令行 `src/bin/engine-txt.rs`。
- 公开的枚举都标 `#[non_exhaustive]`，以后加格式、加种类不算破坏接口。
- **v0.3.0 加的**（Phase 1 定稿，`decisions/0006`；都是加，不改已有的）：

  ```rust
  pub struct Unit { /* 原有的 */ pub links: Vec<Link>, pub html: Option<HtmlHints> }
  pub struct Link { pub at: usize, pub kind: LinkKind, pub target: String, pub text: String }
  //   at：链接记号在 text 里的字节位置；target：原样（转义去掉），柚子链接是「模块名/名字」或文章标题，图片、附件是相对路径；
  //   text：显示的字（柚子链接 | 后面的字，没有就是名字；Markdown 链接的字；图片的说明）
  pub enum LinkKind { Wiki, Embed, Link, Image }             // [[目标]] / [[目标|字]]、![[…]]、[字](地址)、![说明](路径)
  pub struct HtmlHints { pub tag: String, pub ancestors: Vec<String>, pub semantics: Vec<String>, pub emphatic: bool }
  //   EPUB 才有，照 Pith 的 Block：块元素名（只剩分页点的块是 "#page"）、外层元素（由外到里）、epub:type / role（小写）、整块粗体或链接
  pub struct Meta { /* 原有的 */ pub tags: Vec<String>, pub warnings: Vec<String> }
  //   tags：Markdown 正文里的 #标签（照 Pomelo tags.rs）；warnings：EPUB 读的时候跳过、没对上的，一条一句中文
  pub enum Span { /* 原有的 */ Pages { first: String, last: Option<String> } }
  //   Span::pages("110-115" / "iv-x" / "110" / "110-")；last 是 None 读到最后；序列化成 {"pages": "110-115"}
  pub enum Span { /* Phase 4 加的 */ Resume { spine: u32, block: u32, column: u32, within: Option<Box<Span>> } }
  //   EPUB 接着读：Span::resume("4:5", Some(范围))?.from_column(814)；序列化成 {"pages": "102", "from": "4:5", "column": 814}（decisions/0008）
  pub enum UnitKind { /* 原有的 */ Callout { callout: CalloutKind } }   // JSON：{"kind":"callout","callout":"note"}
  pub enum CalloutKind { Note, Tip, Important, Warning, Caution }      // CalloutKind::parse("NOTE")、label() →「备注」（照 Pomelo）
  ```

  - `NoteRef.target` 照旧是字符串：`文件#id`（压缩包里的完整路径），没有链接时是空的。
  - `Span::Pages` 在非 EPUB 上报 `bad_range`（「只有 EPUB 有纸书页码」），书里没有页码表也报 `bad_range`；按页挑单元 Phase 4 做了（§3.3 第 8 条）。
  - `PageSource::label()`（Phase 4 加）：「EPUB 3 的 page-list」「ncx 的 pageList」……，`txt_info` 用。
  - `rust-version` 从 1.85 升到 1.88：`zip` 9.x 要 1.88，从 Pith 搬来的代码用了 let 链和 `as_chunks`。

## 3. 各格式的细节

### 3.1 txt：编码识别（v0.2 Phase 2 定稿；v0.3 起在 engine-core，feature `encoding`）

v0.3 起这一套搬进了 engine-core（它的 `decisions/0008`、设计稿 §8），txt、Markdown、字幕和 engine-excel 的 CSV 共用；本仓库 `src/encoding.rs` 只把它的错误换成本引擎的，`Encoding`、`DetectedBy`、`Newline` 是它的类型再导出（JSON 不变）。规矩照旧：

按这个顺序，第一个成立的就用（`DetectedBy` 记着是哪一步）：

1. 调用方给了 `encoding`（WHATWG 编码名）→ 照它解（`given`）；不认识的名字、encoding_rs 不支持的（HZ、ISO-2022-KR）报 `BadEncodingName`（`bad_args`）。和它一致的 BOM 去掉。
2. 有 BOM（UTF-8、UTF-16 LE / BE）→ 照 BOM（`bom`）。
3. **没有 BOM 的 UTF-16**（`pattern`）：前 16 KB 按两种字节序各读一遍，九成以上是常见码位（ASCII、Latin、希腊、西里尔、标点、中日韩、全角），且「锚点」占 2% 以上——锚点是高字节为 0 的 ASCII（换行、空格、英文）和最常见的中文标点（，。、：？！；）。只有一种字节序过关就用它。
   - 为什么不只看 0 字节：纯中文的 UTF-16 几乎没有 0 字节（真实样本 110 字节里只有 2 个）。为什么不只看「像不像汉字」：GBK、Big5、Latin 的字节按 UTF-16 读，大多也落在汉字区；锚点要 0、0x01、0x02、0xFF 这样的字节才拼得出来，旧编码的文字里几乎没有。
   - 要在二进制判定和 UTF-8 之前：英文多的 UTF-16 满是 0 字节，又是合法的 UTF-8。
4. 二进制：前 16 KB 里 NUL 超过 1% → `not_text`。
5. 整份是合法 UTF-8 → UTF-8（`valid`）；只有 7 位字节、带 ESC 的，chardetng 认成 ISO-2022-JP 就按它；只有 7 位字节、带 `~{` 的，照 HZ（RFC 1843）解得通（每个 GB 段都用 `~}` 关上、字节在 0x21–0x7E、GB2312 解得出）就按 HZ（`pattern`，encoding_rs 不支持，本引擎自己解）。
6. XML 开头声明了编码（`<?xml … encoding="gb2312"?>`）→ 照声明（`declared`），替换符超过 1% 就往下走。
7. `chardetng` 猜（`guess`，喂前 1 MB）：GBK（按 GB18030 解）、Big5、Shift_JIS、EUC-KR、Windows-125x 等；解出来替换符超过 1% 或含 NUL → `unknown_encoding`。

- `guessed()` = `pattern` 或 `guess`。`replaced` 记着解不出、换成 U+FFFD 的字数（指定的编码不对时照样交回，模型看得到）。
- 统一换行（`\r\n`、`\r` → `\n`），去掉开头的 BOM；其余一个字不改。原文的换行记在 `meta.newline`。
- HZ 也能指定（`hz-gb-2312`），格式不对的地方换成替换符。
- **段**（`src/text.rs`，v0.2 Phase 6 用两版真实《红楼梦》定）：空行（只有空白，含全角空格）分块；块里有两行以上段首缩进的（行首全角空格，或两个以上半角空格后接非 ASCII 的字），在每个缩进的行前分段，没缩进的行算上一段的折行；中文硬折行的块（以汉字为主、折行宽度至少 20 字）里，哪怕只有一行缩进也分段，另外上一行比折行宽度短四分之一以上时下一行另起一段（章回标题、「（本章完）」、单独一行的诗句）；折行宽度取块里十字以上的行最常见的长度。代码和英文的缩进、英文参差的右边不算。一段超过 2000 字时切开：先按整行装，单独一行超过 2000 字的在 2000 字以内找最后一个句末（。！？；… 和后面的引号、括号；英文句号要跟空白）切，找不到才硬切。切出来的每块都是原文里连续的一段，行号照原文。规则的来由见 `decisions/0005`。
- 速度：20 MB 的 GBK 小说（23 万行）release 下 0.5 秒，内存约 126 MB。
- 和 Pith、Pomelo 旧 `decode` 的对照见 `docs/compare-decode.md`。

### 3.2 Markdown：按块切单元（v0.2 Phase 3 定稿，`src/markdown.rs`）

- `pulldown-cmark`（表格、删除线、任务列表、脚注、标题属性、公式），用带原文偏移的迭代器，只看最外层的块。front matter 本引擎自己认（v0.3 Phase 5 改）：只认文件开头 `---` / `+++` 起、第二行不是空行、有一行关上的那一块，涂成空行再交给 pulldown-cmark——它会把文档中间两条 `---` 之间的正文也当成 front matter（`decisions/0009`）。
- 单元：标题、段落、代码块、表格、引用、HTML 块（算段落）、脚注（算段落）各一个；列表拆成每个最外层的项（嵌套的子项跟着父项）。分隔线不算。单元的文字是**原文里那一段**（Markdown 原样，只统一换行），起止行照原文。
- 标题路径：每个单元记着它上面各级标题（跳级的挂在最近的上一级下面）；`paragraph` 是本节里的第几段（从 1 起，代码、表格、列表项、引用都算一段），标题本身是 0。标题文字去掉行内标记（`*一*` → 一，`` `二` `` → 二）。
- front matter 不进单元，放 `meta.front_matter`：`raw`（分隔线之间的原文）、`fields`（顶层单行的 `键: 值` / `键 = 值`，去掉引号；嵌套的、列表不列）、起止行。`title`、`author`、`date`、`lang` 填进 `meta`；没有 front matter 时书名取第一个一级标题。
- 目录：所有标题建成树。
- 和 Pomelo `split_text` 的对照见 `docs/compare-markdown.md`：本仓库的真实文档节边界一样；Setext、缩进代码、front matter 里的 `#`、HTML 块里的 `#` 四种写法 Pomelo 判错。
- find 比的是去掉行内标记后的文字（`markdown::Plain`：pulldown-cmark 再解一遍单元，只留文字、行内代码、公式和 HTML，块和格子之间留换行，每一小段记着原文的字节区间；再照原文的位置去掉见字如面的记号，§3.7），所以 `有**粗体**和` 这种整句也能找到；交回的前后文也是去掉标记的，位置照原文换算。标题的字也这样取。标题的 `{#id}`（VitePress、Hugo、pandoc 的写法）不进标题，放进单元的 `ids`。

### 3.3 EPUB：从容器到块（v0.3 Phase 2 定稿，`src/epub.rs`，`decisions/0006`、`0007`）

整套从 Pith concept-engine 搬（`crates/concept-engine/src/markup.rs` 504 行、`epub.rs` 857 行）：`markup`（容错 XML：认 HTML 实体、自闭合、没关上的标签，从不失败）原样搬；`epub`（`read`、`resolve`、`note_marker`、`block_with_id`、`note_targets`）搬过来，结果换成本引擎的单元。哪块是正文、旁注、注释、导读，段落号怎么编（Pith `text.rs`）留在 Pith。

1. 压缩包（`zip`，只读、deflate）→ `META-INF/container.xml` → OPF。解压有上限（单个文件、总量），超了报 `too_large`，防压缩炸弹。
2. OPF：元数据（书名、作者、语言、出版者、日期、标识）、清单、书脊（`linear="no"` 的不读，照 Pith）。
3. 目录：EPUB 3 的 nav，没有就 EPUB 2 的 ncx → `outline`（层级照目录，`loc` 是目录项指到的那一块）。
4. 页码表，按这个顺序取：EPUB 3 `page-list` → ncx 的 `pageList` → EPUB 2 `page-map.xml` → 正文里的分页锚点（`id="page_12"` 这类）；`meta.page_source` 记从哪来。拆分过的文件名（calibre 的 `*_split_NNN`）照 Pith 的办法对上；对不上的进 `meta.warnings`。
5. 每份正文 → 块 → 单元：文字（空白合并，照 Pith 的 `Builder`）、`ids`、段内分页点（`breaks`）、注释引用（`noterefs`：上标的「［1］」不进正文，记下位置、标记和指向），位置从 Pith 的「按字」换成本引擎的「按字节」。`Unit.html` 带上 Pith `Block` 的 `tag`、`ancestors`、`semantics`、`emphatic`，Pith 接入时照旧判断角色。单元种类：`h1`–`h6` 是标题，`li` 列表项，`blockquote` 引用，`pre` 代码，表格的格子按 Pith 的读法，别的是段落。
6. 位置 `Loc::Epub { spine, file, chapter, paragraph, page }`：`spine` 是书脊第几项（从 1 起，`linear="no"` 的不算）；`chapter` 是这一块之前最近的目录项，带上级的路径（「第一部 › 一」，写法同 Markdown 的标题路径；目录之前是空的，`label()` 换成文件名）；`paragraph` 是这一章里第几块（标题、没有字的块是 0）；`page` 是这一块开头所在的纸书页码，命中后 `Unit::locate` 按段内分页点精确到命中处。块和单元一一对应，没有字的块（只剩分页点的 `#page`、只带 id 的）也留着（`decisions/0007`）。目录项的位置取它指到的那一块，是没有字的锚点块时取同一份正文里后面第一块有字的。
7. 版权保护：`META-INF/encryption.xml` 里加密了正文、目录、OPF → `drm`；只混淆了字体（IDPF `http://www.idpf.org/2008/embedding`、Adobe `http://ns.adobe.com/pdf/enc#RC`）不算，照常读；加密了别的（图片）照读，进 `warnings`。不是压缩包、没有 container、OPF 读不到、书脊是空的 → `damaged`。解压：一个文件最多 `ENTRY_MAX`（64 MB），总量不超过 `Options::max_bytes`，超了 `too_large`；每份正文前查取消。
   - Apple Books 把导入的书存成文件夹（名字照旧以 `.epub` 结尾）：`open` 一个有 `META-INF/container.xml` 的文件夹按 EPUB 读，不跟随符号链接；`meta.bytes` 是读了多少字节。
   - `pre` 里的换行和缩进照留（Pith 合并成一个空格）；正文不是 UTF-8 时照 XML 声明或 `<meta charset>` 解。和 Pith 故意不一样的地方都在 `decisions/0007`、`docs/compare-epub.md`。
8. 读和找（Phase 4 定稿，`src/read_epub.rs`，`decisions/0008`）：
   - `section` 按目录读：目录序号或标题路径，最后一级可以只写开头；一节到下一个同级或上级目录项为止，含小节。
   - `pages`（纸书页码，如 `"110-115"`、`"iv-x"`）按分页点的顺序挑，两头的单元在段内分页点截开；最后一页后面没有分页点时读到那一份正文的末尾；没有页码表报 `bad_range`（「这本书没有纸书页码，用 section」）。
   - `txt_read` 的样子：章变了先写「〔第一部 › 一〕」，标题写成 `#`，每段前「〔第 14 段，第 110 页〕」（从段中间起加「第 N 字起」），段中间换页处插「〔第 111 页〕」。
   - 接着读：`next` 是原来的范围加 `from`（书脊项:块），从块中间停下时加 `column`（`Span::Resume`）。一块就超过 `max_chars` 的截在句子边上。
   - `txt_find` 认 `section`、`pages`、`from`，命中页精确到命中处。`txt_info` 给书名、作者、出版者、目录项数、页码来源和第几页到第几页；`txt_outline` 给目录和起始页码。

核对（Phase 3）：Pith 现有的三份夹具（`fixture.rs` 现拼的英文 EPUB 3 / EPUB 2、中文 EPUB 2）、两本真书（Pith 本机 `local/wealth-of-nations/` 的企鹅英文版和杨敬年中译本）、站主给的书，块的文字、id、分页点、注释引用、HTML 线索、目录、页码表、页码来源**逐字一致**。做法：`local/compare/`（不进 Git）建一个小程序，按路径依赖本机 Pith 的 concept-engine（只读，不改 Pith），把旧实现的结果存成 JSON；engine-txt 的测试读这些 JSON 比对，文件不在就跳过。不一致的写进 `docs/compare-epub.md`；是 Pith 的错的，引擎不跟着错，接 Pith 那一版交站主定。**结果**（2026-11-28，`tests/compare.rs`）：三份夹具和九本书逐块一致，只有标识取法故意不一样，见 `docs/compare-epub.md`。

### 3.4 字幕（v0.2 Phase 3 定稿，`src/subtitles.rs`）

- 开头是 `WEBVTT` 的按 vtt，别的按 srt。编码同 3.1。
- 按行找含 `-->` 的时间行，每个开一条（v0.2 Phase 6 改：真实的《Tears of Steel》中文 srt 在序号、时间、文字之间都空一行，按空行分块会拆错）。vtt：文字是时间行下面连着的非空行，遇到空行就完，紧挨着时间行上面的一行是 cue id；`NOTE`、`STYLE`、`REGION` 块里没有时间行，自然跳过；表头 `WEBVTT - 标题` 的标题填 `meta.title`。srt：文字是到下一条为止的所有非空行，下一条时间行上面最近的非空行是纯数字的算它的序号（放 `Unit.ids`）。
- 时间：`HH:MM:SS,mmm`、`HH:MM:SS.mmm`、`MM:SS.mmm`，小时不限位数，毫秒不足三位按小数补；时间行后面的 cue 设置不管。
- 去掉 `<i>`、`<b>`、`<font …>`、`<c.xxx>`、`<00:00:03.500>`、`{\an8}` 这类标记，保留文字和换行；`<v 说话人>` 写成「说话人：」；`<rt>` 注音去掉；`&amp;`、`&lt;`、`&#…;` 等实体换回字。
- 单元：一条一个，`Loc::Cue { index, start_ms, end_ms }`，`index` 是文件里的第几条（从 1 起，不用 srt 自己写的序号）；去掉标记后没字的那条不出单元，序号照算。
- 一条时间行都没有的 srt 报 `damaged`。

### 3.5 RTF（Mac 专属，v0.2 Phase 4 定稿，`src/rtf.rs`）

- macOS：字节从标准输入交给 `/usr/bin/textutil -stdin -format rtf -convert txt -encoding UTF-8 -stdout`，不写临时文件；一次性子进程，等的时候查取消，取消就杀掉。为什么不用 AppKit 见 `decisions/0004`（实测只差几十毫秒）。
- 让 textutil 写 UTF-16（UTF-8 装不下 RTF 里没配对的代理 `\u-10187`，textutil 会直接失败，pandoc 的测试文件里就有），没配对的换成替换符。textutil 把每个 RTF 段落写成一行、段之间不空行，所以**一行一段**（`text::lines_as_paragraphs`），`Loc::Lines` 的行号指转出来的文字；`meta.encoding` 是 `None`。
- textutil 读坏文件时退出码也是 0，只在 stderr 写一句：没有输出、stderr 有话就报 `damaged`。
- 非 macOS：`unsupported`（「RTF 只在 macOS 上能读」）。
- 只交文字，不留粗体、颜色；文本框（`\shp`）里的字 textutil 不转，读出来是空的（LibreOffice 的 `tdf138210.rtf`）。

### 3.6 本机 HTML 文件：两种做法比较

| 做法 | 好处 | 坏处 |
| --- | --- | --- |
| **A 引擎不解析，交 `other_engine`，提示用 engine-web 的 `web_extract`；App 接线时把 `.html` 直接路由给 engine-web**（推荐） | engine-txt 不依赖 engine-web（不会带上 HTTP、Tavily 那一套）；网页取正文只有一处实现 | 模型可能先找 `txt_read`，要多一次调用 |
| B 开 feature `html`，依赖 engine-web 的取正文部分 | 一个工具读全部文字文件 | 两个引擎版本绑在一起；engine-web 的取正文要拆成单独的 feature，engine-web 那边多一份约束 |

推荐 A：`txt_info` / `txt_read` 遇到 `.html`、`.htm`、`.xhtml`（不在 EPUB 里的）直接交 `other_engine`，`hint` 写「用 web_extract」；`docs/toolkit.md` 写明 App 把这几种扩展名路由到 engine-web。EPUB 里的 XHTML 照 3.3 自己读（要 id 和分页锚点，通用取正文给不了）。

### 3.7 Pomelo 的 Markdown 写法（v0.3 Phase 5 定稿，`src/pomelo.rs`，`decisions/0006`、`0009`）

站主的笔记以 Pomelo「见字如面」的写法为准：CommonMark 加 Bear 的几样，导出的 Markdown 照原样。规则照抄 Pomelo（`src-tauri/src/modules/tags.rs`、`modules/links.rs`、`src/modules/articles/bear.ts`，只读参考）；哪里是代码照 pulldown-cmark（CommonMark）。所有 Markdown 都这样读。

| 写法 | 例子 | engine-txt 怎么读 |
| --- | --- | --- |
| 标签 | `#读书`、`#读书/小说` | `meta.tags`：`#` 在开头或空白后、到空白或 `#` 为止，尾部 `/` 去掉，非空、不超过 50 字、不以 `/` 开头、没有 `//`；代码和 front matter 里的不算；去重、按出现顺序。`# 标题`（有空格）是标题 |
| 柚子链接 | `[[摸鱼读读/夜航西飞]]`、`[[文章标题]]`、`[[目标\|字]]` | `Unit.links`（`Wiki`）：`target` 是目标原样（转义去掉），`text` 是显示的字（`\|` 后面的字，没有就是名字）；find 比显示的字。模块名怎么对上东西、改名、反向链接归 Pomelo |
| 嵌入 | `![[念念不忘/2026-11-02 21:14]]` | `Unit.links`（`Embed`）；导出时 Pomelo 多半已经换成引用 |
| 链接、图片和附件 | `[书摘](夜航西飞读后/书摘.pdf)`、`![](夜航西飞读后/图%202.png)` | `Unit.links`（`Link` / `Image`，地址原样）；光写的网址不算 |
| 高亮 | `==重点==`、`==🟢重点==`（🟢🔴🔵🟡🟣） | find 比的字、标题去掉 `==` 和色块 |
| 下划线、删除线 | `~下划线~`、`~~删除~~` | 去掉记号，字照留 |
| 提示框 | `> [!NOTE]`、`[!TIP]`、`[!IMPORTANT]`、`[!WARNING]`、`[!CAUTION]`，可以跟 `+` / `-` | `UnitKind::Callout`（名字：备注、提示、重要、注意、小心）；find 比的字去掉 `[!NOTE]` |
| 公式 | `$E=mc^2$`、`$$…$$` | find 比的字是公式原文（不带 `$`） |
| 图 | ` ```mermaid ` | 代码块 |
| 折叠记号、图标 | 行尾 `<!-- {"fold":true} -->`、`:pm-star:` | 不进标题、不进 find 比的字 |

- `Link.at` 是记号（`[[`、`![[`、`[`、`![`、`<`）在单元文字里的字节位置。
- `txt_read` 交原文，记号照留；`txt_info` 列标签和各种链接的个数。
- 核对：`tests/pomelo.rs` 照抄 Pomelo 取标签、认链接的函数比；`tests/baseline.rs` 比改之前的结果；`tests/legacy.rs` 比 Pomelo 切节。结果见 `docs/compare-markdown.md`。

## 4. 位置约定和 find

| 格式 | `Loc` | 给模型的写法 | 给人回跳 |
| --- | --- | --- | --- |
| txt、RTF | `Lines { first, last }` | 第 120 行 / 第 120–135 行 | 行号 |
| Markdown | `Section { path, paragraph, first, last }` | 第一章 › 一、背景，第 3 段（第 40 行） | 行号 |
| EPUB | `Epub { spine, file, chapter, paragraph, page }` | 第二章，第 14 段，第 110 页 | `file` + 最近的 id |
| 字幕 | `Cue { index, start_ms, end_ms }` | #12 00:12:03,400 → 00:12:06,100 | 时间点 |

- `txt_find` 照 engine-core §5：查询和单元都归一化后比，先整句、找不到再按词（几个词在同一个单元里），交回原样的前后文。
- 范围参数先挑单元再找：`lines`、`section`（标题路径前缀）、`chapters`（目录序号或标题）、`cues`。
- 在 engine-core 的 find 发出 tag 之前，单元和 `Loc` 先做好，find 那一 Phase 再接上。

## 5. 从三家搬什么、怎么核对旧行为

| 来源 | 搬什么 | 核对 |
| --- | --- | --- |
| Pith concept-engine `markup.rs`、`epub.rs` | 整套 EPUB 读取（v0.3） | 夹具和两本真书逐字一致（3.3） |
| Pith `research/content.rs::decode` | 编码识别的顺序 | 同一批样本：UTF-8、带 BOM、GBK 结果一致；Big5 是改进，记成差别 |
| Pomelo `youzi/files.rs::decode`、`split_text` | UTF-16 BOM、换行统一；Markdown 切节的边界 | 解出的文字一致；节的边界一致（6000 字一切的分段归 Pomelo 自己，留在 App） |
| Peck `files.rs`、`harness/tools/fs.rs` | 不搬，接入时把文字文件的读取换成 engine-txt | 接入时对照：UTF-8 文件结果一致，GBK 文件从乱码变对 |

留在 App 的：Pith 的段落角色和段落号（`text`）、中英对齐；Pomelo 的知识库分段（每段 6000 字）和存库；Peck 的文件树和预览大小限制。

## 6. 样本和真实文件

- **生成样本**（feature `samples`，`samples::generate()` 现拼，提交得了）：UTF-8、带 BOM 的 UTF-8、UTF-16 LE / BE（有、无 BOM）、GBK、Big5、Shift_JIS、`\r\n` 换行、没有空行的长文、二进制；Markdown（ATX 和 Setext 标题、嵌套、代码块里的 `#`、表格、front matter、列表、引用）和见字如面的写法（`pomelo-note.md`，§3.7 表里的每一样，`Expect.tags`、`Expect.links` 写着该认出的标签和链接）；srt、vtt（样式标记、`NOTE`、无序号）；RTF（手写的最小 RTF）；EPUB（v0.3 Phase 1，`src/samples/epub.rs`）：照 Pith `fixture.rs` 现拼的三份（英文 EPUB 3 带 page-list、英文 EPUB 2 带 `page-map.xml` 和 calibre 拆分的文件、中文 EPUB 2 带导读旁注注释；文字在 `samples/wealth/`），加 `ncx-pagelist.epub`（ncx 的 pageList、指到文件开头的页、指到找不到的文件的页、只有图的封面、`linear="no"`、两位作者）、`anchors.epub`（EPUB 3 没有页码表，正文里的 `page_iv`、`page1`、`page-2`；标题、列表、引用、代码、数据表格、脚注、两种 noteref、不算注释的上标）、`font-obfuscation.epub`（IDPF、Adobe 两种字体混淆，照读）、`encrypted.epub`（AES 加密正文 + `rights.xml`，报 `drm`）、`broken.epub`（截断）、`no-container.epub`、`empty-spine.epub`（报 `damaged`）、`sniff-epub`（没扩展名）；`Expect.page_source` 写着页码该从哪来。
- **真实文件**（`local/`，不进 Git，测试用环境变量 `ENGINE_TXT_LOCAL` 指过去，没有就跳过；来源和许可证见 `local/SOURCES.md`，v0.2 Phase 6 站主让本机 Claude 从网上找公开材料）：`txt/chardet/` chardet 测试集的 26 份真实编码样本；`txt/novels/` 两版《红楼梦》（Gutenberg 的繁体版、网上的简体网文排版版，都是公有领域）和本机转出的 GBK + CRLF、Big5、带 BOM 的 UTF-16 副本；`subtitles/` Blender 开放电影《Sintel》《Tears of Steel》的社区字幕（GBK、UTF-16、UTF-8 带不带 BOM，CC BY）和 web-platform-tests 的 WebVTT；`rtf/` LibreOffice、pandoc 的 RTF 测试文件；`md/` Vue 中文文档、Rust 中文书、Rust 博客（TOML front matter）、CommonMark 的 README（Setext 标题）。`tests/real_files.rs` 核对：编码副本分出来的单元逐字一样；随机截 300 段原文去找（模型照着打的写法，含简体找繁体）都在原处整句找到；字幕的时间行全认出来；顺着 `next` 每份都读得到底。
- 批量核对：`examples/probe`（或命令行 `engine-txt call txt_info`）把 `local/` 下每份文件读一遍，打印格式、编码、单元数、目录项数、页码来源，人看一遍。

## 7. Mac 专属

只有 RTF（`textutil`）。其余在 Linux 上能编译能测；`check.sh` 外另跑 `cargo check --target aarch64-unknown-linux-gnu --all-targets`。云端 Claude 不做 engine-txt（分工见「二」），Codex 在本机做。

## 8. 还没定的

- **先接哪家 App**（开 v0.4 前问站主）。建议 **Pith 先**：EPUB 从它搬，能逐字对出不变，概念研究直接换成调引擎；Pomelo 接入会带出行为变化（知识库收 EPUB、GBK txt），要站主点头；Peck 最后，换掉 `from_utf8_lossy`。
- Pomelo 的知识库要不要收 EPUB、Peck 的读文件工具要不要读 EPUB：接入那一版问站主。
- 字体混淆、DRM 的判定细节：v0.3 Phase 2 用样本、Phase 6 用站主的书核对。
- 搬过来时发现 Pith 读错的地方：引擎不跟着错，记进 `docs/compare-epub.md`，接 Pith 那一版问站主。
