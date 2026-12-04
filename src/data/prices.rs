use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::fs::File;
use std::path::PathBuf;
use std::str::FromStr;

use ahash::AHashMap;
use ahash::AHashSet;
use chrono::NaiveDate;
use derive_more::Display;
use pyo3::Py;
use pyo3::PyAny;
use pyo3::PyTypeInfo;
use pyo3::pyclass;
use pyo3::pymethods;
use serde::Deserialize;
use serde::Serialize;
use simd_csv::ZeroCopyByteRecord;
use simd_csv::ZeroCopyReaderBuilder;

use crate::data::arrow::IntoPandasDataFrame;
use crate::model::instrument::Instrument;
use crate::model::instrument_id::InstrumentId;
use crate::model::letter_month::LetterMonth;
use crate::model::month::ContractMonth;
use crate::model::roll_cycle::RollCycle;
use crate::model::valid_float::ValidFloat;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Display,
)]
#[display("Price({date} {instrument_id} {month} {settle} {volume})")]
pub struct Price {
    pub date: NaiveDate,
    pub instrument_id: InstrumentId,
    pub month: ContractMonth,
    pub settle: ValidFloat,
    pub volume: ValidFloat,
}

#[pyclass(module = "project.rust")]
pub struct PriceData(PathBuf);

#[pymethods]
impl PriceData {
    #[new]
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    #[pyo3(name = "read")]
    pub fn read_frame(
        &self,
        instrument_id: InstrumentId,
    ) -> anyhow::Result<Py<PyAny>> {
        let mut rows: Vec<Price> = self
            .read(instrument_id)?
            .values()
            .flat_map(|month| month.values().copied())
            .collect();
        rows.sort();
        Ok(rows.into_dataframe()?)
    }

    pub fn priced_months(
        &self,
        instrument_id: InstrumentId,
    ) -> anyhow::Result<BTreeSet<ContractMonth>> {
        Ok(self
            .files(instrument_id)?
            .into_iter()
            .map(|file| file.month)
            .collect())
    }

    pub fn files(
        &self,
        instrument_id: InstrumentId,
    ) -> anyhow::Result<BTreeSet<PriceFile>> {
        let dir = self.0.join(instrument_id.as_str());
        if !dir.is_dir() {
            anyhow::bail!(
                "no portara directory for {instrument_id}: {}",
                dir.display()
            );
        }
        let mut files = BTreeSet::new();
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext != "txt" && ext != "csv" {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some(suffix) = stem.strip_prefix(instrument_id.as_str()) else {
                continue;
            };
            let Ok(month) = ContractMonth::from_str(suffix) else {
                continue;
            };

            let file = PriceFile {
                instrument_id,
                month,
                path,
            };
            files.insert(file);
        }
        if files.is_empty() {
            anyhow::bail!(
                "no price files for {instrument_id} in {}",
                dir.display()
            );
        }
        
        Ok(files)
    }

    pub fn roll_cycle(
        &self,
        instrument: &Instrument,
    ) -> anyhow::Result<RollCycle> {
        let priced_months = self.priced_months(instrument.id)?;
        let held_months = priced_months
            .into_iter()
            .filter(|m| {
                *m >= instrument.start_month
                    && instrument.hold_cycle.contains(&m.letter_month)
            })
            .collect::<BTreeSet<_>>();
        Ok(RollCycle(held_months))
    }
}

impl PriceData {
    pub fn read(
        &self,
        instrument_id: InstrumentId,
    ) -> anyhow::Result<BTreeMap<ContractMonth, BTreeMap<NaiveDate, Price>>>
    {
        let files = self.files(instrument_id)?;
        let mut prices = BTreeMap::new();
        for file in files {
            prices.insert(file.month, file.read()?);
        }
        Ok(prices)
    }
}

#[pyclass(module = "project.rust", frozen, eq, hash, get_all, str, ord)]
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Display)]
#[display("{instrument_id} {month} {}", path.display())]
pub struct PriceFile {
    instrument_id: InstrumentId,
    month: ContractMonth,
    path: PathBuf,
}

#[pymethods]
impl PriceFile {
    #[pyo3(name = "read")]
    pub fn read_frame(&self) -> anyhow::Result<Py<PyAny>> {
        let mut rows: Vec<Price> = self.read()?.into_values().collect();
        rows.sort();
        Ok(rows.into_dataframe()?)
    }

    pub fn __repr__(&self) -> String {
        format!("{}({})", <Self as PyTypeInfo>::NAME, self)
    }
}

impl PriceFile {
    pub fn read(&self) -> anyhow::Result<BTreeMap<NaiveDate, Price>> {
        let mut reader = ZeroCopyReaderBuilder::new()
            .has_headers(true)
            .from_reader(File::open(&self.path)?);
        let mut prices = BTreeMap::new();
        while let Some(row) = reader.read_byte_record()? {
            let date = parse_yyyymmdd(row.get(0).unwrap())?;
            let price = Price {
                date,
                instrument_id: self.instrument_id,
                month: self.month,
                settle: parse_float(row.get(4).unwrap())?,
                volume: parse_float(row.get(5).unwrap())?,
            };
            if prices.insert(date, price).is_some() {
                anyhow::bail!(
                    "duplicate date {date} in {}",
                    self.path.display()
                );
            }
        }
        if prices.is_empty() {
            anyhow::bail!("no prices in {}", self.path.display());
        }
        Ok(prices)
    }
}

pub(crate) fn parse_float(bytes: &[u8]) -> anyhow::Result<ValidFloat> {
    let value: f64 = std::str::from_utf8(bytes)?.parse()?;
    Ok(ValidFloat::from(value))
}

pub(crate) fn parse_yyyymmdd(bytes: &[u8]) -> anyhow::Result<NaiveDate> {
    let yyyymmdd: i64 = std::str::from_utf8(bytes)?.parse()?;
    let year = yyyymmdd / 10_000;
    let month = (yyyymmdd / 100) % 100;
    let day = yyyymmdd % 100;
    NaiveDate::from_ymd_opt(year as i32, month as u32, day as u32).ok_or_else(|| {
        anyhow::anyhow!(
            "invalid date: {yyyymmdd} (year={year}, month={month}, day={day})"
        )
    })
}
