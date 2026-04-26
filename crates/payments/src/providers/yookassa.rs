use std::collections::HashMap;

use payments_yookassa::{
    apis::{self, configuration::Configuration, payments_api},
    models,
};
use serde_json::Value;

use crate::{
    ApiError, CapturePayment, ConfirmationRequest, Currency, IdempotencyKey, Money, Payment,
    PaymentConfirmation, PaymentError, PaymentMethod, PaymentProvider, PaymentStatus,
};

const PROVIDER: &str = "yookassa";

#[derive(Clone, Debug)]
pub struct YooKassaClient {
    configuration: Configuration,
}

impl YooKassaClient {
    pub fn new(shop_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self::from_config(YooKassaConfig::new(shop_id, secret_key))
    }

    pub fn from_config(config: YooKassaConfig) -> Self {
        let default_configuration = Configuration::default();

        let configuration = Configuration {
            base_path: config.base_url.unwrap_or(default_configuration.base_path),
            user_agent: config.user_agent.or_else(|| {
                Some(format!(
                    "payments/{version} payments-yookassa",
                    version = env!("CARGO_PKG_VERSION")
                ))
            }),
            client: default_configuration.client,
            basic_auth: Some((config.shop_id, Some(config.secret_key))),
            oauth_access_token: default_configuration.oauth_access_token,
            bearer_access_token: default_configuration.bearer_access_token,
            api_key: default_configuration.api_key,
        };

        Self { configuration }
    }

    pub fn from_raw_configuration(configuration: Configuration) -> Self {
        Self { configuration }
    }

    pub fn raw_configuration(&self) -> &Configuration {
        &self.configuration
    }
}

#[derive(Clone, Debug)]
pub struct YooKassaConfig {
    shop_id: String,
    secret_key: String,
    base_url: Option<String>,
    user_agent: Option<String>,
}

impl YooKassaConfig {
    pub fn new(shop_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self {
            shop_id: shop_id.into(),
            secret_key: secret_key.into(),
            base_url: None,
            user_agent: None,
        }
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }
}

impl PaymentProvider for YooKassaClient {
    async fn create_payment(
        &self,
        request: crate::payment::CreatePayment,
        idempotency_key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        let request = to_yookassa_create_payment_request(request)?;

        let payment =
            payments_api::payments_post(&self.configuration, idempotency_key.as_str(), request)
                .await
                .map_err(map_yookassa_error)?;

        from_yookassa_payment(payment)
    }

    async fn get_payment(&self, payment_id: &str) -> Result<Payment, PaymentError> {
        ensure_not_blank(payment_id, "payment_id")?;

        let payment = payments_api::payments_payment_id_get(&self.configuration, payment_id)
            .await
            .map_err(map_yookassa_error)?;

        from_yookassa_payment(payment)
    }

    async fn capture_payment(
        &self,
        payment_id: &str,
        request: CapturePayment,
        idempotency_key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        ensure_not_blank(payment_id, "payment_id")?;

        let mut raw_request = models::PaymentCaptureRequest::new();
        raw_request.amount = request
            .amount
            .map(|amount| Box::new(to_yookassa_money(&amount)));

        let payment = payments_api::payments_payment_id_capture_post(
            &self.configuration,
            payment_id,
            idempotency_key.as_str(),
            raw_request,
        )
        .await
        .map_err(map_yookassa_error)?;

        from_yookassa_payment(payment)
    }

    async fn cancel_payment(
        &self,
        payment_id: &str,
        idempotency_key: &IdempotencyKey,
    ) -> Result<Payment, PaymentError> {
        ensure_not_blank(payment_id, "payment_id")?;

        let payment = payments_api::payments_payment_id_cancel_post(
            &self.configuration,
            payment_id,
            idempotency_key.as_str(),
        )
        .await
        .map_err(map_yookassa_error)?;

        from_yookassa_payment(payment)
    }
}

pub(crate) fn to_yookassa_create_payment_request(
    request: crate::payment::CreatePayment,
) -> Result<models::CreatePaymentRequest, PaymentError> {
    let mut raw_request = models::CreatePaymentRequest::new(to_yookassa_money(&request.amount));

    raw_request.description = request.description;
    raw_request.capture = Some(request.capture);
    raw_request.metadata = (!request.metadata.is_empty())
        .then(|| request.metadata.into_iter().collect::<HashMap<_, _>>());

    if let Some(confirmation) = request.confirmation {
        raw_request.confirmation = Some(Box::new(to_yookassa_confirmation(confirmation)?));
    }

    if let Some(payment_method) = request.payment_method {
        match payment_method {
            PaymentMethod::Saved { id } => {
                ensure_not_blank(&id, "payment_method.id")?;
                raw_request.payment_method_id = Some(id);
            }
            method => {
                raw_request.payment_method_data =
                    Some(Box::new(to_yookassa_payment_method_data(method)?));
            }
        }
    }

    Ok(raw_request)
}

