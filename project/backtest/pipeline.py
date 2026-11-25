from pathlib import Path
import pandas as pd

from project.strategy.forecast import ForecastEngine
from project.strategy.forecast import Forecast
from project.strategy.position import PositionEngine
from project.strategy.position import PositionSizer
from project.strategy.portfolio import PortfolioEngine
from project.strategy.portfolio import Portfolio

from project.rust import Instrument
from project.rust import InstrumentId
from project.rust import Aggregator

def run_pipeline(
    data_path: Path,
    iids: set[InstrumentId],
    forecast: Forecast,
    sizer: PositionSizer,
    portfolio: Portfolio,
    capital: float = 1_000_000.0,
    write: Path | None = None,
):
    assert isinstance(data_path, Path)
    assert isinstance(iids, set)
    assert isinstance(forecast, Forecast)
    assert isinstance(sizer, PositionSizer)
    assert isinstance(portfolio, Portfolio)
    assert isinstance(capital, float)
    assert isinstance(write, Path | None)
    
    instrument_dfs: dict[str, pd.DataFrame] = {}
    
    for iid in iids:
        print(f"calculating {iid}")
        
        instrument = Instrument.get(iid)
        aggregator = Aggregator(instrument, data_path)
        
        df: pd.DataFrame = aggregator.run()
        df["forecast"] = ForecastEngine.calculate(forecast, df)
        df["strategy_position"] = PositionEngine.calculate(sizer, df)
        df["strategy_pnl"] = _calculate_pnl(
            df["held_month"],
            df["strategy_position"],
            df["adjusted_settle"],
            df["rate"],
            0.0,
            instrument.multiplier,
        )
        instrument_dfs[iid.as_str()] = df
    
    strategy_pnl_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs["strategy_pnl"] for iid in iids}
    ).dropna(how="all")
    portfolio_weights: pd.DataFrame = PortfolioEngine.calculate(portfolio, strategy_pnl_matrix)
    
    for iid in iids:
        instrument = Instrument.get(iid)
        df: pd.DataFrame = instrument_dfs[iid.as_str()]
        df["portfolio_weight"] = portfolio_weights[iid.as_str()].reindex(df.index)
        df["scaled_position"] = df["portfolio_weight"] * df["position"]
        df["instrument_pnl"]: pd.Series = _calculate_pnl(
            df["held_month"],
            df["scaled_position"],
            df["adjusted_settle"],
            df["rate"],
            instrument.commission,
            instrument.multiplier,
        )
    
    instrument_pnl_matrix = pd.DataFrame(
        {iid.as_str(): instrument_dfs["instrument_pnl"] for iid in iids}
    ).dropna(how="all")
    
    df = pd.DataFrame()
    df["portfolio_pnl"] = instrument_pnl_matrix.sum(axis=1, min_count=1).fillna(0.0)
    df["equity"] = capital + df["portfolio_pnl"].cumsum()
    df["returns"] = df["portfolio_pnl"] / capital
    portfolio = df
    
    if write is not None:
        store = dict[str, pd.DataFrame]
        store["portfolio"] = portfolio
        for iid, df in instrument_dfs.items():
            store[iid, df]
        store["portfolio_weights"] = portfolio_weights
        store["strategy_pnl_matrix"] = strategy_pnl_matrix
        store["instrument_pnl_matrix"] = instrument_pnl_matrix
        for name, df in store.items():
            df.to_csv(write / (name + ".csv"))
    
    
    
    
    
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
        roll = month != month.shift(1)
        trades = position.diff().abs()
        trades = trades.mask(
            roll,
            position.abs() + position.shift(1).abs().fillna(0.0),
        )
        pnl -= commission * trades * rates

    return pnl