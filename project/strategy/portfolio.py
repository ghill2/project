from functools import lru_cache
from pathlib import Path
import pandas as pd

from project.rust import Instrument
from project.rust import InstrumentId
from project.rust import Aggregator

from project.strategy.forecast import Forecast
from project.strategy.sizer import PositionSizer
from project.strategy.weighter import Weighter
from sysquant.estimators.forecast_scalar import forecast_scalar
from project.common import calculate_pnl
from project.common import calculate_trades
    
class Portfolio:
    def __init__(
        self,
        data_path: Path,
        instruments: set[Instrument],
        forecast: Forecast,
        sizer: PositionSizer,
        weighter: Weighter,
        capital: float,
        volatility_target: float,
    ) -> None:
        assert isinstance(data_path, Path)
        assert isinstance(instruments, set)
        assert isinstance(forecast, Forecast)
        assert isinstance(sizer, PositionSizer)
        assert isinstance(weighter, Weighter)
        assert isinstance(capital, float)
        assert isinstance(volatility_target, float)
        assert volatility_target >= 0.0 and volatility_target <= 1.0
        assert capital > 0.0
        self.instruments: dict[InstrumentId, Instrument] = {i.id: i for i in instruments}
        self.iids: list[InstrumentId] = sorted(
            (i.id for i in instruments), key=lambda iid: iid.as_str()
        )
        self.forecast = forecast
        self.sizer = sizer
        self.weighter = weighter
        self.data_path = data_path
        self.capital = capital
        self.volatility_target = volatility_target
    
    @lru_cache(maxsize=None)
    def aggregation(self, iid: InstrumentId) -> pd.DataFrame:
        aggregator = Aggregator(self.instruments[iid], self.data_path)
        return aggregator.run()
    
    @lru_cache(maxsize=None)
    def index(self, iid: InstrumentId) -> pd.DatetimeIndex:
        return self.aggregation(iid).index
    
    @lru_cache(maxsize=None)
    def raw_forecast(self, iid: InstrumentId) -> pd.Series:
        return self.forecast.calculate(self.aggregation(iid))
    
    @lru_cache(maxsize=None)
    def raw_forecast_matrix(self) -> pd.DataFrame:
        forecasts: dict[InstrumentId, pd.Series] = {}
        for iid in self.iids:
            forecasts[iid] = self.raw_forecast(iid)
        return pd.DataFrame(forecasts).dropna(how="all")
    
    @lru_cache(maxsize=None)
    def forecast_scalar(self, iid: InstrumentId) -> pd.Series:
        """
        calculate and apply the forecast scalar to normalise forecasts
        Rob Carver method: center the forecasts to an absolute value of 10 and cap outliers -+ 20
        """
        return self._forecast_scalar().reindex(self.index(iid))
    
    @lru_cache(maxsize=None)
    def _forecast_scalar(self) -> pd.Series:
        return forecast_scalar(self.raw_forecast_matrix())
    
    @lru_cache(maxsize=None)
    def scaled_forecast(self, iid: InstrumentId) -> pd.Series:
        return (self.raw_forecast(iid) * self.forecast_scalar(iid)).clip(-20.0, 20.0)
    
    @lru_cache(maxsize=None)
    def subsystem_position(self, iid: InstrumentId) -> pd.Series:
        return self.sizer.calculate(
            instrument=self.instruments[iid],
            aggregations=self.aggregation(iid),
            forecasts=self.scaled_forecast(iid),
        )
    
    @lru_cache(maxsize=None)
    def gross_subsystem_pnl(self, iid: InstrumentId) -> pd.Series:
        aggregations: pd.DataFrame = self.aggregation(iid)
        return calculate_pnl(
            month=aggregations["held_month"],
            position=self.subsystem_position(iid),
            adjusted_settle=aggregations["adjusted_settle"],
            rates=aggregations["rate"],
            multiplier=self.instruments[iid].multiplier,
        )
    
    @lru_cache(maxsize=None)
    def subsystem_pnl_matrix(self) -> pd.DataFrame:
        return pd.DataFrame(
            {iid.as_str(): self.gross_subsystem_pnl(iid) for iid in self.iids}
        ).dropna(how="all")
    
    @lru_cache(maxsize=None)
    def portfolio_weight(self, iid: InstrumentId) -> pd.DataFrame:
        return self._portfolio_weight()[iid.as_str()].reindex(self.index(iid))
    
    @lru_cache(maxsize=None)
    def _portfolio_weight(self) -> pd.DataFrame:
        return self.weighter.calculate(self.subsystem_pnl_matrix())
    
    @lru_cache(maxsize=None)
    def unrounded_position(self, iid: InstrumentId) -> pd.Series:
        return (
            self.portfolio_weight(iid)
            * self.subsystem_position(iid)
            * self.capital
            * self.volatility_target
            / (256.0**0.5) # root of business days in year
        )
    
    @lru_cache(maxsize=None)
    def rounded_position(self, iid: InstrumentId) -> pd.Series:
        return self.unrounded_position(iid).round()
    
    @lru_cache(maxsize=None)
    def trades(self, iid: InstrumentId) -> pd.Series:
        return calculate_trades(
            month=self.aggregation(iid)["held_month"],
            position=self.rounded_position(iid),
        )
    
    @lru_cache(maxsize=None)
    def costs(self, iid: InstrumentId) -> pd.Series:
        return (
            self.instruments[iid].commission
            * self.trades(iid)
            * self.aggregation(iid)["rate"]
        )
    
    @lru_cache(maxsize=None)
    def gross_instrument_pnl(self, iid: InstrumentId) -> pd.Series:
        aggregations: pd.DataFrame = self.aggregation(iid)
        return calculate_pnl(
            aggregations["held_month"],
            self.rounded_position(iid),
            aggregations["adjusted_settle"],
            aggregations["rate"],            
            self.instruments[iid].multiplier,
        )
        
    @lru_cache(maxsize=None)
    def net_instrument_pnl(self, iid: InstrumentId) -> pd.Series:
        return self.gross_instrument_pnl(iid) - self.costs(iid)
    
    @lru_cache(maxsize=None)
    def turnover(self, iid: InstrumentId) -> pd.Series:
        aggregations: pd.DataFrame = self.aggregation(iid)
        return (
            self.trades(iid)
            * aggregations["settle"]
            * self.instruments[iid].multiplier
            * aggregations["rate"]
        )
    
    @lru_cache(maxsize=None)
    def net_instrument_pnl_matrix(self) -> pd.DataFrame:
        return pd.DataFrame(
            {iid.as_str(): self.net_instrument_pnl(iid) for iid in self.iids}
        ).dropna(how="all")
        
    @lru_cache(maxsize=None)
    def cost_matrix(self) -> pd.DataFrame:
        return pd.DataFrame(
            {iid.as_str(): self.costs(iid) for iid in self.iids}
        ).dropna(how="all")
    
    @lru_cache(maxsize=None)
    def turnover_matrix(self) -> pd.DataFrame:
        return pd.DataFrame(
            {iid.as_str(): self.turnover(iid) for iid in self.iids}
        ).dropna(how="all")
    
    @lru_cache(maxsize=None)
    def results_dataframe(self, iid: InstrumentId) -> pd.DataFrame:
        df: pd.DataFrame = self.aggregation(iid)
        df["forecast"] = self.raw_forecast(iid)
        df["forecast_scalar"] = self.forecast_scalar(iid)
        df["scaled_forecast"] = self.scaled_forecast(iid)
        df["subsystem_position"] = self.subsystem_position(iid)
        df["gross_subsystem_pnl"] = self.gross_subsystem_pnl(iid)
        df["portfolio_weight"] = self.portfolio_weight(iid)
        df["unrounded_position"] = self.unrounded_position(iid)
        df["trades"] = self.trades(iid)
        df["costs"] = self.costs(iid)
        df["net_instrument_pnl"] = self.net_instrument_pnl(iid)
        df["turnover"] = self.turnover(iid)
        return df
    
    def export(self, dir: Path) -> None:
        dir.mkdir(parents=True, exist_ok=True)
        
        events = pd.concat(
            [self.aggregation(iid).reset_index() for iid in self.iids],
            ignore_index=True,
        )
        events.to_parquet(dir / "events.parquet")
        
        for iid in self.iids:
            results: pd.DataFrame = self.results_dataframe(iid)
            results.to_csv(dir / f"{iid}.csv")
        
        self.turnover_matrix().to_csv(dir / "turnover_matrix.csv")
        self.cost_matrix().to_csv(dir / "cost_matrix.csv")
        self.net_instrument_pnl_matrix().to_csv(dir / "net_instrument_pnl_matrix.csv")
        self.subsystem_pnl_matrix().to_csv(dir / "subsystem_pnl_matrix.csv")
        self.raw_forecast_matrix().to_csv(dir / "raw_forecast_matrix.csv")