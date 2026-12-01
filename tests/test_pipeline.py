import tempfile
from pathlib import Path

import pandas as pd
from pandas.testing import assert_series_equal

from project.backtest.pipeline import _calculate_pnl
from project.backtest.pipeline import _calculate_trades
from project.backtest.pipeline import run_pipeline
from project.strategy.forecast import Momentum
from project.strategy.portfolio import EqualWeighted
from project.strategy.position import VolatilitySizer
from project.globals import data_path

from project.rust import InstrumentId

def test_calculate_trades():
    """
    assert trades are correctly calculated
    on a roll date, the previous contract position is closed, and the new contract opened
    this results in a larger value on a roll date
    otherwise for normal dates the value is the difference
    between the previous day's position and the current day's position
    """
    
    month = pd.Series(["2024H", "2024H", "2024H", "2024J", "2024J", "2024J"])
    position = pd.Series([4.0, 4.0, 6.0, 6.0, 6.0, 2.0])

    trades: pd.Series = _calculate_trades(month, position)

    assert_series_equal(
        trades,
        pd.Series([4.0, 0.0, 2.0, 12.0, 0.0, 4.0]),
    )

    month = pd.Series(["2024H", "2024H"])
    position = pd.Series([0.0, 3.0])

    trades = _calculate_trades(month, position)

    assert_series_equal(trades, pd.Series([0.0, 3.0]))

def test_calculate_pnl():
    month = pd.Series(["2024H", "2024H", "2024H", "2024H", "2024H"])
    position = pd.Series([0.0, 2.0, 2.0, 0.0, 0.0])
    adjusted_settle = pd.Series([100.0, 100.0, 101.0, 102.0, 102.0])
    rates = pd.Series([1.5] * 5)

    pnl: pd.Series = _calculate_pnl(month, position, adjusted_settle, rates, 0.0, 10.0)

    # yesterdays position earns todays move
    assert_series_equal(
        pnl,
        pd.Series([float("nan"), 0.0, 30.0, 30.0, 0.0]),
    )

    month = pd.Series(["2024H", "2024H", "2024H", "2024J", "2024J"])
    position = pd.Series([0.0, 2.0, 2.0, 2.0, 2.0])
    adjusted_settle = pd.Series([100.0, 100.0, 101.0, 101.0, 103.0])

    pnl: pd.Series = _calculate_pnl(month, position, adjusted_settle, rates, 2.0, 10.0)

    # a roll pays to close and reopen
    assert_series_equal(
        pnl,
        pd.Series([float("nan"), -6.0, 30.0, -12.0, 60.0]),
    )


def test_pipeline_golden():
    """
    assert the pipeline reproduces pinned position sums
    three real instruments over source data
    used while refactoring the system the check at a higher level the system reproduces like before
    """
    tmp = Path(tempfile.mkdtemp())
    
    run_pipeline(
        data_path=data_path(),
        iids={InstrumentId.FVS, InstrumentId.CLA, InstrumentId.CB},
        forecast=Momentum(),
        sizer=VolatilitySizer(),
        portfolio=EqualWeighted(),
        write=tmp,
    )

    events: pd.DataFrame = pd.read_parquet(tmp / "events.parquet")

    # whole contracts only
    assert (events["position"] == events["position"].round()).all()

    sums: pd.Series = events.groupby("instrument_id")["position"].sum()
    assert sums["CB"] == 11_692_878.0
    assert sums["CLA"] == 7_009_489.0
    assert sums["FVS"] == -29_578_688.0
    assert events["position"].sum() == -10_876_321.0