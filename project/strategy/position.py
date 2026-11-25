import pandas as pd


class PositionSizer:
    def __init__(self, params: dict | None = None):
        self.params = dict(params or {})

    def calculate(self, df: pd.DataFrame) -> pd.Series:
        raise NotImplementedError


class BasicSizer(PositionSizer):
    def calculate(self, df: pd.DataFrame) -> pd.Series:        
        forecast: pd.Series = df["forecast"]
        scale = float(self.params.get("scale", 1.0))
        return (forecast / 10.0 * scale)
    
    
class PositionEngine:
    def calculate(sizer: PositionSizer, df: pd.DataFrame) -> pd.Series:
        assert isinstance(sizer, PositionSizer)
        assert isinstance(df, pd.DataFrame)
        assert "forecast" in df.columns
        results: pd.Series = sizer.calculate(df)
        assert isinstance(results, pd.Series)
        assert results.index.equals(df.index)
        return results.rename("position")