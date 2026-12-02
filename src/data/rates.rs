use std::collections::BTreeMap;
use std::fs::File;
use std::path::PathBuf;

use chrono::NaiveDate;
use pyo3::Py;
use pyo3::PyAny;
use pyo3::pyclass;
use pyo3::pymethods;
use simd_csv::ZeroCopyReaderBuilder;
use strum::IntoEnumIterator;

use crate::data::arrow::IntoPandasDataFrame;
use crate::data::prices::parse_float;
use crate::data::prices::parse_yyyymmdd;
use crate::model::currency::Currency;
use crate::model::valid_float::ValidFloat;

#[pyclass(module = "project.rust")]
pub struct RateData(PathBuf);

#[pymethods]
impl RateData {
    #[new]
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    #[pyo3(name = "read")]
    pub fn read_frame(&self, currency: Currency) -> anyhow::Result<Py<PyAny>> {
        Ok(self.read(currency)?.into_dataframe()?)
    }

    pub fn edge(&self) -> anyhow::Result<NaiveDate> {
        let mut edge = None;
        for currency in Currency::iter().filter(|c| *c != Currency::GBP) {
            let last = self.read(currency)?.keys().next_back().copied();
            edge = edge.max(last);
        }
        edge.ok_or_else(|| anyhow::anyhow!("no portara xrate data found"))
    }
}

impl RateData {
    pub fn read(
        &self,
        currency: Currency,
    ) -> anyhow::Result<BTreeMap<NaiveDate, ValidFloat>> {
        if currency == Currency::GBP {
            anyhow::bail!("no xrate for GBP");
        }
        let quote_pair = match currency {
            Currency::CAD => "IUSDCAD",
            Currency::JPY => "IUSDJPY",
            Currency::CHF => "IUSDCHF",
            Currency::USD => "IGBPUSD",
            Currency::AUD => "IAUDUSD",
            Currency::CNH => "IUSDCNH",
            Currency::SGD => "IUSDSGD",
            Currency::HKD => "IUSDHKD",
            Currency::EUR => "IEURUSD",
            Currency::KRW => "IUSDKRW",
            Currency::INR => "IUSDINR",
            Currency::MYR => "IUSDMYR",
            Currency::GBP => unreachable!(),
        };
        let quote_to_usd = self.read_pair(quote_pair)?;

        if currency == Currency::USD {
            return Ok(quote_to_usd
                .into_iter()
                .map(|(date, price)| (date, ValidFloat::from(1.0 / *price)))
                .collect());
        }

        let usd_to_gbp = self.read_pair("IGBPUSD")?;

        let mut rates = BTreeMap::new();
        for (date, quote_price) in quote_to_usd {
            let Some(&usd_price) = usd_to_gbp.get(&date) else {
                continue;
            };
            let rate = if quote_pair.starts_with("IUSD") {
                (1.0 / *usd_price) / *quote_price
            } else {
                (1.0 / *usd_price) * *quote_price
            };
            rates.insert(date, ValidFloat::from(rate));
        }
        Ok(rates)
    }

    fn read_pair(
        &self,
        pair: &str,
    ) -> anyhow::Result<BTreeMap<NaiveDate, ValidFloat>> {
        let path = self.0.join(pair).join(format!("{pair}.txt"));
        if !path.is_file() {
            anyhow::bail!("no portara rates file: {}", path.display());
        }
        let mut reader = ZeroCopyReaderBuilder::new()
            .has_headers(true)
            .from_reader(File::open(&path)?);
        let mut prices = BTreeMap::new();
        while let Some(row) = reader.read_byte_record()? {
            let date = parse_yyyymmdd(row.get(0).unwrap())?;
            let rate = parse_float(row.get(4).unwrap())?;
            if prices.insert(date, rate).is_some() {
                anyhow::bail!("duplicate date {date} in {}", path.display());
            }
        }
        if prices.is_empty() {
            anyhow::bail!("no rates in {}", path.display());
        }
        Ok(prices)
    }
}
