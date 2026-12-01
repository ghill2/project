import numpy as np
import pandas as pd
from project.strategy.position import VolatilitySizer

def test_volatility_sizer():
    """
    assert positions are inversely scaled to value volatility
    a seeded random walk builds one calm and one choppy price series
    numpy is the standard tool for synthetic price data
    the pysystemtrade vol estimator resamples to business days
    so the frame needs a DatetimeIndex
    """
    rng = np.random.default_rng(7)
    n = 300
    index = pd.bdate_range("2024-01-02", periods=n)
    calm = pd.Series(100.0 + rng.normal(0.0, 0.2, n).cumsum(), index=index)
    choppy = pd.Series(100.0 + rng.normal(0.0, 1.0, n).cumsum(), index=index)

    def frame(price, forecast) -> pd.DataFrame:
        return pd.DataFrame(
            {
                "adjusted_settle": price,
                "multiplier": 10.0,
                "rate": 1.5,
                "forecast": forecast,
            }
        )

    sizer = VolatilitySizer()

    calm_position: pd.Series = sizer.calculate(frame(calm, 10.0))
    choppy_position: pd.Series = sizer.calculate(frame(choppy, 10.0))

    # a positive forecast sizes a long position
    assert (calm_position.tail(100) > 0.0).all()

    # calm positions are much larger than choppy positions
    # less volatility = larger positions
    # large volatility = smaller positions
    assert calm_position.mean() == 0.35606354518782835
    assert choppy_position.mean() == 0.07168678543565814

    # before the volatility warms up the sizer is 0, not NaN or inf
    assert (calm_position.head(3) == 0.0).all()
    assert np.isfinite(calm_position).all()

    # the sign follows the forecast
    negative: pd.Series = sizer.calculate(frame(calm, -10.0))
    assert (negative.tail(100) < 0.0).all()