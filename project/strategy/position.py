import pandas as pd
from sysquant.estimators.vol import robust_daily_vol_given_price


class PositionSizer:
    def calculate(self, df: pd.DataFrame) -> pd.Series:
        raise NotImplementedError


class VolatilitySizer(PositionSizer):
    def __init__(
        self,
        vol_span: int = 35,
    ):
        assert isinstance(vol_span, int)
        self.vol_span = vol_span
        
    def calculate(self, df: pd.DataFrame) -> pd.Series:
        # pysystemtrade uses robust volatility of daily price changes
        price_vol: pd.Series = robust_daily_vol_given_price(
            df["adjusted_settle"],
            days=self.vol_span
        ).reindex(df.index)
        value_vol: pd.Series = price_vol * df["multiplier"] * df["rate"]
        position: pd.Series = df["forecast"] / 10.0 / value_vol
        return position.replace([float("inf"), -float("inf")], 0.0).fillna(0.0)
    
class BasicSizer(PositionSizer):
    def __init__(
        self,
        scalar: float,
    ):
        assert isinstance(scalar, float)
        self.scalar = scalar
        
    def calculate(self, df: pd.DataFrame) -> pd.Series:        
        return (df["forecast"] / 10.0 * self.scalar)
    
class PositionEngine:
    def calculate(sizer: PositionSizer, df: pd.DataFrame) -> pd.Series:
        assert isinstance(sizer, PositionSizer)
        assert isinstance(df, pd.DataFrame)
        assert "forecast" in df.columns
        positions: pd.Series = sizer.calculate(df)
        assert isinstance(positions, pd.Series)
        assert positions.index.equals(df.index)
        assert positions.notna().all()
        return positions.rename("position")
