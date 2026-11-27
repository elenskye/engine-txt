# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。标「计划」的还没加进 `Cargo.toml`，Phase 里定下来再改成实际版本。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `engine-core` | tag `v0.2.0` | UNLICENSED（站主自己的） | 取消、文字来源、工具清单、调用、命令行、find | [repo](https://github.com/elenskye/engine-core) |
| `encoding_rs` | `^0.8.35` | (Apache-2.0 OR MIT) AND BSD-3-Clause | BOM、GBK / GB18030、Big5、Shift_JIS、UTF-16 解码；生成样本时编码（最新的 0.8.44 要 Rust 1.88，本仓库 `rust-version` 是 1.85，先用 0.8.35） | [crate](https://crates.io/crates/encoding_rs) |
| `chardetng` | `^1.0.0` | Apache-2.0 OR MIT | 没有 BOM、不是 UTF-8 时猜编码 | [crate](https://crates.io/crates/chardetng) |
| `serde` | `^1.0.229` | MIT OR Apache-2.0 | 位置、单元、元数据序列化成 JSON（find 的命中、工具结果） | [crate](https://crates.io/crates/serde) |
| `serde_json` | `^1.0.154` | MIT OR Apache-2.0 | 工具的参数和结果（JSON） | [crate](https://crates.io/crates/serde_json) |
| `pulldown-cmark` | `^0.13.6`（不开默认 feature） | MIT | Markdown 解析（带原文偏移） | [crate](https://crates.io/crates/pulldown-cmark) |
| `zip` | `^9.4.1`（不开默认 feature，只开 `deflate-flate2-zlib-rs`；锁在 9.7.3） | MIT | 读 EPUB 压缩包（只读、deflate）；生成样本时拼 EPUB。和 Pith concept-engine 用的同一个大版本（Pith 锁在 9.4.1）；9.x 要 Rust 1.88，本仓库 `rust-version` 从 v0.3.0 起是 1.88 | [crate](https://crates.io/crates/zip) |
