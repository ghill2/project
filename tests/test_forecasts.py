import numpy as np
import pandas as pd

from project.strategy.forecast import apply_forecast_scalar
from project.rust import InstrumentId

def test_apply_forecast_scalar():
    """
    assert forecasts are scaled to a pooled absolute average of 10 and capped at 20
    the scalar is pooled across instruments and shared
    CB starts a month late like a real instrument
    """
    rng = np.random.default_rng(7)
    n = 600
    index = pd.bdate_range("2019-01-02", periods=n)
    raw = {
        InstrumentId.FVS: pd.Series(rng.normal(0.0, 0.8, n), index=index),
        InstrumentId.CLA: pd.Series(rng.normal(0.0, 1.2, n), index=index),
        InstrumentId.CB: pd.Series(rng.normal(0.0, 0.5, n), index=index),
    }
    raw[InstrumentId.CB].iloc[:30] = np.nan

    scaled: dict[InstrumentId, pd.Series] = apply_forecast_scalar(raw)
    values: pd.Series = pd.concat(scaled.values())

    # the pooled absolute forecast centered on 10
    assert np.isclose(values.abs().mean(), 10.0, rtol=0.1)

    # nothing exceeds the cap of 20
    assert values.abs().max() <= 20.0
    assert (values.abs() == 20.0).any()

    # the scaling keeps the sign
    for iid, series in raw.items():
        defined = series.notna()
        assert (np.sign(scaled[iid][defined]) == np.sign(series[defined])).all()

    # an instrument that has not started is nan
    assert scaled[InstrumentId.CB].head(30).isna().all()
    assert int(scaled[InstrumentId.CB].iloc[30:].notna().sum()) == 570