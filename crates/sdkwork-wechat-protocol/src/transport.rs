//! WeChat transport aliases over the shared open-platform transport.

pub use sdkwork_open_core::transport::HttpTransport as WechatTransport;
pub use sdkwork_open_core::transport::{HttpMethod, HttpRequest, HttpResponse};

#[cfg(feature = "reqwest-transport")]
pub use sdkwork_open_core::transport::ReqwestTransport;
