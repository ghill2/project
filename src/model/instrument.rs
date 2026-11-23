use std::collections::BTreeSet;

use serde::Deserialize;
use serde::Serialize;

use crate::model::currency::Currency;
use crate::model::instrument_id::InstrumentId;
use crate::model::letter_month::LetterMonth;
use crate::model::month::ContractMonth;
use crate::model::valid_float::ValidFloat;
use crate::model::xrate::Xrate;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instrument {
    pub id: InstrumentId,
    pub description: String,
    pub quote_currency: Currency,
    pub multiplier: ValidFloat,
    pub hold_cycle: BTreeSet<LetterMonth>,
    pub roll_offset: u8,
    pub start_month: ContractMonth,
}

impl Instrument {
    pub fn xrate(&self) -> Option<Xrate> {
        Xrate::from_quote_currency(self.quote_currency)
    }
}
