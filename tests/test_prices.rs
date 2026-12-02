use std::collections::BTreeSet;

use chrono::NaiveDate;

use project::common::data_dir;
use project::data::prices::PriceData;
use project::model::instrument::Instrument;
use project::model::instrument_id::InstrumentId;
use project::model::letter_month::LetterMonth;

#[test]
fn test_price_data() -> anyhow::Result<()> {
    let instrument = Instrument::get(InstrumentId::FVS)?;
    let price_data = PriceData::new(data_dir());

    let date = NaiveDate::from_ymd_opt(2026, 9, 30).unwrap();
    let prices = price_data.read(InstrumentId::FVS)?;
    let price = prices
        .get(&"2027H".into())
        .expect("2027H priced")
        .get(&date)
        .expect("a row on the pinned date");
    assert_eq!(price.date, date);
    assert_eq!(price.instrument_id, InstrumentId::FVS);
    assert_eq!(price.month, "2027H".into());
    assert_eq!(price.settle, 19.8.into());
    assert_eq!(price.volume, 27.0.into());

    // every file in the directory is a priced month, 214 of them
    let priced = price_data.priced_months(InstrumentId::FVS)?;
    assert_eq!(priced.len(), 214);

    // the roll cycle holds every priced month from the start month on
    let cycle = price_data.roll_cycle(
        InstrumentId::FVS,
        instrument.start_month,
        instrument.hold_cycle.clone(),
    )?;
    assert!(!cycle.0.contains(&"2011Z".into())); // 2011Z is priced but before the start month

    // a hold cycle of H and M only keeps the march and june contracts
    let hold_cycle = BTreeSet::from([LetterMonth::H, LetterMonth::M]);
    let seasonal = price_data.roll_cycle(
        InstrumentId::FVS,
        instrument.start_month,
        hold_cycle,
    )?;
    assert!(seasonal.0.contains(&"2026H".into()));
    assert!(!seasonal.0.contains(&"2026J".into())); // 2026J is priced but not in the hold cycle
    assert_eq!(seasonal.next(&"2026H".into()), Some("2026M".into()));

    Ok(())
}