fn to_yookassa_money(amount: &Money) -> models::MonetaryAmount {
    models::MonetaryAmount::new(amount.value(), to_yookassa_currency(amount.currency()))
}

fn to_yookassa_currency(currency: Currency) -> models::CurrencyCode {
    match currency {
        Currency::Rub => models::CurrencyCode::Rub,
        Currency::Eur => models::CurrencyCode::Eur,
        Currency::Usd => models::CurrencyCode::Usd,
        Currency::Kzt => models::CurrencyCode::Kzt,
        Currency::Byn => models::CurrencyCode::Byn,
        Currency::Uah => models::CurrencyCode::Uah,
        Currency::Uzs => models::CurrencyCode::Uzs,
        Currency::Try => models::CurrencyCode::Try,
        Currency::Inr => models::CurrencyCode::Inr,
        Currency::Mdl => models::CurrencyCode::Mdl,
        Currency::Azn => models::CurrencyCode::Azn,
        Currency::Amd => models::CurrencyCode::Amd,
    }
}

fn from_yookassa_currency(currency: models::CurrencyCode) -> Currency {
    match currency {
        models::CurrencyCode::Rub => Currency::Rub,
        models::CurrencyCode::Eur => Currency::Eur,
        models::CurrencyCode::Usd => Currency::Usd,
        models::CurrencyCode::Kzt => Currency::Kzt,
        models::CurrencyCode::Byn => Currency::Byn,
        models::CurrencyCode::Uah => Currency::Uah,
        models::CurrencyCode::Uzs => Currency::Uzs,
        models::CurrencyCode::Try => Currency::Try,
        models::CurrencyCode::Inr => Currency::Inr,
        models::CurrencyCode::Mdl => Currency::Mdl,
        models::CurrencyCode::Azn => Currency::Azn,
        models::CurrencyCode::Amd => Currency::Amd,
    }
}

fn to_yookassa_confirmation(
    confirmation: ConfirmationRequest,
) -> Result<models::CreatePaymentRequestConfirmation, PaymentError> {
    Ok(match confirmation {
        ConfirmationRequest::Redirect {
            return_url,
            enforce,
        } => {
            ensure_not_blank(&return_url, "confirmation.return_url")?;
            let mut redirect = models::ConfirmationDataRedirect::new(
                models::ConfirmationDataType::Redirect,
                return_url,
            );
            redirect.enforce = enforce;
            models::CreatePaymentRequestConfirmation::ConfirmationDataRedirect(Box::new(redirect))
        }
        ConfirmationRequest::External => {
            let external =
                models::ConfirmationDataExternal::new(models::ConfirmationDataType::External);
            models::CreatePaymentRequestConfirmation::ConfirmationDataExternal(Box::new(external))
        }
        ConfirmationRequest::Qr { return_url } => {
            let mut qr = models::ConfirmationDataQr::new(models::ConfirmationDataType::Qr);
            qr.return_url = return_url;
            models::CreatePaymentRequestConfirmation::ConfirmationDataQr(Box::new(qr))
        }
    })
}

fn to_yookassa_payment_method_data(
    payment_method: PaymentMethod,
) -> Result<models::CreatePaymentRequestPaymentMethodData, PaymentError> {
    Ok(match payment_method {
        PaymentMethod::Saved { .. } => {
            return Err(PaymentError::validation(
                "saved payment method must be passed through payment_method_id",
            ));
        }
        PaymentMethod::BankCard => {
            let method = models::PaymentMethodDataBankCard::new(
                models::payment_method_data_bank_card::Type::BankCard,
            );
            models::CreatePaymentRequestPaymentMethodData::PaymentMethodDataBankCard(Box::new(
                method,
            ))
        }
        PaymentMethod::Sbp => {
            let method =
                models::PaymentMethodDataSbp::new(models::payment_method_data_sbp::Type::Sbp);
            models::CreatePaymentRequestPaymentMethodData::PaymentMethodDataSbp(Box::new(method))
        }
        PaymentMethod::YooMoney => {
            let method = models::PaymentMethodDataYooMoney::new(
                models::payment_method_data_yoo_money::Type::YooMoney,
            );
            models::CreatePaymentRequestPaymentMethodData::PaymentMethodDataYooMoney(Box::new(
                method,
            ))
        }
        PaymentMethod::Sberbank { phone } => {
            let mut method = models::PaymentMethodDataSberbank::new(
                models::payment_method_data_sberbank::Type::Sberbank,
            );
            method.phone = phone;
            models::CreatePaymentRequestPaymentMethodData::PaymentMethodDataSberbank(Box::new(
                method,
            ))
        }
        PaymentMethod::TinkoffBank => {
            let method = models::PaymentMethodDataTinkoffBank::new(
                models::payment_method_data_tinkoff_bank::Type::TinkoffBank,
            );
            models::CreatePaymentRequestPaymentMethodData::PaymentMethodDataTinkoffBank(Box::new(
                method,
            ))
        }
    })
}

