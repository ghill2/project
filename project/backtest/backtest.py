import json
import pandas as pd

from pathlib import Path

from project.strategy.weighter import Weighter
from project.strategy.stats import portfolio_stats
from project.strategy.portfolio import Portfolio

class Backtest:
    def __init__(
        self,
        portfolio: Portfolio,
    ):
        self.portfolio = portfolio
        self.result: pd.DataFrame | None = None
        self.stats: dict | None = None
        
    def run(self) -> dict:
        # construct the portfolio dataframe
        capital: float = self.portfolio.capital
        df = pd.DataFrame()
        df["pnl"] = self.portfolio.net_instrument_pnl_matrix().sum(axis=1, min_count=1).fillna(0.0)
        df["costs"] = self.portfolio.cost_matrix().sum(axis=1, min_count=1).fillna(0.0)
        df["turnover"] = self.portfolio.turnover_matrix().sum(axis=1, min_count=1).fillna(0.0)
        df["equity"] = capital + df["pnl"].cumsum()
        df["returns"] = df["pnl"] / capital
        df["cumulative_turnover"] = df["turnover"].cumsum()
        df["high_water_mark"] = df["equity"].cummax()
        df["drawdown_pct"] = df["equity"] / df["high_water_mark"] - 1
        
        # construct the statistics
        stats: dict[str, float] = portfolio_stats(df)
        stats["turnover"] = float(df["turnover"].sum())
        stats["costs"] = float(df["costs"].sum())
        stats["start_equity"] = capital
        stats["end_equity"] = float(df["equity"].iloc[-1])
        stats["vol_target"] = self.portfolio.volatility_target
        stats["instrument_ids"] = [str(iid) for iid in self.portfolio.iids]
        
        self.result = df
        self.stats = stats
        return self.stats
    
    def export(self, dir: Path) -> None:
        if self.stats is None or self.result is None:
            return
        
        # write the data for the run
        dir.mkdir(parents=True, exist_ok=True)
        
        self.result.to_csv(dir / "backtest.csv")
        with open(dir / "stats.json", "w") as f:
            json.dump(self.stats, f, indent=4, default=str)
