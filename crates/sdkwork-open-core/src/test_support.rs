//! In-memory transport for consumer and crate tests (enabled by `test-support`).

use async_trait::async_trait;
use std::collections::VecDeque;
use std::sync::Mutex;

use crate::error::{Error, Result};
use crate::transport::{HttpRequest, HttpResponse, HttpTransport};

/// Deterministic transport that records requests and returns queued responses.
#[derive(Debug, Default)]
pub struct MockTransport {
    requests: Mutex<Vec<HttpRequest>>,
    responses: Mutex<VecDeque<HttpResponse>>,
}

impl MockTransport {
    /// Creates an empty mock.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a JSON response with status 200.
    ///
    /// # Errors
    ///
    /// Returns a serialization error if `value` cannot be encoded.
    pub fn push_json(&self, value: &serde_json::Value) -> Result<()> {
        let body = serde_json::to_vec(value)?;
        self.push_response(200, body, "application/json");
        Ok(())
    }

    /// Queues a JSON error envelope with status 200.
    ///
    /// # Errors
    ///
    /// Returns a serialization error if the envelope cannot be encoded.
    pub fn push_api_error(&self, errcode: i64, errmsg: &str) -> Result<()> {
        self.push_json(&serde_json::json!({ "errcode": errcode, "errmsg": errmsg }))
    }

    /// Queues a raw response.
    pub fn push_response(&self, status: u16, body: Vec<u8>, content_type: &str) {
        let response = HttpResponse {
            status,
            headers: vec![("Content-Type".to_string(), content_type.to_string())],
            body,
        };
        self.push_raw(response);
    }

    /// Queues a complete response value.
    pub fn push_raw(&self, response: HttpResponse) {
        let mut queue = match self.responses.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        queue.push_back(response);
    }

    /// Returns a snapshot of all requests received so far.
    #[must_use]
    pub fn requests(&self) -> Vec<HttpRequest> {
        match self.requests.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    /// Returns the most recent request.
    #[must_use]
    pub fn last_request(&self) -> Option<HttpRequest> {
        self.requests().last().cloned()
    }

    /// Returns the number of queued responses still unused.
    #[must_use]
    pub fn remaining_responses(&self) -> usize {
        match self.responses.lock() {
            Ok(guard) => guard.len(),
            Err(poisoned) => poisoned.into_inner().len(),
        }
    }
}

#[async_trait]
impl HttpTransport for MockTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
        {
            let mut requests = match self.requests.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            requests.push(request);
        }
        let mut responses = match self.responses.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        responses
            .pop_front()
            .ok_or_else(|| Error::Transport("mock transport has no queued response".to_string()))
    }
}
