use std::collections::BTreeSet;

use crate::model::month::ContractMonth;

#[derive(Clone)]
pub struct RollCycle(pub BTreeSet<ContractMonth>);

impl RollCycle {
    fn next(
        months: &BTreeSet<ContractMonth>,
        current: &ContractMonth,
    ) -> Option<ContractMonth> {
        months.range(current..).nth(1).copied()
    }

    fn previous(
        months: &BTreeSet<ContractMonth>,
        current: &ContractMonth,
    ) -> Option<ContractMonth> {
        months.range(..current).next_back().copied()
    }
}
