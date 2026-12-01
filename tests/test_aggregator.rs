use chrono::NaiveDate;

use project::data::aggregator::Aggregator;
use project::model::instrument::Instrument;
use project::model::instrument_id::InstrumentId;

#[test]
fn roll_emits_held_before_and_forward_after() -> anyhow::Result<()> {
    let data = project::common::data_dir();
    assert!(
        data.is_dir(),
        "portara tree not found at {}",
        data.display()
    );

    let instrument =
        Instrument::get(InstrumentId::FVS).expect("FVS in the table");
    let mut aggregator = Aggregator::load(instrument, data)?;
    let events = aggregator.run_events()?;

    // 2027H -> 2027J on 2026-10-01
    let before = &events[3693];
    let roll = &events[3693 + 1];
    let after = &events[3693 + 2];

    // assertion values
    let held_month = "2027H".into();
    let forward_month = "2027J".into();
    let held_settle = 19.8.into();
    let roll_settle = 22.05.into();
    let after_settle = 22.3.into();
    let differential = 1.9000000000000021.into();
    let before_rate = 0.8541917973462003.into();
    let roll_rate = 0.8520539639229955.into();
    let after_rate = 0.8498602824560079.into();
    let before_day = NaiveDate::from_ymd_opt(2026, 9, 30).unwrap();
    let roll_day = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
    let after_day = NaiveDate::from_ymd_opt(2026, 10, 2).unwrap();

    // the day before the roll, still the held contract at its raw settle
    assert_eq!(before.date, before_day);
    assert_eq!(before.instrument_id, InstrumentId::FVS);
    assert_eq!(before.held_month, held_month);
    assert_eq!(before.rate, before_rate);
    assert_eq!(before.settle, held_settle);
    assert_eq!(before.adjusted_settle, held_settle + differential);

    // the day of the roll
    assert_eq!(roll.date, roll_day);
    assert_eq!(roll.instrument_id, InstrumentId::FVS);
    assert_eq!(roll.held_month, forward_month);
    assert_eq!(roll.rate, roll_rate);
    assert_eq!(roll.settle, roll_settle);
    assert_eq!(roll.adjusted_settle, roll_settle);

    // the day after the roll, the forward contract is held
    assert_eq!(after.date, after_day);
    assert_eq!(after.instrument_id, InstrumentId::FVS);
    assert_eq!(after.held_month, forward_month);
    assert_eq!(after.rate, after_rate);
    assert_eq!(after.settle, after_settle);
    assert_eq!(after.adjusted_settle, after_settle);

    Ok(())
}
