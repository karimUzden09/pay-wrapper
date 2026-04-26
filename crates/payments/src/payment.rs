use std::{collections::BTreeMap, fmt};

use serde::{Deserialize, Serialize};

use crate::{Currency, Money, MoneyError};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct IdempotencyKey(String);

impl IdempotencyKey {
    pub fn new(value: impl Into<String>) -> Result<Self, PaymentError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(PaymentError::validation(
                "idempotency key must not be empty",
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IdempotencyKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapturePayment {
    pub amount: Option<Money>,
}

impl CapturePayment {
    pub fn full() -> Self {
        Self { amount: None }
    }

    pub fn partial(amount: Money) -> Self {
        Self {
            amount: Some(amount),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CreatePayment {
    pub amount: Money,
    pub description: Option<String>,
    pub capture: bool,
    pub confirmation: Option<ConfirmationRequest>,
    pub payment_method: Option<PaymentMethod>,
    pub metadata: BTreeMap<String, String>,
}

impl CreatePayment {
    pub fn new(amount: Money) -> Self {
        Self {
            amount,
            description: None,
            capture: true,
            confirmation: None,
            payment_method: None,
            metadata: BTreeMap::new(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_capture(mut self, capture: bool) -> Self {
        self.capture = capture;
        self
    }

    pub fn with_confirmation(mut self, confirmation: ConfirmationRequest) -> Self {
        self.confirmation = Some(confirmation);
        self
    }

    pub fn with_payment_method(mut self, payment_method: PaymentMethod) -> Self {
        self.payment_method = Some(payment_method);
        self
    }

    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ConfirmationRequest {
    Redirect {
        return_url: String,
        enforce: Option<bool>,
    },
    External,
    Qr {
        return_url: Option<String>,
    },
}

impl ConfirmationRequest {
    pub fn redirect(return_url: impl Into<String>) -> Self {
        Self::Redirect {
            return_url: return_url.into(),
            enforce: None,
        }
    }

    pub fn redirect_with_enforce(return_url: impl Into<String>, enforce: bool) -> Self {
        Self::Redirect {
            return_url: return_url.into(),
            enforce: Some(enforce),
        }
    }

    pub fn qr(return_url: impl Into<String>) -> Self {
        Self::Qr {
            return_url: Some(return_url.into()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PaymentMethod {
    Saved { id: String },
    BankCard,
    Sbp,
    YooMoney,
    Sberbank { phone: Option<String> },
    TinkoffBank,
}

impl PaymentMethod {
    pub fn saved(id: impl Into<String>) -> Self {
        Self::Saved { id: id.into() }
    }

    pub fn sberbank() -> Self {
        Self::Sberbank { phone: None }
    }

    pub fn sberbank_with_phone(phone: impl Into<String>) -> Self {
        Self::Sberbank {
            phone: Some(phone.into()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Payment {
    pub provider: String,
    pub id: String,
    pub status: PaymentStatus,
    pub amount: Money,
    pub paid: bool,
    pub refundable: bool,
    pub test: bool,
    pub created_at: String,
    pub confirmation: Option<PaymentConfirmation>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PaymentStatus {
    Pending,
    WaitingForCapture,
    Succeeded,
    Canceled,
    Unknown(String),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PaymentConfirmation {
    Redirect {
        confirmation_url: String,
        return_url: Option<String>,
    },
    External,
    Qr {
        confirmation_data: String,
    },
    Embedded,
    MobileApplication,
    Unknown(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PaymentError {
    Validation(String),
    Money(MoneyError),
    Transport(String),
    Serialization(String),
    Api(Box<ApiError>),
}

impl PaymentError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }
}

impl From<MoneyError> for PaymentError {
    fn from(error: MoneyError) -> Self {
        Self::Money(error)
    }
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validation(message) => write!(f, "validation error: {message}"),
            Self::Money(error) => write!(f, "money error: {error}"),
            Self::Transport(message) => write!(f, "transport error: {message}"),
            Self::Serialization(message) => write!(f, "serialization error: {message}"),
            Self::Api(error) => write!(f, "provider API error: {error}"),
        }
    }
}

impl std::error::Error for PaymentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Money(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApiError {
    pub provider: &'static str,
    pub status: u16,
    pub code: Option<String>,
    pub description: Option<String>,
    pub parameter: Option<String>,
    pub retry_after_ms: Option<u64>,
    pub body: String,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} returned HTTP {}", self.provider, self.status)?;
        if let Some(code) = &self.code {
            write!(f, " ({code})")?;
        }
        if let Some(description) = &self.description {
            write!(f, ": {description}")?;
        }
        Ok(())
    }
}

impl TryFrom<(&str, Currency)> for Money {
    type Error = PaymentError;

    fn try_from((value, currency): (&str, Currency)) -> Result<Self, Self::Error> {
        Self::new(value, currency).map_err(PaymentError::from)
    }
}
