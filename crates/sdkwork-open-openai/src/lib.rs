//! OpenAI open-platform client.
//!
//! Covers OpenAI text-to-speech synthesis, embeddings, chat completions, and model listing.

#![warn(missing_docs)]

/// OpenAI chat completions endpoint, request, and response helpers.
pub mod chat;
/// OpenAI embeddings endpoint, request, and response helpers.
pub mod embeddings;
/// OpenAI text-to-speech synthesis client.
pub mod tts;
