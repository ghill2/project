# project

rust backed python package, built with maturin.

setup

    uv sync

rebuild the extension after changing rust code

    maturin develop --release

tests

    make test

from pathlib import Path
from project.strategy.forecast import Momentum
from project.strategy.position import VolatilitySizer
from project.strategy.portfolio import EqualWeighted
from project.backtest.pipeline import run_pipeline
from project.globals import data_path
from project.rust import InstrumentId


if __name__ == "__main__":
    run_pipeline(
        data_path=data_path(),
        iids=set(InstrumentId.all()),
        forecast=Momentum(),
        sizer=VolatilitySizer(),
        portfolio=EqualWeighted(),
        write=Path("/Users/g1/Desktop/advisor"),
    )