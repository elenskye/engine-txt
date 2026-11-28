# HANDOFF

更新：2026-11-28 · v0.3.0 Phase 1–3 完成 · 本机 Claude Code（站主让 3、4 两期一起做，不经 Codex）

> 准则更新（2026-11-28）：「五」加了「花钱的规矩」（一次超过 $0.5 或算不出、这个服务 24 小时合计超过 $5 才问站主，按服务分开，引擎算、引擎记共用账本，总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`：开工、每轮 commit 之后、发版打 tag 之后三档，中间产物放 `local/runs/v<版本>/`、`local/tmp/`，`0013`）；「三」加了「引擎带的大文件」（App 用 `cp -c` 放一份 APFS 克隆，`0012`）。共用的代码是 engine-core v0.4.0 的 `spend` 和 `engine-clean`。本引擎：钉 engine-core v0.4.1（git tag，已推），加了 `scripts/clean.sh` 和开工钩子，`./scripts/check.sh` 通过（2026-11-28，在总仓库的会话里做的）。本引擎没有付费调用、没有大文件。11-27 的「改用到的引擎」（「二」末尾，`0009`）照旧。

> **2026-11-28 另做了一件（engine-excel v0.2 Phase 4 的会话，站主同意改本仓库）**：编码识别搬进了 engine-core v0.3.0（feature `encoding`，它的 `decisions/0008`）。本仓库 `src/encoding.rs` 只剩把 `DecodeError` 换成本引擎 `Error` 的一层（规矩和测试都在 engine-core），`Encoding`、`DetectedBy`、`Newline`、`Decoded` 改成再导出（JSON 不变），EPUB 用 engine-core 的 `declared`，去掉了 `chardetng`。**engine-core 的 tag `v0.3.0` 还没推上 GitHub，`Cargo.toml` 暂时指本机 `../engine-core`**（还没推的 tag 用不了 `[patch]`）；推上去以后照 `Cargo.toml` 里的注释换回 git tag（Phase 6 收尾前一定要换）。`./scripts/check.sh`、`real_files`（9 个）、Linux 编译检查都过了。一笔 commit：`v0.3.0: use engine-core encoding`。Phase 3 照旧等站主说「进入下一期」。

## 现在在哪

v0.3.0（EPUB + Pomelo 的 Markdown 写法，`decisions/0006`）的 Phase 1–3 做完、提交了，接着做 Phase 4（站主让 3、4 两期一起做）。没打 tag（v0.3.0 在 Phase 6 收尾时发）。

### Phase 3：和 Pith 逐字对照

- `local/compare/`（不进 Git）：按路径依赖 Pith 本机 `crates/concept-engine` 的小程序（只读，Pith 的 `git status` 是干净的），把 Pith 读三份夹具和 `local/epub/` 九本书的 `Book` 存成 JSON（`local/compare/out/`）。
- `tests/compare.rs`：读 JSON 逐块比元数据、页码来源、提示、每块的文字 / id / 分页点 / 注释引用 / HTML 线索（按字换成字节）、目录项的标题 / 层级 / 指到哪一块。故意不一样的归到 `KNOWN` 的种类，别的都算错。
- **结果：三份夹具（Pith 拼的和本引擎照搬的样本）和九本书逐块一致**，只有四本书的 `identifier` 取的不是 Pith 列表的第一个（本引擎取 `unique-identifier` 指的那个，故意的）。`pre`、拆分前文件名、大小写、非 UTF-8 这些故意的差别在真书里一处也没碰到。写进 `docs/compare-epub.md`。
- Phase 2 看到的「id 落在没有字的块上」定了：不改（Pith `text.rs` 照这个认注释，改了接入时对不上）。

### Phase 1：类型与样本（commit `d0e481b`）

- 版本 0.3.0；`rust-version` 1.85 → 1.88（`zip` 9 要 1.88，从 Pith 搬来的代码用了 let 链和 `as_chunks`）；按新版 clippy 收了旧代码里几处 `if`、`chunks_exact`（行为不变）。
- 新的公共类型（设计稿 §2 定稿，都是加）：`Unit.links`（`Link`、`LinkKind`）、`Unit.html`（`HtmlHints`）、`Meta.tags`、`Meta.warnings`、`Span::Pages`（`Span::pages("110-115")`，非 EPUB 和没有页码表的报 `bad_range`，按页挑单元 Phase 4 做）、`UnitKind::Callout { callout: CalloutKind }`（字段叫 `callout`，因为 JSON 的 `kind` 已经是种类标签）。
- `src/markup.rs` 从 Pith 原样搬来（只排了版），带它的 3 个测试。依赖 `zip` `^9.4.1`（只开 `deflate-flate2-zlib-rs`，锁在 9.7.3），登记了 `THIRD_PARTY.md`。
- 生成样本：`src/samples/epub.rs`——照 Pith `fixture.rs` 的三份（英文 EPUB 3、英文 EPUB 2 拆分版、中文 EPUB 2；文字从 Pith 复制到 `samples/wealth/`）加 8 份小书（`ncx-pagelist`、`anchors`、`font-obfuscation`、`encrypted`、`broken`、`no-container`、`empty-spine`、`sniff-epub`）；`pomelo-note.md`（设计稿 §3.7 表里每一样，`Expect.tags`、`Expect.links` 写着 Phase 5 该认出的）。一共 51 份，`cargo run --example samples --features samples` 落到 `samples/out/`。

### Phase 2：EPUB 读取（本轮第二笔 commit）

- `src/epub.rs`：Pith `epub.rs` 的读法照搬（容器 → OPF → nav / ncx 目录 → page-list / ncx pageList / page-map.xml / 正文锚点 → 块），块和单元一一对应；`Loc::Epub`、`outline`、元数据、`page_source`、`warnings`、`html` 线索、单元种类。`from_bytes` / `open` 都接上了。
- 定下的事和故意和 Pith 不一样的地方写进 `docs/decisions/0007-epub-reading.md`，要点：
  - 位置按字节；没有字的块也留着（目录项、注释的 id 落在上面），`paragraph` 是 0；
  - **`chapter` 是目录路径**（「第一部 › 一」）而不是只有标题：《一九八四》三部里都有「一」到「八」，只写「一」分不清；
  - `pre` 里的换行和缩进照留；
  - `drm`（加密了正文、目录、OPF；只混淆字体的照读）、`damaged`、解压上限（单个文件 64 MB、总量 `max_bytes`）、每份正文前查取消；
  - **能读 Apple Books 存成文件夹的 EPUB**：站主给的《全球通史》就是这种，`open` 文件夹即可；
  - 文件名大小写对不上再找一次、目录指到拆分前的文件名也能对上、不是 UTF-8 的正文照声明的编码解。
- `Loc::label()`：目录之前的单元写文件名；标题（第 0 段）不写「第 0 段」。`txt_read` 的 EPUB 位置标记暂时就是 `label()`，Phase 4 再定。
- `examples/dump.rs`：打印一份文件读出来的样子（元数据、目录、每个单元的位置、种类、HTML 线索、分页点、注释），给人核对用；`examples/probe.rs` 把 `.epub` 文件夹当一本书。
- `docs/compare-epub.md` 先列了故意不一样的地方和 Phase 2 顺手看到的三件事（Phase 3 补全）。
- `ROADMAP.md` Phase 5「做完的样子」加了一条：不是 Pomelo 写的 Markdown，单元、位置、目录和改之前逐字一样。

### 站主给的资料（都在 `local/`，不进 Git）

- `local/md/pomelo/`：96 篇见字如面导出（NUS-ISS、思维模型、财富），30 个附件。有标签（多级）、柚子链接、`==` 高亮、折叠记号、公式；没有提示框和 `:pm-图标:`（生成样本里有）。
- `local/epub/`：《一九八四》《动物农场》《美丽新世界》《仿生人会梦见电子羊吗》《你一生的故事》《卡夫卡中短篇小说全集》《全球通史》（文件夹）+ Pith 的企鹅英文版、杨敬年中译本《国富论》。桌面上那两本《国富论》和 Pith 的逐字节一样，没另存。**没有一本带纸书页码的中文书，也没有带版权保护的**（见「等站主」）。

## 测试

- Phase 3：`cd local/compare && cargo run --release -- "$PWD/.."`，再 `ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test compare -- --nocapture`：**2 个通过**（夹具 6 组、九本书一共 25134 块、3530 个 id、566 个分页点、1994 个注释引用、768 个目录项逐一对上）。

- `./scripts/check.sh`：**通过**（fmt、`cargo test`、clippy `-D warnings`，带不带 `samples` 两组）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：**通过**。
- `tests/epub.rs` 18 个：容器结构；每份样本读出或报对的错；EPUB 3 和 EPUB 2 拆分版读出一样的单元、分页点、目录；英文三章 11 / 5 / 8 段、页码从 101 起不重不漏；段内分页点前后命中的页码不同；中文的章名（粗体 `<p>`）、旁注、注释引用都指得到；ncx pageList、封面只有图、`linear="no"`、找不到的文件进提示；锚点页码（`filepos`、`pagebreak` 不算）、各种块的种类、`pre`、表格、两种 noteref、指数上标；`drm`、`damaged`、没有 mimetype 照读；压缩炸弹报 `too_large`；取消；Apple Books 文件夹和压缩包读出一样；find 精确到段内的页。
- `ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test real_files`：**9 个通过**。九本书都读得出、有目录；注释引用指向的 id 全找得到（企鹅版 131 个、杨敬年译本 1835 个）；企鹅版第一篇第 1–3 章在第 109–126 页（和 Pith `tests/real_books.rs` 一样），页码来源 ncx（照 Pith 的顺序）；随机截 300 段去找，2700 段里 2699 段在原来那一块整句找到（没找到的是「five-and-」，结尾的连字符按断词处理）。最慢的企鹅版 release 下 0.3 秒。

## 未完成与已知问题

- EPUB 的 `txt_read` 接着读（`next`）、`section` 按目录读、`pages` 按页读、四份工具清单的 EPUB 说明：**Phase 4**。现在 `tests/read.rs` 和 `real_files` 的「顺着 next 读到底」先跳过了 EPUB；`txt_info` 还不显示页码来源。
- Pomelo 的标签、链接、提示框、find 去掉记号：**Phase 5**（类型和样本已经有了，`meta.tags`、`links` 现在还是空的）。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- 企鹅版目录最外层是整本书「The Wealth of Nations Books I-III」，所以章的路径很长（「The Wealth of Nations Books I-III › The Wealth of Nations › Book One › CHAPTER I」）。照实交出；Phase 4 定 `section` 写法时可以只写后几级（同 Markdown）。
- README 还写着 v0.2.0，Phase 6 收尾时改。
- RTF、Big5 副本那几条照旧（见 v0.2）。

## 等站主

1. **说「进入下一期」**开 Phase 3（和 Pith 逐字对照：建 `local/compare/` 小程序读 Pith 本机 concept-engine，只读）。
2. **补资料（可选，Phase 4、6 用，不挡开发）**：现在没有一本带纸书页码的中文书，`pages` 只能用英文企鹅版和生成样本核对；也没有带版权保护的书核对 `drm`。有的话放进去：

   ```bash
   open ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub
   ```

   把书拖进这个文件夹就行（Apple Books 里的书右键「在访达中显示」再拖，文件夹形式的也认）。出版社正版、阅读器里能看到「第 N 页」的最好。

## 下一轮

站主说「进入下一期」后做 Phase 3：`local/compare/`（不进 Git）建一个小程序按路径依赖 Pith 的 concept-engine，把它读三份夹具和九本书的 `Book` 存成 JSON；`tests/` 读 JSON 逐块比（文字、id、分页点、注释引用、HTML 线索按字换成字节后比；目录、页码表、页码来源、提示），不一致的写进 `docs/compare-epub.md`。已知会不一样的：`pre`、目录指到拆分前的文件名、`decisions/0007` 那张表。
