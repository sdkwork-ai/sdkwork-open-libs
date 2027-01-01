//! ISO 4217 currency and exact minor-unit money.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::provider::PaymentError;

/// Supported ISO 4217 currencies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    /// Chinese yuan (default).
    #[default]
    /// Chinese yuan.
    Cny,
    /// US dollar.
    Usd,
    /// Euro.
    Eur,
    /// British pound.
    Gbp,
    /// Hong Kong dollar.
    Hkd,
    /// Japanese yen (zero decimal units).
    Jpy,
    /// Australian dollar.
    Aud,
    /// Canadian dollar.
    Cad,
    /// Singapore dollar.
    Sgd,
}

impl Currency {
    /// Returns the ISO 4217 alphabetic code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cny => "CNY",
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
            Self::Hkd => "HKD",
            Self::Jpy => "JPY",
            Self::Aud => "AUD",
            Self::Cad => "CAD",
            Self::Sgd => "SGD",
        }
    }

    /// Returns the number of decimal minor units.
    #[must_use]
    pub const fn minor_units(self) -> u32 {
        match self {
            Self::Jpy => 0,
            _ => 2,
        }
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl FromStr for Currency {
    type Err = PaymentError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_uppercase().as_str() {
            "CNY" => Ok(Self::Cny),
            "USD" => Ok(Self::Usd),
            "EUR" => Ok(Self::Eur),
            "GBP" => Ok(Self::Gbp),
            "HKD" => Ok(Self::Hkd),
            "JPY" => Ok(Self::Jpy),
            "AUD" => Ok(Self::Aud),
            "CAD" => Ok(Self::Cad),
            "SGD" => Ok(Self::Sgd),
            other => Err(PaymentError::InvalidInput(format!(
                "unsupported currency code {other}"
            ))),
        }
    }
}

/// Monetary amount represented as an integer in minor units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    /// Amount in the currency's minor unit (e.g. fen, cents).
    pub amount_minor: i64,
    /// ISO 4217 currency.
    pub currency: Currency,
}

impl Money {
    /// Creates an amount from minor units.
    #[must_use]
    pub const fn from_minor(amount_minor: i64, currency: Currency) -> Self {
        Self {
            amount_minor,
            currency,
        }
    }

    /// Parses an exact decimal string such as `"12.34"` into minor units.
    ///
    /// # Errors
    ///
    /// Returns [`PaymentError::InvalidInput`] for negative, empty, malformed, or over-precise amounts.
    pub fn parse_decimal(value: &str, currency: Currency) -> Result<Self, PaymentError> {
        let value = value.trim();
        if value.is_empty() || value.starts_with('-') {
            return Err(PaymentError::InvalidInput(
                "amount must be a non-negative decimal".to_string(),
            ));
        }
        let mut parts = value.split('.');
        let whole = parts.next().unwrap_or_default();
        let fraction = parts.next().unwrap_or_default();
        if parts.next().is_some() || whole.is_empty() {
            return Err(PaymentError::InvalidInput(
                "amount has an invalid decimal format".to_string(),
            ));
        }
        if !whole.bytes().all(|byte| byte.is_ascii_digit())
            || !fraction.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(PaymentError::InvalidInput(
                "amount contains non-digit characters".to_string(),
            ));
        }
        let decimals = currency.minor_units();
        if fraction.len() > decimals as usize {
            return Err(PaymentError::InvalidInput(
                "amount has more decimal places than the currency supports".to_string(),
            ));
        }
        let whole_minor: i64 = whole
            .parse()
            .map_err(|_| PaymentError::InvalidInput("amount is out of range".to_string()))?;
        let scale = 10i64
            .checked_pow(decimals)
            .ok_or_else(|| PaymentError::InvalidInput("currency scale overflow".to_string()))?;
        let fraction_minor: i64 = if decimals == 0 {
            0
        } else {
            let mut padded = fraction.to_string();
            while padded.len() < decimals as usize {
                padded.push('0');
            }
            padded
                .parse()
                .map_err(|_| PaymentError::InvalidInput("fraction is out of range".to_string()))?
        };
        let amount_minor = whole_minor
            .checked_mul(scale)
            .and_then(|value| value.checked_add(fraction_minor))
            .ok_or_else(|| PaymentError::InvalidInput("amount is out of range".to_string()))?;
        Ok(Self {
            amount_minor,
            currency,
        })
    }

    /// Formats the amount as an exact decimal string.
    #[must_use]
    pub fn to_decimal_string(self) -> String {
        let decimals = self.currency.minor_units();
        if decimals == 0 {
            return self.amount_minor.to_string();
        }
        let scale = 10i64.pow(decimals);
        let whole = self.amount_minor / scale;
        let fraction = (self.amount_minor % scale).unsigned_abs();
        format!("{whole}.{fraction:0width$}", width = decimals as usize)
    }
}
