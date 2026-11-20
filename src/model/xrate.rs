use std::fmt::Debug;
use std::hash::Hash;

use num_enum::IntoPrimitive;
use num_enum::TryFromPrimitive;
use pyo3::pyclass;
use serde::Deserialize;
use serde::Serialize;
use strum::AsRefStr;
use strum::Display as EnumDisplay;
use strum::EnumIter;
use strum::EnumString;
use strum::IntoEnumIterator;
use variant_count::VariantCount;

use crate::model::currency::Currency;

#[pyclass(module = "project.rust", from_py_object)]
#[derive(
    Clone,
    Copy,
    Debug,
    Hash,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    PartialOrd,
    Ord,
    AsRefStr,
    EnumIter,
    EnumDisplay,
    Default,
    IntoPrimitive,
    TryFromPrimitive,
    VariantCount,
    EnumString,
)]
#[repr(u8)]
pub enum Xrate {
    CADGBP,
    JPYGBP,
    CHFGBP,
    USDGBP,
    AUDGBP,
    CNHGBP,
    SGDGBP,
    HKDGBP,
    #[default]
    EURGBP,
    KRWGBP,
    INRGBP,
    MYRGBP,
}

impl Xrate {
    pub fn all() -> Vec<Xrate> {
        Xrate::iter().collect()
    }

    pub fn quote_currency(&self) -> Currency {
        match self {
            Xrate::CADGBP => Currency::CAD,
            Xrate::JPYGBP => Currency::JPY,
            Xrate::CHFGBP => Currency::CHF,
            Xrate::USDGBP => Currency::USD,
            Xrate::AUDGBP => Currency::AUD,
            Xrate::CNHGBP => Currency::CNH,
            Xrate::SGDGBP => Currency::SGD,
            Xrate::HKDGBP => Currency::HKD,
            Xrate::EURGBP => Currency::EUR,
            Xrate::KRWGBP => Currency::KRW,
            Xrate::INRGBP => Currency::INR,
            Xrate::MYRGBP => Currency::MYR,
        }
    }
}

impl Xrate {
    pub fn from_quote_currency(currency: Currency) -> Option<Self> {
        match currency {
            Currency::CAD => Some(Xrate::CADGBP),
            Currency::JPY => Some(Xrate::JPYGBP),
            Currency::CHF => Some(Xrate::CHFGBP),
            Currency::USD => Some(Xrate::USDGBP),
            Currency::AUD => Some(Xrate::AUDGBP),
            Currency::CNH => Some(Xrate::CNHGBP),
            Currency::SGD => Some(Xrate::SGDGBP),
            Currency::HKD => Some(Xrate::HKDGBP),
            Currency::EUR => Some(Xrate::EURGBP),
            Currency::KRW => Some(Xrate::KRWGBP),
            Currency::INR => Some(Xrate::INRGBP),
            Currency::MYR => Some(Xrate::MYRGBP),
            Currency::GBP => None,
        }
    }
}
