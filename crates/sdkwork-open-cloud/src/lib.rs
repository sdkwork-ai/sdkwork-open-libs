//! Provider-neutral cloud compute capability contracts.

#![warn(missing_docs)]

use async_trait::async_trait;
use sdkwork_open_core::Result;
use serde::{Deserialize, Serialize};

/// Normalized instance lifecycle status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudInstanceStatus {
    /// Instance is starting.
    Pending,
    /// Instance is running.
    Running,
    /// Instance is stopped.
    Stopped,
    /// Instance is stopping.
    Stopping,
    /// Instance is terminated or deleted.
    Terminated,
    /// Provider reported a state outside the SDKWork vocabulary.
    #[default]
    Unknown,
}

/// Normalized cloud compute instance.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudInstance {
    /// Provider instance id.
    pub id: String,
    /// Display name when reported.
    pub name: Option<String>,
    /// Region or zone id.
    pub region: Option<String>,
    /// Normalized lifecycle status.
    pub status: CloudInstanceStatus,
    /// Public IPv4 address when assigned.
    pub public_ip: Option<String>,
    /// Private IPv4 address when assigned.
    pub private_ip: Option<String>,
    /// Provider instance type / size.
    pub instance_type: Option<String>,
}

/// Provider-neutral compute operations required by SDKWork cloud modules.
#[async_trait]
pub trait CloudComputeProvider: Send + Sync {
    /// Lists instances in the configured region.
    async fn list_instances(&self) -> Result<Vec<CloudInstance>>;
    /// Starts one instance and returns its normalized state.
    async fn start_instance(&self, instance_id: &str) -> Result<CloudInstance>;
    /// Stops one instance and returns its normalized state.
    async fn stop_instance(&self, instance_id: &str) -> Result<CloudInstance>;
}
