# HANDOFF

更新：2026-11-29 · v0.3.3 开发完，等 engine-core v0.5.0 推上去再打 tag · 本机 Claude Code

> 准则（2026-11-28）：「五」有「花钱的规矩」（总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）；「三」有「引擎带的大文件」（`0012`）；「二」末尾「改用到的引擎」（`0009`）。本引擎没有付费调用、没有大文件。
>
> **现在 `Cargo.toml` 有一段指本机的 `[patch]`**：依赖仍写已推的 engine-core `v0.4.1`，`[patch]` 换成本机 `../engine-core`（0.5.0，tag 打了、还没推）。Cargo 即使有 `[patch]` 也要先在 GitHub 上找到依赖写的 tag，所以没推之前不能直接写 `v0.5.0`。

## 现在在哪

v0.3.2 已发（txt 章回目录，tag `v0.3.2`）。v0.3.3（段落的稳定编号）代码、测试、文档都做完了；engine-core v0.5.0 已提交、打了 tag。等站主把 engine-core 推上去，就把依赖改成 `v0.5.0`、删掉 `[patch]`，再跑一遍检查、打 `v0.3.3`。

## 本轮做了什么

- **v0.3.2**（`dd5e470`，tag `v0.3.2`）：txt 章回目录，见 `CHANGELOG.md`。
- **engine-core v0.5.0**（`ce9d88e`，tag `v0.5.0`，在 engine-core 仓库）：`stable_id::{normalized, of, assign}`，设计稿 §11，`decisions/0009`。
- **v0.3.3**：
  - `Unit::key`，`open`、`from_bytes` 读完填（`src/lib.rs` 的 `with_keys`）；
  - `find::find_by`（内部）让工具拿到命中单元的编号，`txt_find` 的 `data.hits[].key`、`txt_read` 的 `data.keys`，给模型的文字不变；
  - 测试：`tests/txt.rs` 的 `stable_keys_in_samples`、`tests/tools.rs` 的 `keys_ride_in_data_only`、`tests/real_files.rs` 的 `stable_keys_survive_edits`；
  - 文档：设计稿 §2、§4，`docs/toolkit.md`，README、ROADMAP、CHANGELOG，`docs/txt-capabilities.md` 表里一行。

## 测试

- `./scripts/check.sh`：**通过**（v0.3.2、v0.3.3 各跑过）；`cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples` 通过。engine-core 的 `check.sh` 和 Linux 检查也通过。
- 真实文件 13 组**通过**（`ENGINE_TXT_LOCAL=$PWD/local cargo test --release --test real_files -- --nocapture`）：
  - 章回：两版《红楼梦》五种编码都是 120 回；《白鲸》《双城记》《傲慢与偏见》《爱丽丝》章数都对；
  - 编号：GBK + CRLF、UTF-16 副本和原文逐个一样；《红楼梦》改一段、插一段、删一段、挪一回之后，3211 段里只有改了、删了的 2 段对不上；179 份真实文件、61,666 个单元没有撞号。

## 未完成与已知问题

- 中文书正文里也有「〔〕」，和位置标记用的括号一样；引擎写的标记「第」后面有空格，模型要靠这个分辨。
- 《美丽新世界》的作者读出来是「奥尔德斯&#183;赫胥黎」：书的 OPF 转义了两次，Pith 也一样，没改。
- `pages` 只在企鹅版的真页码和两本造的中文页码上核对过；DRM 只在拼出来的样本上核对过。以后有真书，拖进 `local/epub/` 跑真实文件那几组就行。
- RTF 文本框里的字 textutil 不转；Big5 副本里 4 个 `?` 是转换时就有的。

## 等站主

1. **push engine-core**（先推它，engine-txt 才能打 `v0.3.3`）：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-core && git push origin main && git push origin v0.5.0
   ```

2. **push 本仓库**：`main` 和 tag `v0.3.0`、`v0.3.1`、`v0.3.2`（`v0.3.3` 打了再推）：

   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-txt && git push origin main && git push origin v0.3.0 v0.3.1 v0.3.2
   ```

3. **验收**（不挡开发）：`ROADMAP.md`「用户验收清单」。
4. **开 Pith 1.3.0 时**提醒 Pith 的会话，先改它计划里「engine-txt 不等，先写独立的 crate」那三处：`ROADMAP.md`、`docs/requirements.md` 第 58 行、`docs/decisions/0034` 第 64 行。

## 下一轮

engine-core 推上去以后：`Cargo.toml` 的 engine-core 改成 `tag = "v0.5.0"`、删掉 `[patch]` 那一段，`cargo update -p engine-core`，`THIRD_PARTY.md` 改成 `v0.5.0`，跑 `./scripts/check.sh`，commit、打 `v0.3.3`、`./scripts/clean.sh --release --yes`。之后是 v0.4.0（接 Pith 1.3.0），见 `ROADMAP.md`。
