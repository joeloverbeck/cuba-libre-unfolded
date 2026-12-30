//! Why the rules authority refuses a choice (#755), as data the table reads: the decision
//! panel words a refused row's pill and button from it, and works no reason out from the
//! choice's id, its remedies or the card.
use super::{Choice, TRANSFER_REMEDY};

/// Why a choice is refused. Each refusal that the decision panel lists states one, and a
/// supported choice states none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// An unimplemented Event text or Launder.
    NotBuilt,
    /// This action cannot handle the Cash on a piece it would affect.
    CashBlocked,
    /// A Resource transfer would pay for it. Stated only together with that remedy
    /// (`Choice::needs_transfer`).
    NeedsTransfer,
    /// The open Operation has to pay for a space first.
    PayFirst,
    /// Another step of this decision has to come first.
    EarlierStep,
    /// It accompanies another Operation, and the faction can still go back to choose one.
    OtherOperation,
    /// The rules refuse it here, and no step of this decision changes that.
    Rules,
    /// The faction has no Guerrilla on the map, so the rules, and not this build, refuse March,
    /// 26July's Infiltrate with it, or Syndicate's Terror (R 3.3.2, 3.3.4). A Terror refused for
    /// want of an Underground Guerrilla states `NoSpace`.
    NoGuerrilla,
    /// No City or Province is at a level where the faction may Rally, so the rules refuse its Rally
    /// and 26July's Infiltrate with it (R 3.3.1, 4.1); or none is there for Syndicate's Construct
    /// (R 3.3.5), for an Attack and its Ambush (R 3.3.3, 4.3.2), or for a Terror and 26July's
    /// Kidnap (R 3.3.4, 4.3.3).
    NoSpace,
    /// It is the one already chosen, as the side that Profit is on.
    Chosen,
}

impl Choice {
    /// Whether the choice opens Syndicate's Construct, Limited or not.
    #[cfg(feature = "tabletop")]
    pub(crate) fn opens_construct(&self) -> bool {
        matches!(
            self.action(),
            super::construct::OPEN | super::construct::LIMITED
        )
    }

    /// Whether the choice opens Attack or leads to its Ambush.
    #[cfg(feature = "tabletop")]
    pub(crate) fn opens_attack(&self) -> bool {
        matches!(
            self.action(),
            "attack"
                | super::attack::DIRECTORIO_ATTACK
                | super::attack::AMBUSH
                | super::attack::DIRECTORIO_AMBUSH
        )
    }

    /// Whether the choice opens Terror or leads to 26July's Kidnap in one.
    #[cfg(feature = "tabletop")]
    pub(crate) fn opens_terror(&self) -> bool {
        matches!(
            self.action(),
            super::terror::M26_TERROR
                | super::terror::DIRECTORIO_TERROR
                | super::terror::SYNDICATE_TERROR
                | "terror:kidnap"
        )
    }

    /// States why the choice is refused; a supported choice states nothing.
    pub(super) fn refused_as(mut self, refusal: Refusal) -> Self {
        self.refusal = (!self.supported).then_some(refusal);
        self
    }

    /// Names `remedy`, a step of this decision that has to come before this refused choice.
    /// Where a Resource transfer would pay for the choice as it stands, `remedy` is the
    /// other way out, and the refusal stays the transfer's.
    pub(super) fn after_step(mut self, remedy: impl Into<String>) -> Self {
        self.remedies.push(remedy.into());
        if self.refusal == Some(Refusal::NeedsTransfer) {
            return self;
        }
        self.refused_as(Refusal::EarlierStep)
    }

    /// Names a Resource transfer as what would pay for this refused choice: the remedy and
    /// the refusal in one statement, so that neither stands without the other.
    pub(super) fn needs_transfer(&mut self) {
        self.remedies.push(TRANSFER_REMEDY.to_owned());
        self.refusal = Some(Refusal::NeedsTransfer);
    }
}
