# ROADMAP

现在：**v0.4.1**（2026-12-01，tag `v0.4.1`）只改钉 engine-core `v0.5.1`（find 查询那头带横线时找不到），别的照旧。上一版：**v0.4.0 完成**（tag `v0.4.0`，2026-11-30，接 Pith 1.3.0）。下一步接 Pomelo（v0.5.0）→ Peck（v0.6.0）（站主 2026-11-29 定，`decisions/0010`；为什么这样排见 `docs/txt-capabilities.md`「四」）。

分工见 `CLAUDE.md`「二」：Codex 在本机实施，本机 Claude 审核、commit、打 tag。1.0.0 = 引擎完成 + 用到它的 App（Pith、Pomelo、Peck）都接上并通过验收。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-txt | 完成（没打 tag） |
| v0.2.0 | txt（猜编码）、Markdown（标题路径、front matter、代码块、表格）、字幕 srt / vtt、RTF（Mac，借 `textutil`）；HTML 交给 engine-web；`txt_info`、`txt_outline`、`txt_read`、`txt_find`；工具包和命令行 | engine-txt | 完成（tag `v0.2.0`） |
| v0.3.0 | EPUB（从 Pith concept-engine 搬，和 Pith 逐块一致）；按纸书页码读和找；加密的报 `drm`；Markdown 以 Pomelo 见字如面的写法为准，标签和链接单独交出来；编码识别搬进 engine-core | engine-txt | 完成（tag `v0.3.0`） |
| v0.3.1 | 整理文档；和别家 Harness、三家 App 比文字能力（`docs/txt-capabilities.md`） | engine-txt | 完成（tag `v0.3.1`） |
| v0.3.2 | txt 小说的章回目录 | engine-txt | 完成（tag `v0.3.2`） |
| v0.3.3 | 段落的稳定编号（算法放进 engine-core v0.5.0） | engine-core、engine-txt | 完成（tag `v0.3.3`；engine-core tag `v0.5.0`） |
| v0.4.0 | 接 Pith（Pith 1.3.0，和 engine-web 同一版）；引擎补切块、注释配对和页码跨度、书的全部标识、EPUB 的图 | Pith 为主，引擎补接口 | 完成（tag `v0.4.0`） |
| v0.5.0 | 接 Pomelo（排在 Pomelo 接 engine-web 之后） | 同上 | 大纲 |
| v0.6.0 | 接 Peck（排在 Peck 接 engine-web 之后）；引擎补照原编码写回、正则 | 同上 | 大纲 |
| v1.0.0 | 完全体：接口和工具清单审一遍，三家改钉 v1.0.0 回归；之后转维护、不冻结（总仓库 `decisions/0017`） | 全部 | 大纲 |

- v0.3.2、v0.3.3 是站主定的补丁号：不分 Phase，做完就发。
- App 那边每次接入是它自己的一个版本，程度到时问站主；同一个 App 一次只接一个引擎，两个刚好同时要接就并进同一版（Pith 1.3.0 就是）。
- Pomelo、Peck 谁先轮到谁先接，版本号照实际的先后排。
- 不排的候选：缓存（同一份文件反复调用不重读，影响小）、MOBI / AZW3 / FB2、EPUB 的封面、Obsidian 写法。有人要再说（EPUB 的插图进了 v0.4.0）。

## v0.3.2 txt 章回目录（补丁，完成）

纯文本小说也能用 `txt_outline` 看目录、用 `section` 按章读。下面是开工前的计划；做出来的规则见 `docs/design.md` §3.1，结果见「做完的版本」。

- **认什么**：单独成段、只有一行的标题。
  - 「第X回」「第X章」，也认节、卷、部、篇、集，后面可以跟回目。X 可以是汉字数（含「两」「〇」「零」，和 Gutenberg 版那样逐位写的「一一九」「一二零」）、阿拉伯数字、全角数字。
  - 外面套括号的：网上版《红楼梦》写成 `[(第1章  甄士隐梦幻识通灵 贾雨村风尘怀闺秀)]`。
  - 英文的「Chapter 12」「CHAPTER IV」「Chapter One」。
  - 层级：卷、部、篇在上，回、章在下，节再往下。
- **不认什么**（正文里的句子）：
  - 太长（暂定 40 字以上）或带句中标点（，。！？；：、）。两版都有行首就是「第四回中既将薛家母子……」的句子，Gutenberg 版还有「第二回了．你怎么嘗不出來？」。
  - 编号前后接不上的（同一级大致递增，跳太多不算）；整份认出不到 3 个，当没有目录。
  - 同一个标题紧挨着重复的只算一个：Gutenberg 版第四十五回的标题隔三行写了两遍。
  - 书前目录：开头一串紧挨着、中间没有正文的标题，不当章。
