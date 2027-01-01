//! Provider-neutral object storage capability contracts.

#![warn(missing_docs)]

/// Built-in cloud object-storage provider metadata.
pub mod providers;

use async_trait::async_trait;
use sdkwork_open_core::Result;
use serde::{Deserialize, Serialize};

/// Stored object metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageObject {
    /// Object key within the bucket.
    pub key: String,
    /// Size in bytes.
    pub size: Option<u64>,
    /// Opaque entity tag when reported.
    pub etag: Option<String>,
    /// Media type when reported.
    pub content_type: Option<String>,
    /// Last-modified timestamp in RFC 3339 when reported.
    pub last_modified: Option<String>,
}

/// Object payload with metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredObject {
    /// Object metadata.
    pub metadata: StorageObject,
    /// Raw object bytes.
    pub body: Vec<u8>,
}

/// List objects result with pagination cursor.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageObjectList {
    /// Objects in this page.
    pub objects: Vec<StorageObject>,
    /// Opaque continuation token when more objects exist.
    pub next_cursor: Option<String>,
}

/// Provider-neutral object storage operations.
#[async_trait]
pub trait ObjectStorageProvider: Send + Sync {
    /// Uploads or replaces an object.
    async fn put_object(
        &self,
        key: &str,
        body: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<StorageObject>;
    /// Downloads an object.
    async fn get_object(&self, key: &str) -> Result<StoredObject>;
    /// Reads object metadata without the body.
    async fn head_object(&self, key: &str) -> Result<StorageObject>;
    /// Deletes an object idempotently.
    async fn delete_object(&self, key: &str) -> Result<()>;
    /// Lists objects under a prefix.
    async fn list_objects(
        &self,
        prefix: Option<&str>,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<StorageObjectList>;
}
