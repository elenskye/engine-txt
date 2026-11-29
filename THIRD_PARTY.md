# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `engine-core` | tag `v0.5.0`（feature `encoding`） | UNLICENSED（站主自己的） | 取消、文字来源、工具清单、调用、命令行、find；编码识别（带着 `encoding_rs`、`chardetng`）；段落的稳定编号（`stable_id`） | [repo](https://github.com/elenskye/engine-core) |
| `encoding_rs` | `^0.8.35`（锁在 0.8.35，和 engine-core 同一份） | (Apache-2.0 OR MIT) AND BSD-3-Clause | EPUB 里不是 UTF-8 的正文照声明的编码解；生成样本时编码 | [crate](https://crates.io/crates/encoding_rs) |
| `serde` | `^1.0.229` | MIT OR Apache-2.0 | 位置、单元、元数据序列化成 JSON | [crate](https://crates.io/crates/serde) |
| `serde_json` | `^1.0.154` | MIT OR Apache-2.0 | 工具的参数和结果 | [crate](https://crates.io/crates/serde_json) |
| `pulldown-cmark` | `^0.13.6`（不开默认 feature） | MIT | Markdown 解析（带原文偏移） | [crate](https://crates.io/crates/pulldown-cmark) |
| `zip` | `^9.4.1`（只开 `deflate-flate2-zlib-rs`；锁在 9.7.3） | MIT | 读 EPUB 压缩包（只读、deflate）；生成样本时拼 EPUB。和 Pith concept-engine 同一个大版本；9.x 要 Rust 1.88 | [crate](https://crates.io/crates/zip) |