- **交出来的**：
  - `txt_outline` 列章回，并写明是「按章回标题认的」（像编码写「猜的」）；
  - `txt_read` 的 `section` 按章读，`next` 接着读；
  - 认出章回的 txt，位置写成 `Section`（章回名、第几段、行号，和 Markdown 一样），认不出的照旧 `Lines`；
  - 第一个章回前面的字（版权页、序）单独算一节。
- **核对**：
  - `local/txt/novels` 两版《红楼梦》都认出 120 回，同一版的各种编码目录一样：网上版有 UTF-8、GBK CRLF 两份，Gutenberg 版有 UTF-8、Big5、UTF-16 三份。
  - Gutenberg 版行首像「第X回」的一共 123 行，多出来的是 2 句正文和 1 个重复的标题，都不算。
  - 挑几回用 `section` 读，开头、结尾都对。
  - 「Chapter N」用造的样本核对；站主手上有英文 txt 小说，放进 `local/txt/novels/` 再跑一遍。
  - 没有章回的 txt（`local/txt/chardet` 那些）目录照旧是空的。
- 文档：设计稿 §3.1 写怎么认；`samples` 加章回小说的样本。

## v0.3.3 段落的稳定编号（补丁，带 engine-core v0.5.0，完成）

每个单元一个按内容算的短编号：文件别处改了，重读以后这一段的编号不变。下面是开工前的计划；做出来的样子见 `docs/design.md` §4 和 engine-core 设计稿 §11，结果见「做完的版本」。

- **engine-core v0.5.0**：次版本，只加不改，照「改用到的引擎」做。加一个函数，给一份文件的单元依次算编号。
  - 先统一字：用一套单独写死的归一化，只统一空白、全角半角。不借 find 的归一化，因为 find 以后还会改，一改编号就全变了。
  - 再算哈希：用写死的算法，不用 Rust 标准库的 `DefaultHasher`（它换个 Rust 版本就可能变）。取 40 位，写成 8 个字母和数字，去掉容易看混的那几个。
  - 一份文件里同样的字出现几次（每回末尾的「（本章完）」），或者不同的字撞了号，照先后加 `-2`、`-3`。
  - 只看这一段自己的字：别处增、删、改、挪，这一段编号不变；这一段自己改了，编号就变，App 再按内容去找（Pith 有 `reanchor`）。
  - 测试写死几组字和编号。编号给出去就不能变，谁改了算法，测试就过不了。
  - engine-web 以后用同一个函数，什么时候接到时在它那边排。已经钉 v0.4.1 的引擎（engine-pdf 等）不受影响。
- **engine-txt**：
  - `Unit` 加一个字段（暂名 `key`），所有格式都有。EPUB 原来的「书脊项:块」id 照旧留着。
  - `txt_read`、`txt_find` 的结果里带上编号，但不插进正文，不多占 token。
  - 钉 engine-core v0.5.0。
- **核对**：
  - 同一份文件改一段、插一段、删一段、挪一章，再换编码、换换行，重读以后没动过的段编号都不变。
  - 两版《红楼梦》、几本 EPUB、Markdown 笔记各跑一遍，数一数撞号的有多少。
- **先后**：
  1. engine-core 先提交、打 tag `v0.5.0`；engine-txt 开发时在 `Cargo.toml` 用 `[patch]` 指本机路径。
  2. 站主把 engine-core 推上 GitHub。
  3. engine-txt 改回钉 tag，再打 `v0.3.3`。

## v0.4.0 接 Pith（Pith 1.3.0「进知识库的路」，和 engine-web 同一版）

Pith 不再先自己写独立的 crate、以后再搬。Phase 计划在 Pith 的 `docs/decisions/0044`（站主 2026-11-30 定范围，看那一份就够），程度照 Pith 的规矩；Pith 计划里「engine-txt 不等」的三处已改。

- **站主定的范围**（2026-11-30）：本机的文件和文件夹一次性导入（再导一次更新同一份）；txt、Markdown、RTF、本机 HTML、字幕、EPUB 都收；知识库收图片（图片文件，和材料里带的图）。**不做 Flomo、Obsidian 专门的导入**，Markdown 照常收，`[[链接]]` 当普通字。
- **换掉的**：
  - `research/content.rs` 读 txt 的解码（Big5 不再乱码）；
  - `agent/extract.rs` 排版的规范文件里的 txt、Markdown（不再一律当 UTF-8）；
  - concept-engine 的 `epub`、`markup`：用现成的对照程序逐块对出不变，再删（Pith 第 4 期）；
  - 知识库按空行切块，换成引擎的切块（新材料和改了正文的材料）。
