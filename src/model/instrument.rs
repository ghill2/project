use std::collections::BTreeSet;

use pyo3::pyclass;
use pyo3::pymethods;
use serde::Deserialize;
use serde::Serialize;

use crate::model::currency::Currency;
use crate::model::hold_cycle::HoldCycle;
use crate::model::instrument_id::InstrumentId;
use crate::model::instruments::INSTRUMENTS;
use crate::model::letter_month::LetterMonth;
use crate::model::month::ContractMonth;
use crate::model::valid_float::ValidFloat;

#[pyclass(module = "project.rust", from_py_object, get_all)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instrument {
    pub id: InstrumentId,
    pub description: String,
    pub quote_currency: Currency,
    pub multiplier: ValidFloat,
    pub commission: ValidFloat,
    pub margin: ValidFloat,
    pub hold_cycle: HoldCycle,
    pub roll_offset: u16,
    pub start_month: ContractMonth,
}

#[pymethods]
impl Instrument {
    #[staticmethod]
    pub fn get(id: InstrumentId) -> anyhow::Result<Instrument> {
        INSTRUMENTS
            .get(&id)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("no instrument for {id}"))
    }

    #[staticmethod]
    pub fn all() -> Vec<Instrument> {
        INSTRUMENTS.values().cloned().collect()
    }
}
