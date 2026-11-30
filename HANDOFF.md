# HANDOFF

更新：2026-11-29 · v0.3.2、v0.3.3 发版（tag `v0.3.2`、`v0.3.3`）· 本机 Claude Code

> 准则（2026-11-29）：不再用云端开发，GUIDE 去掉了云端 Claude 那一方（总仓库 `docs/decisions/0014`），`CLAUDE.md`「二」「四」照新的重新生成。

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。`Cargo.toml` 钉 engine-core 的 git tag `v0.5.0`（已推，没有本机路径的 `[patch]`）。

## 现在在哪

v0.3.3 已发。下一步 **v0.4.0：接 Pith，并进 Pith 1.3.0**（和 engine-web 同一版），在 Pith 的仓库开，程度问站主；引擎要补的（切块、Obsidian 写法、注释配对和页码跨度、ISBN）跟着那一版做。排法见 `ROADMAP.md`、`docs/decisions/0010`。

## 本轮做了什么

- **v0.3.2**（`dd5e470`，tag `v0.3.2`）：txt 章回目录（`src/chapters.rs`，设计稿 §3.1）。认「第X回」「第X章」「卷一」「Chapter N」「Book the First」、楔子和尾声这类；书前目录、行首像标题的正文、重复的标题、编号接不上的不算。标题单独成单元，位置换成 `Section`；`Meta::outline_guessed`；`section` 能写「第3回」「chapter 3」。
- **英文样本**（站主让从网上抓）：Gutenberg 的《白鲸》《双城记》《傲慢与偏见》《爱丽丝漫游奇境》，aleph.pglaf.org 镜像，放 `local/txt/novels/`，记进 `local/SOURCES.md`。
- **engine-core v0.5.0**（在 engine-core 仓库，`ce9d88e`，tag `v0.5.0`，站主已推）：`stable_id::{normalized, of, assign}`。
- **准则同步**：总仓库另一个会话定了「引擎都只在本机开发，不用云端」（总仓库 `decisions/0014`），同步进了 `CLAUDE.md`「二」「四」（去掉云端 Claude 的分工和云端分支）；照 GUIDE 的规矩带在本仓库的下一笔提交里（`d0d7778`）。
- **v0.3.3**（`fd05989` 开发，`d0d7778` 改钉 tag）：`Unit::key`；`txt_read` 的 `data.keys`、`txt_find` 的 `data.hits[].key`，给模型的文字不变；钉 engine-core `v0.5.0`。

## 测试

- `./scripts/check.sh`：**通过**（钉 GitHub 上的 `v0.5.0` 以后又跑了一遍）；`cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples` 通过。
- 真实文件 13 组**通过**（`ENGINE_TXT_LOCAL=$PWD/local cargo test --release --test real_files -- --nocapture`）：
  - 章回：两版《红楼梦》五种编码都是 120 回、每一回都能按「第N回」读到；《白鲸》136（135 章 + 尾声）、《双城记》48（3 卷 45 章）、《傲慢与偏见》61、《爱丽丝》12；书前目录都没混进来；字一个不丢；chardet 的 26 份照旧没有目录；
  - 编号：GBK + CRLF、UTF-16 副本和原文逐个一样；《红楼梦》改一段、插一段、删一段、挪一回之后，3211 段里只有改了、删了的 2 段对不上；179 份真实文件、61,666 个单元没有撞号。
- engine-core：`check.sh`（25 组）和 Linux 检查通过；写死的编号另用 Python 照同一算法算过。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。以后有真书，拖进 `local/epub/` 跑真实文件那几组就行。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的。

## 等站主

1. **push 本仓库**：`main` 和 tag `v0.3.2`、`v0.3.3`（`v0.3.0`、`v0.3.1` 已在 GitHub 上）：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.2 v0.3.3
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。
3. Pith 1.3.0 的计划定了（2026-11-30，Pith `docs/decisions/0044`；Pith 计划里「engine-txt 不等」的三处已改）：站主说「开工」后由 Pith 的会话照那份做，引擎补的四样写在本仓库 `ROADMAP.md`「v0.4.0」。

## 下一轮

v0.4.0 接 Pith（Pith 1.3.0「进知识库的路」，和 engine-web 同一版）：计划在 Pith `docs/decisions/0044`（2026-11-30 定；不做 Obsidian 写法，加 EPUB 的图），在 Pith 的会话里做。引擎这边：第 3 期切块，第 4 期注释配对、页码跨度、书号、EPUB 的图，第 4 期收尾打 tag。做法见 `ROADMAP.md`「v0.4.0」。
