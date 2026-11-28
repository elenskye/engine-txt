# HANDOFF

更新：2026-11-28 · v0.3.0 Phase 1–5 完成 · 本机 Claude Code（站主让 5、6 两期一起做）

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。编码识别在 engine-core（feature `encoding`），`Cargo.toml` 钉 engine-core 的 git tag `v0.4.1`（已推）。

## 现在在哪

v0.3.0（EPUB + Pomelo 的 Markdown 写法，`decisions/0006`）的 Phase 1–5 做完、提交了，接着做 Phase 6（收尾）。没打 tag。

| Phase | 做了什么 | commit |
| --- | --- | --- |
| 1 类型与样本 | 新类型、`markup.rs`、`zip`、51 份生成样本 | `d0e481b` |
| 2 EPUB 读取 | `src/epub.rs`，`decisions/0007` | `7c1d197` |
| 3 和 Pith 逐字对照 | `tests/compare.rs`，`docs/compare-epub.md` | `8876bf8` |
| 4 EPUB 的读和找 | `src/read_epub.rs`，`decisions/0008` | `9386766` |
| 5 Pomelo 的 Markdown 写法 | `src/pomelo.rs`，`decisions/0009` | 本轮 |

### Phase 5：Pomelo 见字如面的写法

- **先存了改之前的结果**：`tests/baseline.rs` 把 121 份 Markdown 读出来的样子连原文存进 `local/baseline/markdown.json`（不进 Git），改完比。
- `src/pomelo.rs`：
  - 标签照 Pomelo `tags.rs` 认，进 `meta.tags`；
  - 柚子链接照 `links.rs` 的 `found_in` 认（不用 pulldown-cmark 的双链，它对 `\|`、嵌套认得不一样）；
  - Bear 的记号（高亮和色块、`~下划线~`、`:pm-图标:`、折叠记号）、提示框照 `bear.ts` 认。
- `src/markdown.rs`：
  - `Unit.links` 收柚子链接、嵌入、Markdown 链接、图片；
  - 引用的第一行是 `[!NOTE]` 这五种的，单元种类是 `Callout`；
  - find 比的字和标题去掉记号，柚子链接换成显示的字，公式留原文（开了 `ENABLE_MATH`）。
  - `CalloutKind::label()` 改成 Pomelo 的名字（备注、提示、重要、注意、小心）。
- **修了 v0.2 的一个错**：pulldown-cmark 把文档中间两条 `---` 之间的正文当成 front matter，这段字读不到也找不到。站主的 6 篇笔记中招，一共 36 个单元。现在 front matter 只认文件开头的那一块，本引擎自己认。
- `txt_info` 列标签和各种链接的个数（`data.tags`、`data.links`）；`txt_info`、`txt_find` 的清单补了说明和见字如面的例子。
- 结果（`docs/compare-markdown.md`）：
  - 和 Pomelo 照抄的函数比：96 篇笔记、公开文档、本仓库文档一共 119 份，100 个标签、83 个柚子链接**全部一样**；三种写法两边认代码不一样（缩进代码块、front matter 里的 `#`、表格格子里反引号中间有 `|`），笔记里一处都没有。
  - 切节：96 篇笔记和 Pomelo `split_text` 一样（修 front matter 之前《Decision Tree》差一节）。
  - 和改之前比：不是 Pomelo 写的文档单元、位置、目录逐字一样，只有 find 比的字在有 `[[` 的地方变；笔记只有标题和 find 比的字变了。
- `tests/legacy.rs` 修了个小毛病：`local/md/` 多了 `pomelo` 文件夹，它按文件读就报错，改成递归只取 `.md`。

## 测试

- `./scripts/check.sh`：**通过**（fmt、`cargo test`、clippy `-D warnings`，带不带 `samples` 两组）。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets`，带不带 `--features samples`：**都通过**。
- 新的和改了的：
  - `src/pomelo.rs` 4 个单元测试：标签、柚子链接、Bear 的记号、提示框；
  - `src/markdown.rs` 加 2 个：只认开头的 front matter；记号去掉后命中换回原文的位置；
  - `tests/markdown.rs` 加 2 个：见字如面样本的标签、7 个链接的位置、五种提示框；跨高亮、色块、下划线、柚子链接、公式、图标的整句 find；
  - `tests/pomelo.rs` 3 个：和 Pomelo 照抄的函数比（生成样本每次跑，真实文件要 `ENGINE_TXT_LOCAL`）；
  - `tests/baseline.rs` 1 个：和改之前比（要 `ENGINE_TXT_LOCAL`）。
- 用真实文件的几组（`ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test real_files --test baseline --test pomelo --test compare --test legacy`）：**全部通过**。`compare` 要先跑 `cd local/compare && cargo run --release -- "$PWD/.."`。

## 未完成与已知问题

- 企鹅版目录最外层是整本书，章的路径很长；`txt_read` 只在章变了时写一次。
- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- 提示框的 find 比的字开头多一个换行（`[!NOTE]` 那一行去掉后剩下的），不影响找。
- 正文里光写的网址不算链接（Pomelo 的规则里也没有）。

## 等站主

不等什么。站主说没有带纸书页码的中文书、带版权保护的书，Phase 6 照站主的建议自己造：拿一本中文书塞 page-list，用脚本造几种版权保护的 EPUB 和只混淆字体的对照。

## 下一轮

Phase 6（照 `ROADMAP.md` 那一行）：真实文件批量核对（笔记随机截段去找、带页码的中文书、版权保护的样本）；README、`CHANGELOG.md`、`docs/toolkit.md`；确认 engine-core 钉的是推上去的 tag；Linux 编译检查；打 tag `v0.3.0`。
