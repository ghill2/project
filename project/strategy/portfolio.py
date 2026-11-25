import numpy as np
import pandas as pd

from project.rust import Instrument
from project.rust import InstrumentId


class Portfolio:
    def __init__(self, params: dict | None = None):
        self.params = dict(params or {})

    def calculate(
        self,
        pnl: pd.DataFrame,
    ) -> pd.Series:
        raise NotImplementedError


class EqualWeighted(Portfolio):
    def calculate(
        self,
        pnl: pd.DataFrame,
    ) -> pd.DataFrame:
        live = pnl.notna()
        weights: pd.DataFrame = live.div(live.sum(axis=1), axis=0).where(live)
        row_sums = weights.sum(axis=1).dropna()
        assert np.allclose(row_sums, 1.0)
        assert (weights.dropna() >= 0).all().all()
        return weights
    
class PortfolioEngine:
    def calculate(portfolio: Portfolio, pnl: pd.DataFrame) -> pd.DataFrame:
        assert isinstance(portfolio, Portfolio)
        assert isinstance(pnl, pd.DataFrame)
        results: pd.DataFrame = portfolio.calculate(pnl)
        assert isinstance(results, pd.DataFrame)
        assert results.columns.equals(pnl.columns)
        assert results.shape == pnl.shape
        return results
        
        