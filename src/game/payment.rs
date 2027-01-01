//! What Government's Operations pay (R 6.3.1) and how each payment is worded. Nothing is paid in the
//! free Operation of a Launder (R 3.1.2), and no Government Operation costs 0 otherwise, so a recorded
//! payment of 0 reads "free".
use super::*;

/// What Government pays for a step of its Operation as it resolves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Price {
    Pays(u8),
    /// It paid before, and a Launder could come between the two (R 2.3.6).
    Paid,
    /// The Operation is free (R 3.1.2).
    Free,
}

impl Price {
    /// The Resources that the step still costs.
    pub(super) fn due(self) -> u8 {
        match self {
            Self::Pays(cost) => cost,
            Self::Paid | Self::Free => 0,
        }
    }

    /// As a commit's label ends: "pay 3 Resources", "already paid" or "free".
    pub(super) fn label(self) -> String {
        match self {
            Self::Pays(cost) => format!("pay {}", resources(cost)),
            Self::Paid => "already paid".into(),
            Self::Free => "free".into(),
        }
    }

    /// As a sentence that opens a commit's explanation, with what stays of `balance`.
    pub(super) fn sentence(self, balance: u8) -> String {
        match self {
            Self::Pays(cost) => format!(
                "Government pays {} ({balance} → {}).",
                resources(cost),
                balance - cost
            ),
            Self::Paid => "Government has already paid.".into(),
            Self::Free => "The Operation is free (R 3.1.2).".into(),
        }
    }
}

/// What a space or an Operation paid, as its record says it: "paid 3 Resources", or "free" for
/// the free Operation of a Launder. No Government Operation costs 0 otherwise (R 6.3.1).
pub(super) fn paid_words(paid: u8) -> String {
    match paid {
        0 => "free".into(),
        paid => format!("paid {}", resources(paid)),
    }
}

/// The same in a drawn line: "paid 3".
pub(super) fn paid_brief(paid: u8) -> String {
    match paid {
        0 => "free".into(),
        paid => format!("paid {paid}"),
    }
}

/// What Garrison or Sweep paid, as its Finish opens: "Paid 3 Resources", or "Free".
pub(super) fn paid_opening(paid: u8) -> String {
    match paid {
        0 => "Free".into(),
        paid => format!("Paid {}", resources(paid)),
    }
}

impl Game {
    /// What Government's Operation in progress costs per payment: the US Alliance rate
    /// (R 6.3.1), or nothing when it is free (R 3.1.2).
    pub(super) fn operation_cost(&self) -> u8 {
        if self.operations.free() {
            0
        } else {
            self.coin_cost()
        }
    }

    /// What a step of the Operation in progress costs, whose payment may have come before it.
    pub(super) fn price(&self, paid_before: bool) -> Price {
        if paid_before {
            Price::Paid
        } else if self.operations.free() {
            Price::Free
        } else {
            Price::Pays(self.coin_cost())
        }
    }
}
