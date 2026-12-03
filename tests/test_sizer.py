import numpy as np
import pandas as pd
from pandas.testing import assert_series_equal

from project.rust import Instrument
from project.rust import InstrumentId
from project.strategy.sizer import BasicSizer
from project.strategy.sizer import VolatilitySizer


def test_volatility_sizer():
    """
    assert positions are inversely scaled to value volatility
    a seeded random walk builds one calm and one choppy price series
    numpy is the standard tool for synthetic price data
    the pysystemtrade vol estimator resamples to business days
    so the frame needs a DatetimeIndex
    the value volatility scales with the instrument multiplier, FVS is 100
    """
    rng = np.random.default_rng(7)
    n = 300
    index = pd.bdate_range("2024-01-02", periods=n)
    calm = pd.Series(100.0 + rng.normal(0.0, 0.2, n).cumsum(), index=index)
    choppy = pd.Series(100.0 + rng.normal(0.0, 1.0, n).cumsum(), index=index)

    def frame(price) -> pd.DataFrame:
        return pd.DataFrame({"adjusted_settle": price, "rate": 1.5}, index=index)

    instrument = Instrument.get(InstrumentId.FVS)
    sizer = VolatilitySizer()

    calm_position: pd.Series = sizer.calculate(
        instrument,
        frame(calm),
        pd.Series(10.0, index=index),
    )
    choppy_position: pd.Series = sizer.calculate(
        instrument,
        frame(choppy),
        pd.Series(10.0, index=index),
    )

    # a positive forecast sizes a long position
    assert (calm_position.tail(100) > 0.0).all()

    # calm positions are much larger than choppy positions
    # less volatility = larger positions
    # large volatility = smaller positions
    assert calm_position.mean() == 0.035606354518782836
    assert choppy_position.mean() == 0.007168678543565813

    # before the volatility warms up the sizer is 0, not NaN or inf
    assert (calm_position.head(3) == 0.0).all()
    assert np.isfinite(calm_position).all()

    # the sign follows the forecast
    negative: pd.Series = sizer.calculate(
        instrument,
        frame(calm),
        pd.Series(-10.0, index=index),
    )
    assert (negative.tail(100) < 0.0).all()


def test_basic_sizer():
    """
    assert positions are a scalar multiple of the forecast
    """
    index = pd.bdate_range("2024-01-02", periods=5)
    forecasts = pd.Series([10.0, -10.0, 20.0, 0.0, 5.0], index=index)
    frame = pd.DataFrame({"adjusted_settle": 100.0, "rate": 1.0}, index=index)
    instrument = Instrument.get(InstrumentId.FVS)

    positions: pd.Series = BasicSizer(scalar=2.0).calculate(
        instrument,
        frame,
        forecasts,
    )

    assert_series_equal(positions, forecasts / 10.0 * 2.0)
