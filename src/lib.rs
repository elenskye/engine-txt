//! engine-txt：Peck、Pith、Pomelo 共用的纯文本引擎。
//!
//! 读 txt（猜编码）、Markdown、EPUB、RTF、字幕 srt / vtt，交回带位置的文字、目录和元数据，
//! 并提供统一的 `txt_find`。v0.1.0 只有计划，接口见 `docs/design.md`。

/// 引擎版本，和 `Cargo.toml` 一致。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::VERSION, "0.1.0");
    }
}