- **新加的**：本机文件、文件夹种进知识库，块记单元的 `key` 和位置；Pith 的模型拿到 `txt_info`、`txt_outline`、`txt_read`、`txt_find`（只放行知识库里的本机文件）。
- **留在 Pith 的**：段落角色、Glasgow 段落号、中英对齐；Word 先用 Pith 的 docx-engine（以后 engine-word 整块换）。
- **引擎补的**（跟着这一版发，Pith 第 4 期收尾打 tag `v0.4.0`）：
  - 切块：`Document::chunks(最多几字)`，每块带起止单元和位置，块多大由 App 定（Pith 第 3 期）；
  - 注释配对、页码跨度（「110–111」）、书的全部标识（ISBN），Pith 的 `text.rs` 就能少一截（第 4 期）；
  - EPUB 的图：每个单元带它的图（路径、说明），按路径取图的字节（第 4 期；原来是「不排的候选」）。
- **不做了**：Obsidian 写法（`%%注释%%`、`^块编号`、`[[笔记#^块]]`、front matter 的 `aliases`），站主不要 Obsidian 专门的导入；以后有人要再说。

## v0.5.0 接 Pomelo（排在 Pomelo 接 engine-web 之后）

- **换掉的**：
  - `youzi/files.rs` 的 `decode`：GBK、Big5 不再拒收；
  - `split_text`（`#` 开新节、每 6000 字硬切），换成引擎的节和切块；
  - 标签和柚子链接：v0.3.0 照 Pomelo 的规则写的，接入时逐个对照再换。
- **多出来的**：文本引用有了位置（节、段、行），点开能跳到那一段。
- **要守住的**：
  - 收哪些格式；
  - 知识库的目录、按段读、按字找；
  - 出处写成「文件名 · 第 3 页」。
- **接入时问站主**：知识库收不收 EPUB、字幕、GBK 的 txt。
- `pomelo_text` 改文件时保留原编码，这一版不动。v0.6.0 的写回做好后，到 v1.0 回归时再换。

## v0.6.0 接 Peck（排在 Peck 接 engine-web 之后）

- **换掉的**：`read_file` 读文字的那一路换成 `txt_read`，GBK 不再乱码，UTF-16 也不再当二进制拒收。要不要读 EPUB，接入时问站主。
- **引擎补的**：
  - 照原编码、原换行写回：engine-core 加一个函数，又是一个次版本。引擎仍然只交字节、不碰文件，Peck 改 GBK 文件时用；
  - 正则找：`txt_find` 加一个选项。
- 到 v1.0 回归时，Pomelo 的 `pomelo_text` 也换成这个写回。

## 做完的版本

每版改了什么见 `CHANGELOG.md`，为什么这样做见 `docs/decisions/`，和三家旧实现的对照见 `docs/compare-*.md`。

- **v0.4.0**（2026-11-30，跟着 Pith 1.3.0 第 3、4 期）：切块 `Document::chunks`（`d3c6cb1`），全部标识、页码跨度、注释配对、EPUB 的图和 `epub_entry`（`32702e2`）。Pith 的知识库用它切块、收书里的插图，概念研究读 EPUB 换成本引擎、删掉了 Pith concept-engine 的 `epub`、`markup`（换之前三份夹具、两本《国富论》和 `local/epub/` 的九本书解析出的文本逐段一样，只有一本书末尾指到只有封底图的目录项，旧读法多一个空单元）。
- **v0.2.0**（2026-11-27，6 个 Phase）：骨架与样本 → txt 与编码 → Markdown 与字幕 → RTF 与转交 → 工具包与 find（钉 engine-core `v0.2.0`）→ 真实文件与收尾。
- **v0.3.0**（2026-11-28，6 个 Phase，`decisions/0006`）：
  1. 类型与样本（`d0e481b`）；
  2. EPUB 读取（`7c1d197`，`decisions/0007`）；中间把编码识别搬进 engine-core（`80ea2eb`，钉 `v0.4.1`）；
  3. 和 Pith 逐字对照（`8876bf8`，`docs/compare-epub.md`）；
  4. EPUB 的读和找（`9386766`，`decisions/0008`）；
  5. Pomelo 的 Markdown 写法（`9e6bd76`，`decisions/0009`，`docs/compare-markdown.md`）；
  6. 真实文件与收尾（`b8d5f8a`）：站主手头没有带纸书页码的中文书、带版权保护的书，照站主的建议自己造（两本加了页码表的中文书、几种 DRM 在 `META-INF/` 里的样子）。
