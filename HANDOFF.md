# HANDOFF

更新于 2026-12-01。**v0.4.1**（tag `v0.4.1`，本机打的、等推）：只改钉 engine-core `v0.5.1`（find 查询那头带横线时找不到的 Bug，engine-word v0.4.0 收尾时发现，站主定当轮修、所有引擎和 App 改钉）；`./scripts/check.sh` 通过，接口和行为别的不变。下面是 v0.4.0 及以前的状态，照旧有效。

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App（Pith、Pomelo、Peck；直接、间接用到和正在接的都算），动之前必读 App 的 `CLAUDE.md`、照它的规矩做；App 没在做新版时改钉、改接口算补丁号，照 App 的规矩装正式版。改已有接口不用再先问，同一轮把用到它的引擎和 App 都改好（在 App 的会话里改照旧先问）。所有引用统一钉最新 tag，用法的差别写进文档。v1.0.0 只是完全体的标志，不冻结。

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

- **push v0.4.1**（engine-core `v0.5.1` 已推；推了以后 Pith、Pomelo、Peck 才能换回钉 tag）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.4.1
  ```

1. **push 本仓库**：`main` 和 tag `v0.4.0`（`v0.3.2`、`v0.3.3` 还没推的话一起推）。Pith 1.3.0 第 7 期装正式版前要改钉 `v0.4.0`，所以要在那之前推：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.2 v0.3.3 v0.4.0
   ```

2. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。

## 下一轮

v0.5.0 接 Pomelo（排在 Pomelo 接 engine-web 之后）：知识库分段换成 `chunks`（Pomelo 6000 字一块），GBK、Big5 能收了。做法见 `ROADMAP.md`「v0.5.0」。
