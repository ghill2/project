use std::collections::BTreeMap;
use std::sync::Arc;

use arrow_array::Array;
use arrow_array::Float64Array;
use arrow_array::RecordBatch;
use arrow_array::StringArray;
use arrow_array::TimestampNanosecondArray;
use arrow_schema::DataType;
use arrow_schema::Field;
use arrow_schema::Schema;
use arrow_schema::TimeUnit;
use chrono::NaiveDate;
use chrono::NaiveTime;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_arrow::PyTable;

use crate::data::aggregator::AggregationEvent;
use crate::data::prices::Price;
use crate::model::valid_float::ValidFloat;

fn ns_timestamps(
    dates: impl IntoIterator<Item = NaiveDate>,
) -> TimestampNanosecondArray {
    dates
        .into_iter()
        .map(|date| {
            Some(
                date.and_time(NaiveTime::MIN)
                    .and_utc()
                    .timestamp_nanos_opt()
                    .expect("date outside timestamp[ns] range"),
            )
        })
        .collect()
}

fn utf8s(values: impl Iterator<Item = String>) -> StringArray {
    values.map(Some).collect()
}

fn f64s(values: impl Iterator<Item = f64>) -> Float64Array {
    values.map(Some).collect()
}

pub trait IntoRecordBatch {
    fn into_record_batch(self) -> anyhow::Result<RecordBatch>;
}

impl IntoRecordBatch for Vec<AggregationEvent> {
    fn into_record_batch(self) -> anyhow::Result<RecordBatch> {
        let schema = Arc::new(Schema::new(vec![
            Field::new(
                "date",
                DataType::Timestamp(TimeUnit::Nanosecond, None),
                false,
            ),
            Field::new("instrument_id", DataType::Utf8, false),
            Field::new("held_month", DataType::Utf8, false),
            Field::new("rate", DataType::Float64, false),
            Field::new("settle", DataType::Float64, false),
            Field::new("adjusted_settle", DataType::Float64, false),
        ]));

        Ok(RecordBatch::try_new(
            schema,
            vec![
                Arc::new(ns_timestamps(self.iter().map(|event| event.date))),
                Arc::new(utf8s(
                    self.iter().map(|event| event.instrument_id.to_string()),
                )),
                Arc::new(utf8s(
                    self.iter().map(|event| event.held_month.to_string()),
                )),
                Arc::new(f64s(self.iter().map(|event| *event.rate))),
                Arc::new(f64s(self.iter().map(|event| *event.settle))),
                Arc::new(f64s(self.iter().map(|event| *event.adjusted_settle))),
            ],
        )?)
    }
}

impl IntoRecordBatch for Vec<Price> {
    fn into_record_batch(self) -> anyhow::Result<RecordBatch> {
        let schema = Arc::new(Schema::new(vec![
            Field::new(
                "date",
                DataType::Timestamp(TimeUnit::Nanosecond, None),
                false,
            ),
            Field::new("instrument_id", DataType::Utf8, false),
            Field::new("month", DataType::Utf8, false),
            Field::new("settle", DataType::Float64, false),
            Field::new("volume", DataType::Float64, false),
        ]));

        Ok(RecordBatch::try_new(
            schema,
            vec![
                Arc::new(ns_timestamps(self.iter().map(|price| price.date))),
                Arc::new(utf8s(
                    self.iter().map(|price| price.instrument_id.to_string()),
                )),
                Arc::new(utf8s(
                    self.iter().map(|price| price.month.to_string()),
                )),
                Arc::new(f64s(self.iter().map(|price| *price.settle))),
                Arc::new(f64s(self.iter().map(|price| *price.volume))),
            ],
        )?)
    }
}

impl IntoRecordBatch for BTreeMap<NaiveDate, ValidFloat> {
    fn into_record_batch(self) -> anyhow::Result<RecordBatch> {
        let schema = Arc::new(Schema::new(vec![
            Field::new(
                "date",
                DataType::Timestamp(TimeUnit::Nanosecond, None),
                false,
            ),
            Field::new("rate", DataType::Float64, false),
        ]));

        Ok(RecordBatch::try_new(
            schema,
            vec![
                Arc::new(ns_timestamps(self.keys().copied())),
                Arc::new(f64s(self.values().map(ValidFloat::as_f64))),
            ],
        )?)
    }
}

pub trait IntoPandasDataFrame {
    fn into_dataframe(self) -> anyhow::Result<Py<PyAny>>;
}

impl IntoPandasDataFrame for RecordBatch {
    fn into_dataframe(self) -> anyhow::Result<Py<PyAny>> {
        assert_sorted(&self)?;
        Python::attach(|py| {
            let frame = to_pandas_frame(&self, py)?;
            Ok(frame.call_method1("set_index", ("date",))?.unbind())
        })
    }
}

fn to_pandas_frame<'py>(
    batch: &RecordBatch,
    py: Python<'py>,
) -> anyhow::Result<Bound<'py, PyAny>> {
    let table = PyTable::try_new(vec![batch.clone()], batch.schema())?
        .into_pyarrow(py)?;
    let arrow_dtype = py.import("pandas")?.getattr("ArrowDtype")?;
    let args = PyDict::new(py);
    args.set_item("types_mapper", arrow_dtype)?;
    Ok(table.call_method("to_pandas", (), Some(&args))?)
}

impl<T> IntoPandasDataFrame for T
where
    T: IntoRecordBatch,
{
    fn into_dataframe(self) -> anyhow::Result<Py<PyAny>> {
        self.into_record_batch()?.into_dataframe()
    }
}

fn assert_sorted(batch: &RecordBatch) -> anyhow::Result<()> {
    let column = batch
        .column_by_name("date")
        .ok_or_else(|| anyhow::anyhow!("no date column"))?;
    let dates = column
        .as_any()
        .downcast_ref::<TimestampNanosecondArray>()
        .ok_or_else(|| anyhow::anyhow!("date column is not ns timestamp"))?;
    for pair in dates.values().windows(2) {
        if pair[0] > pair[1] {
            anyhow::bail!("date column is not sorted");
        }
    }
    Ok(())
}
