//! Idiomatic facade over payment-provider API clients.
//!
//! The crate exposes provider-neutral domain types and provider adapters.
//! Generated OpenAPI clients stay behind the adapters and are still available
//! through [`raw`] when an integration needs provider-specific fields.

mod money;
mod payment;
mod provider;

pub mod providers;

pub use money::{Currency, Money, MoneyError};
pub use payment::{
    ApiError, CapturePayment, ConfirmationRequest, CreatePayment, IdempotencyKey, Payment,
    PaymentConfirmation, PaymentError, PaymentMethod, PaymentStatus,
};
pub use provider::PaymentProvider;

/// Low-level generated clients for provider-specific escape hatches.
pub mod raw {
    pub use payments_yookassa as yookassa;
}
