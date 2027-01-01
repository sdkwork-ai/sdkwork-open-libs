//! Tests for common payment money and provider types.

use sdkwork_open_payment::{Currency, Money, PaymentError};

#[test]
fn decimal_money_round_trips_without_floats() -> Result<(), PaymentError> {
    let money = Money::parse_decimal("12.3", Currency::Usd)?;
    assert_eq!(money.amount_minor, 1230);
    assert_eq!(money.to_decimal_string(), "12.30");
    let yen = Money::parse_decimal("1500", Currency::Jpy)?;
    assert_eq!(yen.amount_minor, 1500);
    assert_eq!(yen.to_decimal_string(), "1500");
    assert_eq!(Currency::Cny.code(), "CNY");
    Ok(())
}

#[test]
fn over_precise_amount_is_rejected() {
    assert!(matches!(
        Money::parse_decimal("1.234", Currency::Cny),
        Err(PaymentError::InvalidInput(_))
    ));
    assert!(matches!(
        Money::parse_decimal("-1", Currency::Cny),
        Err(PaymentError::InvalidInput(_))
    ));
}
