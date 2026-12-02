use chrono::NaiveDate;

use project::data::rates::RateData;
use project::model::currency::Currency;

#[test]
fn test_rate_conversions_to_unified_format() -> anyhow::Result<()> {
    /*
    checks the conversions from the raw daily cross rate daily into
    the unified form is GBP per unit of quote currency

    the test checks conversions are correct for one date
    IGBPUSD 1.3264, IEURUSD 1.133, IUSDCAD 1.4233
    */
    let data = project::common::data_dir();
    assert!(
        data.is_dir(),
        "portara tree not found at {}",
        data.display()
    );

    let date = NaiveDate::from_ymd_opt(2026, 9, 30).unwrap();
    let rate_data = RateData::new(data);

    // GBP is the base currency, there is no rate for it
    assert!(rate_data.rates(Currency::GBP).is_err());

    // USD inverts IGBPUSD: one GBP = 1.3264 USD
    let usd = rate_data.rates(Currency::USD)?;
    assert_eq!(usd.get(&date), Some(&0.7539203860072377.into()));

    // EUR multiplies the pair: (1 / 1.3264) * 1.133
    let eur = rate_data.rates(Currency::EUR)?;
    assert_eq!(eur.get(&date), Some(&0.8541917973462003.into()));

    // CAD divides the pair: (1 / 1.3264) / 1.4233
    let cad = rate_data.rates(Currency::CAD)?;
    assert_eq!(cad.get(&date), Some(&0.529698858994757.into()));

    // every currency is read out to the same last date
    let edge = NaiveDate::from_ymd_opt(2026, 10, 27).unwrap();
    assert_eq!(rate_data.edge()?, edge);

    Ok(())
}
