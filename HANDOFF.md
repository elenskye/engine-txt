# HANDOFF

更新：2026-11-29 · v0.3.2 发版（tag `v0.3.2`）· 本机 Claude Code

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。`Cargo.toml` 钉 engine-core 的 git tag `v0.4.1`（已推，没有本机路径的 `[patch]`）。

## 现在在哪

v0.3.2 已发（txt 章回目录）。站主让 v0.3.2、v0.3.3 一起做，同一个会话接着做 **v0.3.3 段落的稳定编号**（`ROADMAP.md`「v0.3.3」）。之后的排法见 `docs/decisions/0010`。

## 本轮做了什么（v0.3.2）

- 新加 `src/chapters.rs`：认单独一行的章回标题，规则写在设计稿 §3.1。认出 3 个以上带编号的，标题单独成单元，单元位置从 `Lines` 换成 `Section`，交出目录；认不出的一点不变。
- `Meta::outline_guessed`（新字段）；`section` 能写「第3回」「chapter 3」（`src/read.rs`）；`txt_outline`、`txt_info` 的文字和四个工具清单的说明、例子（`src/tools.rs`、`tools/*.json`）。
- 样本 `chapters.txt`、`chapters-en.txt`；测试 `tests/txt.rs`、`tests/real_files.rs`（`novels_have_chapter_outlines`）。
- 站主让抓的英文样本：Gutenberg 的《白鲸》《双城记》《傲慢与偏见》《爱丽丝漫游奇境》，从 aleph.pglaf.org 镜像下（镜像慢，两本断了几次，续传下全），放 `local/txt/novels/`，记进 `local/SOURCES.md`。
- 文档：设计稿 §2、§3.1、§4、§5，`docs/toolkit.md`，README、ROADMAP、CHANGELOG，`docs/txt-capabilities.md` 表里两行。

## 测试

- `./scripts/check.sh`：**通过**；`cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples` 通过。
- `ENGINE_TXT_LOCAL=$PWD/local cargo test --release --test real_files -- --nocapture`：12 组**通过**。
  - 两版《红楼梦》五种编码都是 120 回，「第1回」到「第120回」每一回都读得到；
  - 《白鲸》136（135 章 + 尾声）、《双城记》48（3 卷 45 章）、《傲慢与偏见》61、《爱丽丝》12，书前目录都没混进来；
  - 字一个不丢；chardet 的 26 份照旧没有目录；随机截段去找照旧 300/300。
- 20 MB 的 txt（八份网上版《红楼梦》接起来，认出 960 回）认章回多花不到 0.1 秒。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。以后有真书，拖进 `local/epub/` 跑真实文件那几组就行。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的。

## 等站主

1. **push**：本仓库的 `main` 和 tag `v0.3.0`、`v0.3.1`、`v0.3.2`（总仓库不推）：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.0 v0.3.1 v0.3.2
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。
3. **开 Pith 1.3.0 时**提醒 Pith 的会话，先改它计划里「engine-txt 不等，先写独立的 crate」那三处：`ROADMAP.md`、`docs/requirements.md` 第 58 行、`docs/decisions/0034` 第 64 行。

## 下一轮

接着做 **v0.3.3**：engine-core 先出 v0.5.0（稳定编号的函数），engine-txt 开发时用 `[patch]` 指本机的 engine-core；engine-core 推上去以后 engine-txt 才能钉 tag、打 `v0.3.3`。做法和核对标准见 `ROADMAP.md`「v0.3.3」。
