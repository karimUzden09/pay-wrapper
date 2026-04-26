use std::future::Future;

use crate::{CapturePayment, CreatePayment, IdempotencyKey, Payment, PaymentError};

pub trait PaymentProvider: Clone + Send + Sync {
    fn create_payment(
        &self,
        request: CreatePayment,
        idempotency_key: &IdempotencyKey,
    ) -> impl Future<Output = Result<Payment, PaymentError>> + Send;

    fn get_payment(
        &self,
        payment_id: &str,
    ) -> impl Future<Output = Result<Payment, PaymentError>> + Send;

    fn capture_payment(
        &self,
        payment_id: &str,
        request: CapturePayment,
        idempotency_key: &IdempotencyKey,
    ) -> impl Future<Output = Result<Payment, PaymentError>> + Send;

    fn cancel_payment(
        &self,
        payment_id: &str,
        idempotency_key: &IdempotencyKey,
    ) -> impl Future<Output = Result<Payment, PaymentError>> + Send;
}
