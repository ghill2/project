if __name__ == "__main__":
    ################################################################################################        
    # Loading prices querying months
    
    from project.globals import data_path
    import pandas as pd
    from project.rust import PriceData
    from project.rust import ContractMonth
    from project.rust import PriceFile
    from project.rust import InstrumentId
    data = PriceData(data_path())
    prices: pd.DataFrame = data.read(InstrumentId.FVS)
    print(prices)
    
    months: set[ContractMonth] = data.priced_months(InstrumentId.FVS)
    
    ################################################################################################        
    # Loading files
    
    files: set[PriceFile] = data.files(InstrumentId.FVS)
    file: PriceFile = list(files)[0]
    print(file.instrument_id)
    print(file.month)
    print(file.path)
    
    ################################################################################################        
    # Loading instruments
    
    from project.rust import Instrument
    from project.rust import InstrumentId
    instrument = Instrument.get(InstrumentId.FVS)
    print(instrument.id)
    print(instrument.description)
    print(instrument.quote_currency)
    print(instrument.multiplier)
    print(instrument.commission)
    print(instrument.margin)
    print(instrument.hold_cycle)
    print(instrument.roll_offset)
    print(instrument.start_month)
    
    instruments: list[Instrument] = Instrument.all()
    print(f"{len(instruments)} instruments loaded")
    
    ################################################################################################    
    # Loading cross rates and query the data edge
    import datetime
    import pandas as pd
    from project.globals import data_path
    from project.rust import RateData
    from project.rust import Currency
    data = RateData(data_path())
    edge: datetime.date = data.edge()
    print(f"data edge={edge}")
    
    rates: pd.DataFrame = data.read(Currency.CAD)
    print(rates)
    
    ################################################################################################        
    # Querying the hold cycle
    
    from project.rust import Instrument
    from project.rust import InstrumentId
    from project.rust import RollCycle
    
    data = PriceData(data_path())
    instrument = Instrument.get(InstrumentId.FVS)
    cycle: RollCycle = data.roll_cycle(instrument)
    
    month = ContractMonth("2021F")
    print(f"the hold cycle is {instrument.hold_cycle}")
    print(f"the forward month is {cycle.next(month)}")
    print(f"the previous month is {cycle.previous(month)}")
    print(f"the cycle has {len(cycle)} months")
    print(f"the cycle contains the month: {month in cycle}")
    
    ################################################################################################    
    # Aggregating continuous prices
    
    from project.rust import Instrument
    from project.rust import InstrumentId
    from project.rust import Aggregator

    instrument = Instrument.get(InstrumentId.FVS)
    aggregator = Aggregator(instrument, data_path())
    aggregations: pd.DataFrame = aggregator.run()
    print(aggregations.head())
    
    ################################################################################################    
    # Portfolio
    from pathlib import Path
    from project.rust import Instrument
    from project.rust import InstrumentId
    from project.rust import Aggregator
    from project.strategy.sizer import VolatilitySizer
    from project.strategy.weighter import EqualWeighted
    from project.strategy.forecast import Momentum
    from project.strategy.portfolio import Portfolio
    
    portfolio = Portfolio(
        data_path=data_path(),
        instruments=set(Instrument.all()),
        forecast=Momentum(),
        sizer=VolatilitySizer(),
        weighter=EqualWeighted(),
        volatility_target=0.30,
        capital=50_000_000.0,
    )
    
    iid = InstrumentId.FVS
    print(portfolio.aggregation(iid).head())
    print(portfolio.raw_forecast(iid).head())
    print(portfolio.raw_forecast_matrix().head())
    print(portfolio.forecast_scalar(iid).head())
    print(portfolio.scaled_forecast(iid).head())
    print(portfolio.subsystem_position(iid).head())
    print(portfolio.gross_subsystem_pnl(iid).head())
    print(portfolio.subsystem_pnl_matrix().head())
    print(portfolio.portfolio_weight(iid).head())
    print(portfolio.unrounded_position(iid).head())
    print(portfolio.rounded_position(iid).head())
    print(portfolio.trades(iid).head())
    print(portfolio.costs(iid).head())
    print(portfolio.gross_instrument_pnl(iid).head())
    print(portfolio.net_instrument_pnl(iid).head())
    print(portfolio.turnover(iid).head())
    print(portfolio.results_dataframe(iid).head())
    portfolio.export(Path("/Users/g1/Desktop/advisor"))
    
    ################################################################################################    
    # Backtest
    from project.backtest.backtest import Backtest
    
    backtest = Backtest(portfolio)
    backtest.run()
    backtest.export(Path("/Users/g1/Desktop/advisor"))