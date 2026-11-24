import pandas as pd

class Forecast:
    def __init__(self, params: dict | None = None):
        self.params = dict(params or {})

    def calculate(self, frame: pd.DataFrame) -> pd.Series:
        raise NotImplementedError
    
class Momentum(Forecast):
    def calculate(self, frame: pd.DataFrame) -> pd.Series:
        price: pd.Series = frame["adjusted_settle"]
        
        fast_span = int(self.params.get("fast", 32))
        fast = price.ewm(span=fast_span).mean()
        
        slow_span = int(self.params.get("slow", 128))
        slow = price.ewm(span=slow_span).mean()
        
        vol_span = int(self.params.get("vol_span", 64))
        volatility = price.diff().ewm(span=vol_span).std()
        return (fast - slow) / volatility


class MeanReversion(Forecast):
    def calculate(self, frame: pd.DataFrame) -> pd.Series:
        price: pd.Series = frame["adjusted_settle"]
        
        span: int = int(self.params.get("span", 32))
        mean = price.ewm(span=span).mean()
        
        vol_span: int = int(self.params.get("vol_span", 64))
        volatility = price.diff().ewm(span=vol_span).std()
        return -(price - mean) / volatility
    
class ForecastEngine:
    def calculate(forecast: Forecast, df: pd.DataFrame) -> pd.Series:
        assert isinstance(forecast, Forecast)
        assert isinstance(df, pd.DataFrame)
        forecasts: pd.Series = forecast.calculate(df)
        assert isinstance(forecasts, pd.Series)
        assert forecasts.index.equals(df.index)
        return forecasts.rename("forecast")