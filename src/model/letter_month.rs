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
use variant_count::VariantCount;

use crate::impl_serde_as_str;

#[pyclass(module = "project.rust", from_py_object, frozen, eq, hash, ord, str)]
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
pub enum LetterMonth {
    #[default]
    F, // January
    G, // February
    H, // March
    J, // April
    K, // May
    M, // June
    N, // July
    Q, // August
    U, // September
    V, // October
    X, // November
    Z, // December
}

impl_serde_as_str!(LetterMonth);

#[pymethods]
impl LetterMonth {
    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }
}

impl LetterMonth {
    pub fn char(&self) -> char {
        match self {
            LetterMonth::F => 'F',
            LetterMonth::G => 'G',
            LetterMonth::H => 'H',
            LetterMonth::J => 'J',
            LetterMonth::K => 'K',
            LetterMonth::M => 'M',
            LetterMonth::N => 'N',
            LetterMonth::Q => 'Q',
            LetterMonth::U => 'U',
            LetterMonth::V => 'V',
            LetterMonth::X => 'X',
            LetterMonth::Z => 'Z',
        }
    }

    pub fn month_name(&self) -> &'static str {
        match self {
            LetterMonth::F => "Jan",
            LetterMonth::G => "Feb",
            LetterMonth::H => "Mar",
            LetterMonth::J => "Apr",
            LetterMonth::K => "May",
            LetterMonth::M => "Jun",
            LetterMonth::N => "Jul",
            LetterMonth::Q => "Aug",
            LetterMonth::U => "Sep",
            LetterMonth::V => "Oct",
            LetterMonth::X => "Nov",
            LetterMonth::Z => "Dec",
        }
    }
}

impl TryFrom<char> for LetterMonth {
    type Error = anyhow::Error;

    fn try_from(letter: char) -> Result<Self, Self::Error> {
        match letter {
            'F' => Ok(LetterMonth::F),
            'G' => Ok(LetterMonth::G),
            'H' => Ok(LetterMonth::H),
            'J' => Ok(LetterMonth::J),
            'K' => Ok(LetterMonth::K),
            'M' => Ok(LetterMonth::M),
            'N' => Ok(LetterMonth::N),
            'Q' => Ok(LetterMonth::Q),
            'U' => Ok(LetterMonth::U),
            'V' => Ok(LetterMonth::V),
            'X' => Ok(LetterMonth::X),
            'Z' => Ok(LetterMonth::Z),
            _ => Err(anyhow::anyhow!("Invalid letter month: {letter}")),
        }
    }
}