fn from_yookassa_payment(payment: models::Payment) -> Result<Payment, PaymentError> {
    let amount = Money::new(
        payment.amount.value.clone(),
        from_yookassa_currency(payment.amount.currency),
    )?;

    Ok(Payment {
        provider: PROVIDER.to_owned(),
        id: payment.id,
        status: from_yookassa_status(payment.status),
        amount,
        paid: payment.paid,
        refundable: payment.refundable,
        test: payment.test,
        created_at: payment.created_at,
        confirmation: payment
            .confirmation
            .map(|confirmation| from_yookassa_confirmation(*confirmation)),
    })
}

fn from_yookassa_status(status: models::PaymentStatus) -> PaymentStatus {
    match status {
        models::PaymentStatus::Pending => PaymentStatus::Pending,
        models::PaymentStatus::WaitingForCapture => PaymentStatus::WaitingForCapture,
        models::PaymentStatus::Succeeded => PaymentStatus::Succeeded,
        models::PaymentStatus::Canceled => PaymentStatus::Canceled,
    }
}

fn from_yookassa_confirmation(confirmation: models::PaymentConfirmation) -> PaymentConfirmation {
    match confirmation {
        models::PaymentConfirmation::ConfirmationRedirect(redirect) => {
            PaymentConfirmation::Redirect {
                confirmation_url: redirect.confirmation_url,
                return_url: redirect.return_url,
            }
        }
        models::PaymentConfirmation::ConfirmationExternal(_) => PaymentConfirmation::External,
        models::PaymentConfirmation::ConfirmationQr(qr) => PaymentConfirmation::Qr {
            confirmation_data: qr.confirmation_data,
        },
        models::PaymentConfirmation::ConfirmationEmbedded(_) => PaymentConfirmation::Embedded,
        models::PaymentConfirmation::ConfirmationMobileApplication(_) => {
            PaymentConfirmation::MobileApplication
        }
    }
}

fn map_yookassa_error<T: std::fmt::Debug>(error: apis::Error<T>) -> PaymentError {
    match error {
        apis::Error::Reqwest(error) => PaymentError::Transport(error.to_string()),
        apis::Error::Serde(error) => PaymentError::Serialization(error.to_string()),
        apis::Error::Io(error) => PaymentError::Transport(error.to_string()),
        apis::Error::ResponseError(response) => PaymentError::Api(Box::new(parse_api_error(
            response.status.as_u16(),
            response.content,
        ))),
    }
}

fn parse_api_error(status: u16, body: String) -> ApiError {
    let parsed = serde_json::from_str::<Value>(&body).ok();

    ApiError {
        provider: PROVIDER,
        status,
        code: parsed
            .as_ref()
            .and_then(|value| value.get("code"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        description: parsed
            .as_ref()
            .and_then(|value| value.get("description"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        parameter: parsed
            .as_ref()
            .and_then(|value| value.get("parameter"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        retry_after_ms: parsed
            .as_ref()
            .and_then(|value| value.get("retry_after"))
            .and_then(Value::as_u64),
        body,
    }
}

fn ensure_not_blank(value: &str, field: &str) -> Result<(), PaymentError> {
    if value.trim().is_empty() {
        return Err(PaymentError::validation(format!(
            "{field} must not be empty"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_yookassa_create_request_with_api_discriminators() {
        let request = crate::payment::CreatePayment::new(Money::rub(10_500))
            .with_description("Order #42")
            .with_confirmation(ConfirmationRequest::redirect("https://example.com/return"))
            .with_payment_method(PaymentMethod::BankCard)
            .with_metadata("order_id", "42");

        let raw = to_yookassa_create_payment_request(request).unwrap();
        let json = serde_json::to_value(raw).unwrap();

        assert_eq!(json["amount"]["value"], "105.00");
        assert_eq!(json["amount"]["currency"], "RUB");
        assert_eq!(json["confirmation"]["type"], "redirect");
        assert_eq!(json["payment_method_data"]["type"], "bank_card");
        assert_eq!(json["metadata"]["order_id"], "42");
    }

    #[test]
    fn parses_yookassa_api_error_body() {
        let error = parse_api_error(
            400,
            r#"{"type":"error","code":"invalid_request","description":"bad","parameter":"amount"}"#
                .to_owned(),
        );

        assert_eq!(error.status, 400);
        assert_eq!(error.code.as_deref(), Some("invalid_request"));
        assert_eq!(error.description.as_deref(), Some("bad"));
        assert_eq!(error.parameter.as_deref(), Some("amount"));
    }
}
