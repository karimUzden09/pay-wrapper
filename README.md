# pay-wrapper

`pay-wrapper` - workspace для идиоматичной Rust-обертки над API платежных систем.

Основная идея:

- `crates/payments` - публичная библиотека, с которой работает приложение.
- `crates/payments-yookassa` - низкоуровневый клиент YooKassa, сгенерированный по OpenAPI.
- новые провайдеры добавляются отдельными crate вида `payments-<provider>` и адаптером в `crates/payments/src/providers`.

Код приложения не должен напрямую зависеть от сгенерированных OpenAPI-моделей. Вместо этого он использует общие типы `Money`, `CreatePayment`, `PaymentProvider`, `Payment`, `PaymentError` и конкретный клиент провайдера.

## Установка

Для локального использования из другого workspace:

```toml
[dependencies]
payments = { path = "../pay-wrapper/crates/payments" }
```

Если используете async runtime, добавьте его в свое приложение, например:

```toml
[dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Быстрый старт с YooKassa

```rust
use payments::{
    ConfirmationRequest, CreatePayment, IdempotencyKey, Money, PaymentMethod, PaymentProvider,
    providers::yookassa::YooKassaClient,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = YooKassaClient::new(
        std::env::var("YOOKASSA_SHOP_ID")?,
        std::env::var("YOOKASSA_SECRET_KEY")?,
    );

    let request = CreatePayment::new(Money::rub(10_500))
        .with_description("Order #42")
        .with_capture(true)
        .with_confirmation(ConfirmationRequest::redirect(
            "https://example.com/payments/return",
        ))
        .with_payment_method(PaymentMethod::BankCard)
        .with_metadata("order_id", "42");

    let idempotency_key = IdempotencyKey::new("order-42-create-payment-v1")?;
    let payment = client.create_payment(request, &idempotency_key).await?;

    println!("payment id: {}", payment.id);
    println!("payment status: {:?}", payment.status);

    if let Some(confirmation) = payment.confirmation {
        println!("confirmation: {:?}", confirmation);
    }

    Ok(())
}
```

## Деньги

`Money` намеренно не принимает `f64`, чтобы не ловить ошибки округления в платежах.
Внутри сумма хранится как `rust_decimal::Decimal`, а наружу вместе с ней всегда идет валюта.

```rust
use payments::{Currency, Money};

let amount = Money::rub(10_500); // 105.00 RUB, аргумент в копейках
let amount = Money::from_minor_units(99, Currency::Rub); // 0.99 RUB
let amount = Money::new("1000.00", Currency::Rub)?;
```

`Money::new` валидирует формат: сумма должна быть положительной, без разделителей тысяч, с точкой в качестве десятичного разделителя.
Если дробная часть не указана или указана не полностью, значение нормализуется под валюту: `Money::new("100", Currency::Rub)` даст `100.00`.

Если сумма уже есть как `Decimal`, используйте `Money::from_decimal`:

```rust
use payments::{Currency, Money};
use rust_decimal::Decimal;

let amount = Money::from_decimal(Decimal::new(10_500, 2), Currency::Rub)?;
```

## Idempotency-Key

Для операций, которые меняют состояние, wrapper требует `IdempotencyKey` отдельным аргументом:

- `create_payment`
- `capture_payment`
- `cancel_payment`

Это сделано явно, потому что YooKassa требует заголовок `Idempotence-Key`, а для платежей безопаснее привязывать ключ к бизнес-операции: например `order-42-create-payment-v1`, `order-42-capture-v1`.

```rust
let key = IdempotencyKey::new("order-42-create-payment-v1")?;
let payment = client.create_payment(request, &key).await?;
```

## Создание платежа

Минимальный запрос:

```rust
use payments::{CreatePayment, Money};

let request = CreatePayment::new(Money::rub(10_500));
```

Запрос с редиректом пользователя:

```rust
use payments::{ConfirmationRequest, CreatePayment, Money, PaymentMethod};

let request = CreatePayment::new(Money::rub(10_500))
    .with_description("Order #42")
    .with_confirmation(ConfirmationRequest::redirect(
        "https://example.com/payments/return",
    ))
    .with_payment_method(PaymentMethod::BankCard)
    .with_metadata("order_id", "42");
```

Сохраненный способ оплаты:

```rust
use payments::{CreatePayment, Money, PaymentMethod};

let request = CreatePayment::new(Money::rub(10_500))
    .with_payment_method(PaymentMethod::saved("payment_method_id_from_provider"));
