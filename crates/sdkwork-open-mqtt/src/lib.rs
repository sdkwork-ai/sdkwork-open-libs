//! MQTT client library ownership and re-export.
//!
//! Consumer repositories depend on this crate instead of pinning `rumqttc`
//! directly; the MQTT client remains available under [`rumqttc`].

#![warn(missing_docs)]

/// Re-exported MQTT client library.
pub use rumqttc;
