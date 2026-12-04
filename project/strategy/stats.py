import pandas as pd
import quantstats as qs


def portfolio_stats(
    portfolio: pd.DataFrame,
) -> dict[str, float]:
    assert isinstance(portfolio, pd.DataFrame)
    start_equity = float(portfolio["equity"].iloc[0])
    end_equity = float(portfolio["equity"].iloc[-1])
    returns: pd.Series = portfolio["pnl"] / start_equity
    years: float = len(returns) / 252.0
    annual_return = float((end_equity / start_equity) ** (1 / years) - 1)
    max_drawdown = float(portfolio["drawdown_pct"].min())
    return {
        "total_return": end_equity / start_equity - 1,
        "annual_return": annual_return,
        "max_drawdown": max_drawdown,
        "volatility": float(qs.stats.volatility(returns)),
        "sharpe": float(qs.stats.sharpe(returns)),
        "sortino": float(qs.stats.sortino(returns)),
        "calmar": annual_return / abs(max_drawdown),
        "var_95": float(qs.stats.var(returns, sigma=1.65)),
        "cvar_95": float(qs.stats.cvar(returns)),
        "omega": float(qs.stats.omega(returns)),
        "exposure_time": float(qs.stats.exposure(returns)),
    }
