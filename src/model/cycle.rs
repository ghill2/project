use std::collections::BTreeSet;

use pyo3::Py;
use pyo3::PyAny;
use pyo3::pyclass;
use pyo3::pymethods;
use pyo3::types::PyAnyMethods;
use pyo3::types::PyList;
use pyo3::{PyResult, Python};

use crate::model::month::ContractMonth;

#[pyclass(module = "project.rust")]
#[derive(Clone)]
pub struct RollCycle(pub BTreeSet<ContractMonth>);

#[pymethods]
impl RollCycle {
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
