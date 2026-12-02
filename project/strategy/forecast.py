import pandas as pd
from sysquant.estimators.forecast_scalar import forecast_scalar

from project.rust import InstrumentId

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

def calculate_forecast(forecast: Forecast, df: pd.DataFrame) -> pd.Series:
    assert isinstance(forecast, Forecast)
    assert isinstance(df, pd.DataFrame)
    forecasts: pd.Series = forecast.calculate(df)
    assert isinstance(forecasts, pd.Series)
    assert forecasts.index.equals(df.index)
    return forecasts.rename("forecast")
    
def apply_forecast_scalar(forecasts: dict[InstrumentId, pd.Series]) -> dict[InstrumentId, pd.Series]:
    """
    calculate and apply the forecast scalar to normalise forecasts
    Rob Carver method: center the forecasts to an absolute value of 10 and cap outliers -+ 20
    """
    forecasts_matrix = pd.DataFrame(forecasts).dropna(how="all")
    scalar: pd.Series = forecast_scalar(forecasts_matrix)
    results: dict[InstrumentId, pd.Series] = {}
    for iid, series in forecasts.items():
        results[iid] = (series * scalar).clip(-20.0, 20.0) # apply the forecast scalar to the forecasts
    return results