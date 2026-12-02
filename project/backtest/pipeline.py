import json
import pandas as pd

from typing import Any
from pathlib import Path

from project.strategy.forecast import ForecastEngine
from project.strategy.forecast import Forecast
from project.strategy.position import PositionEngine
from project.strategy.position import PositionSizer
from project.strategy.portfolio import PortfolioEngine
from project.strategy.portfolio import Portfolio
from project.strategy.stats import portfolio_stats

from sysquant.estimators.forecast_scalar import forecast_scalar
from syscore.dateutils import ROOT_BDAYS_INYEAR

from project.rust import Instrument
from project.rust import InstrumentId
from project.rust import Aggregator

def run_pipeline(
    data_path: Path,
    iids: set[InstrumentId],
    forecast: Forecast,
    sizer: PositionSizer,
    portfolio: Portfolio,
    write: Path,
    vol_target: float = 0.30,
    capital: float = 50_000_000.0,
):
    assert isinstance(data_path, Path)
    assert isinstance(iids, set)
    assert isinstance(forecast, Forecast)
    assert isinstance(sizer, PositionSizer)
    assert isinstance(portfolio, Portfolio)
    assert isinstance(write, Path)
    assert isinstance(vol_target, float)
    assert isinstance(capital, float)
    assert vol_target >= 0.0 and vol_target <= 1.0
    
    instrument_dfs: dict[str, pd.DataFrame] = {}
    
    # process the aggregators for every instrument
    for iid in iids:
        print(f"processing {type(Aggregator).__name__} {iid}...")
        instrument = Instrument.get(iid)
        aggregator = Aggregator(instrument, data_path)
        df: pd.DataFrame = aggregator.run()
        instrument_dfs[iid.as_str()] = df
    
    # calculate the forecast for every instrument
    for iid in iids:    
        print(f"forecasting {iid}...")
        instrument = Instrument.get(iid)
        df = instrument_dfs[iid.as_str()]
        df["multiplier"] = instrument.multiplier
        df["commission"] = instrument.commission
        df["forecast"] = ForecastEngine.calculate(forecast, df)
    
    # calculate and apply the forecast scalar to normalise forecasts
    # Rob Carver method: center the forecasts to an absolute value of 10 and cap outliers -+ 20
    forecasts_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs[iid.as_str()]["forecast"] for iid in iids}
    ).dropna(how="all")
    scalar: pd.Series = forecast_scalar(forecasts_matrix)
    for iid in iids:
        df: pd.DataFrame = instrument_dfs[iid.as_str()]
        # apply the forecast scalar to the forecasts
        df["forecast"] = (df["forecast"] * scalar).clip(-20.0, 20.0)
    
    # calculate the position size of every instrument based on the instrument's volatility
    for iid in iids:
        instrument = Instrument.get(iid)
        df: pd.DataFrame = instrument_dfs[iid.as_str()]
        
        # calculate the position size
        df["strategy_position"] = PositionEngine.calculate(sizer, df)
        
        # calculate the pnl of the strategy (Rob Carver calls this subsystem position)
        df["strategy_pnl"] = _calculate_pnl(
            df["held_month"],
            df["strategy_position"],
            df["adjusted_settle"],
            df["rate"],
            0.0,
            instrument.multiplier,
        )
    
    # construct the portfolio weighting
    strategy_pnl_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs[iid.as_str()]["strategy_pnl"] for iid in iids}
    ).dropna(how="all")
    portfolio_weights: pd.DataFrame = PortfolioEngine.calculate(portfolio, strategy_pnl_matrix)
    
    # calculate the target position of all instruments
    for iid in iids:
        instrument = Instrument.get(iid)
        df: pd.DataFrame = instrument_dfs[iid.as_str()]
        
        df["portfolio_weight"] = portfolio_weights[iid.as_str()].reindex(df.index)
        
        # apply the instruments portfolio weight to its strategy position
        df["weighted_position"] = df["portfolio_weight"] * df["strategy_position"]
        
        # daily cash vol target, annual capital target divided by sqrt(256)
        df["target_position"] = df["weighted_position"] * capital * vol_target / ROOT_BDAYS_INYEAR
        
        # round to whole contracts
        df["position"] = df["target_position"].round()
    
    # calculate accounting per instrument
    for iid in iids:    
        instrument = Instrument.get(iid)
        df: pd.DataFrame = instrument_dfs[iid.as_str()]
        
        df["trades"] = _calculate_trades(
            df["held_month"],
            df["position"],
        )
        df["costs"] = instrument.commission * df["trades"] * df["rate"]
        df["instrument_pnl"]: pd.Series = _calculate_pnl(
            df["held_month"],
            df["position"],
            df["adjusted_settle"],
            df["rate"],
            instrument.commission,
            instrument.multiplier,
        )
        
        df["turnover"] = df["trades"] * df["settle"] * df["multiplier"] * df["rate"]
    
    # construct the portfolio dataframe
    instrument_pnl_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs[iid.as_str()]["instrument_pnl"] for iid in iids}
    ).dropna(how="all")
    costs_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs[iid.as_str()]["costs"] for iid in iids}
    ).dropna(how="all")
    turnover_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs[iid.as_str()]["turnover"] for iid in iids}
    ).dropna(how="all")
    
    portfolio = df = pd.DataFrame()
    df["pnl"] = instrument_pnl_matrix.sum(axis=1, min_count=1).fillna(0.0)
    df["costs"] = costs_matrix.sum(axis=1, min_count=1).fillna(0.0)
    df["turnover"] = turnover_matrix.sum(axis=1, min_count=1).fillna(0.0)
    df["equity"] = capital + df["pnl"].cumsum()
    df["returns"] = df["pnl"] / capital
    df["cumulative_turnover"] = df["turnover"].cumsum()
    df["high_water_mark"] = df["equity"].cummax()
    df["drawdown_pct"] = df["equity"] / df["high_water_mark"] - 1
    
    # construct the statistics
    stats: dict[str, float] = portfolio_stats(portfolio)
    stats["turnover"] = portfolio["turnover"].sum()
    stats["costs"] = portfolio["costs"].sum()
    stats["start_equity"] = capital
    stats["end_equity"] = portfolio["equity"].iloc[-1]
    stats["vol_target"] = vol_target
    stats["instrument_ids"] = [str(iid) for iid in iids]
    
    # write the data for the run
    write.mkdir(parents=True, exist_ok=True)
    events = pd.concat(
        [df.reset_index() for df in instrument_dfs.values()],
        ignore_index=True,
    )
    events.to_parquet(write / "events.parquet")
    portfolio.to_parquet(write / "portfolio.parquet")
    portfolio_weights.to_parquet(write / "weights.parquet")
    with open(write / "stats.json", "w") as f:
        json.dump(stats, f, indent=4, default=str)
    return stats

def _calculate_trades(
    month: pd.Series,
    position: pd.Series,
) -> pd.Series:
    roll = month != month.shift(1)
    trades = position.diff().abs()
    return trades.mask(
        roll,
        position.abs() + position.shift(1).abs().fillna(0.0),
    )

    
def _calculate_pnl(
    month: pd.Series,
    position: pd.Series,
    adjusted_settle: pd.Series,
    rates: pd.Series,
    commission: float,
    multiplier: float,
) -> pd.Series:
    assert isinstance(month, pd.Series)
    assert isinstance(position, pd.Series)
    assert isinstance(adjusted_settle, pd.Series)
    assert isinstance(rates, pd.Series)
    assert isinstance(commission, float)
    assert isinstance(multiplier, float)
    assert commission >= 0.0
    assert multiplier >= 0.0
    
    pnl: pd.Series = (
        position.shift(1)
        * adjusted_settle.diff()
        * multiplier
        * rates
    )
    
    if commission > 0.0:
        pnl -= commission * _calculate_trades(month, position) * rates

    return pnl
