//! 取消和文字来源。
//!
//! engine-core v0.2.0 发 tag 之前的占位，形状照它的设计稿（`engine-core/docs/design.md` §5.3、§6）；
//! 钉上 tag 以后这里换成 `pub use engine_core::{Cancel, Cancelled, Source}`，调用方的写法不变。

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

/// 取消标记：可克隆、跨线程；App 在别的线程 `cancel()`，引擎逐单元 `check()`。
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn check(&self) -> Result<(), Cancelled> {
        if self.is_cancelled() {
            Err(Cancelled)
        } else {
            Ok(())
        }
    }
}

/// `Cancel::check` 在已取消时交回的错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("已取消。")
    }
}

impl std::error::Error for Cancelled {}

/// 单元里的字从哪来：本引擎读的都是原文（`Text`）；`Ocr` 留给有扫描页的格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    #[default]
    Text,
    Ocr,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_is_shared_between_clones() {
        let a = Cancel::new();
        let b = a.clone();
        assert!(a.check().is_ok());
        b.cancel();
        assert!(a.is_cancelled());
        assert_eq!(a.check(), Err(Cancelled));
    }

    #[test]
    fn cancel_crosses_threads() {
        let c = Cancel::new();
        let d = c.clone();
        std::thread::spawn(move || d.cancel()).join().unwrap();
        assert!(c.is_cancelled());
    }
}
