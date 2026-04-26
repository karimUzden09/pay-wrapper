use std::{fmt, str::FromStr};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum Currency {
    Rub,
    Eur,
    Usd,
    Kzt,
    Byn,
    Uah,
    Uzs,
    Try,
    Inr,
    Mdl,
    Azn,
    Amd,
}

impl Currency {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Rub => "RUB",
            Self::Eur => "EUR",
            Self::Usd => "USD",
            Self::Kzt => "KZT",
            Self::Byn => "BYN",
            Self::Uah => "UAH",
            Self::Uzs => "UZS",
            Self::Try => "TRY",
            Self::Inr => "INR",
            Self::Mdl => "MDL",
            Self::Azn => "AZN",
            Self::Amd => "AMD",
        }
    }

    pub const fn fraction_digits(self) -> u8 {
        2
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Currency {
    type Err = MoneyError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "RUB" => Ok(Self::Rub),
            "EUR" => Ok(Self::Eur),
            "USD" => Ok(Self::Usd),
            "KZT" => Ok(Self::Kzt),
            "BYN" => Ok(Self::Byn),
            "UAH" => Ok(Self::Uah),
            "UZS" => Ok(Self::Uzs),
            "TRY" => Ok(Self::Try),
            "INR" => Ok(Self::Inr),
            "MDL" => Ok(Self::Mdl),
            "AZN" => Ok(Self::Azn),
            "AMD" => Ok(Self::Amd),
            _ => Err(MoneyError::UnsupportedCurrency(value.to_owned())),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Money {
    #[serde(with = "rust_decimal::serde::str")]
    amount: Decimal,
    currency: Currency,
}

impl Money {
    pub fn new(value: impl AsRef<str>, currency: Currency) -> Result<Self, MoneyError> {
        let amount = parse_decimal(value.as_ref(), currency)?;
        Self::from_decimal(amount, currency)
    }

    pub fn from_decimal(amount: Decimal, currency: Currency) -> Result<Self, MoneyError> {
        let amount = normalize_amount(amount, currency)?;
        Ok(Self { amount, currency })
    }

    pub fn from_minor_units(minor_units: u64, currency: Currency) -> Self {
        Self::try_from_minor_units(minor_units, currency)
            .expect("money amount in minor units must be greater than zero")
    }

    pub fn try_from_minor_units(minor_units: u64, currency: Currency) -> Result<Self, MoneyError> {
        if minor_units == 0 {
            return Err(MoneyError::ZeroAmount);
        }

        let amount =
            Decimal::from_i128_with_scale(minor_units as i128, currency.fraction_digits() as u32);

        Ok(Self { amount, currency })
    }

    pub fn rub(kopecks: u64) -> Self {
        Self::from_minor_units(kopecks, Currency::Rub)
    }

    pub fn amount(&self) -> Decimal {
        self.amount
    }

    pub fn value(&self) -> String {
        format_decimal(self.amount, self.currency)
    }

    pub fn currency(&self) -> Currency {
        self.currency
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MoneyError {
    Empty,
    InvalidFormat(String),
    TooManyFractionDigits {
        currency: Currency,
        max: u8,
        actual: usize,
    },
    ZeroAmount,
    UnsupportedCurrency(String),
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("money amount is empty"),
            Self::InvalidFormat(value) => write!(f, "invalid money amount format: {value}"),
            Self::TooManyFractionDigits {
                currency,
                max,
                actual,
            } => write!(
                f,
                "{currency} supports at most {max} fraction digits, got {actual}"
            ),
            Self::ZeroAmount => f.write_str("money amount must be greater than zero"),
            Self::UnsupportedCurrency(currency) => {
                write!(f, "unsupported currency code: {currency}")
            }
        }
    }
}

impl std::error::Error for MoneyError {}

fn parse_decimal(value: &str, currency: Currency) -> Result<Decimal, MoneyError> {
    if value.is_empty() {
        return Err(MoneyError::Empty);
    }

    if value.matches('.').count() > 1 || value.ends_with('.') {
        return Err(MoneyError::InvalidFormat(value.to_owned()));
    }

    let (whole, fraction) = match value.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (value, ""),
    };

    if whole.is_empty()
        || !whole.bytes().all(|byte| byte.is_ascii_digit())
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(MoneyError::InvalidFormat(value.to_owned()));
    }

    let max = currency.fraction_digits();
    if fraction.len() > max as usize {
        return Err(MoneyError::TooManyFractionDigits {
            currency,
            max,
            actual: fraction.len(),
        });
    }

    Decimal::from_str(value).map_err(|_| MoneyError::InvalidFormat(value.to_owned()))
}

fn normalize_amount(amount: Decimal, currency: Currency) -> Result<Decimal, MoneyError> {
    let amount = amount.normalize();

    if amount <= Decimal::ZERO {
        return Err(MoneyError::ZeroAmount);
    }

    let max = currency.fraction_digits();
    if amount.scale() > max as u32 {
        return Err(MoneyError::TooManyFractionDigits {
            currency,
            max,
            actual: amount.scale() as usize,
        });
    }

    Ok(amount)
}

fn format_decimal(amount: Decimal, currency: Currency) -> String {
    let digits = currency.fraction_digits() as usize;
    let raw = amount.to_string();

    if digits == 0 {
        return raw
            .split_once('.')
            .map_or(raw.clone(), |(whole, _)| whole.to_owned());
    }

    match raw.split_once('.') {
        Some((whole, fraction)) => {
            format!("{whole}.{fraction:0<width$}", width = digits)
        }
        None => format!("{raw}.{zeros}", zeros = "0".repeat(digits)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_minor_units() {
        assert_eq!(Money::rub(1).value(), "0.01");
        assert_eq!(Money::rub(10_500).value(), "105.00");
    }

    #[test]
    fn normalizes_decimal_amounts() {
        assert_eq!(Money::new("10", Currency::Rub).unwrap().value(), "10.00");
        assert_eq!(Money::new("10.5", Currency::Rub).unwrap().value(), "10.50");
    }

    #[test]
    fn stores_decimal_amounts() {
        let amount = Money::new("10.50", Currency::Rub).unwrap();

        assert_eq!(amount.amount(), Decimal::new(105, 1));
        assert_eq!(amount.value(), "10.50");
    }

    #[test]
    fn rejects_invalid_amounts() {
        assert!(Money::new("0.00", Currency::Rub).is_err());
        assert!(Money::new("10.001", Currency::Rub).is_err());
        assert!(Money::new("10.", Currency::Rub).is_err());
        assert!(Money::new("-10.00", Currency::Rub).is_err());
    }
}
