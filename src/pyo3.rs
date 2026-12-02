use pyo3::prelude::*;

use crate::{
    data::{
        aggregator::Aggregator,
        prices::{PriceData, PriceFile},
        rates::RateData,
    },
    model::{
        currency::Currency, hold_cycle::HoldCycle, instrument::Instrument,
        instrument_id::InstrumentId, letter_month::LetterMonth,
        month::ContractMonth, roll_cycle::RollCycle,
    },
};

#[pyfunction]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[pymodule]
fn rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_class::<Instrument>()?;
    m.add_class::<InstrumentId>()?;
    m.add_class::<Aggregator>()?;
    m.add_class::<PriceData>()?;
    m.add_class::<RateData>()?;
    m.add_class::<PriceFile>()?;
    m.add_class::<RollCycle>()?;
    m.add_class::<HoldCycle>()?;
    m.add_class::<ContractMonth>()?;
    m.add_class::<LetterMonth>()?;
    m.add_class::<Currency>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn version_matches_manifest() {
        assert_eq!(version(), "0.1.0");
    }
}
