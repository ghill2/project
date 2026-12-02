import pandas as pd
from sysquant.estimators.vol import robust_daily_vol_given_price
from project.rust import Instrument

class PositionSizer:
    def _calculate(self, df: pd.DataFrame) -> pd.Series:
        raise NotImplementedError


class VolatilitySizer(PositionSizer):
    def __init__(
        self,
        vol_span: int = 35,
    ):
        assert isinstance(vol_span, int)
        self.vol_span = vol_span
    
    def calculate(
        self,
        instrument: Instrument,
        aggregations: pd.DataFrame,
        forecasts: pd.Series,
    ) -> pd.Series:
        assert isinstance(instrument, Instrument)
        assert isinstance(aggregations, pd.DataFrame)
        assert isinstance(forecasts, pd.Series)
        assert len(aggregations) == len(forecasts)
        positions: pd.Series = self._calculate(instrument, aggregations, forecasts)
        assert isinstance(positions, pd.Series)
        assert positions.index.equals(aggregations.index)
        assert positions.notna().all()
        return positions.rename("position")
        
    def _calculate(
        self,
        instrument: Instrument,
        aggregations: pd.DataFrame,
        forecasts: pd.Series,
    ) -> pd.Series:
        # pysystemtrade uses robust volatility of daily price changes
        price_vol: pd.Series = robust_daily_vol_given_price(
            aggregations["adjusted_settle"],
            days=self.vol_span
        ).reindex(aggregations.index)
        value_vol: pd.Series = price_vol * instrument.multiplier * aggregations["rate"]
        position: pd.Series = forecasts / 10.0 / value_vol
        return position.replace([float("inf"), -float("inf")], 0.0).fillna(0.0)
    
class BasicSizer(PositionSizer):
    def __init__(
        self,
        scalar: float,
    ):
        assert isinstance(scalar, float)
        self.scalar = scalar
        
    def calculate(
        self,
        instrument: Instrument,
        aggregations: pd.DataFrame,
        forecasts: pd.Series,
    ) -> pd.Series:
        return (forecasts / 10.0 * self.scalar)