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
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_arrow::PyTable;

use crate::data::aggregator::AggregationEvent;

pub trait IntoRecordBatch {
    fn into_record_batch(self) -> anyhow::Result<RecordBatch>;
}

impl IntoRecordBatch for Vec<AggregationEvent> {
    fn into_record_batch(self) -> anyhow::Result<RecordBatch> {
        let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).expect("unix epoch");

        let dates: TimestampNanosecondArray = self
            .iter()
            .map(|e| {
                Some((e.date - epoch).num_days() as i64 * 86_400_000_000_000)
            })
            .collect();
        let instrument_ids: StringArray = self
            .iter()
            .map(|e| Some(e.instrument_id.to_string()))
            .collect();
        let held_months: StringArray = self
            .iter()
            .map(|e| Some(e.held_month.to_string()))
            .collect();
        let rates: Float64Array = self.iter().map(|e| *e.rate).collect();
        let settles: Float64Array = self.iter().map(|e| *e.settle).collect();
        let adjusted: Float64Array =
            self.iter().map(|e| *e.adjusted_settle).collect();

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
                Arc::new(dates),
                Arc::new(instrument_ids),
                Arc::new(held_months),
                Arc::new(rates),
                Arc::new(settles),
                Arc::new(adjusted),
            ],
        )?)
    }
}

pub trait IntoPandasDataFrame {
    fn into_dataframe(self) -> anyhow::Result<Py<PyAny>>;
}

impl IntoPandasDataFrame for RecordBatch {
    fn into_dataframe(self) -> anyhow::Result<Py<PyAny>> {
        assert_sorted_unique(&self)?;

        Python::attach(|py| {
            let table = PyTable::try_new(vec![self.clone()], self.schema())?
                .into_pyarrow(py)?;

            let arrow_dtype = py.import("pandas")?.getattr("ArrowDtype")?;
            let args = PyDict::new(py);
            args.set_item("types_mapper", arrow_dtype)?;
            let frame = table.call_method("to_pandas", (), Some(&args))?;

            Ok(frame.call_method1("set_index", ("date",))?.unbind())
        })
    }
}

impl<T> IntoPandasDataFrame for Vec<T>
where
    Vec<T>: IntoRecordBatch,
{
    fn into_dataframe(self) -> anyhow::Result<Py<PyAny>> {
        self.into_record_batch()?.into_dataframe()
    }
}

fn assert_sorted_unique(batch: &RecordBatch) -> anyhow::Result<()> {
    let column = batch
        .column_by_name("date")
        .ok_or_else(|| anyhow::anyhow!("no date column"))?;
    let dates = column
        .as_any()
        .downcast_ref::<TimestampNanosecondArray>()
        .ok_or_else(|| anyhow::anyhow!("date column is not ns timestamp"))?;
    for pair in dates.values().windows(2) {
        if pair[0] >= pair[1] {
            anyhow::bail!("date column is not strictly increasing");
        }
    }
    Ok(())
}
