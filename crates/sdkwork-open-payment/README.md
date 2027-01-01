# sdkwork-open-payment

Common payment domain models and `PaymentProvider` abstraction.

## Public API

- `Currency` (CNY/USD/EUR/GBP/HKD/JPY/AUD/CAD/SGD), `Money` with integer minor units and exact `parse_decimal` / `to_decimal_string`.
- `PaymentScene`, `PaymentStatus`, `PaymentRequest`, `PaymentIntent`, `PaymentQuery`, `RefundRequest`, `RefundResult`, `PaymentNotification`.
- `PaymentProvider` async trait (create, query, refund, verify_notification) and `PaymentError`.
- Provider implementations live in `sdkwork-wechat-payment` (`PaymentClient`) and `sdkwork-open-alipay` (`AlipayClient`).

## Test

`cargo test -p sdkwork-open-payment`
