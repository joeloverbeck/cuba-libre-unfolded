//! Syndicate Construct (R 2.3.5, 3.3.5).
use super::*;

mod holder_return;
mod management;
mod profit;

pub(in crate::game) use holder_return::{
    CASH_MOVES, CHOOSE_DESTINATION, cash_words, destinations as cash_destinations,
    no_own_holder_left,
};
pub use holder_return::{CashDestination, ReturnedCash};
pub(crate) use holder_return::{
    VOLUNTARY as VOLUNTARY_CASH_TRANSFER, destination as cash_destination, plain as plain_return,
    returned_cash,
};
pub(super) use profit::{COMMIT as PROFIT_COMMIT, CONSTRUCT_PROFIT, OWED_POLICY, cash_holders};
pub use profit::{
    CashPlacement, CloseItem, CloseTag, CloseTarget, HolderRow, ProfitSide, ProfitState,
    ProfitView, Selection,
};

pub const CONSTRUCT_COST: u8 = 5;
/// Construct without a Special Activity: Operation Only on card 18, the 2nd
/// Eligible's Operation on card 20.
pub(super) const CONSTRUCT_PLAIN: &str = "syndicate:construct";
pub(super) const LIMITED: &str = "syndicate:limited-operation";
pub(super) const FINISH: &str = "end-construct";
pub(crate) const DECLINE_LAUNDER: &str = "construct:decline-launder";
pub(crate) const LAUNDER_OWN: &str = "construct:launder:own";
pub(crate) const LAUNDER_OTHER: &str = "construct:launder:other";
pub(super) const EMPTY_FINISH_POLICY: &str =
    "Finishing with zero paid spaces earns no Pass income (local policy, #215).";
const BACK: &str = "back-to-choice";
const SYNDICATE: Faction = Faction::Syndicate;
const CASINO_LIMIT: u8 = 2;

/// Construct is a Limited Operation when it follows the 1st Eligible's Operation Only
/// (R 2.3.4–5): in this build, card 18 after Government's Assault and card 22 after
/// 26July's Rally.
pub(crate) fn construct_name(limited: bool) -> &'static str {
    if limited {
        "Limited Construct"
    } else {
        "Construct"
    }
}

/// Citation for the inherited card 18 Back and partial-funding local policies,
/// extended to Raúl (card 22) in spec #477.
pub(super) fn limited_policy_for_card(current_card: u8) -> &'static str {
    if current_card == 22 {
        "local policy, #215, #477"
    } else {
        "local policy, #215"
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Construct {
    paid: Vec<ConstructResolution>,
    pub(super) side_effect_committed: bool,
    authorizations: Vec<ConstructAuthorization>,
    special: Special,
    launder_pending: bool,
}

/// The Special Activity this Construct may take: none, or Profit in its lifecycle when
/// Syndicate chose Construct with Profit, an Operation with a Special Activity
/// (R 2.3.4, 4.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Special {
    None,
    Profit(ProfitState),
}

/// A giver's conditional reply, kept in decision order until it settles or is released.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstructAuthorization {
    pub giver: Faction,
    pub asked: u8,
    pub amount: u8,
}

/// The funding still needed before conditional authorizations can move Resources.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConstructFunding {
    pub authorizations: Vec<ConstructAuthorization>,
    pub shortfall: u8,
}

/// The effect of a nonzero reply while Limited Construct needs conditional funding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructFundingReply {
    Held {
        authorization: ConstructAuthorization,
        shortfall: u8,
    },
    Settled(ConstructSettlement),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstructSettlement {
    pub(crate) earlier: Vec<ConstructMovement>,
    pub(crate) final_reply: ConstructMovement,
}

impl ConstructSettlement {
    pub(crate) fn movements(&self) -> impl Iterator<Item = &ConstructMovement> {
        self.earlier
            .iter()
            .chain(std::iter::once(&self.final_reply))
    }

