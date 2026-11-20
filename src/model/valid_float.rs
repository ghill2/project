use std::iter::Sum;
use std::ops::Add;
use std::ops::AddAssign;
use std::ops::Deref;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Neg;
use std::ops::Sub;
use std::ops::SubAssign;
use std::str::FromStr;

use pyo3::IntoPyObject;
use pyo3::Python;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, Default, Copy, Serialize, Deserialize)]
#[repr(transparent)]
pub struct ValidFloat(pub f64);

impl ValidFloat {
    pub const ZERO: Self = ValidFloat(0.0);
    pub const ONE: Self = ValidFloat(1.0);
    pub const TWO: Self = ValidFloat(2.0);
    pub const TEN: Self = ValidFloat(10.0);
    pub const HUNDRED: Self = ValidFloat(100.0);
    pub const MAX: Self = Self(f64::MAX);
    pub const MIN: Self = Self(f64::MIN);

    pub fn new(value: f64) -> Self {
        assert!(value.is_finite());
        Self(value)
    }

    #[inline(always)]
    pub fn as_f64(&self) -> f64 {
        self.0
    }
}

impl Deref for ValidFloat {
    type Target = f64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromStr for ValidFloat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let val: f64 = s.parse()?;
        if !val.is_finite() {
            Err(anyhow::anyhow!("Invalid ValidFloat: {s}"))
        } else {
            Ok(ValidFloat(val))
        }
    }
}

impl std::fmt::Display for ValidFloat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<'py> IntoPyObject<'py> for ValidFloat {
    type Target = <f64 as IntoPyObject<'py>>::Target;
    type Output = <f64 as IntoPyObject<'py>>::Output;
    type Error = <f64 as IntoPyObject<'py>>::Error;

    fn into_pyobject(
        self,
        py: Python<'py>,
    ) -> Result<Self::Output, Self::Error> {
        self.0.into_pyobject(py)
    }
}

impl From<f64> for ValidFloat {
    fn from(value: f64) -> Self {
        Self::new(value)
    }
}

impl PartialEq for ValidFloat {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for ValidFloat {}

impl PartialOrd for ValidFloat {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ValidFloat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.partial_cmp(other).unwrap()
    }
}
