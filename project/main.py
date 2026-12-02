import pandas as pd
from project.globals import data_path
from project.rust import Instrument
from project.rust import InstrumentId
from project.rust import PriceData
from project.rust import ContractMonth
from project.rust import PriceFile


if __name__ == "__main__":
    data = PriceData(data_path())
    df: pd.DataFrame = data.read(InstrumentId.FVS)
    
    months: set[ContractMonth] = data.priced_months(InstrumentId.FVS)
    
    files: set[PriceFile] = data.files(InstrumentId.FVS)
    file: PriceFile = list(files)[0]
    print(file.instrument_id)
    print(file.month)
    print(file.path)
    
    instrument: Instrument = Instrument.get(InstrumentId.FVS)
    print(instrument.id)
    print(instrument.description)
    print(instrument.quote_currency)
    print(instrument.multiplier)
    print(instrument.commission)
    print(instrument.margin)
    print(instrument.hold_cycle)
    print(instrument.roll_offset)
    print(instrument.start_month)