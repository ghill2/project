from pathlib import Path

from project.strategy.forecast import Momentum
from project.strategy.position import BasicSizer
from project.strategy.portfolio import EqualWeighted
from project.backtest.pipeline import run_pipeline
from project.rust import InstrumentId


if __name__ == "__main__":
    run_pipeline(
        data_path=Path("/Users/g1/Desktop/pytower_test_data/frozen/daily"),
        iids=set(InstrumentId.all())
        forecast=Momentum(),
        sizer=BasicSizer(),
        portfolio=EqualWeighted(),
    )
    
    