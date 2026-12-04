use crate::model::letter_month::LetterMonth;
use anyhow::Context;
use derive_more::Display;
use pyo3::Py;
use pyo3::PyAny;
use pyo3::PyResult;
use pyo3::PyTypeInfo;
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
        assert!(letters.len() > 0);
        Self(letters)
    }

    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }

    pub fn next(&self, current: &LetterMonth) -> anyhow::Result<LetterMonth> {
        self.0
            .range(*current..)
            .copied()
            .find(|month| month > current)
            .or_else(|| self.0.first().copied())
            .context("hold cycle is empty")
    }

    pub fn previous(
        &self,
        current: &LetterMonth,
    ) -> anyhow::Result<LetterMonth> {
        self.0
            .range(..*current)
            .next_back()
            .or_else(|| self.0.last())
            .copied()
            .context("hold cycle is empty")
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
