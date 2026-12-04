use std::fmt::Debug;
use std::hash::Hash;
use std::str::FromStr;

use num_enum::IntoPrimitive;
use num_enum::TryFromPrimitive;
use pyo3::PyTypeInfo;
use pyo3::pyclass;
use pyo3::pymethods;
use strum::AsRefStr;
use strum::Display;
use strum::EnumIter;
use strum::EnumString;
use strum::IntoEnumIterator;
use variant_count::VariantCount;

use crate::impl_serde_as_str;

#[pyclass(module = "project.rust", from_py_object, frozen, str, eq, hash, ord)]
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Default,
    EnumString,
    EnumIter,
    Display,
    AsRefStr,
    TryFromPrimitive,
    IntoPrimitive,
    VariantCount,
)]
#[repr(u8)]
pub enum Currency {
    CAD,
    JPY,
    CHF,
    USD,
    AUD,
    CNH,
    SGD,
    HKD,
    EUR,
    KRW,
    INR,
    MYR,
    #[default]
    GBP,
}
impl_serde_as_str!(Currency);

impl Currency {
    pub fn all() -> Vec<Currency> {
        Currency::iter().collect()
    }
}

#[pymethods]
impl Currency {
    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }
}