- **v0.3.3**（2026-11-29，补丁）：段落的稳定编号 `Unit::key`。算法照计划放进 engine-core v0.5.0（`stable_id`，只加不改）：只去空白、全角换半角，FNV-1a + `fmix64` 取 40 位，8 个字母数字。工具只在 `data` 里交。《红楼梦》改一段、插一段、删一段、挪一回之后，只有改了、删了的两段对不上；179 份真实文件、61,666 个单元没有撞号。
- **v0.3.2**（2026-11-29，补丁）：txt 的章回目录（`src/chapters.rs`，设计稿 §3.1）。两版《红楼梦》五种编码都认出 120 回、每一回都能按「第N回」读到；站主让从网上抓的四本 Gutenberg 英文书（《白鲸》135 章加尾声、《双城记》3 卷 45 章、《傲慢与偏见》61 章、《爱丽丝漫游奇境》12 章）章数都对，书前目录没混进来。比计划多认的：标题下面紧跟分隔线、和上下文粘在一行（Gutenberg 版《红楼梦》有三回）、两行的标题（「CHAPTER I.」下一行是章名）、「卷一」、楔子和尾声这类。
- **v0.3.1**（2026-11-29，补丁）：只动文档。设计稿重排（三家旧读法并进 §0，接口写成现在的样子，样本改成表），依赖表、规则里过时的说法改掉；写了能力对比 `docs/txt-capabilities.md`。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发。在 engine-txt 目录里先 `cargo build --release --bin engine-txt`：

- [ ] v0.2.0：看中文读起来顺不顺、位置对不对；最好再换成自己的一份 GBK 小说：
  - `./target/release/engine-txt call txt_info '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt"}'`：编码是「GBK（猜的）」、换行 CRLF。
  - `./target/release/engine-txt call txt_read '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt","lines":"1058-1070"}'`：「（本章完）」和第 6 回的标题各占一段。
  - `./target/release/engine-txt call txt_find '{"file":"local/txt/novels/hongloumeng-gutenberg.big5.txt","query":"刘姥姥","max_hits":5}'`：简体找繁体，交回行号和前后文。
  - `./target/release/engine-txt call txt_outline '{"file":"local/md/vue-zh-reactivity.md"}'`，再挑一个目录序号用 `txt_read` 的 `section` 读。
- [ ] v0.3.2：txt 小说的章回目录：
  - `./target/release/engine-txt call txt_outline '{"file":"local/txt/novels/hongloumeng-web.gbk-crlf.txt"}'`：120 回，回目对；
  - `./target/release/engine-txt call txt_read '{"file":"local/txt/novels/hongloumeng-gutenberg-24264.txt","section":"第31回"}'`：从「第三十一回 撕扇子作千金一笑」读起；
  - `./target/release/engine-txt call txt_outline '{"file":"local/txt/novels/tale-of-two-cities-gutenberg-98.txt","depth":1}'`：三卷，书前目录不在里面；
  - 有自己的 txt 小说（网上下的那种）就拖进 `local/txt/novels/` 跑一遍 `txt_outline`，看章回认得全不全、有没有把正文认成标题。
- [ ] v0.3.3：段落的稳定编号：
  - `./target/release/engine-txt call txt_find '{"file":"local/txt/novels/hongloumeng-web.txt","query":"刘姥姥"}'`：结果的 `data.hits` 每处有一个 8 位的 `key`，给模型的那段文字里没有；
  - 把一份自己的 Markdown 笔记复制一份，在中间加一段、改另一段，两份各跑一次 `txt_read`：没动过的段，`data.keys` 里的编号一样。
- [ ] v0.3.0：
  - `./target/release/engine-txt call txt_read '{"file":"local/epub/动物农场（加了页码表）.epub","pages":"22-23"}'`：从第二章第 5 段的第 29 个字起（第 22 页在段中间开始），段中间换页的地方插「〔第 23 页〕」，读起来顺。页码是造的，看的是截得对不对、标记读得顺不顺。
  - `./target/release/engine-txt call txt_find '{"file":"local/epub/动物农场（加了页码表）.epub","query":"那么，我还可不可以在我的鬃毛上扎缎带"}'`：交回「第二章，第 6 段，第 22 页」。
  - `./target/release/engine-txt call txt_outline '{"file":"local/epub/一九八四.epub"}'`：和阅读器里的目录一样；挑一章用 `txt_read` 的 `section` 读，开头结尾对。
  - `./target/release/engine-txt call txt_info '{"file":"local/md/pomelo/NUS-ISS/asd/Agile Software Development.md"}'`：标签 `#NUS-ISS/asd` 和 Pomelo 里这篇的一样，柚子链接 18 个。
  - `./target/release/engine-txt call txt_outline '{"file":"local/md/pomelo/NUS-ISS/msd/android/Android Resource.md"}'`：标题里没有 `==🔴`、折叠记号（「R 类【考点】」）；用 `txt_find` 找「R 类【考点】」找得到。
  - 有带纸书页码的中文书、带版权保护的书时，拖进 `local/epub/` 再跑一遍上面的 `txt_info`、`txt_read`：页码和纸书对得上；加密的报「有版权保护，读不了」。
