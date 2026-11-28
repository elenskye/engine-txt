# HANDOFF

更新：2026-11-28 · v0.3.0 Phase 1–4 完成 · 本机 Claude Code（站主让 3、4 两期一起做，不经 Codex）

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。编码识别在 engine-core（feature `encoding`，它的 `decisions/0008`），本仓库 `src/encoding.rs` 只剩换错误的一层；`Cargo.toml` 钉 engine-core 的 git tag `v0.4.1`（已推，没有本机路径的 `[patch]`）。

## 现在在哪

v0.3.0（EPUB + Pomelo 的 Markdown 写法，`decisions/0006`）的 Phase 1–4 做完、提交了，**停在这里等站主说「进入下一期」开 Phase 5（Pomelo 的 Markdown 写法）**。没打 tag（v0.3.0 在 Phase 6 收尾时发）。

| Phase | 做了什么 | commit |
| --- | --- | --- |
| 1 类型与样本 | 新类型（`Unit.links`、`Unit.html`、`Meta.tags`、`Meta.warnings`、`Span::Pages`、`UnitKind::Callout`）、`markup.rs`、`zip`、51 份生成样本 | `d0e481b` |
| 2 EPUB 读取 | `src/epub.rs`，块和单元一一对应，`decisions/0007` | `7c1d197` |
| 3 和 Pith 逐字对照 | `local/compare/` + `tests/compare.rs`，结果在 `docs/compare-epub.md` | `8876bf8` |
| 4 EPUB 的读和找 | `src/read_epub.rs`、四份工具清单，`decisions/0008` | 本轮第二笔 |

### Phase 3：和 Pith 逐字对照

- `local/compare/`（不进 Git）：按路径依赖 Pith 本机 `crates/concept-engine` 的小程序（只读，跑完 Pith 的 `git status` 是干净的）。它把 Pith 读三份夹具和 `local/epub/` 九本书的 `Book` 存成 JSON，放在 `local/compare/out/`。
- `tests/compare.rs`：读 JSON 逐块比，比的项目：
  - 元数据、页码来源、提示；
  - 每块的文字、id、分页点、注释引用、HTML 线索（Pith 按字的位置换成字节再比）；
  - 目录项的标题、层级、指到哪一块。

  故意不一样的归到 `KNOWN` 的几个种类，别的一律算错。
- **结果：逐块一致**。三份夹具（Pith 拼的、本引擎照搬的样本都比了）和九本书一共 25134 块、5530 个 id、566 个分页点、1991 个注释引用、768 个目录项。唯一的差别是四本书的 `identifier` 不是 Pith 列表的第一个：本引擎取 `unique-identifier` 指的那个，是故意的。
  - `pre`、拆分前的文件名、文件名大小写、非 UTF-8 这几样故意的差别，在真书里一处也没碰到。
- Phase 2 留下的「id 落在没有字的块上」定了：**不改**。Pith `text.rs` 照这个行为认注释，改了接入时就对不上。App 按注释引用找正文时往后看一个单元，这条写进了 `docs/toolkit.md`。

### Phase 4：EPUB 的读和找

- `src/read_epub.rs`（`Document::select`、`read`、`scoped` 遇到 EPUB 都转到这里）：
  - **`section`**：目录序号或标题路径（照 Markdown：先完全一样，再结尾一样）。EPUB 另加一条：最后一级可以只写开头，「第二章」找「第二章 论分工的原由」，但「CHAPTER I」不会找到「CHAPTER II」。一节到下一个同级或上级目录项为止，含小节。
  - **`pages`**：按分页点的顺序，两头在段中间截开。最后一页后面没有分页点时，读到那一份正文的末尾（企鹅版第 570 页后面是没有页码的第二册）。页码不分大小写；没有的页报 `bad_range`，说明写「这本书的页码从 101 到 127，一共 27 页」。
  - **接着读**：新加 `Span::Resume`。`next` 是原来的范围加 `from`（书脊项:块），从块中间停下时再加 `column`，比如 `{"pages": "102", "from": "4:5", "column": 814}`。`Span::resume("4:5", 范围)`、`from_column` 也认它。一块就超过 `max_chars` 的，截在句子边上。
  - **读出来的样子**（`decisions/0008`）：
    - 章变了先写一行章的路径「〔Book One › CHAPTER I〕」；
    - 标题写成 `#`，页码变了时前一行写「〔第 101 页〕」；
    - 每段前写「〔第 3 段，第 32 字起，第 102 页〕」；
    - 段中间换页的地方插「〔第 103 页〕」；
    - 没有字的单元不写。

    原定每段都写全「〔第二章，第 14 段，第 110 页〕」，但真书的章路径太长，所以改成只在变了的时候写一次。
- `src/tools.rs`：
  - 参数：`pages` 是第五种范围；`from` 和 `section`、`pages`、`column` 一起用。组合不对报 `bad_args`，EPUB 用 `lines` 报 `bad_range`。
  - `txt_info` 给 EPUB 的书名、作者、出版者、目录项数、纸书页码（第几页到第几页、几个分页点、从哪来）、提示；EPUB 不写行数。`data` 加了 `publisher`、`identifier`、`page_source`、`pages`、`warnings`。
  - `txt_outline` 给 EPUB 的起始页码（`data` 带 `spine`、`file`、`page`）。
  - `txt_read` 的开头写书名和页码范围。
