import pandas as pd

def calculate_pnl(
    month: pd.Series,
    position: pd.Series,
    adjusted_settle: pd.Series,
    rates: pd.Series,
    multiplier: float,
) -> pd.Series:
    assert isinstance(month, pd.Series)
    assert isinstance(position, pd.Series)
    assert isinstance(adjusted_settle, pd.Series)
    assert isinstance(rates, pd.Series)
    assert isinstance(multiplier, float)
    assert multiplier >= 0.0    
    return (
        position.shift(1)
        * adjusted_settle.diff()
        * multiplier
        * rates
    )
    
def calculate_trades(
    month: pd.Series,
    position: pd.Series,
) -> pd.Series:
    roll = month != month.shift(1)
    trades = position.diff().abs()
    return trades.mask(
        roll,
        position.abs() + position.shift(1).abs().fillna(0.0),
    )