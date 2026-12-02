import numpy as np
import pandas as pd


class Weighter:
    def __init__(self, params: dict | None = None):
        self.params = dict(params or {})
    
    def calculate(
        self,
        subsystem_pnl_matrix: pd.DataFrame,
    ) -> pd.DataFrame:
        assert isinstance(subsystem_pnl_matrix, pd.DataFrame)
        results: pd.DataFrame = self._calculate(subsystem_pnl_matrix)
        assert isinstance(results, pd.DataFrame)
        assert results.columns.equals(subsystem_pnl_matrix.columns)
        assert results.shape == subsystem_pnl_matrix.shape
        return results
    
    def _calculate(
        self,
        subsystem_pnl_matrix: pd.DataFrame,
    ) -> pd.Series:
        raise NotImplementedError


class EqualWeighted(Weighter):
    def _calculate(
        self,
        subsystem_pnl_matrix: pd.DataFrame,
    ) -> pd.DataFrame:
        live = subsystem_pnl_matrix.notna()
        weights: pd.DataFrame = live.div(live.sum(axis=1), axis=0).where(live)
        row_sums = weights.sum(axis=1).dropna()
        assert np.allclose(row_sums, 1.0)
        assert (weights.dropna() >= 0).all().all()
        return weights