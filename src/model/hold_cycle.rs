use crate::model::letter_month::LetterMonth;
use derive_more::Display;
use pyo3::Py;
use pyo3::PyAny;
use pyo3::PyResult;
use pyo3::Python;
use pyo3::pyclass;
use pyo3::pymethods;
use pyo3::types::PyAnyMethods;
use pyo3::types::PyList;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeSet;

#[pyclass(module = "project.rust", from_py_object, str)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Display)]
#[display("{}", self.0.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(""))]
pub struct HoldCycle(BTreeSet<LetterMonth>);

#[pymethods]
impl HoldCycle {
    #[new]
    pub fn new(letters: BTreeSet<LetterMonth>) -> Self {
        Self(letters)
    }

    pub fn next(&self, current: &LetterMonth) -> Option<LetterMonth> {
        self.0.range(current..).nth(1).copied()
    }

    pub fn previous(&self, current: &LetterMonth) -> Option<LetterMonth> {
        self.0.range(..current).next_back().copied()
    }

    pub fn letters(&self) -> Vec<LetterMonth> {
        self.0.iter().copied().collect()
    }

    pub fn contains(&self, month: &LetterMonth) -> bool {
        self.0.contains(&month)
    }

    pub fn __len__(&self) -> usize {
        self.0.len()
    }

    pub fn __iter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let letters = PyList::new(py, self.letters())?;
        Ok(letters.as_any().try_iter()?.into())
    }

    pub fn __contains__(&self, month: LetterMonth) -> bool {
        self.0.contains(&month)
    }
}
