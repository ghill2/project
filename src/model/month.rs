use derive_more::Display;
use pyo3::PyTypeInfo;
use pyo3::pyclass;
use pyo3::pymethods;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialOrd;
use std::fmt;
use std::str::FromStr;

use crate::impl_serde_as_str;
use crate::model::letter_month::LetterMonth;

#[pyclass(
    module = "project.rust",
    from_py_object,
    get_all,
    frozen,
    eq,
    hash,
    str,
    ord
)]
#[derive(PartialEq, Eq, Hash, Clone, Copy, Display)]
#[display("{year}{letter_month}")]
pub struct ContractMonth {
    pub year: u16,
    pub letter_month: LetterMonth,
}
impl_serde_as_str!(ContractMonth);

#[pymethods]
impl ContractMonth {
    #[new]
    pub fn new(value: &str) -> anyhow::Result<Self> {
        Ok(Self::from_str(value)?)
    }

    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }
}

impl FromStr for ContractMonth {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() != 5 {
            return Err(anyhow::anyhow!(
                "Invalid format, expected 5 characters: {value}"
            ));
        }

        let year = value[..4].parse::<u16>().map_err(|_| {
            anyhow::anyhow!("Invalid year in contract month: {value}")
        })?;

        let ch = value.chars().nth(4).ok_or_else(|| {
            anyhow::anyhow!("Missing letter month in contract month: {value}")
        })?;

        let letter_month = LetterMonth::try_from(ch)?;

        Ok(Self { year, letter_month })
    }
}

impl From<&str> for ContractMonth {
    fn from(value: &str) -> Self {
        Self::from_str(value).expect("valid contract month")
    }
}

impl fmt::Debug for ContractMonth {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl Ord for ContractMonth {
    fn cmp(&self, other: &Self) -> Ordering {
        self.year
            .cmp(&other.year)
            .then_with(|| self.letter_month.cmp(&other.letter_month))
    }
}

impl PartialOrd for ContractMonth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Default for ContractMonth {
    fn default() -> Self {
        Self::from_str("1970F").unwrap()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::ContractMonth;

    #[test]
    fn str_literals_into_contract_months() {
        let months: BTreeSet<ContractMonth> =
            BTreeSet::from(["2012X".into(), "2027J".into()]);
        assert!(months.contains(&"2012X".into()));
        assert!(!months.contains(&"2011Z".into()));
    }
}
