import numpy as np
import pandas as pd

from project.strategy.portfolio import EqualWeighted

def test_equally_weighted_portfolio():
    """
    assert weights are split equally across the instruments with pnl
    an instrument without pnl on a day gets no weight,
    the survivors renormalise to carry the whole 1.0
    """
    index = pd.bdate_range("2024-01-02", periods=3)
    pnl = pd.DataFrame(
        {
            "A": [1.0, 1.0, 1.0],
            "B": [1.0, 1.0, 2.0],
        },
        index=index,
    )

    weights: pd.DataFrame = EqualWeighted().calculate(pnl)

    # every instrument trading, every weight is half
    assert weights["A"].tolist() == [0.5, 0.5, 0.5]
    assert weights["B"].tolist() == [0.5, 0.5, 0.5]

    # B stops reporting pnl, A carries the entire weight
    pnl = pd.DataFrame(
        {
            "A": [1.0, 1.0, 1.0],
            "B": [1.0, np.nan, np.nan],
        },
        index=index,
    )

    weights = EqualWeighted().calculate(pnl)

    assert weights["A"].tolist() == [0.5, 1.0, 1.0]
    assert weights["B"].isna().tolist() == [False, True, True]

    # three live instruments, one drops out
    pnl = pd.DataFrame(
        {
            "A": [1.0, 1.0],
            "B": [1.0, np.nan],
            "C": [1.0, 1.0],
        },
        index=pd.bdate_range("2024-01-02", periods=2),
    )

    weights = EqualWeighted().calculate(pnl)

    assert np.allclose(weights.iloc[0], np.full(3, 1.0 / 3.0))
    assert weights.iloc[1].dropna().tolist() == [0.5, 0.5]
    assert weights["B"].isna().tolist() == [False, True]
    
    # check the engine preserves the shape and columns
    assert weights.columns.equals(pnl.columns)
    assert weights.shape == pnl.shape

if __name__ == "__main__":
    test_equally_weighted_portfolio()
