//! Query-string builder that keeps optional values explicit.

/// Ordered query parameters. Insertion order is preserved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pairs: Vec<(String, String)>,
}

impl Query {
    /// Creates an empty query.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a parameter.
    #[must_use]
    pub fn push(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.pairs.push((key.into(), value.into()));
        self
    }

    /// Appends a parameter only when the value is present.
    #[must_use]
    pub fn push_opt<V: Into<String>>(mut self, key: impl Into<String>, value: Option<V>) -> Self {
        if let Some(value) = value {
            self.pairs.push((key.into(), value.into()));
        }
        self
    }

    /// Appends every pair of another query.
    #[must_use]
    pub fn extend(mut self, other: Query) -> Self {
        self.pairs.extend(other.pairs);
        self
    }

    /// Returns the ordered key/value pairs.
    #[must_use]
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }

    /// Returns true when no parameters are present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}