    pub(crate) fn total(&self) -> u8 {
        self.movements().map(|m| m.authorization.amount).sum()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstructMovement {
    pub(crate) authorization: ConstructAuthorization,
    pub(crate) giver_balance: [u8; 2],
    pub(crate) syndicate_balance: [u8; 2],
}

struct FundingProjection {
    balances: [i16; 4],
    reply: Option<ConstructFundingReply>,
}

impl ConstructFunding {
    pub(crate) const CONDITION: &str =
        "Resources move only when authorizations fund a legal payment.";

    pub(crate) fn authorized(&self) -> u8 {
        self.authorizations.iter().map(|a| a.amount).sum()
    }

    pub(crate) fn summary(&self) -> String {
        format!(
            "{} conditionally authorized · {} still needed",
            self.authorized(),
            self.shortfall
        )
    }

    #[cfg(feature = "tabletop")]
    pub(crate) fn projected_balances(
        &self,
        balances: [u8; 4],
        terms: &TransferTerms,
        asked: u8,
        amount: u8,
    ) -> (i16, i16) {
        let projection = self.project(balances, terms, asked, amount);
        (
            projection.balances[terms.giver.index()],
            projection.balances[SYNDICATE.index()],
        )
    }

    fn project(
        &self,
        balances: [u8; 4],
        terms: &TransferTerms,
        asked: u8,
        amount: u8,
    ) -> FundingProjection {
        debug_assert_eq!(terms.recipient, SYNDICATE);
        let mut balances = balances.map(i16::from);
        let authorization = ConstructAuthorization {
            giver: terms.giver,
            asked,
            amount,
        };
        let permitted = amount <= terms.limit;
        if amount < self.shortfall {
            return FundingProjection {
                balances,
                reply: (permitted && amount > 0).then_some(ConstructFundingReply::Held {
                    authorization,
                    shortfall: self.shortfall - amount,
                }),
            };
        }

        // Project even a refused draft in signed Resources. Only a permitted
        // amount can describe a movement, which always has legal balances.
        let mut move_one = |authorization: ConstructAuthorization| {
            let giver = authorization.giver.index();
            let recipient = SYNDICATE.index();
            let from = balances[giver];
            let to = balances[recipient];
            let amount = i16::from(authorization.amount);
            balances[giver] -= amount;
            balances[recipient] += amount;
            permitted.then(|| ConstructMovement {
                authorization,
                giver_balance: [
                    from.try_into().unwrap(),
                    balances[giver].try_into().unwrap(),
                ],
                syndicate_balance: [
                    to.try_into().unwrap(),
                    balances[recipient].try_into().unwrap(),
                ],
            })
        };
        let earlier = self
            .authorizations
            .iter()
            .copied()
            .filter_map(&mut move_one)
            .collect();
        let reply = move_one(authorization).map(|final_reply| {
            ConstructFundingReply::Settled(ConstructSettlement {
                earlier,
                final_reply,
            })
        });
        FundingProjection { balances, reply }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstructPlan {
    Open,
    Place,
}

impl ConstructPlan {
    const ALL: [Self; 2] = [Self::Open, Self::Place];

    fn id(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Place => "place",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Open => "Open 1 closed Casino",
            Self::Place => "Place 1 closed Casino",
        }
    }

    pub(crate) fn result(self) -> &'static str {
        match self {
            Self::Open => "opened 1 closed Casino",
            Self::Place => "placed 1 closed Casino",
        }
    }

    fn requirement(self, space: &Space, available: u8) -> Result<(), &'static str> {
        match self {
            Self::Open if space.casino_count(State::Closed) == 0 => {
                Err("No closed Casino to open here (R 3.3.5).")
            }
            Self::Place if total(&space.pieces, SYNDICATE, Kind::Casino) >= CASINO_LIMIT => {
                Err("This space already has two Casinos (R 1.4.2).")
            }
            Self::Place if available == 0 => Err("No Casino in Available Forces (R 1.4.1)."),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstructResolution {
    pub space: String,
    pub paid: u8,
    pub plan: ConstructPlan,
}

impl ConstructResolution {
    /// The payment as the DONE list states it (#357): one item, the space, what it
    /// paid and what Construct did there. `space` is the space's name.
    pub fn done(&self, space: &str) -> ResultItem {
        ResultItem::new(self.summary(space))
    }

    pub(crate) fn summary(&self, space: &str) -> String {
        format!(
            "{space} · paid {} · {}",
            resources(self.paid),
            self.plan.result()
        )
    }
}

struct ConstructSpaceRefusal {
    explanation: &'static str,
    tag: &'static str,
}

fn qualifying_space(space: &Space) -> Result<(), ConstructSpaceRefusal> {
    if space.terrain == Terrain::EconomicCenter {
        Err(ConstructSpaceRefusal {
            explanation: "Construct selects Cities or Provinces (R 3.3.5).",
            tag: "Choose a City or Province",
        })
    } else if !matches!(
        space.control(),
        Some(Faction::Government | Faction::Syndicate)
    ) {
        Err(ConstructSpaceRefusal {
            explanation: "Construct requires Government or Syndicate Control (R 3.3.5).",
            tag: "Needs Government or Syndicate Control (R 3.3.5).",
        })
    } else {
        Ok(())
    }
}

fn payment(action: &str) -> Option<(&str, ConstructPlan)> {
    let (space, plan) = action.strip_prefix("construct:")?.split_once(':')?;
    Some((
        space,
        ConstructPlan::ALL.into_iter().find(|p| p.id() == plan)?,
    ))
}

impl Game {
    /// Syndicate's Construct is open on card 17, 18, 20 or 22 until Syndicate's action
    /// is recorded. Card 18's Construct state stays through card 19, where it is closed.
    /// Card 17's never reaches card 18: Syndicate acts last there, and no supported
    /// advance follows its Construct (#525).
    pub(super) fn construct_is_open(&self) -> bool {
        self.construct.is_some()
            && matches!(self.current_card, 17 | 18 | 20 | 22)
            && !self.sequence.acted(Faction::Syndicate)
    }

    /// Records Syndicate's finished Construct in its Sequence of Play box, naming Profit
    /// when it accompanied the Operation (R 2.3.4, 4.1).
    fn record_construct(&mut self) {
        let kind = match self.construct_box() {
            SequenceBox::OperationWithSpecialActivity => {
                CardActionKind::OperationWithSpecialActivity {
                    operation: Operation::Construct,
                    special_activity: self.profit_committed().then_some(SpecialActivity::Profit),
                }
            }
            SequenceBox::OperationOnly => CardActionKind::OperationOnly(Operation::Construct),
            _ => CardActionKind::LimitedOperation(Operation::Construct),
        };
        self.sequence.record(Faction::Syndicate, kind);
    }

    pub(super) fn construct_paid(&self) -> &[ConstructResolution] {
        self.construct.as_ref().map_or(&[], |op| op.paid.as_slice())
    }

    pub(super) fn mark_construct_side_effect(&mut self) {
        if let Some(construct) = &mut self.construct {
            construct.side_effect_committed = true;
        }
    }

    pub(super) fn construct_committed(&self) -> bool {
        self.construct
            .as_ref()
            .is_some_and(|op| !op.paid.is_empty() || op.side_effect_committed)
    }

    pub(super) fn construct_may_go_back(&self) -> bool {
        self.construct_is_open()
            && self.construct_box() == SequenceBox::LimitedOperation
            && !self.construct_committed()
    }

    pub(super) fn construct_payment_owed(&self) -> bool {
        self.construct_is_open()
            && self.construct_box() == SequenceBox::LimitedOperation
            && self.construct_paid().is_empty()
    }

    pub(super) fn can_afford_construct_payment(&self, balance: u8) -> bool {
        self.spaces.iter().any(|space| {
            ConstructPlan::ALL.into_iter().any(|plan| {
                self.construct_payment_requirement(space, plan, balance)
                    .is_ok()
            })
        })
    }

    pub(super) fn construct_authorizations(&self) -> &[ConstructAuthorization] {
        self.construct.as_ref().map_or(&[], |op| &op.authorizations)
    }

    pub(super) fn construct_reserved(&self, giver: Option<Faction>) -> u8 {
        self.construct_authorizations()
            .iter()
            .filter(|a| giver.is_none_or(|giver| giver == a.giver))
            .map(|a| a.amount)
            .sum()
    }

    fn construct_funding_shortfall(&self) -> Option<u8> {
        let held = self.construct_balance() + self.construct_reserved(None);
        (self.construct_may_go_back()
            && held < CONSTRUCT_COST
            && self.can_afford_construct_payment(CONSTRUCT_COST))
        .then(|| CONSTRUCT_COST - held)
    }

    pub(super) fn construct_funding(&self) -> Option<ConstructFunding> {
        Some(ConstructFunding {
            authorizations: self.construct_authorizations().to_vec(),
            shortfall: self.construct_funding_shortfall()?,
        })
    }

    /// Citation for the inherited card 18 Back and partial-funding local policies,
    /// extended to Raúl (card 22) in spec #477.
    pub(super) fn limited_policy(&self) -> &'static str {
        limited_policy_for_card(self.current_card)
    }

    pub(super) fn construct_authorization_refusal(&self, amount: u8) -> Option<String> {
        if !self.construct_payment_owed() || amount == 0 {
            return None;
        }
        if self.construct_funding_shortfall().is_some() {
            return None;
        }
        let policy = self.limited_policy();
        let needed = CONSTRUCT_COST.saturating_sub(self.construct_balance());
        if amount < needed {
            return Some(format!(
                "Syndicate needs {} more for its required Limited Construct payment. Authorize at least {needed} to fund it, or decline ({policy}).",
                resources(needed)
            ));
        }
        (!self.can_afford_construct_payment(self.construct_balance() + amount)).then(|| {
            format!(
                "Syndicate needs a legal space for its required Limited Construct payment ({policy})."
            )
        })
    }

    pub(super) fn construct_authorization_condition(
        &self,
        funding: &ConstructFunding,
        terms: &TransferTerms,
        asked: u8,
        amount: u8,
    ) -> Option<String> {
        let reply = funding
            .project(self.resources, terms, asked, amount)
            .reply?;
        let policy = self.limited_policy();
        Some(match reply {
            ConstructFundingReply::Held { shortfall, .. } => format!(
                "Hold {} conditionally. {} still needed before any of these Resources move ({policy}).",
                resources(amount),
                resources(shortfall)
            ),
            ConstructFundingReply::Settled(settlement) if settlement.earlier.is_empty() => format!(
                "Move {} now. Syndicate chooses where to pay (R 1.5.1, 3.3.5).",
                resources(amount)
            ),
            ConstructFundingReply::Settled(settlement) => format!(
                "Move {} now, including all conditional authorizations. Syndicate chooses where to pay ({policy}).",
                resources(settlement.total())
            ),
        })
    }

    pub(super) fn authorize_construct_funding(
        &mut self,
        giver: Faction,
        recipient: Faction,
        asked: u8,
        amount: u8,
    ) -> Option<ConstructFundingReply> {
        if amount == 0 || recipient != SYNDICATE {
            return None;
        }
        let funding = self.construct_funding()?;
        let terms = self.terms(giver, recipient);
        let FundingProjection { balances, reply } =
            funding.project(self.resources, &terms, asked, amount);
        let reply = reply.expect("Offered nonzero conditional authorization");
        let construct = self.construct.as_mut().expect("Limited Construct funding");
        match &reply {
            ConstructFundingReply::Held { authorization, .. } => {
                construct.authorizations.push(*authorization);
            }
            ConstructFundingReply::Settled(_) => {
                construct.authorizations.clear();
                self.resources = balances.map(|balance| balance.try_into().unwrap());
                self.mark_construct_side_effect();
            }
        }
        Some(reply)
    }

    pub(super) fn limited_construct_choice(&self) -> Choice {
        let explanation = Said::words(
            "Choose one Government- or Syndicate-controlled City or Province and pay 5 Resources to open or place a Casino. No Special Activity.",
        )
        .cites()
        .then(if self.current_card == 22 {
            "Finishing ends card 22 and makes Syndicate Ineligible for card 23, Radio Rebelde (R 2.3.7)."
        } else {
            ""
        });
        self.offer(
            LIMITED,
            "Limited Operation · Construct",
            true,
            "R 2.3.4–5, 3.3.5",
            explanation,
        )
    }

    pub(super) fn plain_construct_choice(&self) -> Choice {
        if self.current_card == 17
            && let Some(first) = self.sequence.first_non_pass()
        {
            // Card 17, 2nd Eligible after the 1st Eligible's Event: as on card 20 (#525).
            return self.offer(
                CONSTRUCT_PLAIN,
                "Construct · without a Special Activity",
                true,
                "R 3.3.5",
                format!(
                    "Pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino, with no Special Activity, as 2nd Eligible after {}'s Event (R 2.3.4, 3.3.5). It is recorded in the Operation + Special Activity box (local policy). Finishing settles card 17 (R 2.3.7).",
                    first.faction.name()
                ),
            );
        }
        if self.current_card == 17 {
            // Card 17, 1st Eligible after the other three factions Pass (#525).
            return self.offer(
                CONSTRUCT_PLAIN, "Construct · Operation Only", true, "R 3.3.5",
                "Pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino. No Special Activity (R 2.3.4, 3.3.5). No faction follows Syndicate on card 17, so finishing settles the card (R 2.3.7).",
            );
        }
        if self.current_card == 20 {
            // After the 1st Eligible's Event, the 2nd Eligible's Operation, a Special
            // Activity if desired (R 2.3.4), takes the Operation + Special Activity box
            // (local policy).
            return self.offer(
                CONSTRUCT_PLAIN, "Construct · without a Special Activity", true, "R 3.3.5",
                "Pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino, with no Special Activity, as 2nd Eligible after 26July's Event (R 2.3.4, 3.3.5). It is recorded in the Operation + Special Activity box (local policy).",
            );
        }
        self.offer(
            CONSTRUCT_PLAIN, "Construct · Operation Only", true, "R 3.3.5",
            "Pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino. No Special Activity (R 2.3.4, 3.3.5).",
        )
    }

    /// Card 18's 1st Eligible Construct, after Government's Pass, is Operation Only;
    /// after Government's Assault it is a Limited Operation (R 2.3.4–5).
    /// Card 20's 2nd Eligible Construct after 26July's Event takes the Operation +
    /// Special Activity box, with or without Profit (local policy; R 2.3.4 names none).
    /// Card 22's 2nd Eligible Construct after 26July's Rally is a Limited Operation (R 2.3.4–5).
    /// Card 17's box follows its Sequence of Play (#525): as 1st Eligible, Operation +
    /// Special Activity once Profit is committed and Operation Only otherwise (R 2.3.4);
    /// after the 1st Eligible's Event, the Operation + Special Activity box (local
    /// policy); after its Operation, a Limited Operation (R 2.3.4–5).
    pub(super) fn construct_box(&self) -> SequenceBox {
        if self.current_card == 17 {
            return match self
                .sequence
                .operation_without_activity(Operation::Construct)
            {
                CardActionKind::OperationOnly(_) if self.profit_committed() => {
                    SequenceBox::OperationWithSpecialActivity
                }
                kind => kind.sequence_box(),
            };
        }
        if self.current_card == 20 {
            SequenceBox::OperationWithSpecialActivity
        } else if self.current_card == 18 && self.sequence.passed(Faction::Government) {
            SequenceBox::OperationOnly
        } else {
            SequenceBox::LimitedOperation
        }
    }

    /// Whether this Construct is the 2nd Eligible's Operation after the 1st Eligible's
    /// Event, the case whose box the rules do not name (cards 20 and 17).
    pub(super) fn construct_follows_event(&self) -> bool {
        self.sequence.first_non_pass().is_some_and(|first| {
            first.faction != SYNDICATE && matches!(first.kind, CardActionKind::Event(_))
        })
    }

    /// Whether R 2.3.6 offers a Launder opportunity at Finish Construct: on Raúl (card 22),
    /// Syndicate paid Resources for Limited Construct (no Special Activity) and at least
    /// one faction holds Cash on the map.
    pub(super) fn construct_launder_opportunity(&self) -> bool {
        self.current_card == 22 && self.launder_opportunity(!self.construct_paid().is_empty())
    }

    /// Whether R 2.3.6 Launder is currently pending after closing Construct's payment step.
    pub(super) fn construct_launder_pending(&self) -> bool {
        self.construct_is_open() && self.construct.as_ref().is_some_and(|op| op.launder_pending)
    }

    /// Pieces holding Cash on the map, in map and holder order, naming the first holder
    /// of a `(faction, kind, state)` in a space plainly and any later one by its ordinal
    /// (GLOSSARY.md, "Cash holder"), e.g.
    /// `"Government Troop in Havana (1 Cash) and 2nd Government Troop in Havana (1 Cash)"`.
    fn cash_holders_summary(&self) -> String {
        let mut holders = Vec::new();
        for space in &self.spaces {
            for (idx, held) in space.cash.iter().enumerate() {
                let rank = space.cash[..=idx]
                    .iter()
                    .filter(|other| other.piece() == held.piece())
                    .count() as u8;
                let nth = if rank > 1 {
                    format!("{} ", pile_facts::ordinal(rank))
                } else {
                    String::new()
                };
                let faction = held.faction.name();
                let piece = match held.kind {
                    Kind::Troops => format!("{faction} Troop"),
                    Kind::Police => format!("{faction} Police cube"),
                    Kind::Guerrilla => match held.state {
                        State::Underground => format!("Underground {faction} Guerrilla"),
                        State::Active => format!("Active {faction} Guerrilla"),
                        _ => format!("{faction} Guerrilla"),
                    },
                    _ => format!("{faction} piece"),
                };
                holders.push(format!(
                    "{nth}{piece} in {} ({})",
                    space.name,
                    cash_words(held.cash)
                ));
            }
        }
        results::either_and(&holders)
    }

    /// The rule notes under a Construct commit's ON COMMIT list: Finish Construct's box
    /// after an Event and its zero-space policy, and Finish without laundering. `None`
    /// for another step.
    pub(super) fn construct_rule_notes(
        &self,
        action: &str,
        preview: &Preview,
    ) -> Option<Vec<String>> {
        if action == DECLINE_LAUNDER {
            return Some(vec![self.construct_decline_note()]);
        }
        if action != FINISH {
            return None;
        }
        let mut notes = vec![];
        // The box note is the 2nd Eligible's after an Event (cards 20 and 17), not a 1st
        // Eligible Construct with Profit on card 17 (#525).
        if preview.records == Some(SequenceBox::OperationWithSpecialActivity)
            && self.construct_follows_event()
        {
            notes.push(CARD_20_CONSTRUCT_BOX.into());
        }
        if self.construct_paid().is_empty() {
            notes.push(EMPTY_FINISH_POLICY.into());
        }
        Some(notes)
    }

    /// Rule note for **Finish without laundering** after a paid Limited Construct on Raúl.
    pub(super) fn construct_decline_note(&self) -> String {
        let holders = self.cash_holders_summary();
        format!(
            "Cash stays with its current holders: {holders} (R 4.5.2). Card {} ends after Eligibility is adjusted; {} remains in preview (R 2.3.7).",
            self.current_card,
            titles::title(self.draw_deck[0])
        )
    }

    /// Choices offered while R 2.3.6 Launder is pending after closing Construct's
    /// payment step on Raúl: **Finish without laundering** plus applicable own-faction
    /// and/or other-faction Cash Launder inspection options.
    fn construct_launder_choices(&self) -> Vec<Choice> {
        let holders = self.cash_holders_summary();
        let decline = format!(
            "Finish Limited Construct without laundering Cash. Cash stays with its current holders: {holders} (R 4.5.2). Card {} ends and Eligibility adjusts for card {} (R 2.3.7).",
            self.current_card, self.draw_deck[0]
        );
        self.launder_choices(
            SYNDICATE,
            "Limited Construct",
            launder::LaunderActions {
                decline: DECLINE_LAUNDER,
                own: LAUNDER_OWN,
                other: LAUNDER_OTHER,
            },
            "R 2.3.6, 2.3.7, 4.5.2",
            decline,
        )
    }

    fn construct_space_requirement(&self, space: &Space) -> Result<(), ConstructSpaceRefusal> {
        let paid = self.construct_paid();
        if !paid.is_empty() && self.construct_box() == SequenceBox::LimitedOperation {
            return Err(ConstructSpaceRefusal {
                explanation: "Limited Construct pays in just one space. Finish Construct to record the Operation (R 2.3.5).",
                tag: "One space paid · Finish Construct",
            });
        }
        if paid.iter().any(|result| result.space == space.id) {
            return Err(ConstructSpaceRefusal {
                explanation: "Construct already paid in this space (R 3.1).",
                tag: "Construct already paid here",
            });
        }
        qualifying_space(space)
    }

    fn casino_inventory(&self) -> u8 {
        total(&self.available, SYNDICATE, Kind::Casino)
    }

    fn construct_balance(&self) -> u8 {
        self.resources[SYNDICATE.index()]
    }

    fn construct_payment_requirement(
        &self,
        space: &Space,
        plan: ConstructPlan,
        balance: u8,
    ) -> Result<(), &'static str> {
        self.construct_space_requirement(space)
            .map_err(|refusal| refusal.explanation)?;
        plan.requirement(space, self.casino_inventory())?;
        if balance < CONSTRUCT_COST {
            return Err("Syndicate needs 5 Resources to pay for Construct (R 3.3.5).");
        }
        Ok(())
    }

    pub(super) fn construct_refusal(&self, action: &str) -> Option<String> {
        if !self.construct_is_open() {
            return None;
        }
        if self.construct_launder_pending() {
            if action == BACK {
                return Some(
                    "A Construct effect has committed. Finish without laundering to record the Operation."
                        .into(),
                );
            }
            if payment(action).is_some() {
                return Some(
                    "Limited Construct pays in just one space, and payments are closed while Launder is pending (R 2.3.5–6)."
                        .into(),
                );
            }
            if action == FINISH {
                return Some(
                    "Construct payments are already closed. Inspect Launder or choose Finish without laundering (R 2.3.6)."
                        .into(),
                );
            }
            return None;
        }
        if action == BACK && self.construct_committed() {
            return Some(if self.construct_payment_owed() {
                format!(
                    "A Construct effect has committed. Finish Construct after paying in one space ({}).",
                    self.limited_policy()
                )
            } else {
                "A Construct effect has committed. Finish Construct to record the Operation.".into()
            });
        }
        let (space, plan) = payment(action)?;
        if self.removal.is_some() {
            return Some(
                "Choose Done to leave piece management before paying for Construct.".into(),
            );
        }
        let spot = self.spaces.iter().find(|s| s.id == space)?;
        self.construct_payment_requirement(spot, plan, self.construct_balance())
            .err()
            .map(str::to_owned)
    }

    pub(super) fn construct_reason(&self, space: &Space, here: &[&Choice]) -> String {
        if let Err(refusal) = self.construct_space_requirement(space) {
            return refusal.tag.into();
        }
        if let Some(choice) = here.first() {
            if choice.supported {
                return format!("Construct costs {}", resources(CONSTRUCT_COST));
            }
            if !choice.remedies.is_empty() {
                return remedy_line(&choice.remedies);
            }
            return format!("Needs {}", resources(CONSTRUCT_COST));
        }
        // With neither plan offered, there is no closed Casino to open. Placement
        // is blocked by either the supply or a stack made up of two open Casinos.
        if self.casino_inventory() == 0 {
            "No closed or available Casino".into()
        } else {
            "Two open Casinos fill this space".into()
        }
    }

    pub(super) fn construct_choices(&self) -> Vec<Choice> {
        if self.construct_launder_pending() {
            return self.construct_launder_choices();
        }
        if self.removal.is_some() {
            return self.construct_management_choices();
        }
        if self.profit_mode() {
            return self.profit_choices();
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        let mut choices = vec![];
        let available = self.casino_inventory();
        let balance = self.construct_balance();
        let transfer_helps = balance < CONSTRUCT_COST
            && self.balance_after_transfers(SYNDICATE) + self.construct_reserved(None)
                >= CONSTRUCT_COST;
        for space in self
            .spaces
            .iter()
            .filter(|space| self.construct_space_requirement(space).is_ok())
        {
            for plan in ConstructPlan::ALL
                .into_iter()
                .filter(|plan| plan.requirement(space, available).is_ok())
            {
                let refusal = self
                    .construct_payment_requirement(space, plan, balance)
                    .err();
                let explanation = refusal.map_or_else(
                    || {
                        format!(
                            "Pay {} ({balance} → {}). {} in {} (R 3.3.5).",
                            resources(CONSTRUCT_COST),
                            balance - CONSTRUCT_COST,
                            plan.label(),
                            space.name
                        )
                    },
                    str::to_owned,
                );
                let mut choice = self
                    .offer(
                        &format!("construct:{}:{}", space.id, plan.id()),
                        plan.label(),
                        refusal.is_none(),
                        "R 3.3.5",
                        explanation,
                    )
                    .at(&space.id, true)
                    .stopped_by_cost(refusal.is_some() && !transfer_helps);
                if refusal.is_some() && transfer_helps {
                    choice.remedies.push(TRANSFER_REMEDY.to_owned());
                }
                choices.push(choice);
            }
        }
        let paid = self.construct_paid();
        let limited = self.construct_box() == SequenceBox::LimitedOperation;
        let next = self.current_card + 1;
        let record = self.construct_box().record_words();
        let launder_opportunity = self.construct_launder_opportunity();
        let explanation = match (limited, paid.last()) {
            (false, None) if self.profit_committed() => format!(
                "Profit needs Construct in at least one space: pay for a space on the map first (R 4.1). {OWED_POLICY}"
            ),
            (false, Some(_)) if self.profit_committed() => {
                let count = paid.len();
                let unit = if count == 1 { "space" } else { "spaces" };
                format!(
                    "Record {record} after paying in {count} {unit} and using Profit. Syndicate becomes Ineligible for card {next} (R 2.3.4, 2.3.7)."
                )
            }
            (false, None) => format!(
                "Record {record}. {EMPTY_FINISH_POLICY} Syndicate becomes Ineligible for card {next} (R 2.3.7)."
            ),
            (false, Some(_)) => {
                let count = paid.len();
                let unit = if count == 1 { "space" } else { "spaces" };
                format!(
                    "Record {record} after paying in {count} {unit}. Syndicate becomes Ineligible for card {next} (R 2.3.4, 2.3.7)."
                )
            }
            (true, Some(result)) if launder_opportunity => {
                let space = self.spaces.iter().find(|s| s.id == result.space).unwrap();
                format!(
                    "{}. Close Construct's payment step and inspect R 2.3.6 Launder options before Eligibility adjusts (Cash is held on the map after a paid Construct space).",
                    result.summary(&space.name)
                )
            }
            (true, Some(result)) => {
                let space = self.spaces.iter().find(|s| s.id == result.space).unwrap();
                format!(
                    "{}. Syndicate becomes Ineligible for card {next} (R 2.3.7).",
                    result.summary(&space.name)
                )
            }
            (true, None) => {
                "Pay for one space on the map before finishing Limited Construct (R 2.3.5).".into()
            }
        };
        choices.extend(self.use_profit_choice());
        // A Finish that waits for a payment names it when some space can be paid now
        // or after a Resource transfer (honest hints, #525; as Assault's, #524).
        let owes = (limited && paid.is_empty()) || self.profit_owes_space();
        let payable = choices.iter().any(|c| {
            c.action().starts_with("construct:") && (c.supported || !c.remedies.is_empty())
        });
        let mut finish = self.offer(
            FINISH,
            "Finish Construct",
            !owes,
            // Finish then opens Launder's decision (2.3.6), or ends the Construct a
            // Limited Operation (2.3.5) or an Operation (2.3.4) is.
            if limited && launder_opportunity && !paid.is_empty() {
                "R 2.3.6, 3.3.5"
            } else if limited {
                "R 2.3.5, 3.3.5"
            } else {
                "R 2.3.4, 3.3.5"
            },
            explanation,
        );
        if owes && payable {
            finish.remedies.push("Pay for one space".to_owned());
        }
        choices.push(finish);
        choices.push(self.offer(
            "transfer",
            "Resource transfer",
            true,
            TRANSFER_RULE,
            Said::words("Syndicate may give Resources or ask another faction for Resources. The giver decides how much to transfer.").cites(),
        ));
        choices.push(self.syndicate_manage_choice());
        choices.extend(self.voluntary_cash_transfer_choice());
        if self.construct_may_go_back() {
            choices.push(self.construct_back_choice());
        }
        choices
    }

    pub(super) fn construct_back_choice(&self) -> Choice {
        let funding = if self.construct_authorizations().is_empty() {
            ""
        } else {
            " Release the conditional authorizations."
        };
        let withdrawal = if self.transfer.is_some() {
            " Withdraw the pending request."
        } else {
            ""
        };
        let policy = self.limited_policy();
        let mut left = self.clone();
        left.leave_construct();
        let options = Self::back_options(&left, SYNDICATE);
        let mut choice = self.offer(
            BACK,
            "Back to the action choice",
            true,
            "R 2.3.5 · local policy",
            format!("Leave before committing any effect.{withdrawal}{funding} Syndicate may choose {options} ({policy})."),
        );
        choice.owner = SYNDICATE;
        choice
    }

    /// Back: the Construct, its conditional authorizations and any pending request are
    /// withdrawn.
    fn leave_construct(&mut self) {
        self.construct = None;
        self.transfer = None;
    }

    pub(super) fn is_construct_action(action: &str) -> bool {
        action == FINISH
            || action == DECLINE_LAUNDER
            || payment(action).is_some()
            || action == profit::COMMIT
    }

    pub(super) fn construct_payment_notes(&self, action: &str) -> Option<Vec<String>> {
        let (id, plan) = payment(action)?;
        let space = self.spaces.iter().find(|s| s.id == id)?;
        let before_available = self.casino_inventory();
        // The Casinos placed or opened here and the Casinos Available are the
        // preview's ON COMMIT items (`Preview::on_commit`); these are its rule notes.
        let mut notes = vec![
            match plan {
                ConstructPlan::Place => "Control stays as it is: a closed Casino counts for neither Control nor Syndicate's open Casinos until it opens (R 1.4.4, 1.7).",
                ConstructPlan::Open => "Once open, this Casino counts for Control and among Syndicate's open Casinos (R 1.4.4, 1.7).",
            }
            .to_owned(),
        ];
        notes.extend(
            ConstructPlan::ALL
                .into_iter()
                .filter(|other| *other != plan)
                .filter_map(|other| other.requirement(space, before_available).err())
                .map(str::to_owned),
        );
        Some(notes)
    }

    pub(super) fn apply_construct(
        &mut self,
        action: &str,
        next_revision: u64,
    ) -> Result<Option<ConstructFundingReply>, String> {
        match action {
            DECLINE_LAUNDER => {
                let construct = self
                    .construct
                    .as_mut()
                    .filter(|op| op.launder_pending)
                    .ok_or("Construct Launder is not pending.")?;
                construct.launder_pending = false;
                self.record_construct();
                self.transfer = None;
            }
            _ if self.construct_launder_pending() => {
                return Err(self.construct_refusal(action).unwrap_or_else(|| {
                    "Construct payments are closed while Launder is pending (R 2.3.6).".into()
                }));
            }
            _ if self.removal.is_some() => self.apply_construct_management(action)?,
            CONSTRUCT_PLAIN | LIMITED | CONSTRUCT_PROFIT => {
                self.construct = Some(Construct {
                    paid: vec![],
                    side_effect_committed: false,
                    authorizations: vec![],
                    special: if action == CONSTRUCT_PROFIT {
                        Special::Profit(ProfitState::Unused)
                    } else {
                        Special::None
                    },
                    launder_pending: false,
                });
            }
            _ if Self::is_profit_action(action) => self.apply_profit(action)?,
            "remove" => self.removal = Some(Removal::Selecting),
            BACK => self.leave_construct(),
            FINISH => {
                if self.profit_owes_space() {
                    return Err(format!(
                        "Profit needs Construct in at least one space (R 4.1). {OWED_POLICY}"
                    ));
                }
                if self.construct_launder_opportunity() {
                    self.construct
                        .as_mut()
                        .expect("Construct is open")
                        .launder_pending = true;
                } else {
                    self.record_construct();
                }
                self.transfer = None;
            }
            _ if self.transfer.is_some() || action == "transfer" => {
                return self.execute(action, next_revision);
            }
            _ => {
                let (id, plan) = payment(action).ok_or("Unsupported Construct decision.")?;
                let index = self
                    .spaces
                    .iter()
                    .position(|s| s.id == id)
                    .ok_or("Unknown Construct space.")?;
                self.construct_payment_requirement(
                    &self.spaces[index],
                    plan,
                    self.construct_balance(),
                )?;
                let space = &mut self.spaces[index];
                match plan {
                    ConstructPlan::Open => {
                        space.open_casinos(1).expect("A checked closed Casino");
                    }
                    ConstructPlan::Place => {
                        self.available
                            .iter_mut()
                            .find(|p| p.kind == Kind::Casino)
                            .unwrap()
                            .count -= 1;
                        if let Some(group) = space
                            .pieces
                            .iter_mut()
                            .find(|p| p.kind == Kind::Casino && p.state == State::Closed)
                        {
                            group.count += 1;
                        } else {
                            space.pieces.push(Group {
                                faction: SYNDICATE,
                                kind: Kind::Casino,
                                state: State::Closed,
                                count: 1,
                            });
                        }
                    }
                }
                self.resources[SYNDICATE.index()] -= CONSTRUCT_COST;
                self.construct
                    .as_mut()
                    .unwrap()
                    .paid
                    .push(ConstructResolution {
                        space: id.into(),
                        paid: CONSTRUCT_COST,
                        plan,
                    });
            }
        }
        Ok(None)
    }
}

impl Game {
    /// The notes of Syndicate's Construct and Profit, on any card: `None` for a step
    /// that is not Construct's.
    pub(super) fn construct_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        let returns = self.construct_is_open()
            && (action.starts_with("remove:") || action.starts_with("close-casino:"));
        if !Self::is_construct_action(action) && !returns {
            return None;
        }
        let card = self.current_card;
        let ends = if card == 18 {
            "Card 18 ends after Eligibility is adjusted. Card 19 stays in preview (R 2.3.7).".into()
        } else {
            format!(
                "Card {card} ends after Eligibility is adjusted. {} stays in preview (R 2.3.7).",
                titles::title(self.draw_deck[0])
            )
        };
        Some(match action {
            construct::FINISH if after.construct_launder_pending() => vec![
                "Closes Construct's payment step. Because Cash is held on the map after a paid space, R 2.3.6 opens the Launder decision before Eligibility adjusts.".into(),
            ],
            construct::FINISH => {
                let mut notes = vec![];
                if self.construct_paid().is_empty() {
                    notes.push(construct::EMPTY_FINISH_POLICY.into());
                }
                if after.card_adjustment().is_some() {
                    notes.push(ends);
                }
                notes
            }
            construct::DECLINE_LAUNDER => vec![self.construct_decline_note()],
            _ if action == construct::PROFIT_COMMIT => self.profit_notes(after),
            _ if returns => {
                let mut notes = vec!["0 Resources · no Profit.".to_owned()];
                notes.extend(self.holder_return_notes(action));
                notes
            }
            _ => self.construct_payment_notes(action).unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construct_transfer_enforces_recipient_cap_in_both_directions() {
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
            assault::FINISH,
            "syndicate:limited-operation",
        ] {
            game.apply(action).unwrap();
        }
        let mut conditional = game.clone();
        // Reserve incoming room even when the second giver could send 49 on its own.
        conditional.resources = [49, 4, 5, 3];
        for action in ["transfer", "ask:1:2", "authorize:1", "transfer", "ask:0:45"] {
            conditional.apply(action).unwrap();
        }
        let pending = conditional.observe();
        assert_eq!(pending.transfer_terms[0].limit, 45);
        let refused = conditional
            .submit(
                pending.owner,
                pending.revision,
                &format!("{}:authorize:46", pending.revision),
            )
            .unwrap_err();
        assert!(refused.contains("1 Resource conditionally authorized toward that cap"));
        assert_eq!(conditional.observe(), pending);
        conditional.apply("authorize:45").unwrap();
        assert_eq!(conditional.observe().resources, [4, 3, 5, 49]);

        // R 1.8 permits these balances, beyond the Resources available in this
        // two-card slice. This rules-only position tests both directions at 48/49.
        game.resources = [2, 48, 5, 48];
        game.apply("transfer").unwrap();
        let selecting = game.observe();
        assert_eq!(selecting.transfer_terms.len(), 6);
        let from_government = &selecting.transfer_terms[0];
        assert_eq!((from_government.held, from_government.limit), (48, 1));
        game.apply("ask:0:1").unwrap();
        let pending = game.observe();
        assert_eq!(pending.owner, Faction::Government);
        let over_cap = game
            .submit(
                pending.owner,
                pending.revision,
                &format!("{}:authorize:2", pending.revision),
            )
            .unwrap_err();
        assert!(over_cap.contains("Syndicate holds 48 of at most 49 Resources"));
        assert_eq!(game.observe(), pending);
        game.apply("authorize:1").unwrap();
        assert_eq!(game.observe().resources, [1, 48, 5, 49]);

        game.apply("transfer").unwrap();
        let outbound = game.observe();
        let over_cap = game
            .submit(
                outbound.owner,
                outbound.revision,
                &format!("{}:give:1:2", outbound.revision),
            )
            .unwrap_err();
        assert!(over_cap.contains("26July holds 48 of at most 49 Resources"));
        assert_eq!(game.observe(), outbound);
        game.apply("give:1:1").unwrap();
        assert_eq!(game.observe().resources, [1, 49, 5, 48]);
    }

    #[test]
    fn construct_stacks_casinos_separately_and_opens_even_when_inventory_is_empty() {
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "transfer",
            "give:0:4",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
            "assault:havana:syndicate",
            assault::FINISH,
            "syndicate:limited-operation",
        ] {
            game.apply(action).unwrap();
        }
        let havana = game
            .spaces
            .iter()
            .position(|space| space.id == "havana")
            .unwrap();
        let bases = game
            .available
            .iter_mut()
            .find(|piece| piece.faction == Faction::Government && piece.kind == Kind::Base)
            .unwrap();
        bases.count -= 2;
        game.spaces[havana].pieces.push(Group {
            count: 2,
            ..bases.clone()
        });
        let placements = |game: &Game| {
            let view = game.observe();
            view.choices
                .iter()
                .filter(|choice| choice.supported && choice.space() == Some("havana"))
                .map(|choice| choice.action().to_owned())
                .collect::<Vec<_>>()
        };
        // R 1.4.2 permits two non-Casino Bases plus two Casinos.
        assert_eq!(
            placements(&game),
            ["construct:havana:open", "construct:havana:place"]
        );
        let mut filled = game.clone();
        filled.apply("construct:havana:place").unwrap();
        assert_eq!(
            total(&filled.spaces[havana].pieces, SYNDICATE, Kind::Casino),
            2
        );
        assert_eq!(
            total(
                &filled.spaces[havana].pieces,
                Faction::Government,
                Kind::Base
            ),
            2
        );

        // Distribute the seven spare Casinos without exceeding any space's stacking limit.
        let supply = game
            .available
            .iter_mut()
            .find(|piece| piece.kind == Kind::Casino)
            .unwrap();
        assert_eq!(supply.count, 7);
        supply.count = 0;
        for space in game
            .spaces
            .iter_mut()
            .filter(|space| space.terrain != Terrain::EconomicCenter)
            .take(7)
        {
            assert!(total(&space.pieces, SYNDICATE, Kind::Casino) < 2);
            if let Some(group) = space
                .pieces
                .iter_mut()
                .find(|p| p.kind == Kind::Casino && p.state == State::Closed)
            {
                group.count += 1;
            } else {
                space.pieces.push(Group {
                    faction: SYNDICATE,
                    kind: Kind::Casino,
                    state: State::Closed,
                    count: 1,
                });
            }
        }
        assert_eq!(game.spaces[havana].casino_count(State::Closed), 2);
        assert_eq!(placements(&game), ["construct:havana:open"]);
        let view = game.observe();
        let refused = game
            .submit(
                SYNDICATE,
                view.revision,
                &format!("{}:construct:havana:place", view.revision),
            )
            .unwrap_err();
        assert!(refused.contains("already has two Casinos"), "{refused}");
        let refused = game
            .submit(
                SYNDICATE,
                view.revision,
                &format!("{}:construct:camaguey-city:place", view.revision),
            )
            .unwrap_err();
        assert!(
            refused.contains("No Casino in Available Forces"),
            "{refused}"
        );
        assert_eq!(game.observe(), view);
        game.apply("construct:havana:open").unwrap();
        assert_eq!(game.spaces[havana].casino_count(State::Open), 1);
        assert_eq!(game.spaces[havana].casino_count(State::Closed), 1);
        assert_eq!(game.casino_inventory(), 0);
    }

    /// #357: each committed payment is one DONE item in the authority's words, in the
    /// order paid. Construct costs 5 per space (R 3.3.5) and places a closed Casino
    /// where it builds. Card 20 is the played Havana tie (#349's photographs), card 18
    /// Syndicate's Operation Only after Government's Pass (`tests/native/construct.rs`).
    #[test]
    fn each_committed_payment_is_one_done_item() {
        let done = |game: &Game| -> Vec<ResultItem> {
            let view = game.observe();
            view.construct_paid
                .iter()
                .map(|paid| {
                    let space = view.spaces.iter().find(|s| s.id == paid.space).unwrap();
                    paid.done(&space.name)
                })
                .collect()
        };
        let mut card_20 = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain([
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "syndicate:construct-profit",
                "construct:santiago:place",
            ])
        {
            card_20.apply(action).unwrap();
        }
        assert_eq!(
            done(&card_20),
            [ResultItem::new(
                "Santiago de Cuba · paid 5 Resources · placed 1 closed Casino"
            )]
        );
        card_20.apply("construct:pinar-del-rio:place").unwrap();
        assert_eq!(card_20.observe().resources[SYNDICATE.index()], 16 - 2 * 5);
        assert_eq!(
            done(&card_20),
            [
                ResultItem::new("Santiago de Cuba · paid 5 Resources · placed 1 closed Casino"),
                ResultItem::new("Pinar del Río · paid 5 Resources · placed 1 closed Casino"),
            ]
        );

        let mut card_18 = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:construct",
            "construct:camaguey-city:place",
            "construct:havana:place",
        ] {
            card_18
                .apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        assert_eq!(
            done(&card_18),
            [
                ResultItem::new("Camagüey City · paid 5 Resources · placed 1 closed Casino"),
                ResultItem::new("Havana · paid 5 Resources · placed 1 closed Casino"),
            ]
        );
    }

    #[test]
    fn cash_holders_summary_and_decline_note_disambiguate_same_class_holders() {
        let mut game = Game::opening_with_seed(1);
        game.current_card = 22;
        game.draw_deck[0] = 23;
        let havana = game.spaces.iter().position(|s| s.id == "havana").unwrap();
        let santiago = game.spaces.iter().position(|s| s.id == "santiago").unwrap();

        // Two distinct Havana Government Troops each holding 1 Cash.
        game.spaces[havana].cash = vec![
            CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            },
            CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            },
        ];
        assert_eq!(
            game.cash_holders_summary(),
            "Government Troop in Havana (1 Cash) and 2nd Government Troop in Havana (1 Cash)"
        );
        assert_eq!(
            game.construct_decline_note(),
            "Cash stays with its current holders: Government Troop in Havana (1 Cash) and 2nd Government Troop in Havana (1 Cash) (R 4.5.2). Card 22 ends after Eligibility is adjusted; Radio Rebelde remains in preview (R 2.3.7)."
        );

        // Mixed stacked Cash on same-class holders, plus different-class holders in Havana
        // and a same-class holder in another space (ordinals reset per space and class).
        game.spaces[havana].cash = vec![
            CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 2,
            },
            CashHolder {
                faction: Faction::Government,
                kind: Kind::Police,
                state: State::Ordinary,
                cash: 1,
            },
            CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            },
        ];
        game.spaces[santiago].cash = vec![CashHolder {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            cash: 1,
        }];
        assert_eq!(
            game.cash_holders_summary(),
            "Government Troop in Havana (2 Cash), Government Police cube in Havana (1 Cash), 2nd Government Troop in Havana (1 Cash) and Government Troop in Santiago de Cuba (1 Cash)"
        );

        // Different Guerrilla faces are distinct classes; same-face Guerrillas in one space
        // disambiguate by ordinal.
        game.spaces[santiago].cash.clear();
        game.spaces[havana].cash = vec![
            CashHolder {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 2,
            },
            CashHolder {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: State::Active,
                cash: 1,
            },
            CashHolder {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            },
        ];
        assert_eq!(
            game.cash_holders_summary(),
            "Underground Directorio Guerrilla in Havana (2 Cash), Active Directorio Guerrilla in Havana (1 Cash) and 2nd Underground Directorio Guerrilla in Havana (1 Cash)"
        );
    }
}
