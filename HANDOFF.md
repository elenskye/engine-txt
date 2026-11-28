# HANDOFF

更新：2026-11-29 · v0.3.1 发版（tag `v0.3.1`）· 本机 Claude Code

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。`Cargo.toml` 钉 engine-core 的 git tag `v0.4.1`（已推，没有本机路径的 `[patch]`）。

## 现在在哪

v0.3.1 是补丁版，只动文档，代码和接口和 v0.3.0 一样。下一步 v0.4.0 接第一个 App，开工前问站主先接哪家。要先看 `docs/txt-capabilities.md`「四」：Pith 的计划（`ROADMAP.md`、`decisions/0034`）写着 1.3.0 的文本导入「不等 engine-txt，先在 Pith 里写独立的 crate」，而 engine-txt 现在已经交得出 1.3.0 要的大部分东西。

## 本轮做了什么

- `docs/design.md` 重排（244 → 199 行）：
  - 三家原来的读法和搬法并进 §0（原 §0、§5）；
  - Rust 接口写成现在的样子（v0.3 加的字段并进原来的类型）；
  - 编码识别的顺序指到 engine-core 设计稿 §8，这里只留来由；
  - 样本和真实文件改成两张表（§5）。节号 §3.x 不变，代码注释里指 §5、§6 的两处改了。
- 新加 `docs/txt-capabilities.md`：别家 Harness（Claude Code、Codex、Gemini CLI 等）怎么读文字文件，三家 App 现在有什么、以后要什么，engine-txt 能做到什么、还缺什么，之后怎么开发。来源在文末。
- 过时的说法改掉：
  - `THIRD_PARTY.md`：engine-core 是 `v0.4.1`；`rust-version` 已是 1.88；
  - `CLAUDE.md`「六」：依赖不再是「候选」，DRM 加上正文像密文的那条，`local/` 的目录，文档表加上 `compare-*.md` 和 `txt-capabilities.md`；
  - `docs/toolkit.md`、`docs/compare-markdown.md` 里的版本流水账。
- README、ROADMAP、CHANGELOG 写上 v0.3.1。
- 版本号 0.3.1：`Cargo.toml`、`Cargo.lock`、`src/lib.rs` 的版本测试。
- 总仓库（`personal-engine-studio`）的 `ROADMAP.md`、`README.md` 里 engine-txt 的状态从 v0.2 改成 v0.3.1，另一笔 commit。

## 测试

- `./scripts/check.sh`：**通过**（fmt、`cargo test`、clippy `-D warnings`，带不带 `samples` 两组）。
- 真实文件那几组没重跑：这一版代码没变，v0.3.0 的结果照旧（见 `ROADMAP.md`「做完的版本」和 git 里 v0.3.0 的 HANDOFF）。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。以后有真书，拖进 `local/epub/` 跑真实文件那几组就行。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的。

## 等站主

1. **push**：本仓库的 `main` 和 tag `v0.3.0`、`v0.3.1`：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.0 v0.3.1
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。
3. 开 v0.4.0 前定**先接哪家 App**，以及 `docs/txt-capabilities.md`「四」里的引擎候选做不做、并进哪一版。

## 下一轮

站主定了先接哪家，就在那个 App 的仓库开 v0.4.0（程度问站主），引擎这边按需补接口（补了就是 engine-txt 的补丁号或次版本号）。建议的先后和理由见 `docs/txt-capabilities.md`「四」。
