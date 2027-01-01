//! Common payment domain models and provider abstraction.
//!
//! Provider crates implement [`PaymentProvider`] with their native wire protocols: WeChat Pay
//! APIv3/v2, Alipay trade APIs, and wallet integrations (Google Pay / Apple Pay) that produce or
//! consume provider-specific tokens. Amounts are always exchanged as integer minor units;
//! [`Money::parse_decimal`] performs exact decimal parsing without floating point.
//!
//! # Example
//!
//! ```
//! use sdkwork_open_payment::{Currency, Money};
//! let money = Money::parse_decimal("12.34", Currency::Usd)?;
//! assert_eq!(money.amount_minor, 1234);
//! assert_eq!(money.to_decimal_string(), "12.34");
//! # Ok::<(), sdkwork_open_payment::PaymentError>(())
//! ```

#![warn(missing_docs)]

pub mod money;
pub mod provider;
pub mod types;

pub use money::{Currency, Money};
pub use provider::{PaymentError, PaymentProvider};
pub use types::{
    PaymentIntent, PaymentNotification, PaymentQuery, PaymentRequest, PaymentScene, PaymentStatus,
    RefundRequest, RefundResult,
};
