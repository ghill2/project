use std::collections::BTreeMap;
use std::path::PathBuf;

use ahash::AHashMap;
use chrono::{NaiveDate, TimeDelta};
use derive_more::Display;
use pyo3::Py;
use pyo3::PyAny;
use pyo3::pyclass;
use pyo3::pymethods;
use serde::Deserialize;
use serde::Serialize;

use crate::common::weekdays;
use crate::data::arrow::IntoPandasDataFrame;
use crate::data::prices::{Price, PriceData};
use crate::data::rates::RateData;
use crate::model::currency::Currency;
use crate::model::cycle::RollCycle;
use crate::model::instrument::Instrument;
use crate::model::instrument_id::InstrumentId;
use crate::model::month::ContractMonth;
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
#[display(
    "AggregationEvent({date} {instrument_id} {held_month} rate={rate} settle={settle} {adjusted_settle})"
)]
pub struct AggregationEvent {
    pub date: NaiveDate,
    pub instrument_id: InstrumentId,
    pub held_month: ContractMonth,
    pub rate: ValidFloat,
    pub settle: ValidFloat,
    pub adjusted_settle: ValidFloat,
}

#[pyclass(module = "project.rust", from_py_object)]
#[derive(Clone)]
pub struct Aggregator {
    instrument: Instrument,
    rates: BTreeMap<NaiveDate, ValidFloat>,
    prices: BTreeMap<ContractMonth, BTreeMap<NaiveDate, Price>>,
    roll_cycle: RollCycle,
    results: Vec<AggregationEvent>,
    dates: Vec<NaiveDate>,
    held_month: ContractMonth,
    held_expiry: NaiveDate,
}

#[pymethods]
impl Aggregator {
    const MIN_FORWARD_VOLUME: f64 = 20.0;

    #[new]
    pub fn load(instrument: Instrument, path: PathBuf) -> anyhow::Result<Self> {
        let rate_data = RateData::new(path.clone());
        let price_data = PriceData::new(path);

        let rates = if instrument.quote_currency == Currency::GBP {
            BTreeMap::new()
        } else {
            rate_data.rates(instrument.quote_currency)?
        };

        let instrument_id = instrument.id;
        let start_month = instrument.start_month;
        let prices = price_data.read(instrument_id)?;

        let roll_cycle = price_data.roll_cycle(
            instrument_id,
            start_month,
            instrument.hold_cycle.clone(),
        )?;

        let rate_edge = rate_data.edge()?;
        let price_edge = prices
            .values()
            .flat_map(|month| month.keys().max().copied())
            .max()
            .expect("month prices non-empty");
        let end_date = rate_edge.min(price_edge);

        let month_prices = prices
            .get(&start_month)
            .ok_or_else(|| anyhow::anyhow!("no prices for {start_month}"))?;
        let start_date = month_prices
            .keys()
            .min()
            .copied()
            .expect("month prices non-empty");
        let held_expiry = month_prices
            .keys()
            .max()
            .copied()
            .expect("month prices non-empty");
        let dates = weekdays(start_date, end_date);

        Ok(Self {
            instrument,
            rates,
            prices,
            roll_cycle,
            results: vec![],
            dates,
            held_month: start_month,
            held_expiry,
        })
    }

    pub fn run(&mut self) -> anyhow::Result<Py<PyAny>> {
        self.run_events()?.into_dataframe()
    }
}

impl Aggregator {
    pub fn run_events(&mut self) -> anyhow::Result<Vec<AggregationEvent>> {
        for date in std::mem::take(&mut self.dates) {
            if let Some(event) = self.aggregate(date)? {
                self.results.push(event);
            }
        }
        Ok(std::mem::take(&mut self.results))
    }

    fn aggregate(
        &mut self,
        date: NaiveDate,
    ) -> anyhow::Result<Option<AggregationEvent>> {
        let Some(current) = self.price(&self.held_month, &date).copied() else {
            if date > self.held_expiry && self.forward_month().is_none() {
                anyhow::bail!(
                    "{} past expiry {} of {}",
                    date,
                    self.held_expiry,
                    self.held_month
                );
            }
            return Ok(None);
        };

        let event_price = match self.roll_check(date).copied() {
            Some(forward) => {
                self.roll(&current, &forward)?;
                forward
            }
            None => current,
        };

        let event = self.make_event(&event_price)?;
        Ok(Some(event))
    }

    fn roll_date(&self) -> NaiveDate {
        self.held_expiry - TimeDelta::days(self.instrument.roll_offset as i64)
    }

    fn forward_month(&self) -> Option<ContractMonth> {
        self.roll_cycle.next(&self.held_month)
    }

    fn roll_check(&self, date: NaiveDate) -> Option<&Price> {
        if date < self.roll_date() {
            return None;
        }
        let Some(forward_month) = self.forward_month() else {
            return None;
        };
        let Some(forward_price) = self.price(&forward_month, &date) else {
            return None;
        };
        if forward_price.volume.as_f64() < Self::MIN_FORWARD_VOLUME {
            return None;
        }
        Some(forward_price)
    }

    fn roll(&mut self, current: &Price, forward: &Price) -> anyhow::Result<()> {
        let differential = forward.settle.as_f64() - current.settle.as_f64();
        for event in &mut self.results {
            event.adjusted_settle =
                ValidFloat::from(event.adjusted_settle.as_f64() + differential);
        }
        self.held_month = forward.month;
        self.held_expiry = self.expiry(&self.held_month)?;
        Ok(())
    }

    fn make_event(&self, price: &Price) -> anyhow::Result<AggregationEvent> {
        Ok(AggregationEvent {
            date: price.date,
            instrument_id: self.instrument.id,
            held_month: price.month,
            rate: self.rate(&price.date)?,
            settle: price.settle,
            adjusted_settle: price.settle,
        })
    }

    fn rate(&self, date: &NaiveDate) -> anyhow::Result<ValidFloat> {
        if self.instrument.quote_currency == Currency::GBP {
            return Ok(ValidFloat::ONE);
        }
        self.rates
            .range(..=date)
            .next_back()
            .map(|(_, rate)| *rate)
            .ok_or_else(|| anyhow::anyhow!("no rate on or before {date}"))
    }

    fn expiry(&self, month: &ContractMonth) -> anyhow::Result<NaiveDate> {
        self.prices_for_month(month)?
            .keys()
            .max()
            .copied()
            .ok_or_else(|| anyhow::anyhow!("no prices for {month}"))
    }

    fn price(&self, month: &ContractMonth, date: &NaiveDate) -> Option<&Price> {
        self.prices.get(month).and_then(|m| m.get(date))
    }

    fn prices_for_month(
        &self,
        month: &ContractMonth,
    ) -> anyhow::Result<&BTreeMap<NaiveDate, Price>> {
        self.prices
            .get(month)
            .ok_or_else(|| anyhow::anyhow!("no prices for {month}"))
    }
}
