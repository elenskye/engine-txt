//! engine-txt：Peck、Pith、Pomelo 共用的纯文本引擎。
//!
//! 读 txt（猜编码）、Markdown、EPUB、RTF、字幕 srt / vtt，交回带位置的文字、目录和元数据，
//! 并提供统一的 `txt_find`。只读不写。接口见 `docs/design.md`。

mod cancel;
mod error;
mod loc;
mod types;

#[cfg(feature = "samples")]
pub mod samples;

pub use cancel::{Cancel, Cancelled, Source};
pub use error::{Error, OtherFormat};
pub use loc::{Loc, timestamp};
pub use types::{
    Anchor, DEFAULT_MAX_BYTES, DetectedBy, Document, Encoding, Field, Format, FrontMatter, Meta,
    Newline, NoteRef, Options, OutlineItem, PageBreak, PageSource, Unit, UnitKind,
};

/// 引擎版本，和 `Cargo.toml` 一致。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::VERSION, "0.2.0");
    }
}