```

Двухстадийный платеж:

```rust
use payments::{CreatePayment, Money};

let request = CreatePayment::new(Money::rub(10_500))
    .with_capture(false);
```

## Получение платежа

```rust
use payments::PaymentProvider;

let payment = client.get_payment("2f3a...").await?;
```

## Capture

Полное списание:

```rust
use payments::{CapturePayment, IdempotencyKey, PaymentProvider};

let key = IdempotencyKey::new("order-42-capture-v1")?;
let payment = client
    .capture_payment("2f3a...", CapturePayment::full(), &key)
    .await?;
```

Частичное списание:

```rust
use payments::{CapturePayment, IdempotencyKey, Money, PaymentProvider};

let key = IdempotencyKey::new("order-42-partial-capture-v1")?;
let payment = client
    .capture_payment("2f3a...", CapturePayment::partial(Money::rub(5_000)), &key)
    .await?;
```

## Cancel

```rust
use payments::{IdempotencyKey, PaymentProvider};

let key = IdempotencyKey::new("order-42-cancel-v1")?;
let payment = client.cancel_payment("2f3a...", &key).await?;
```

## Ошибки

Все провайдеры приводятся к `PaymentError`:

```rust
match client.get_payment("2f3a...").await {
    Ok(payment) => println!("status: {:?}", payment.status),
    Err(payments::PaymentError::Api(error)) => {
        eprintln!("provider: {}", error.provider);
        eprintln!("http status: {}", error.status);
        eprintln!("code: {:?}", error.code);
        eprintln!("description: {:?}", error.description);
        eprintln!("raw body: {}", error.body);
    }
    Err(error) => eprintln!("{error}"),
}
```

В `ApiError` сохраняется raw body ответа провайдера. Это помогает логировать ошибки и не терять детали, которые еще не нормализованы общей моделью.

## Низкоуровневый доступ к generated client

Если нужно поле или endpoint, которого еще нет в обертке, можно использовать generated client напрямую:

```rust
use payments::raw::yookassa;
use payments::providers::yookassa::YooKassaClient;

let client = YooKassaClient::new("shop_id", "secret_key");
let raw_config = client.raw_configuration();

// Например, прямой вызов generated API:
// let me = yookassa::apis::default_api::me_get(raw_config).await?;
```

Такой код лучше держать на границе интеграции. Когда сценарий становится общим, перенесите его в `crates/payments`.

## Как добавить нового провайдера

1. Добавьте generated crate в `crates/payments-<provider>`.
2. Добавьте crate в root `Cargo.toml`:

```toml
[workspace]
members = [
    "crates/payments",
    "crates/payments-yookassa",
    "crates/payments-new-provider",
]
```

3. Если generated crate называется `openapi`, переименуйте package в `payments-<provider>`, чтобы future generated clients не конфликтовали:

```toml
[package]
name = "payments-new-provider"
```

4. Добавьте модуль `crates/payments/src/providers/<provider>.rs`.
5. Реализуйте клиент провайдера и `PaymentProvider`:

```rust
use payments::{CapturePayment, CreatePayment, IdempotencyKey, Payment, PaymentError, PaymentProvider};

#[derive(Clone)]
pub struct NewProviderClient {
    // raw generated configuration/client
}

impl PaymentProvider for NewProviderClient {
    async fn create_payment(
        &self,
        request: CreatePayment,
        idempotency_key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        todo!("convert common request to provider request, call API, convert response back")
    }

    async fn get_payment(&self, payment_id: &str) -> Result<Payment, PaymentError> {
        todo!()
    }

    async fn capture_payment(
        &self,
        payment_id: &str,
        request: CapturePayment,
        idempotency_key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        todo!()
    }

    async fn cancel_payment(
        &self,
        payment_id: &str,
        idempotency_key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        todo!()
    }
}
```

6. Нормализуйте ошибки провайдера в `PaymentError::Api`.
7. Добавьте unit-тесты на конвертацию request/response и на разбор ошибок.

## Что уже реализовано

- общие типы `Money`, `Currency`, `CreatePayment`, `CapturePayment`, `Payment`, `PaymentStatus`;
- trait `PaymentProvider`;
- адаптер `providers::yookassa::YooKassaClient`;
- create/get/capture/cancel для YooKassa;
- нормализация ошибок YooKassa в `PaymentError`;
- raw escape hatch через `payments::raw::yookassa`;
- тесты на формат денег, сериализацию YooKassa request и разбор API-ошибок.

## Проверка

```bash
cargo fmt
cargo check
cargo test
```
