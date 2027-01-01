//! WeChat error model re-exported from the shared open-platform core.

pub use sdkwork_open_core::error::{Error, Result};

/// Convenience alias matching the common WeChat terminology.
pub type WechatError = Error;
