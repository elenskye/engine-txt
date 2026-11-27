# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。标「计划」的还没加进 `Cargo.toml`，Phase 里定下来再改成实际版本。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `engine-core` | 计划（tag `v0.2.0`） | UNLICENSED（站主自己的） | 工具清单、调用、命令行、find、取消 | [repo](https://github.com/elenskye/engine-core) |
| `encoding_rs` | 计划 | (Apache-2.0 OR MIT) AND BSD-3-Clause | BOM、GBK / GB18030、Big5、UTF-16 解码 | [crate](https://crates.io/crates/encoding_rs) |
| `chardetng` | 计划 | Apache-2.0 OR MIT | 没有 BOM、不是 UTF-8 时猜编码 | [crate](https://crates.io/crates/chardetng) |
| `pulldown-cmark` | 计划 | MIT | Markdown 解析（带原文偏移） | [crate](https://crates.io/crates/pulldown-cmark) |
| `zip` | 计划（v0.3） | MIT | 读 EPUB 压缩包 | [crate](https://crates.io/crates/zip) |