- 新加的公共接口（都是加）：`Span::Resume`、`Span::resume`、`PageSource::label()`。
- 四份清单补了 EPUB 的说明、参数和 9 个例子（`check_examples` 全跑）；`docs/toolkit.md` 加了「EPUB」一节；`docs/design.md` §2、§3.3 第 8 条定稿；`ROADMAP.md` Phase 3、4 标完成。

### 站主给的资料（都在 `local/`，不进 Git）

- `local/md/pomelo/`：96 篇见字如面导出（Phase 5 用）。
- `local/epub/`：《一九八四》《动物农场》《美丽新世界》《仿生人会梦见电子羊吗》《你一生的故事》《卡夫卡中短篇小说全集》《全球通史》（文件夹），加上 Pith 的企鹅英文版和杨敬年中译本《国富论》。**没有一本带纸书页码的中文书，也没有带版权保护的**（见「等站主」）。

## 测试

- `./scripts/check.sh`：**通过**（fmt、`cargo test`、clippy `-D warnings`，带不带 `samples` 两组）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets`，带不带 `--features samples`：**都通过**。
- `tests/epub.rs` 23 个（Phase 4 新加 5 个）：
  - 按目录序号、路径、标题开头读一节，三章分开读合起来等于整篇（去掉篇名）；
  - 按页读，结果和不经引擎自己算的逐字一样（`max_chars` 取 100000、300、7 各一次）；
  - 四份有页码的样本，一页一页读合起来不重不漏，`110-` 读到最后；
  - 页码出错的说明、页码大小写；
  - `from` 的写法和来回转换、不在范围里、别的格式不收；
  - 段中间换页处前后各取一截去找，页码各是各的，按页、按章找只在范围里。
- `tests/read.rs`：**每份生成样本（EPUB 也包括在内）**用 1、30、700、5000 字顺着 `next` 读到底，每个字只读一次。
- `tests/tools.rs` 9 个：
  - EPUB 整本、按页、按章用 `max_chars` 500 照 `next` 接着读到底，原来的范围一直带着；
  - 参数组合出错；
  - `txt_info`、`txt_outline`、`txt_find` 的 EPUB 结果。
- `tests/common/mod.rs`：EPUB 读的测试共用的辅助函数。认位置标记时只认引擎写的那种（「第」后面有空格），杨敬年译本里「〔第一编导读〕」这样的正文不会被当成标记。
- 用真书的两组（先跑 `cd local/compare && cargo run --release -- "$PWD/.."`）：
  - `ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test compare`：**2 个通过**。
  - `ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test real_files`：**10 个通过**。新的一个是九本书都：顺着 `next` 整本读到底；每一节（一共 768 节）读到的正好是那一节；企鹅版 566 页一页一页读，合起来正好是第一页到最后一页。432 份真实文件顺着 `next` 都读得到底。

## 未完成与已知问题

- Pomelo 的标签、链接、提示框、find 去掉记号：**Phase 5**（类型和样本已经有了，`meta.tags`、`links` 现在还是空的）。
- 企鹅版目录最外层是整本书，所以章的路径很长（「The Wealth of Nations Books I-III › The Wealth of Nations › Book One › CHAPTER I」）。照实交出：`txt_read` 只在章变了时写一次，`txt_find` 每处都写全；`section` 可以只写后几级。
- 中文书正文里也有「〔〕」，和位置标记用的括号一样。引擎写的标记「第」后面有空格，对得出来，但模型读的时候要靠这个空格分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- README 还写着 v0.2.0，Phase 6 收尾时改。RTF、Big5 副本那几条照旧（见 v0.2）。

## 等站主

1. **说「进入下一期」**开 Phase 5（Pomelo 的 Markdown 写法）。
2. **补资料（可选，Phase 6 用，不挡开发）**：现在没有一本带纸书页码的中文书，`pages` 只核对了英文企鹅版和生成样本；也没有带版权保护的书，`drm` 没在真书上核对过。有的话放进去：

   ```bash
   open ~/Documents/GitHub/personal-engine-studio/engine-txt/local/epub
   ```

   把书拖进这个文件夹就行。Apple Books 里的书右键「在访达中显示」再拖，文件夹形式的也认。最好是出版社正版、阅读器里能看到「第 N 页」的。

## 下一轮

站主说「进入下一期」后做 Phase 5，照 `ROADMAP.md` 那一行：

1. **先存一份改之前的结果**：v0.2 的样本和 `local/md/` 里不是 Pomelo 写的文档，读出来的单元、位置、目录都存下来，改完要逐字一样。
2. 解析开提示框、公式、双链；`markdown::Plain` 去掉 `==`、色块、`~`、提示框记号、`[[ ]]`、`:pm-图标:`、折叠记号。
3. `meta.tags` 照 Pomelo `tags.rs`；`Unit.links`。
4. 照抄 Pomelo 取标签、认链接的函数，在 `pomelo-note.md` 和 `local/md/pomelo/` 上对照，差别写进 `docs/compare-markdown.md`。
