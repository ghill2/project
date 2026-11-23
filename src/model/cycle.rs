use std::collections::BTreeSet;

use crate::model::month::ContractMonth;

#[derive(Clone)]
pub struct RollCycle(pub BTreeSet<ContractMonth>);

impl RollCycle {
    pub fn next(&self, current: &ContractMonth) -> Option<ContractMonth> {
        self.0.range(current..).nth(1).copied()
    }

    pub fn previous(&self, current: &ContractMonth) -> Option<ContractMonth> {
        self.0.range(..current).next_back().copied()
    }
}
