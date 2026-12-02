# project

rust backed python package, built with maturin.

setup

    uv sync

rebuild the extension after changing rust code

    maturin develop --release

tests

    make test

----------------------------------------------------------------------------------------------------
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

----------------------------------------------------------------------------------------------------
from project.rust import PriceData, RateData, ContractMonth, LetterMonth, Currency

price_data = PriceData(data_path())
price_data.read(InstrumentId.FVS)            # long DataFrame [date, instrument_id, month, settle, volume], sorted by month then date
price_data.priced_months(InstrumentId.FVS)   # set[ContractMonth] — 214 for FVS
price_data.roll_cycle(iid, inst.start_month, inst.hold_cycle)  # RollCycle: next(), previous(), months(), len(), iteration, `in`
price_data.files(InstrumentId.FVS)           # set[PriceFile]: .instrument_id, .month, .path, .read() → date-indexed DataFrame

rate_data = RateData(data_path())
rate_data.edge()                             # datetime.date (2026-10-27)
rate_data.rates(Currency.USD)                # date-indexed DataFrame with rate column

ContractMonth("2027H")                       # constructible from string, equal/hashable by value


RollCycle __repr__
ContractMonth __repr__

move to dates for dataframe indexes