# HANDOFF

更新：2026-11-29 · v0.3.1 之后排计划（只动文档，没发版）· 本机 Claude Code

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。`Cargo.toml` 钉 engine-core 的 git tag `v0.4.1`（已推，没有本机路径的 `[patch]`）。

## 现在在哪

v0.3.1 已发。站主 2026-11-29 排了之后的版本（`docs/decisions/0010`，版本表和做法在 `ROADMAP.md`）：

1. **v0.3.2 txt 章回目录**（下一步，补丁）；
2. v0.3.3 段落的稳定编号（补丁；算法放进 engine-core，出 v0.5.0）；
3. v0.4.0 接 Pith：并进 Pith 1.3.0，和 engine-web 同一版，Pith 不再自己写独立的 crate；
4. v0.5.0 接 Pomelo、v0.6.0 接 Peck：两家都排在各自接 engine-web 之后。

## 本轮做了什么

只排计划，没写代码：

- 新加 `docs/decisions/0010-plan-after-031.md`：站主定了什么、为什么、没选的。
- `ROADMAP.md`：
  - 版本表加 v0.3.2、v0.3.3，v0.4.0–v0.6.0 写上接哪家、排在哪、引擎补什么；
  - 每版一节写清做法和核对标准。v0.3.2 的标准是对着两版《红楼梦》数出来的：Gutenberg 版行首像「第X回」的 123 行 = 120 回 + 2 句正文 + 1 个重复的标题；网上版是 `[(第N章 …)]`，120 个。
- `docs/txt-capabilities.md`「四」：写上站主定的，版本指到 `ROADMAP.md`。工作区里原来就有一处没提交的改动（删了「简短结果」那两行和第 7 条里的那一项），照现状一起提交了。
- `README.md` 的「现在」一句。
- 总仓库 `ROADMAP.md`（另一笔 commit）：
  - 总览里 engine-core、engine-web、engine-txt 三行的下一步；
  - 「各 App 的接入顺序」三家都加上 engine-txt，Pith 的 engine-web 提到 1.3.0；
  - engine-core 版本表加 v0.5.0（大纲），engine-web 的 v0.7.0 写上并进 Pith 1.3.0；
  - 「等站主」加一条：开 Pith 1.3.0 时提醒改 Pith 的计划。
- Pith 仓库没动：站主定等 Pith 1.3.0 开工时由 Pith 的会话改它自己计划里的三处。

## 测试

- `./scripts/check.sh`：**通过**（这一轮只改文档）。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。以后有真书，拖进 `local/epub/` 跑真实文件那几组就行。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的。

## 等站主

1. **push**：本仓库的 `main` 和 tag `v0.3.0`、`v0.3.1`（总仓库不推）：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.0 v0.3.1
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。
3. **开 Pith 1.3.0 时**提醒 Pith 的会话，先改它计划里「engine-txt 不等，先写独立的 crate」那三处：`ROADMAP.md`、`docs/requirements.md` 第 58 行、`docs/decisions/0034` 第 64 行。
4. 有英文 txt 小说的话放进 `local/txt/novels/`，v0.3.2 拿来核对「Chapter N」；没有就用造的样本。

## 下一轮

站主说开工就做 **v0.3.2**（补丁，不分 Phase，做完就发）。做法和核对标准见 `ROADMAP.md`「v0.3.2」。开工照 `CLAUDE.md`「五」：先读设计稿 §3.1 和 `src/` 里 txt 的分段（`docs/decisions/0005`）。然后做 v0.3.3：engine-core 先出 v0.5.0，engine-core 推上去以后 engine-txt 才能钉 tag、打 `v0.3.3`。
