//! Meta application credentials and Graph version.

use std::fmt;

/// Default Meta Graph API version.
pub const DEFAULT_GRAPH_VERSION: &str = "v23.0";
/// Default Graph API origin.
pub const DEFAULT_GRAPH_BASE: &str = "https://graph.facebook.com";
/// Facebook OAuth dialog origin.
pub const FACEBOOK_OAUTH_BASE: &str = "https://www.facebook.com";

/// Meta application credentials.
#[derive(Clone)]
pub struct MetaCredentials {
    /// App id (`client_id`).
    pub app_id: String,
    /// App secret used for OAuth, appsecret_proof, and webhook signatures.
    pub app_secret: String,
    /// Graph API version (`v23.0`).
    pub graph_version: String,
    /// Graph API origin.
    pub graph_base: String,
}

impl fmt::Debug for MetaCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MetaCredentials")
            .field("app_id", &self.app_id)
            .field("graph_version", &self.graph_version)
            .field("graph_base", &self.graph_base)
            .finish_non_exhaustive()
    }
}

impl MetaCredentials {
    /// Creates credentials with the default Graph version and origin.
    #[must_use]
    pub fn new(app_id: impl Into<String>, app_secret: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            app_secret: app_secret.into(),
            graph_version: DEFAULT_GRAPH_VERSION.to_string(),
            graph_base: DEFAULT_GRAPH_BASE.to_string(),
        }
    }

    /// Replaces the Graph API version.
    #[must_use]
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.graph_version = version.into();
        self
    }

    /// Replaces the Graph API origin.
    #[must_use]
    pub fn with_graph_base(mut self, graph_base: impl Into<String>) -> Self {
        self.graph_base = graph_base.into();
        self
    }
}
