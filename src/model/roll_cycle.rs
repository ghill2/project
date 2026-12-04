use std::collections::BTreeSet;
use std::fmt;

use pyo3::Py;
use pyo3::PyAny;
use pyo3::PyTypeInfo;
use pyo3::pyclass;
use pyo3::pymethods;
use pyo3::types::PyAnyMethods;
use pyo3::types::PyList;
use pyo3::{PyResult, Python};

use crate::model::month::ContractMonth;

#[pyclass(module = "project.rust", str)]
#[derive(Clone)]
pub struct RollCycle(pub BTreeSet<ContractMonth>);

impl fmt::Display for RollCycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let months = self
            .0
            .iter()
            .map(|month| month.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        write!(f, "{months}")
    }
}

#[pymethods]
impl RollCycle {
    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }

    pub fn next(&self, current: &ContractMonth) -> Option<ContractMonth> {
        self.0.range(current..).nth(1).copied()
    }

    pub fn previous(&self, current: &ContractMonth) -> Option<ContractMonth> {
        self.0.range(..current).next_back().copied()
    }

    pub fn months(&self) -> Vec<ContractMonth> {
        self.0.iter().copied().collect()
    }

    pub fn __len__(&self) -> usize {
        self.0.len()
    }

    pub fn __iter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let months = PyList::new(py, self.months())?;
        Ok(months.as_any().try_iter()?.into())
    }

    pub fn __contains__(&self, month: ContractMonth) -> bool {
        self.0.contains(&month)
    }
}
