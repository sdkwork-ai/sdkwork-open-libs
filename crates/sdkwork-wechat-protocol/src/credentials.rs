//! Application credentials for direct enterprise access and service-provider (component) access.

use std::fmt;
use std::sync::Arc;

use crate::error::{Error, Result};
use crate::token::AccessTokenProvider;

/// Credentials of one WeChat application (mini program or official account) and its access mode.
#[derive(Clone)]
pub enum AppCredentials {
    /// Enterprise direct access with `appid + appsecret`.
    Direct {
        /// Application id.
        app_id: String,
        /// Application secret.
        app_secret: String,
    },
    /// Third-party service-provider access with an authorizer application id.
    Component {
        /// Authorizer application id (the operated mini program or official account).
        app_id: String,
        /// Service provider (component) application id.
        component_app_id: String,
        /// Provider for the component-level access token.
        component_token_provider: Arc<dyn AccessTokenProvider>,
    },
}

impl fmt::Debug for AppCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Direct { app_id, .. } => formatter
                .debug_struct("Direct")
                .field("app_id", app_id)
                .finish_non_exhaustive(),
            Self::Component {
                app_id,
                component_app_id,
                ..
            } => formatter
                .debug_struct("Component")
                .field("app_id", app_id)
                .field("component_app_id", component_app_id)
                .finish_non_exhaustive(),
        }
    }
}

impl AppCredentials {
    /// Creates direct enterprise credentials.
    #[must_use]
    pub fn direct(app_id: impl Into<String>, app_secret: impl Into<String>) -> Self {
        Self::Direct {
            app_id: app_id.into(),
            app_secret: app_secret.into(),
        }
    }

    /// Creates service-provider credentials for one authorizer application.
    #[must_use]
    pub fn component(
        app_id: impl Into<String>,
        component_app_id: impl Into<String>,
        component_token_provider: Arc<dyn AccessTokenProvider>,
    ) -> Self {
        Self::Component {
            app_id: app_id.into(),
            component_app_id: component_app_id.into(),
            component_token_provider,
        }
    }

    /// Returns the operated application id.
    #[must_use]
    pub fn app_id(&self) -> &str {
        match self {
            Self::Direct { app_id, .. } | Self::Component { app_id, .. } => app_id,
        }
    }

    /// Returns the app secret in direct mode.
    #[must_use]
    pub fn app_secret(&self) -> Option<&str> {
        match self {
            Self::Direct { app_secret, .. } => Some(app_secret),
            Self::Component { .. } => None,
        }
    }

    /// Returns true for service-provider (component) mode.
    #[must_use]
    pub fn is_component(&self) -> bool {
        matches!(self, Self::Component { .. })
    }

    /// Returns the service-provider application id, when in component mode.
    #[must_use]
    pub fn component_app_id(&self) -> Option<&str> {
        match self {
            Self::Component {
                component_app_id, ..
            } => Some(component_app_id),
            Self::Direct { .. } => None,
        }
    }

    /// Returns the component-level access token in service-provider mode.
    pub async fn component_access_token(&self) -> Result<Option<String>> {
        match self {
            Self::Direct { .. } => Ok(None),
            Self::Component {
                component_token_provider,
                ..
            } => {
                let token = component_token_provider
                    .access_token()
                    .await
                    .map_err(|error| Error::Token(error.to_string()))?;
                Ok(Some(token.value))
            }
        }
    }
}

impl From<&AppCredentials> for AppCredentials {
    fn from(credentials: &AppCredentials) -> Self {
        credentials.clone()
    }
}
