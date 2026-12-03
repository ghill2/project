import json
import tempfile
from pathlib import Path

import pandas as pd
import pytest
from pandas.testing import assert_series_equal

from project.backtest.backtest import Backtest
from project.common import calculate_pnl
from project.common import calculate_trades
from project.globals import data_path
from project.rust import Instrument
from project.rust import InstrumentId
from project.strategy.forecast import Momentum
from project.strategy.portfolio import Portfolio
from project.strategy.sizer import VolatilitySizer
from project.strategy.weighter import EqualWeighted

GOLDEN_IIDS = [InstrumentId.CB, InstrumentId.CLA, InstrumentId.FVS]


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

    trades: pd.Series = calculate_trades(month, position)

    assert_series_equal(
        trades,
        pd.Series([4.0, 0.0, 2.0, 12.0, 0.0, 4.0]),
    )

    month = pd.Series(["2024H", "2024H"])
    position = pd.Series([0.0, 3.0])

    trades = calculate_trades(month, position)

    assert_series_equal(trades, pd.Series([0.0, 3.0]))


def test_calculate_pnl():
    """
    assert yesterdays position earns todays move
    """
    month = pd.Series(["2024H", "2024H", "2024H", "2024H", "2024H"])
    position = pd.Series([0.0, 2.0, 2.0, 0.0, 0.0])
    adjusted_settle = pd.Series([100.0, 100.0, 101.0, 102.0, 102.0])
    rates = pd.Series([1.5] * 5)

    pnl: pd.Series = calculate_pnl(month, position, adjusted_settle, rates, 10.0)

    assert_series_equal(
        pnl,
        pd.Series([float("nan"), 0.0, 30.0, 30.0, 0.0]),
    )


def test_backtest_golden():
    """
    assert the backtest reproduces pinned position sums and statistics
    three real instruments over source data
    used while refactoring the system the check at a higher level the system reproduces like before
    """
    portfolio = Portfolio(
        data_path=data_path(),
        instruments={Instrument.get(iid) for iid in GOLDEN_IIDS},
        forecast=Momentum(),
        sizer=VolatilitySizer(),
        weighter=EqualWeighted(),
        capital=50_000_000.0,
        volatility_target=0.30,
    )
    backtest = Backtest(portfolio)
    backtest.run()

    for iid in GOLDEN_IIDS:
        position: pd.Series = portfolio.rounded_position(iid)
        assert (position == position.round()).all()

    sums: dict[InstrumentId, float] = {
        iid: portfolio.rounded_position(iid).sum() for iid in GOLDEN_IIDS
    }
    assert sums[InstrumentId.CB] == 11_692_878.0
    assert sums[InstrumentId.CLA] == 7_009_489.0
    assert sums[InstrumentId.FVS] == -29_578_688.0
    assert sum(sums.values()) == -10_876_321.0

    stats = backtest.stats
    assert stats["instrument_ids"] == ["CB", "CLA", "FVS"]
    assert stats["vol_target"] == 0.30
    assert stats["start_equity"] == 50_000_000.0
    assert stats["end_equity"] == pytest.approx(246_387_827.47914535)
    assert stats["turnover"] == pytest.approx(166_901_193_147.9225)
    assert stats["costs"] == pytest.approx(17_081_576.7243909)

    tmp = Path(tempfile.mkdtemp())
    backtest.export(tmp)
    assert (tmp / "backtest.csv").is_file()
    written = json.loads((tmp / "stats.json").read_text())
    assert written["end_equity"] == pytest.approx(stats["end_equity"])
