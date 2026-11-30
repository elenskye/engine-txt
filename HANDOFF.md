# HANDOFF

更新：2026-11-30 · v0.4.0 发版（tag `v0.4.0`，接 Pith 1.3.0）· 本机 Claude Code（Pith 的会话，照总仓库 `decisions/0009`）

> 准则（2026-11-29）：不再用云端开发，GUIDE 去掉了云端 Claude 那一方（总仓库 `docs/decisions/0014`）。

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。`Cargo.toml` 钉 engine-core 的 git tag `v0.5.0`（已推，没有本机路径的 `[patch]`）。

## 现在在哪

v0.4.0 已发（接 Pith 1.3.0 第 3、4 期；Pith 那边开发时用 `[patch]` 指本机，Pith 第 7 期改钉 `v0.4.0`）。下一步 **v0.5.0 接 Pomelo**（排在 Pomelo 接 engine-web 之后），程度到时问站主。

## 本轮做了什么

- **切块**（`d3c6cb1`）：`Document::chunks(最多几字)`、`Chunk`（`src/chunks.rs`，设计稿 §4）。Pith 的知识库一块 600 字，标题单独拿出来。
- **EPUB 补的**（`32702e2`）：`Meta::identifiers`、`Unit::page_span()`、`Document::note_target()`、`Unit::images` + `ImageRef` + `epub_entry()`。
- Pith 那边（Pith 的仓库）：concept-engine 读 EPUB 换成本引擎（适配在 Pith `crates/concept-engine/src/epub_engine.rs`），删了它的 `epub` 读法和 `markup`。

## 测试

- `./scripts/check.sh`：**通过**（带不带 `samples`）。新测试：`tests/chunks.rs`（每份生成样本、四种块大小：字不丢不重、不超上限、编号不重、区间连着）、`src/chunks.rs` 的单元测试、`tests/epub.rs` 的 `pictures_identifiers_page_spans_and_note_targets`、`page_spans_cover_breaks_inside_a_paragraph`。
- 和 Pith 的对照（`ENGINE_TXT_LOCAL=$PWD/local cargo test --release --features samples --test compare`）：照旧逐块一致，全部标识也一样。
- Pith 那边：三份夹具、两本《国富论》、`local/epub/` 的九本书，旧读法和本引擎解析出的文本逐段一样（只有《卡夫卡中短篇小说全集》末尾指到只有封底图的目录项，旧读法多一个空单元）。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的。
- EPUB 的图只认 `<img>`（不认 SVG 里的 `<image>`、CSS 背景图）；只有图、在正文最前面又没有后面的块的，不收。

## 等站主

1. **push 本仓库**：`main` 和 tag `v0.4.0`（`v0.3.2`、`v0.3.3` 还没推的话一起推）。Pith 1.3.0 第 7 期装正式版前要改钉 `v0.4.0`，所以要在那之前推：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.2 v0.3.3 v0.4.0
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。

## 下一轮

v0.5.0 接 Pomelo（排在 Pomelo 接 engine-web 之后）：知识库分段换成 `chunks`（Pomelo 6000 字一块），GBK、Big5 能收了。做法见 `ROADMAP.md`「v0.5.0」。
