//! Ordinary paid Rally (R 3.1, 3.3.1, 4.5.2).
use super::cash::{Pick, cash_words};
use super::rally::guerrilla;
use super::rally_exchange::{ExchangeStep, PendingExchange, exchange_rows};
use super::*;

pub(super) const START: &str = "directorio:rally";
/// Directorio's one-space Limited Rally as 2nd Eligible after an Operation
/// (R 2.3.4–5, 3.3.1). It opens the same paid Rally as [`START`].
pub(crate) const LIMITED: &str = "directorio:limited-operation";
/// The local policies that Limited Rally inherits from Limited Construct (#215), extended
/// by #523: Back before the first committed effect, its one required payment, and
/// partial funding.
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #523, #530";
/// Syndicate's ordinary paid Rally, which Profit, Muscle or Bribe may accompany
/// (R 2.3.4, 3.3.1, 4.5.1, 4.5.3, 4.5.4; #556, #558, #559).
pub(super) const SYNDICATE_START: &str = "syndicate:rally";
/// Syndicate's one-space Limited Rally (R 2.3.5, 3.3.1; #556). Limited
/// Construct holds `syndicate:limited-operation`.
pub(crate) const SYNDICATE_LIMITED: &str = "syndicate:limited-rally";
pub(super) const FINISH: &str = "paid-rally:finish";
pub(super) const PAYMENT: &str = "paid-rally:";
pub(super) const COST: u8 = 1;
/// What a payment's preview says it does.
const PAYS: &str = "Pay 1 Resource and use this space for Rally (R 3.1, 3.3.1).";
/// The remedy of a Limited Rally's Finish before its one payment (#523).
const LIMITED_REMEDY: &str = "Pay for one Rally space";

impl RallyResolution {
    /// A paid Rally space as the executing faction's DONE item (spec #353): the space, what it
    /// paid and what Rally did there, such as "Camagüey Province · paid 1 Resource ·
    /// placed 1 Underground Guerrilla". A procedure that moved nothing (placing none,
    /// or flipping none) is no change, so the item states only the payment and a rule
    /// note says what Rally did ([`RallyResolution::paid_note`]; OPS-4 resume, item 7).
    pub fn paid_done(&self, space_name: &str, faction: Faction) -> ResultItem {
        let paid = format!("{space_name} · {}", payment::paid_words(self.paid));
        if !self.action.changes() {
            return ResultItem::new(paid);
        }
        let line = self.action.line(space_name, faction);
        ResultItem::new(format!("{paid} · {}", self.action.done()))
            .drawn(line.say(payment::paid_brief(self.paid)))
    }

    /// A paid space whose Rally moved nothing, or a flip that carried Cash Underground,
    /// as a rule note.
    pub fn paid_note(&self, space_name: &str, faction: Faction) -> Option<String> {
        match self.action {
            RallyAction::Place(0) => Some(format!("{space_name}: Rally placed no Guerrillas.")),
            RallyAction::FlipUnderground(0) => Some(format!(
                "{space_name}: Rally flipped no Guerrillas Underground."
            )),
            _ => self.carried_note(space_name, faction),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaidRally {
    pub faction: Faction,
    pub resolutions: Vec<RallyResolution>,
    /// A space paid ahead for before a Launder, to be resolved before any other (R 2.3.6).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) ahead: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub pending_exchange: Option<PendingExchange>,
    /// The Special Activity this Rally may take: Syndicate's ordinary Rally
    /// (R 2.3.5, 4.1; #556). `None` for every other Rally.
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) activity: Option<SyndicateActivity>,
}

impl PaidRally {
    pub(super) fn new(faction: Faction) -> Self {
        Self {
            faction,
            resolutions: Vec::new(),
            ahead: None,
            pending_exchange: None,
            activity: None,
        }
    }

    /// This Rally with a Special Activity open to it, unused.
    pub(super) fn with_activity(mut self) -> Self {
        self.activity = Some(SyndicateActivity::Unused);
        self
    }

    fn resolution(&self, space: &Space) -> Option<&RallyResolution> {
        self.resolutions.iter().find(|step| step.space == space.id)
    }

    fn used(&self, space: &Space) -> bool {
        self.resolution(space).is_some()
    }

    /// Why Rally cannot resolve in `space`, or `None` where the rules leave it open.
    pub(super) fn space_refusal(&self, space: &Space) -> Option<String> {
        if self.ahead.as_ref().is_some_and(|ahead| *ahead != space.id) {
            return Some("Resolve the already paid Rally space first (R 3.1).".into());
        }
        if let Some(step) = self.resolution(space) {
            return Some(if step.paid == 0 {
                format!("Free Rally was already resolved in {} (R 3.1).", space.name)
            } else {
                format!("Rally was already paid in {} (R 3.1).", space.name)
            });
        }
        exclusion(space, self.faction).map(str::to_owned)
    }

    pub(super) fn committed(&self) -> bool {
        !self.resolutions.is_empty() || self.ahead.is_some()
    }

    /// This Rally as [`Observation::paid_rally`] publishes it.
    pub(super) fn view(&self, side_effect: bool, finished: bool) -> PaidRallyView {
        PaidRallyView {
            faction: self.faction,
            resolutions: self.resolutions.clone(),
            committed_side_effect: side_effect,
            ahead: self.ahead.clone(),
            finished,
            pending_exchange: self.pending_exchange.clone(),
            activity: self.activity.clone(),
        }
    }
}

/// A paid Rally as [`Observation::paid_rally`] publishes it: the currently executing one, or
/// the last non-laundered one finished on the card (never a paused Rally waiting underneath
/// a Launder's free Operation, nor a finished Launder free Rally).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaidRallyView {
    pub faction: Faction,
    pub resolutions: Vec<RallyResolution>,
    pub(super) committed_side_effect: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahead: Option<String>,
    finished: bool,
    pub pending_exchange: Option<PendingExchange>,
    pub(super) activity: Option<SyndicateActivity>,
}

impl PaidRallyView {
    /// Whether Rally is the currently executing Operation (before Finish).
    pub fn payment_open(&self) -> bool {
        !self.finished
    }
}

pub(super) fn payment(action: &str) -> Option<(&str, RallyAction)> {
    rally::procedure(action.strip_prefix(PAYMENT)?)
}

fn exclusion(space: &Space, faction: Faction) -> Option<&'static str> {
    if space.terrain == Terrain::EconomicCenter {
        return Some("No Rally in economic centers.");
    }
    match (faction, space.support) {
        (Faction::Directorio, -2) => Some("Active Opposition blocks Rally."),
        (Faction::M26, 1) => Some("Passive Support blocks Rally."),
        (Faction::M26 | Faction::Directorio, 2) => Some("Active Support blocks Rally."),
        _ => None,
    }
}

/// Whether Rally may flip `faction`'s Guerrillas in `space`: where it has a Base, for
/// Syndicate an open Casino (R 1.4.4, 3.3.1).
fn may_flip(space: &Space, faction: Faction) -> bool {
    if faction == Faction::Syndicate {
        space.casino_count(State::Open) > 0
    } else {
        total(&space.pieces, faction, Kind::Base) > 0
    }
}

impl Game {
    fn paid_rally_transfer_choice(&self, rally: &PaidRally) -> Choice {
        let name = rally.faction.name();
        self.offer(
            "transfer",
            "Resource transfer",
            true,
            TRANSFER_RULE,
            format!("{name} may give or ask for Resources. Only their giver can authorize them (R 1.5.1)."),
        )
    }

    /// The faction's voluntary removal in its open Rally, as each menu of the Rally offers it
    /// (R 1.4.1). Before Rally's first payment a removal commits the attempt, so it must leave
    /// the Resource that payment needs (Limited Construct's policy; #563 for every Rally),
    /// with a Base exchange pending too (#757). Where the faction has no space to Rally in, it
    /// waits for Subvert to make one (#818).
    fn paid_rally_removal_choice(&self, rally: &PaidRally) -> Choice {
        if let Some(refused) = self.laundered_removal_refusal() {
            return refused;
        }
        let faction = rally.faction;
        let name = faction.name();
        let cost = if self.operations.free() { 0 } else { COST };
        if self.rally_payment_owed()
            && let Some(no_space) = self.no_rally_space(faction)
        {
            let policy = self.rally_policy();
            return self
                .offer(
                    "remove",
                    "Remove own pieces",
                    false,
                    Game::removal_rule(faction),
                    format!("{no_space} A voluntary removal would commit Rally ({policy})."),
                )
                .after_step("Subvert a Province first");
        }
        let waits = self.rally_payment_owed() && self.resources[faction.index()] < cost;
        let words = if waits {
            let policy = self.rally_policy();
            Said::words(if self.operations.limited() {
                format!(
                    "Limited Rally needs 1 {name} Resource for its one space before {name} removes pieces ({policy})."
                )
            } else {
                format!(
                    "Rally needs 1 {name} Resource for a space before {name} removes pieces ({policy})."
                )
            })
        } else if faction == Faction::Syndicate {
            Said::words("Choose a Syndicate group on the map. Close open Casinos in place or return pieces to Available Forces.").cites()
        } else {
            Said::words(format!(
                "{name} may return its own pieces to Available Forces during Rally."
            ))
            .cites()
        };
        let mut removal = self
            .offer(
                "remove",
                if faction == Faction::Syndicate {
                    "Manage own pieces"
                } else {
                    "Remove own pieces"
                },
                !waits,
                Game::removal_rule(faction),
                words,
            )
            .refused_as(Refusal::Rules);
        // As for a space's payment: a transfer can fund the one the removal waits for.
        if waits && self.balance_after_transfers(faction) >= cost {
            removal.needs_transfer();
        }
        removal
    }

    /// The open paid Rally's choices.
    ///
    /// Precedence: voluntary removal → open Syndicate Special Activity → open Resource transfer →
    /// ordinary payment or pending Base exchange.
    pub(super) fn open_paid_rally_choices(&self, rally: &PaidRally) -> Vec<Choice> {
        if self.removal.is_some() {
            return self.removal_menu();
        }
        if self.profit_mode() {
            return self.profit_choices();
        }
        if self.muscle_mode() {
            return self.muscle_choices();
        }
        if self.bribe_mode() {
            return self.bribe_choices();
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        let mut choices = self.paid_rally_choices(rally);
        choices.extend(self.use_profit_choice());
        choices.extend(self.use_muscle_choice());
        choices.extend(self.use_bribe_choice());
        if rally.faction == Faction::M26 && rally.pending_exchange.is_none() {
            choices.extend(self.infiltrate_offer());
        }
        if rally.faction == Faction::Directorio && rally.pending_exchange.is_none() {
            let balance = self.resources[Faction::Directorio.index()];
            choices.extend(self.subvert_offer(self.operations.limited(), |gain| {
                !self.rally_payment_owed() || balance.saturating_add(gain) >= COST
            }));
        }
        if rally.faction == Faction::Syndicate && self.operations.limited() {
            // As Subvert's refusal inside a Limited Rally (R 2.3.5).
            choices.push(self.limited_profit_choice());
            choices.push(self.limited_muscle_choice());
            choices.push(self.limited_bribe_choice());
        }
        choices.extend(self.launder_offer());
        choices
    }

    fn paid_rally_choices(&self, rally: &PaidRally) -> Vec<Choice> {
        if let Some(pending) = &rally.pending_exchange {
            let mut choices = self.pending_exchange_choices(pending);
            choices.push(self.paid_rally_transfer_choice(rally));
            choices.push(self.paid_rally_removal_choice(rally));
            return choices;
        }
        let faction = rally.faction;
        let name = faction.name();
        let available = total(&self.available, faction, Kind::Guerrilla);
        let available_bases = total(&self.available, faction, Kind::Base);
        let balance = self.resources[faction.index()];
        let free = self.operations.free();
        let paid_before = rally.ahead.is_some();
        let cost = if free || paid_before { 0 } else { COST };
        let can_pay = balance >= cost;
        let payment = if free {
            "R 3.1.2, 3.3.1. Free.".into()
        } else if paid_before {
            "R 3.3.1. Already paid.".into()
        } else if can_pay {
            "R 3.3.1. Pay 1 Resource and use this space.".into()
        } else {
            format!("R 3.3.1. Needs 1 {name} Resource.")
        };
        let mut choices = Vec::new();
        // A Limited Rally stops offering spaces after its one resolved space (R 2.3.5).
        let limited_resolved = self.limited_rally_resolved(rally);
        for space in &self.spaces {
            if limited_resolved
                || rally.used(space)
                || exclusion(space, faction).is_some()
                || rally.ahead.as_ref().is_some_and(|ahead| *ahead != space.id)
            {
                continue;
            }
            let space_start = choices.len();
            let eff = self.effective_space(space);
            let bases = total(&space.pieces, faction, Kind::Base);
            let population = space.population;
            let (quantities, arithmetic) = if bases > 0 {
                let ceiling = rally::recruitment_ceiling(faction, bases, population);
                let limit = ceiling.min(available);
                let base_name = if bases == 1 { "Base" } else { "Bases" };
                let total = if faction == Faction::M26 {
                    format!("2 × {bases} {base_name} + 2 × {population} population")
                } else {
                    format!("{bases} {base_name} + {population} population")
                };
                let arithmetic = if limit < ceiling {
                    format!("{total} = {ceiling}. Available: {limit}.")
                } else {
                    format!("{total} allows up to {limit}.")
                };
                (0..=limit, arithmetic)
            } else {
                (
                    1..=available.min(1),
                    "Place one Available Guerrilla Underground.".into(),
                )
            };
            for quantity in quantities {
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}:place:{quantity}", space.id),
                        RallyAction::Place(quantity).description(),
                        can_pay,
                        "R 3.3.1",
                        Said::words(&arithmetic).line(&payment),
                    )
                    .at(&space.id, quantity > 0)
                    .stopped_by_cost(!can_pay),
                );
            }
            for row in exchange_rows(&eff, faction, available_bases) {
                let (rule, said) = match row.asks {
                    None => (
                        "R 3.3.1",
                        "Return the selected Guerrillas to Available and place 1 Base.".to_owned(),
                    ),
                    Some(asks) => (
                        "R 3.3.1, 4.5.2",
                        format!(
                            "{asks} {}",
                            if free || paid_before {
                                "before the Base is placed."
                            } else {
                                "before paying."
                            }
                        ),
                    ),
                };
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}", row.step),
                        row.label,
                        can_pay,
                        rule,
                        Said::words(said).line(&payment),
                    )
                    .at(&space.id, true)
                    .stopped_by_cost(!can_pay),
                );
            }
            if may_flip(space, faction) {
                let turned = Pick::all(&eff, guerrilla(faction, State::Active));
                let (active, carried) = (turned.count, turned.cash(&eff));
                let effect = match active {
                    0 => "No Guerrillas change face.".to_owned(),
                    1 if carried > 0 => format!(
                        "Turn 1 Active Guerrilla Underground ({} moves with it and stays {name}'s, R 4.5.2).",
                        cash_words(carried)
                    ),
                    1 => "Turn 1 Active Guerrilla Underground.".to_owned(),
                    _ if carried > 0 => format!(
                        "Turn every Active Guerrilla Underground ({} moves with them and stays {name}'s, R 4.5.2).",
                        cash_words(carried)
                    ),
                    _ => "Turn every Active Guerrilla Underground.".to_owned(),
                };
                let flip = RallyAction::FlipUnderground(active);
                let label = if active == 0 {
                    "Turn all Guerrillas Underground".into()
                } else {
                    flip.description()
                };
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}:flip:{active}", space.id),
                        label,
                        can_pay,
                        "R 3.3.1",
                        Said::words(effect).line(&payment),
                    )
                    .at(&space.id, active > 0)
                    .stopped_by_cost(!can_pay),
                );
            }
            // If a space paid ahead before a Launder now has no Guerrilla Available (and no Base
            // or Casino), allow resolving it with 0 placed so the player may return a Guerrilla
            // first or finish the paid space cleanly (local policy, #807).
            if paid_before && choices.len() == space_start {
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}:place:0", space.id),
                        RallyAction::Place(0).description(),
                        true,
                        "R 3.3.1",
                        Said::words(
                            "No Guerrilla is Available; return one from the map first, or place none.",
                        )
                        .line(&payment),
                    )
                    .at(&space.id, false),
                );
            }
            if !paid_before && choices.len() > space_start {
                choices.extend(self.launder_before_space(launder::RALLY, space, cost));
            }
        }
        // An unaffordable space opens once another faction authorizes a transfer, while
        // any of them has a Resource to give (R 1.5.1), so the map marks it blocked with
        // that remedy, as Terror's spaces (#522). Finish needs a paid space (#563).
        if !can_pay && self.balance_after_transfers(faction) >= cost {
            for payment in &mut choices {
                payment.needs_transfer();
                // A named remedy: no longer stopped by its cost alone (`Site::unpayable`).
                if let Some(site) = &mut payment.site {
                    site.unpayable = false;
                }
            }
        }
        choices.push(self.paid_rally_transfer_choice(rally));
        choices.push(self.paid_rally_removal_choice(rally));
        if !self.operations.committed() {
            choices.push(self.paid_rally_back_choice(rally));
        }
        if self.operations.limited() {
            let finish = self.limited_rally_finish(rally, &choices);
            choices.push(finish);
            return choices;
        }
        let ahead = rally.ahead.as_deref().map(|id| &self.space_named(id).name);
        let handoff = self.paid_rally_handoff();
        let finish_rule = if ahead.is_some() {
            "R 3.1, 3.3.1"
        } else if handoff.is_some() {
            "R 2.3.4–5, 3.1, 3.3.1"
        } else {
            "R 2.3.7, 3.1, 3.3.1"
        };
        let explanation = if let Some(ahead) = ahead {
            format!("Resolve Rally in {ahead}, which {name} has paid for, before finishing.")
        } else if let Some(activity) = self.activity_owing_space() {
            format!(
                "{} needs Rally in at least one space: pay for a space on the map first (R 4.1). {}",
                activity.name(),
                syndicate_activity::owed_policy(activity, Operation::Rally)
            )
        } else if rally.resolutions.is_empty() {
            // Executing nothing in any space is no Operation (#563).
            format!(
                "Pay for a space on the map before finishing Rally ({}).",
                super::NEEDS_A_SPACE_SOURCE
            )
        } else if let Some(next) = handoff
            && (self.infiltrated()
                || self.subverted()
                || self.syndicate_activity_committed().is_some())
        {
            format!(
                "Record Operation + Special Activity. {} can Pass, choose a Limited Operation, or play the Event as 2nd Eligible (R 2.3.4–5).",
                next.name()
            )
        } else if let Some(next) = handoff {
            format!(
                "Record Operation Only. {} can Pass or choose a Limited Operation as 2nd Eligible. {} remains open (R 2.3.4–5).",
                next.name(),
                super::titles::title(self.current_card)
            )
        } else {
            let finishing = self.finishing();
            let spaces = rally.resolutions.len();
            let unit = if spaces == 1 { "space" } else { "spaces" };
            let used = self
                .operations
                .current()
                .and_then(|operation| operation.special_activity())
                .map_or(String::new(), |activity| {
                    format!(" and using {}", activity.name())
                });
            format!(
                "Record {} after paying in {spaces} {unit}{used}. {name} becomes Ineligible{} (R 2.3.4, 2.3.7).",
                finishing.box_taken().record_words(),
                self.for_preview_card(),
            )
        };
        let owes = rally.resolutions.is_empty();
        let blocked = owes || ahead.is_some();
        let finish_rule = if owes && ahead.is_none() {
            super::NEEDS_A_SPACE_RULE
        } else {
            finish_rule
        };
        let mut finish = self
            .offer(FINISH, "Finish Rally", !blocked, finish_rule, explanation)
            .refused_as(if ahead.is_some() {
                Refusal::EarlierStep
            } else {
                Refusal::PayFirst
            });
        if let Some(ahead) = ahead {
            finish.remedies.push(format!("Rally in {ahead} first"));
        } else if owes && Self::rally_payment_offered(&choices) {
            finish.remedies.push(LIMITED_REMEDY.to_owned());
        }
        choices.push(finish);
        choices
    }

    /// Limited Rally's Finish: it needs the one space, then records the Limited Operation (or
    /// resumes the interrupted Operation when free from a Launder).
    fn limited_rally_finish(&self, rally: &PaidRally, offered: &[Choice]) -> Choice {
        let name = rally.faction.name();
        let free = self.operations.free();
        let ahead = rally.ahead.as_deref().map(|id| &self.space_named(id).name);
        let (supported, refusal, explanation) = if let Some(ahead) = ahead {
            (
                false,
                Refusal::EarlierStep,
                format!(
                    "Resolve Rally in {ahead}, which {name} has paid for, before finishing (R 3.1)."
                ),
            )
        } else {
            match rally.resolutions.first() {
                None if free => (
                    false,
                    Refusal::EarlierStep,
                    "Rally in one space on the map before finishing.".into(),
                ),
                None => (
                    false,
                    Refusal::PayFirst,
                    format!(
                        "Pay for one space on the map before finishing Limited Rally (R 2.3.5; {LIMITED_POLICY})."
                    ),
                ),
                Some(step) if free => (
                    true,
                    Refusal::PayFirst,
                    format!(
                        "Rallied in {} (free). {}",
                        self.space_named(&step.space).name,
                        self.finishing().records(self.current_card)
                    ),
                ),
                Some(step) => (
                    true,
                    Refusal::PayFirst,
                    format!(
                        "{} after paying in {}. {name} becomes Ineligible, and card {} settles (R 2.3.5, 2.3.7).",
                        self.finishing().box_taken().records(),
                        self.space_named(&step.space).name,
                        self.current_card
                    ),
                ),
            }
        };
        let rule = if free {
            "R 2.3.5, 2.3.6, 3.3.1"
        } else {
            "R 2.3.5, 2.3.7, 3.3.1"
        };
        let mut finish = self
            .offer(FINISH, "Finish Rally", supported, rule, explanation)
            .refused_as(refusal);
        if let Some(ahead) = ahead {
            finish.remedies.push(format!("Rally in {ahead} first"));
        } else if !supported && free && Self::rally_payment_offered(offered) {
            finish.remedies.push("Rally in 1 space first".to_owned());
        } else if !supported && Self::rally_payment_offered(offered) {
            finish.remedies.push(LIMITED_REMEDY.to_owned());
        }
        finish
    }

    /// Whether a Rally space can be paid for now or after a remedy, so that Finish's
    /// refusal can name paying for one as its remedy.
    fn rally_payment_offered(offered: &[Choice]) -> bool {
        offered
            .iter()
            .filter(|c| c.action().starts_with(PAYMENT))
            .any(|c| c.supported || !c.remedies.is_empty())
    }

    /// The faction that becomes 2nd Eligible when this paid Rally finishes: the next
    /// Eligible faction yet to act, when the Rally is the card's 1st Eligible action
    /// (R 2.3.4–5). `None` when the Rally is the 2nd Eligible action and so ends the
    /// card (R 2.3.7).
    pub(super) fn paid_rally_handoff(&self) -> Option<Faction> {
        let rally = self.operations.rally()?;
        if self
            .sequence
            .first_non_pass()
            .is_some_and(|first| first.faction != rally.faction)
        {
            return None;
        }
        self.pass_successor(rally.faction)
    }

    /// Whether `rally` can pay for a space now: it holds the cost, and some space it may
    /// select and has not used takes a Guerrilla from Available Forces or a flip
    /// (R 3.1, 3.3.1).
    pub(super) fn rally_space_payable(&self, rally: &PaidRally) -> bool {
        let faction = rally.faction;
        let available = total(&self.available, faction, Kind::Guerrilla) > 0;
        self.resources[faction.index()] >= COST
            && self.spaces.iter().any(|space| {
                !rally.used(space)
                    && exclusion(space, faction).is_none()
                    && (available || may_flip(space, faction))
            })
    }

    /// Why the rules leave `faction` no City or Province to Rally in, or `None` where it has one
    /// (R 3.3.1). Neither its Resources nor its Available Forces matter: a transfer can bring the
    /// one, and a voluntary removal the other (R 1.4.1, 1.5.1).
    fn no_rally_space(&self, faction: Faction) -> Option<String> {
        (self.spaces.iter())
            .all(|space| exclusion(space, faction).is_some())
            .then(|| {
                let levels = if faction == Faction::M26 {
                    "has Support"
                } else {
                    "is at Active Support or Active Opposition"
                };
                format!(
                    "Every City and Province {levels}, so {} has no space to Rally in.",
                    faction.name()
                )
            })
    }

    /// Whether `faction` has at least one immediately playable free Limited Rally space without
    /// first returning a piece to Available Forces (which waits until after a Launder's first
    /// effect; local policy, #806, #807).
    pub(super) fn has_free_rally_space(&self, faction: Faction) -> bool {
        let available = total(&self.available, faction, Kind::Guerrilla);
        let available_bases = total(&self.available, faction, Kind::Base);
        self.spaces.iter().any(|space| {
            exclusion(space, faction).is_none()
                && (available > 0
                    || may_flip(space, faction)
                    || !exchange_rows(&self.effective_space(space), faction, available_bases)
                        .is_empty())
        })
    }

    /// Why `faction` cannot open a Rally, or `None` where it can.
    pub(super) fn rally_opening_refusal(&self, faction: Faction, limited: bool) -> Option<Said> {
        (self.no_rally_space(faction))
            .filter(|_| limited || !self.subvert_gives_rally_a_space(faction))
            .map(Said::stop)
    }

    /// Whether Subvert inside a full Rally can set a Province to Neutral for `faction` to Rally
    /// in (R 4.1, 4.4.1).
    fn subvert_gives_rally_a_space(&self, faction: Faction) -> bool {
        faction == Faction::Directorio && self.may_subvert_a_province()
    }

    /// Whether the open paid Rally still owes a paid space before Finish: a Limited
    /// Rally's one space, an ordinary Rally's first (R 2.3.4, 3.1; #563).
    pub(super) fn rally_payment_owed(&self) -> bool {
        self.operations
            .rally()
            .is_some_and(|rally| rally.resolutions.is_empty() && rally.ahead.is_none())
    }

    /// The policy behind the open paid Rally's Back and removal wait.
    pub(super) fn rally_policy(&self) -> &'static str {
        if self.operations.limited() {
            LIMITED_POLICY
        } else {
            super::ORDINARY_POLICY
        }
    }

    /// Whether the open Rally is a Limited Rally that has resolved its one space.
    fn limited_rally_resolved(&self, rally: &PaidRally) -> bool {
        !rally.resolutions.is_empty() && self.operations.limited()
    }

    /// Why a Rally step is refused that the menu does not list: a Syndicate Special Activity
    /// or a second space of a Limited Rally (R 2.3.5, 2.3.6). `None` for any other step.
    pub(super) fn paid_rally_refusal(&self, action: &str) -> Option<String> {
        let rally = self.operations.rally()?;
        if rally.faction == Faction::Syndicate
            && self.operations.limited()
            && (Self::is_profit_action(action)
                || Self::is_muscle_action(action)
                || Self::is_bribe_action(action))
        {
            return Some(format!("{NO_LIMITED_ACTIVITY} (R 2.3.5)"));
        }
        (payment(action).is_some()
            && self.limited_rally_resolved(rally)
            && rally.pending_exchange.is_none())
        .then(|| {
            let resolved = &self.space_named(&rally.resolutions[0].space).name;
            if self.operations.free() {
                format!(
                    "Free Limited Rally resolves in just one space, and {resolved} is resolved (R 2.3.5, 2.3.6). {}",
                    self.finishing().to_record()
                )
            } else {
                format!(
                    "Limited Rally pays in just one space, and {resolved} is paid. Finish Rally to record the Limited Operation (R 2.3.5)."
                )
            }
        })
    }

    /// Rally's Back, before its first effect; it withdraws a pending request.
    pub(super) fn paid_rally_back_choice(&self, rally: &PaidRally) -> Choice {
        if self.operations.laundered() {
            return self.laundered_back_choice("back-to-choice");
        }
        let faction = rally.faction;
        let name = faction.name();
        let limited = self.operations.limited();
        let explanation = if self.transfer.is_some() {
            let policy = if limited {
                LIMITED_POLICY
            } else {
                "local policy, #284"
            };
            format!(
                "Withdraw the pending request and reconsider the action while Rally has no committed effects ({policy}). {TRANSFERS_STAND}"
            )
        } else if limited {
            format!(
                "Reconsider the action before Limited Rally's first Operation effect. {TRANSFERS_STAND} {name} may choose Pass or another option ({LIMITED_POLICY})."
            )
        } else {
            let effects = if faction == Faction::Syndicate {
                "a paid space, a committed Profit, Muscle or Bribe, a removal or a closed Casino"
            } else {
                "a paid space or a removal"
            };
            format!(
                "Reconsider the action before Rally's first effect, {effects}; a Resource transfer is not one (local policy, #284; owner's decision of 2026-12-10, #531). {TRANSFERS_STAND}"
            )
        };
        let mut back = self.offer(
            "back-to-choice",
            "Back to the action choice",
            true,
            if limited {
                LIMITED_BACK_RULE
            } else {
                WITHDRAW_RULE
            },
            explanation,
        );
        back.owner = faction;
        back
    }

    pub(super) fn paid_rally_space_reason(
        &self,
        rally: &PaidRally,
        space: &Space,
        here: &[&Choice],
    ) -> String {
        let faction = rally.faction;
        if let Some(reason) = self.exchange_space_reason(space) {
            return reason;
        }
        if let Some(ahead) = rally.ahead.as_deref() {
            if ahead == space.id {
                "Paid · resolve Rally here".into()
            } else {
                "Resolve the paid space first".into()
            }
        } else if let Some(step) = rally.resolution(space) {
            if step.paid == 0 {
                "Free Rally resolved (R 3.1).".into()
            } else {
                "Rally paid here (R 3.1).".into()
            }
        } else if let Some(reason) = exclusion(space, faction) {
            reason.into()
        } else if self.limited_rally_resolved(rally) {
            "Limited Rally: 1 space (R 2.3.5).".into()
        } else if here.is_empty() {
            "No Guerrillas in Available Forces.".into()
        } else if self.operations.free() {
            "Rally is free (R 3.1.2).".into()
        } else if self.resources[faction.index()] < COST {
            format!("Needs 1 {} Resource.", faction.name())
        } else {
            "Rally costs 1 Resource (R 3.3.1).".into()
        }
    }

    pub(super) fn apply_paid_rally(
        &mut self,
        space: &str,
        action: RallyAction,
    ) -> Result<(), String> {
        let rally = self.operations.rally().ok_or("Paid Rally is not open.")?;
        let faction = rally.faction;
        let paid_before = rally.ahead.is_some();
        let free = self.operations.free();
        let carried_cash = match action {
            RallyAction::FlipUnderground(n) if n > 0 => {
                let space = self.space_named(space);
                Pick::all(space, guerrilla(faction, State::Active)).cash(space)
            }
            RallyAction::ReplaceWithBase {
                underground,
                active,
            } => {
                let target = self.space_named(space);
                if target.free(guerrilla(faction, State::Underground)) < underground
                    || target.free(guerrilla(faction, State::Active)) < active
                {
                    return Err(
                        "R 4.5.2: choose the Cash-holding Guerrilla(s) to return and where their Cash goes."
                            .into(),
                    );
                }
                0
            }
            _ => 0,
        };
        let step = RallyResolution {
            space: space.into(),
            action,
            paid: if free { 0 } else { COST },
            cash_moves: vec![],
            carried_cash,
        };
        // The checked submission already verified cost, Available Forces,
        // qualification and that this space is unused. Charge after changing pieces.
        self.change_rally_pieces(faction, &step)?;
        if !paid_before {
            self.operations.pay(COST, &mut self.resources);
        }
        let rally = self.operations.rally_mut().expect("Paid Rally is open");
        rally.ahead = None;
        rally.resolutions.push(step);
        Ok(())
    }

    #[cfg(all(test, feature = "tabletop"))]
    pub(crate) fn paid_rally_for_test(&mut self, faction: Faction) {
        self.operations
            .set_steps(Steps::Rally(PaidRally::new(faction)));
    }

    pub(super) fn paid_rally_placement(
        &self,
        after: &Self,
        action: RallyAction,
    ) -> Vec<AvailableForcesChange> {
        let Some(rally) = self.operations.rally() else {
            return vec![];
        };
        let faction = rally.faction;
        let (kind, state, count) = match action {
            RallyAction::Place(n) if n > 0 => (Kind::Guerrilla, State::Underground, n),
            RallyAction::ReplaceWithBase { .. } => (Kind::Base, State::Ordinary, 1),
            _ => return vec![],
        };
        vec![AvailableForcesChange {
            piece: Group {
                faction,
                kind,
                state,
                count,
            },
            from: total(&self.available, faction, kind),
            to: total(&after.available, faction, kind),
        }]
    }
}

impl Game {
    /// What a paid Rally step's preview states besides its computed changes, on any
    /// card: a payment's cost and the Cash its flipped Guerrillas carry (R 3.3.1, 4.5.2),
    /// an exchange, the Finish that opens Launder or pays for no space, the declined
    /// Launder, and a removal before Rally (R 1.4.1). `None` for another step.
    pub(super) fn paid_rally_notes(&self, after: &Game, action: &str) -> Option<Vec<Note>> {
        let mut notes = said::Notes::default();
        let pays_note = || {
            if self.operations.free() {
                "Free Rally space (R 3.1.2, 3.3.1)."
            } else if self.operations.rally().is_some_and(|r| r.ahead.is_some()) {
                "Rally space was already paid for (R 3.1, 3.3.1)."
            } else {
                PAYS
            }
        };
        if payment(action).is_some() {
            notes.push(pays_note());
        } else if ExchangeStep::parse(action) == Some(ExchangeStep::Commit) {
            notes.push(pays_note());
            notes.extend(self.exchange_notes());
        } else if action == FINISH {
            if after.card_adjustment().is_some() {
                notes.push(self.card_ends_note());
            }
        } else if self.operations.rally().is_some()
            && (action.starts_with("remove:") || action.starts_with("close-casino:"))
        {
            notes.push("R 1.4.1: after Done, Rally uses the remaining pieces.");
            notes.extend(self.holder_return_notes(action));
            notes.extend(self.exchange_removal_notes(after));
        } else {
            return None;
        }
        Some(notes.into_vec())
    }

    /// The rule notes under a Rally commit's ON COMMIT list: an exchange, a free Rally's too.
    /// `None` for another step.
    pub(super) fn rally_commit_rule_notes(&self, action: &str) -> Option<Vec<String>> {
        let commits = ExchangeStep::parse(action) == Some(ExchangeStep::Commit);
        commits.then(|| {
            let pays = action.starts_with(PAYMENT).then(|| {
                if self.operations.free() {
                    "Free Rally space (R 3.1.2, 3.3.1).".to_owned()
                } else if self.operations.rally().is_some_and(|r| r.ahead.is_some()) {
                    "Rally space was already paid for (R 3.1, 3.3.1).".to_owned()
                } else {
                    PAYS.to_owned()
                }
            });
            pays.into_iter().chain(self.exchange_notes()).collect()
        })
    }
}

#[cfg(test)]
impl Game {
    /// Finishes 26July's open card-22 Rally after one paid Sierra Maestra space that
    /// places nothing: Finish needs a paid space (R 2.3.4, 3.1, 4.1; #563). Government
    /// gives 1 when 26July has no Resource.
    pub(crate) fn finish_rally_placing_nothing(&mut self) {
        if self.resources[Faction::M26.index()] == 0 {
            for action in ["transfer", "ask:0:1", "authorize:1"] {
                self.apply(action).unwrap();
            }
        }
        self.apply("paid-rally:sierra-maestra:place:0").unwrap();
        self.apply(FINISH).unwrap();
    }
}

#[cfg(test)]
pub(crate) const CAMAGUEY_RALLY_ACTIONS: &[&str] = &[
    "terror",
    "kidnap",
    "kidnap:roll",
    "terror:santiago:opposition",
    "terror:finish",
    "event:shaded",
    "resolve-shaded",
    "advance-card",
    "government:pass",
    "syndicate:pass",
    "advance-card",
    "event",
    "manifesto:decline",
    "manifesto:place:camaguey-province:guerrilla-base",
    "manifesto:decline",
    "manifesto:decline",
    START,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const EXCHANGE_CASH: &str = "paid-rally:exchange:cash:";
    const EXCHANGE_RECHOOSE: &str = "paid-rally:exchange:rechoose";
    const EXCHANGE_CANCEL: &str = "paid-rally:exchange:cancel";
    const EXCHANGE_COMMIT: &str = "paid-rally:exchange:commit";

    /// Takes a step of a Base exchange that the menu may not offer.
    fn step(game: &Game, action: &str) -> Result<(), String> {
        let step = ExchangeStep::parse(action).expect("a step of a Base exchange");
        game.clone().apply_exchange_step(step)
    }

    mod syndicate_rally;

    const CAMAGUEY: &str = "camaguey-province";
    const FACTION: Faction = Faction::Directorio;

    fn camaguey_rally() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in CAMAGUEY_RALLY_ACTIONS {
            game.apply(action).unwrap();
        }
        game
    }

    fn deploy(game: &mut Game, space: usize, group: Group) {
        game.available
            .iter_mut()
            .find(|p| p.faction == group.faction && p.kind == group.kind)
            .unwrap()
            .count -= group.count;
        if let Some(existing) = game.spaces[space]
            .pieces
            .iter_mut()
            .find(|p| p.piece() == group.piece())
        {
            existing.count += group.count;
        } else {
            game.spaces[space].pieces.push(group);
        }
    }

    pub(crate) fn raul_cash_holder_fixture() -> (Game, usize) {
        // Rule fixture: the retained Fangio route has other factions' Cash in Havana.
        // Give 26July two Cash holders here to exercise its own custody decisions.
        let actor = Faction::M26;
        let mut game = Game::opening_with_seed(19);
        game.current_card = 22;
        game.draw_deck.drain(..5);
        game.sequence.set_opening([false, true, false, true]);
        game.resources[actor.index()] = 3;
        let sierra = game
            .spaces
            .iter()
            .position(|space| space.id == "sierra-maestra")
            .unwrap();
        for state in [State::Active, State::Underground] {
            deploy(
                &mut game,
                sierra,
                Group {
                    faction: actor,
                    kind: Kind::Guerrilla,
                    state,
                    count: 1,
                },
            );
            game.spaces[sierra].cash.push(CashHolder {
                faction: actor,
                kind: Kind::Guerrilla,
                state,
                cash: 1,
            });
        }
        deploy(
            &mut game,
            sierra,
            Group {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                count: 1,
            },
        );
        game.apply("rally").unwrap();
        (game, sierra)
    }

    #[test]
    fn raul_cash_holder_choices_preview_and_commit_for_26july() {
        let actor = Faction::M26;
        let (game, sierra) = raul_cash_holder_fixture();
        let before = game.observe();

        let mut flip = game.clone();
        flip.apply("paid-rally:sierra-maestra:flip:1").unwrap();
        assert_eq!(flip.resources[actor.index()], 2);
        assert_eq!(flip.spaces[sierra].cash.len(), 2);
        assert!(
            flip.spaces[sierra]
                .cash
                .iter()
                .all(|holder| holder.faction == actor
                    && holder.state == State::Underground
                    && holder.cash == 1)
        );
        let after_flip = flip.observe();
        // #807: 26July holds Cash on the map and has paid for a Rally space, so inline
        // Launder is offered while Rally stays open; Finish records Rally directly.
        assert!(
            after_flip
                .choices
                .iter()
                .any(|choice| choice.action() == launder::OPEN && choice.supported)
        );
        flip.apply(FINISH).unwrap();
        assert!(
            flip.observe()
                .paid_rally
                .as_ref()
                .is_none_or(|r| !r.payment_open())
        );

        let exchange = "paid-rally:sierra-maestra:base:1:holders:underground:1,active:1";
        let mut branch = game.clone();
        for action in [
            exchange,
            "paid-rally:exchange:cash:1:government:troops",
            "paid-rally:exchange:cash:2:available",
        ] {
            branch.apply(action).unwrap();
        }
        let ready = branch.observe();
        assert_eq!(ready.spaces, before.spaces);
        assert_eq!(ready.available, before.available);
        assert_eq!(ready.resources, before.resources);
        let commit = ready
            .choices
            .iter()
            .find(|choice| choice.action() == EXCHANGE_COMMIT)
            .unwrap();
        let preview = commit.preview.as_ref().unwrap();
        assert_eq!(preview.resources[0].to, 2);
        assert!(
            preview
                .on_commit
                .iter()
                .any(|item| item.text.contains("Government owns it"))
        );
        assert!(
            preview
                .on_commit
                .iter()
                .any(|item| item.text.contains("1 Cash goes back to Available"))
        );

        let mut cancelled = branch.clone();
        cancelled.apply(EXCHANGE_CANCEL).unwrap();
        assert_eq!(cancelled.spaces, before.spaces);
        assert_eq!(cancelled.available, before.available);
        assert_eq!(cancelled.resources, before.resources);

        let mut obsolete = branch.clone();
        for action in [
            "remove",
            "remove:sierra-maestra:active:1:holder:1:cash:government:troops",
            "done-removal",
        ] {
            obsolete.apply(action).unwrap();
        }
        let after_removal = obsolete.clone();
        let reason = obsolete.apply(EXCHANGE_COMMIT).unwrap_err();
        assert!(
            reason.contains("selected Cash holder was removed"),
            "{reason}"
        );
        assert_eq!(obsolete, after_removal);
        assert_eq!(obsolete.resources, before.resources);
        assert_eq!(
            obsolete.spaces[sierra]
                .cash
                .iter()
                .find(|h| h.faction == Faction::Government)
                .unwrap()
                .cash,
            1
        );
        obsolete.apply(EXCHANGE_CANCEL).unwrap();
        obsolete.apply("paid-rally:sierra-maestra:place:0").unwrap();
        let mixed = obsolete.observe();
        // 26July still holds its Underground Guerrilla's Cash in Sierra Maestra, so inline
        // Launder is offered while Rally is open.
        assert!(
            mixed
                .choices
                .iter()
                .any(|choice| choice.action() == launder::OPEN && choice.supported)
        );
        obsolete.apply(FINISH).unwrap();

        branch.apply(EXCHANGE_COMMIT).unwrap();
        assert_eq!(branch.resources[actor.index()], 2);
        assert_eq!(total(&branch.spaces[sierra].pieces, actor, Kind::Base), 2);
        assert_eq!(
            total(&branch.spaces[sierra].pieces, actor, Kind::Guerrilla),
            0
        );
        assert_eq!(
            branch.spaces[sierra].cash,
            [CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1
            }]
        );
        assert_eq!(branch.cash_available(), 3);
        assert_eq!(branch.cash_violation(), None);
        // Only Government holds Cash now, so 26July's own-Cash Launder is refused (#807;
        // asking another faction for its Cash stays in #808).
        let other_only = branch.observe();
        assert!(other_only.choices.iter().any(|choice| {
            choice.action() == launder::OPEN
                && !choice.supported
                && choice
                    .explanation
                    .contains("No 26July Guerrilla holds Cash")
        }));
        branch.apply(FINISH).unwrap();

        let mut removed_to_available = game;
        for action in [
            "remove",
            "remove:sierra-maestra:active:1:holder:1:cash:available",
            "done-removal",
        ] {
            removed_to_available.apply(action).unwrap();
        }
        assert_eq!(removed_to_available.cash_available(), 3);
        assert_eq!(removed_to_available.resources, before.resources);
        assert_eq!(removed_to_available.cash_violation(), None);
    }

    #[test]
    fn returning_a_base_can_be_the_first_committed_rally_effect() {
        let mut game = camaguey_rally();
        for action in ["remove", "done-removal"] {
            game.apply(action).unwrap();
        }
        assert!(
            game.observe()
                .choices
                .iter()
                .any(|c| c.action() == "back-to-choice")
        );
        for action in ["remove", "remove:camaguey-province:base:1", "done-removal"] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        assert!(view.effected);
        assert!(view.choices.iter().all(|c| c.action() != "back-to-choice"));
    }

    #[test]
    fn paid_recovery_flips_all_active_guerrillas_and_uses_the_space() {
        let mut game = camaguey_rally();
        // No Directorio activation is reachable in this build's preceding cards.
        // Prepare one Active and one Underground Guerrilla without changing inventory.
        let space = game.spaces.iter_mut().find(|s| s.id == CAMAGUEY).unwrap();
        let underground = space
            .pieces
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == Kind::Guerrilla)
            .unwrap();
        assert_eq!(
            (underground.state, underground.count),
            (State::Underground, 2)
        );
        underground.count = 1;
        space.pieces.push(Group {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 1,
        });

        let action = "paid-rally:camaguey-province:flip:1";
        let before = game.observe();
        let choice = before
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap();
        let preview = choice.preview.as_ref().unwrap();
        assert_eq!(
            preview.flips,
            vec![Flip {
                space: CAMAGUEY.into(),
                faction: FACTION,
                kind: Kind::Guerrilla,
                from: State::Active,
                to: State::Underground,
                count: 1,
            }]
        );
        assert!(preview.removed.is_empty());
        assert!(preview.placement_available_forces.is_empty());
        game.submit(FACTION, before.revision, &choice.id).unwrap();

        let after = game.observe();
        let space = after.spaces.iter().find(|s| s.id == CAMAGUEY).unwrap();
        let faces: Vec<_> = space
            .pieces
            .iter()
            .filter(|g| g.faction == FACTION && g.kind == Kind::Guerrilla)
            .map(|g| (g.state, g.count))
            .collect();
        assert_eq!(faces, [(State::Underground, 2)]);
        assert_eq!(after.available, before.available);
        assert_eq!(after.resources[FACTION.index()], 4);
        assert!(!after.choices.iter().any(|c| c.space() == Some(CAMAGUEY)));
        assert!(game.submit(FACTION, before.revision, &choice.id).is_err());
        assert_eq!(game.observe(), after);
    }

    #[test]
    fn paid_exchange_offers_only_legal_guerrilla_mixes() {
        let mut game = camaguey_rally();
        let index = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        let exchange_choices = |game: &Game| {
            game.observe()
                .choices
                .into_iter()
                .filter(|c| c.action().starts_with("paid-rally:camaguey-province:base:"))
                .collect::<Vec<_>>()
        };
        // Prepare two more Guerrillas from Available and expose them to cover all
        // three mixes in the same position.
        deploy(
            &mut game,
            index,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
        );
        let choices = exchange_choices(&game);
        assert_eq!(choices.len(), 3);
        for (underground, expected) in [
            (0, [(State::Active, 0), (State::Underground, 2)]),
            (1, [(State::Active, 1), (State::Underground, 1)]),
            (2, [(State::Active, 2), (State::Underground, 0)]),
        ] {
            let choice = choices
                .iter()
                .find(|c| c.action() == format!("paid-rally:camaguey-province:base:{underground}"))
                .unwrap();
            assert!(choice.supported);
            let mut branch = game.clone();
            branch.submit(FACTION, game.revision, &choice.id).unwrap();
            let committed = branch.observe();
            let space = &committed.spaces[index];
            for (state, count) in expected {
                assert_eq!(
                    space
                        .pieces
                        .iter()
                        .find(|p| p.faction == FACTION
                            && p.kind == Kind::Guerrilla
                            && p.state == state)
                        .map_or(0, |p| p.count),
                    count
                );
            }
            assert_eq!(committed.resources[FACTION.index()], 4);
        }

        let mut full = game.clone();
        // Another faction's non-Casino Base takes the last slot.
        deploy(
            &mut full,
            index,
            Group {
                faction: Faction::Government,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            },
        );
        assert!(exchange_choices(&full).is_empty());

        let mut no_base_available = game.clone();
        let other_spaces: Vec<_> = no_base_available
            .spaces
            .iter()
            .enumerate()
            .filter(|(i, space)| {
                *i != index
                    && space.terrain != Terrain::EconomicCenter
                    && !space.pieces.iter().any(|p| p.kind == Kind::Base)
            })
            .map(|(i, _)| i)
            .take(3)
            .collect();
        assert_eq!(other_spaces.len(), 3);
        for other in other_spaces {
            deploy(
                &mut no_base_available,
                other,
                Group {
                    faction: FACTION,
                    kind: Kind::Base,
                    state: State::Ordinary,
                    count: 1,
                },
            );
        }
        assert!(exchange_choices(&no_base_available).is_empty());

        let mut short = camaguey_rally();
        short.spaces[index]
            .pieces
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count = 1;
        short
            .available
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count += 1;
        assert!(exchange_choices(&short).is_empty());

        game.resources[FACTION.index()] = 0;
        let unaffordable = exchange_choices(&game);
        assert_eq!(unaffordable.len(), 3);
        assert!(
            unaffordable
                .iter()
                .all(|c| !c.supported && c.preview.is_none())
        );
    }

    /// R 3.3.1 legal quantity ranges and boundary refusals on card 21 paid Rally:
    /// - Single recruitment (no Base): `place:1` when Available >= 1, none when Available == 0;
    ///   `place:0` and `place:2` are refused.
    /// - Base-limited recruitment: `0..=(bases + population).min(available)`, testing both
    ///   ceiling-bound and available-bound limits, including `0`, and refusing `limit + 1`.
    /// - Flip: `flip:0` and `flip:n` when Base present; wrong count and no-Base refused.
    #[test]
    fn r331_quantity_ranges_and_boundary_refusals() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        let mat_idx = game.spaces.iter().position(|s| s.id == "matanzas").unwrap();

        // Non-Base space (Matanzas): only `place:1` offered; `place:0`, `place:2`, `flip:0` refused.
        let mat_actions: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| c.space() == Some("matanzas"))
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(mat_actions, ["paid-rally:matanzas:place:1"]);
        for bad in [
            "paid-rally:matanzas:place:0",
            "paid-rally:matanzas:place:2",
            "paid-rally:matanzas:flip:0",
            "paid-rally:matanzas:base:0",
        ] {
            assert!(
                game.submit(FACTION, game.revision, &format!("{}:{bad}", game.revision))
                    .is_err(),
                "{bad} must be refused"
            );
        }

        // Base-limited recruitment ceiling-bound: Camagüey (1 Base + 1 Pop = 2, Available = 11).
        let cam_places: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            cam_places,
            [
                "paid-rally:camaguey-province:place:0",
                "paid-rally:camaguey-province:place:1",
                "paid-rally:camaguey-province:place:2",
            ]
        );
        // Just outside ceiling (3) and wrong flip count (1 when 0 Active) are refused.
        for bad in [
            "paid-rally:camaguey-province:place:3",
            "paid-rally:camaguey-province:flip:1",
        ] {
            assert!(
                game.submit(FACTION, game.revision, &format!("{}:{bad}", game.revision))
                    .is_err(),
                "{bad} must be refused"
            );
        }

        // Add a second Directorio Base in Camagüey (2 Bases + 1 Pop = 3): ceiling becomes 3,
        // and Available == 1 binds it down to `0..=1` while Matanzas still offers `place:1`.
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: FACTION,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            },
        );
        let ceiling_three: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(ceiling_three.len(), 4); // 0..=3
        assert!(
            game.submit(
                FACTION,
                game.revision,
                &format!("{}:paid-rally:camaguey-province:place:4", game.revision)
            )
            .is_err()
        );

        // Drain Available Guerrillas to 1 (camaguey_rally starts with 11 Available;
        // move 10 onto Matanzas to preserve inventory).
        deploy(
            &mut game,
            mat_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 10,
            },
        );
        let avail_bound: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            avail_bound,
            [
                "paid-rally:camaguey-province:place:0",
                "paid-rally:camaguey-province:place:1",
            ]
        );
        assert!(
            game.submit(
                FACTION,
                game.revision,
                &format!("{}:paid-rally:camaguey-province:place:2", game.revision)
            )
            .is_err()
        );

        // Drain last Available Guerrilla to 0: Matanzas offers no recruitment, Camagüey still
        // offers `place:0` and `flip:0`!
        deploy(
            &mut game,
            mat_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            },
        );
        assert!(
            !game
                .observe()
                .choices
                .iter()
                .any(|c| c.action().starts_with("paid-rally:matanzas:place:"))
        );
        let zero_avail: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(zero_avail, ["paid-rally:camaguey-province:place:0"]);
    }

    /// #435: Flipping Active Directorio Guerrillas that hold Cash (including stacked Cash
    /// and multiple holders) carries every marker Underground and preserves Directorio
    /// ownership (R 4.5.2); after paying a space with Cash on the map, inline `launder` is
    /// offered (#807) and `paid-rally:finish` settles directly while preserving all carried
    /// Cash markers.
    #[test]
    fn flip_carries_all_cash_markers_underground_and_preserves_ownership() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        // Legal fixture: 2 Underground + 2 Active Directorio Guerrillas in Camagüey Province,
        // with stacked Cash (2 Cash on Active holder 1) + 1 Cash on Active holder 2.
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
        );
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Active,
            cash: 2,
        });
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Active,
            cash: 1,
        });

        let view = game.observe();
        let flip = view
            .choices
            .iter()
            .find(|c| c.action() == "paid-rally:camaguey-province:flip:2")
            .unwrap();
        assert!(flip.supported);
        assert!(flip.explanation.contains("3 Cash"), "{}", flip.explanation);
        assert!(flip.explanation.contains("4.5.2"), "{}", flip.explanation);
        let preview = flip.preview.as_ref().unwrap();
        assert!(
            preview
                .notes
                .iter()
                .any(|n| n.contains("3 Cash moves Underground")),
            "{:?}",
            preview.notes
        );

        game.submit(FACTION, view.revision, &flip.id).unwrap();
        let after = game.observe();
        assert_eq!(after.resources[FACTION.index()], 4);
        assert_eq!(after.cash_available, 1);
        let cam = &after.spaces[cam_idx];
        assert_eq!(
            cam.cash,
            [
                CashHolder {
                    faction: FACTION,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    cash: 2,
                },
                CashHolder {
                    faction: FACTION,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    cash: 1,
                },
            ]
        );
        assert_eq!(game.cash_violation(), None);
        assert_eq!(
            after.paid_rally.as_ref().unwrap().resolutions[0].carried_cash,
            3
        );
        // Reports and every seat brief account for all 3 carried Cash markers on the
        // flipped Underground Guerrillas, and EVID-9 cash-transfer stays inspection-only
        // for Directorio (deciding + owner) and absent for non-owners.
        let mut reports = crate::reports::Reports::new(&view);
        reports.record_decision(&after, "paid-rally:camaguey-province:flip:2");
        let built = reports.all();
        assert!(
            built.last().unwrap().articles.iter().any(|a| {
                a.lines.iter().any(|l| {
                    l == "3 Cash moves Underground with Directorio's Guerrillas and stays Directorio's."
                })
            }),
            "{:?}",
            built.last().unwrap().articles
        );
        for faction in Faction::ALL {
            let brief =
                serde_json::to_value(crate::faction_seats::Brief::of(&after, faction)).unwrap();
            assert_eq!(brief["cash"]["available"], 1);
            assert_eq!(brief["cash"]["held"].as_array().unwrap().len(), 2);
            let seat_view = crate::faction_seats::View::of(
                &after,
                built.clone(),
                &[],
                faction,
                [crate::faction_seats::Player::Human; 4],
            );
            // Each Cash owner alone is offered its transfers (R 4.5.2).
            let mut choices = seat_view.choices.iter();
            let offered = choices.any(|c| c.id.contains(":cash-transfer"));
            assert_eq!(offered, faction == FACTION);
        }
        // After a paid Cash-carrying flip, inline R 2.3.6 Launder is offered while Rally is
        // open (#807), and Finish directly settles without laundering, preserving all 3 markers.
        assert!(
            after
                .choices
                .iter()
                .any(|c| c.action() == launder::OPEN && c.supported)
        );
        let finish = after.choices.iter().find(|c| c.action() == FINISH).unwrap();
        assert!(finish.supported);
        game.submit(FACTION, after.revision, &finish.id).unwrap();
        let done = game.observe();
        assert_eq!(done.cash_available, 1);
        assert_eq!(done.spaces[cam_idx].cash, after.spaces[cam_idx].cash);
        assert!(done.eligibility.next_card.is_some());
    }

    /// #435 legal fixtures: Base exchange distinguishes holders from non-holders,
    /// handles 1-holder + non-holder, 2-holder exchanges, stacked Cash, atomic commit,
    /// Cancel, obsolete holder/destination (including slot shift), and refuses Base,
    /// Casino, and other-space recipients without partial mutation.
    #[test]
    fn base_exchange_distinguishes_holders_moves_cash_atomically_and_refuses_invalid() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        // Legal fixture in Camagüey Province:
        // 3 Underground DR Guerrillas (Holder 1: 2 Cash stacked, Holder 2: 1 Cash, 1 non-holder)
        // + 2 Active DR Guerrillas (both non-holders) + 1 Government Troop (surviving other-faction piece).
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            },
        );
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
        );
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                count: 1,
            },
        );
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        });
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });

        let view = game.observe();
        let base_actions: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.action().starts_with("paid-rally:camaguey-province:base:"))
            .map(|c| c.action())
            .collect();
        // Plain `base:2` is NOT offered (only 1 non-holder Underground), while `base:1` and `base:0` ARE offered!
        // Holder mixes cover every distinct 1-holder and 2-holder pair.
        assert_eq!(
            base_actions,
            [
                "paid-rally:camaguey-province:base:0",
                "paid-rally:camaguey-province:base:1",
                "paid-rally:camaguey-province:base:1:holders:underground:1",
                "paid-rally:camaguey-province:base:1:holders:underground:2",
                "paid-rally:camaguey-province:base:2:holders:underground:1",
                "paid-rally:camaguey-province:base:2:holders:underground:2",
                "paid-rally:camaguey-province:base:2:holders:underground:1,underground:2",
            ]
        );
        // Forged plain `base:2` is refused without mutation.
        let snap = game.clone();
        let err = game
            .submit(
                FACTION,
                view.revision,
                &format!("{}:paid-rally:camaguey-province:base:2", view.revision),
            )
            .unwrap_err();
        assert!(err.contains("4.5.2"), "{err}");
        assert_eq!(game, snap);

        // Branch 1: Plain non-holder `base:1` commits directly and leaves BOTH Cash holders untouched!
        let mut plain = game.clone();
        plain.apply("paid-rally:camaguey-province:base:1").unwrap();
        assert_eq!(plain.resources[FACTION.index()], 4);
        assert_eq!(plain.spaces[cam_idx].cash, game.spaces[cam_idx].cash);
        assert_eq!(total(&plain.spaces[cam_idx].pieces, FACTION, Kind::Base), 2);
        assert_eq!(plain.cash_violation(), None);

        // Branch 2: Two-holder exchange (`underground:1` with 2 Cash + `underground:2` with 1 Cash).
        // Slot 1 sends 2 Cash to the sole Government Troop; Slot 2 stacks 1 Cash onto that same Troop (3 Cash total)!
        let mut two_holders = game.clone();
        two_holders
            .apply("paid-rally:camaguey-province:base:2:holders:underground:1,underground:2")
            .unwrap();
        // Opening pending exchange commits NOTHING yet!
        assert_eq!(two_holders.resources, game.resources);
        assert_eq!(two_holders.spaces, game.spaces);
        assert_eq!(two_holders.available, game.available);

        // Invalid destinations (Base, Casino, piece only in Havana, premature commit) refused without mutation!
        let pending_snap = two_holders.clone();
        let rev = two_holders.revision;
        for bad in [
            "paid-rally:exchange:cash:1:directorio:base",
            "paid-rally:exchange:cash:1:syndicate:open-casino",
            "paid-rally:exchange:cash:1:government:police", // Police is in Havana, NOT Camagüey!
            "paid-rally:exchange:commit",
        ] {
            assert!(
                two_holders
                    .submit(FACTION, rev, &format!("{rev}:{bad}"))
                    .is_err(),
                "{bad} must be refused"
            );
            assert_eq!(two_holders, pending_snap, "{bad} mutated state");
        }

        // Cancel leaves Resources, pieces, Base, Cash, and `back-to-choice` intact!
        let mut cancelled = two_holders.clone();
        cancelled.apply(EXCHANGE_CANCEL).unwrap();
        assert_eq!(cancelled.resources, game.resources);
        assert_eq!(cancelled.spaces, game.spaces);
        assert_eq!(cancelled.available, game.available);
        assert!(
            cancelled
                .observe()
                .choices
                .iter()
                .any(|c| c.action() == "back-to-choice")
        );

        // Slot 1 -> Government Troops (2 Cash); Slot 2 -> Government Troops holding Cash (stacks to 3 Cash)!
        two_holders
            .apply("paid-rally:exchange:cash:1:government:troops")
            .unwrap();
        let slot2_obs = two_holders.observe();
        let slot2_choices: Vec<&str> = slot2_obs
            .choices
            .iter()
            .filter(|c| c.action().starts_with(EXCHANGE_CASH))
            .map(|c| c.action())
            .collect();
        // Sole Government Troop is now a holder (`government:troops:1`), NOT a plain Troop!
        assert!(slot2_choices.contains(&"paid-rally:exchange:cash:2:government:troops:1"));
        assert!(!slot2_choices.contains(&"paid-rally:exchange:cash:2:government:troops"));
        assert!(slot2_choices.contains(&"paid-rally:exchange:cash:2:directorio:underground"));
        assert!(slot2_choices.contains(&"paid-rally:exchange:cash:2:directorio:active"));
        assert!(slot2_choices.contains(&"paid-rally:exchange:cash:2:available"));

        two_holders
            .apply("paid-rally:exchange:cash:2:government:troops:1")
            .unwrap();
        let ready = two_holders.observe();
        let commit = ready
            .choices
            .iter()
            .find(|c| c.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(commit.supported);
        let preview = commit.preview.as_ref().unwrap();
        assert!(
            preview.on_commit.iter().any(|item| item.text
                == "Camagüey Province: 2 Cash goes under Government's Troops, Government owns it"),
            "{:?}",
            preview.on_commit
        );
        assert!(
            preview.on_commit.iter().any(|item| item.text == "Camagüey Province: 1 Cash goes under Government's Troops holding Cash, Government owns it"),
            "{:?}",
            preview.on_commit
        );

        two_holders.apply(EXCHANGE_COMMIT).unwrap();
        let after_two = two_holders.observe();
        assert_eq!(two_holders.resources[FACTION.index()], 4);
        assert_eq!(
            total(&two_holders.spaces[cam_idx].pieces, FACTION, Kind::Base),
            2
        );
        assert_eq!(
            two_holders.spaces[cam_idx].count(guerrilla(FACTION, State::Underground)),
            1
        );
        assert_eq!(
            two_holders.spaces[cam_idx].cash,
            [CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 3,
            }]
        );
        assert_eq!(two_holders.cash_available(), 1);
        assert_eq!(two_holders.cash_violation(), None);
        // Reports and every seat brief account for both returned holders' stacked Cash,
        // and EVID-9 cash-transfer is visible to Directorio (deciding) and Government (new owner).
        let mut two_reports = crate::reports::Reports::new(&ready);
        two_reports.record_decision(&after_two, EXCHANGE_COMMIT);
        let two_built = two_reports.all();
        assert!(
            two_built.last().unwrap().articles.iter().any(|a| {
                a.lines.iter().any(|l| {
                    l == "Camagüey Province: the 2 Cash returned with Directorio's Guerrilla goes under Government's Troops, Government owns it."
                }) && a.lines.iter().any(|l| {
                    l == "Camagüey Province: the 1 Cash returned with Directorio's Guerrilla goes under Government's Troops holding Cash, Government owns it."
                })
            }),
            "{:?}",
            two_built.last().unwrap().articles
        );
        for faction in Faction::ALL {
            let brief =
                serde_json::to_value(crate::faction_seats::Brief::of(&after_two, faction)).unwrap();
            assert_eq!(brief["cash"]["available"], 1);
            assert_eq!(brief["cash"]["held"].as_array().unwrap().len(), 1);
            assert_eq!(brief["cash"]["held"][0]["owner"], "Government");
            assert_eq!(brief["cash"]["held"][0]["cash"], 3);
            let seat_view = crate::faction_seats::View::of(
                &after_two,
                two_built.clone(),
                &[],
                faction,
                [crate::faction_seats::Player::Human; 4],
            );
            // The Cash's owner alone is offered its transfers (R 4.5.2).
            let mut choices = seat_view.choices.iter();
            let offered = choices.any(|c| c.id.contains(":cash-transfer"));
            assert_eq!(offered, faction == Faction::Government);
        }

        // Branch 3: Obsolete holder (removed mid-pending via voluntary removal, even with slot shift!)
        // and obsolete destination (sole surviving non-holder Directorio Underground Guerrilla removed!).
        let mut obs_holder = game.clone();
        obs_holder
            .apply("paid-rally:camaguey-province:base:2:holders:underground:1")
            .unwrap();
        obs_holder
            .apply("paid-rally:exchange:cash:1:government:troops")
            .unwrap();
        obs_holder.apply("remove").unwrap();
        // Remove Underground Holder 1 (Holder 2 shifts into ordinal 1!).
        obs_holder
            .apply("remove:camaguey-province:underground:1:holder:1:cash:available")
            .unwrap();
        obs_holder.apply("done-removal").unwrap();
        let after_obs = obs_holder.observe();
        let obs_commit = after_obs
            .choices
            .iter()
            .find(|c| c.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(!obs_commit.supported);
        assert!(
            obs_commit.explanation.contains("removed"),
            "{}",
            obs_commit.explanation
        );
        let obs_snap = obs_holder.clone();
        assert!(
            obs_holder
                .submit(FACTION, after_obs.revision, &obs_commit.id)
                .is_err()
        );
        assert_eq!(obs_holder, obs_snap);
        obs_holder.apply(EXCHANGE_CANCEL).unwrap();
        assert!(
            obs_holder
                .operations
                .rally()
                .unwrap()
                .pending_exchange
                .is_none()
        );

        // Obsolete destination: pick surviving Underground DR Guerrilla (`directorio:underground`),
        // then voluntarily remove that plain Underground Guerrilla!
        let mut obs_dest = game.clone();
        obs_dest
            .apply("paid-rally:camaguey-province:base:1:holders:underground:1")
            .unwrap();
        obs_dest
            .apply("paid-rally:exchange:cash:1:directorio:underground")
            .unwrap();
        obs_dest.apply("remove").unwrap();
        // Removing the lone plain Underground Guerrilla leaves zero surviving plain Underground Guerrillas!
        obs_dest
            .apply("remove:camaguey-province:underground:1")
            .unwrap();
        obs_dest.apply("done-removal").unwrap();
        let after_dest = obs_dest.observe();
        let dest_commit = after_dest
            .choices
            .iter()
            .find(|c| c.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(!dest_commit.supported);
        let dest_snap = obs_dest.clone();
        assert!(
            obs_dest
                .submit(FACTION, after_dest.revision, &dest_commit.id)
                .is_err()
        );
        assert_eq!(obs_dest, dest_snap);
        // Rechoose recovers by clearing the obsolete destination and picking Cash Available!
        obs_dest.apply(EXCHANGE_RECHOOSE).unwrap();
        obs_dest
            .apply("paid-rally:exchange:cash:1:available")
            .unwrap();
        obs_dest.apply(EXCHANGE_COMMIT).unwrap();
        assert_eq!(obs_dest.cash_available(), 3); // 2 Cash returned to Available, Holder 2's 1 Cash stays!
        assert_eq!(obs_dest.cash_violation(), None);
    }

    fn camaguey_rally_with_cash(active_guerrillas: u8, underground_cash: &[u8]) -> (Game, usize) {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        for (state, count) in [(State::Underground, 1), (State::Active, active_guerrillas)] {
            deploy(
                &mut game,
                cam_idx,
                Group {
                    faction: FACTION,
                    kind: Kind::Guerrilla,
                    state,
                    count,
                },
            );
        }
        for &cash in underground_cash {
            crate::game::cash::fixture::hold(
                &mut game,
                CAMAGUEY,
                (FACTION, Kind::Guerrilla, State::Underground),
                cash,
            );
        }
        (game, cam_idx)
    }

    #[test]
    fn removal_refuses_commit_to_a_cash_holder_created_only_by_the_exchange() {
        let (mut game, cam_idx) = camaguey_rally_with_cash(2, &[1, 1, 2]);
        let cash_available = game.cash_available();

        for action in [
            "paid-rally:camaguey-province:base:2:holders:underground:1,underground:2",
            "paid-rally:exchange:cash:1:directorio:active",
            "paid-rally:exchange:cash:2:directorio:active:1",
            "remove",
        ] {
            game.apply(action).unwrap();
        }
        let removal = "remove:camaguey-province:underground:1:holder:3:cash:directorio:active";
        let preview = game
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == removal)
            .unwrap()
            .preview
            .unwrap();
        game.apply(removal).unwrap();
        game.apply("done-removal").unwrap();

        let after = game.observe();
        let pending = after.paid_rally.unwrap().pending_exchange.unwrap();
        assert!(!pending.holders[0].destination_obsolete);
        assert!(pending.holders[1].destination_obsolete);
        assert!(preview.notes.iter().any(|note| {
            note.contains("chosen Cash destination") && note.contains("will be obsolete")
        }));
        let commit = after
            .choices
            .iter()
            .find(|choice| choice.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(!commit.supported);
        assert!(
            commit
                .explanation
                .contains("no longer legal after a board change")
        );
        let before_commit = game.clone();
        assert!(game.submit(FACTION, after.revision, &commit.id).is_err());
        assert_eq!(game, before_commit);

        let mut cancelled = game.clone();
        cancelled.apply(EXCHANGE_CANCEL).unwrap();
        assert!(
            cancelled
                .observe()
                .paid_rally
                .unwrap()
                .pending_exchange
                .is_none()
        );
        assert_eq!(cancelled.spaces, game.spaces);

        for action in [
            EXCHANGE_RECHOOSE,
            "paid-rally:exchange:cash:1:directorio:active",
            "paid-rally:exchange:cash:2:directorio:active:2",
            EXCHANGE_COMMIT,
        ] {
            game.apply(action).unwrap();
        }
        let holders = &game.spaces[cam_idx].cash;
        assert_eq!(holders.len(), 2);
        for holder in holders {
            assert_eq!(holder.piece(), (FACTION, Kind::Guerrilla, State::Active));
            assert_eq!(holder.cash, 2);
        }
        assert_eq!(game.cash_available(), cash_available);
        assert_eq!(game.cash_violation(), None);
    }

    #[test]
    fn removal_append_preserves_pending_cash_destinations_on_real_holders_and_free_pieces() {
        let (mut game, cam_idx) = camaguey_rally_with_cash(4, &[1, 1]);
        // The exchange returns Active holder 1. Its recipient ordinal 1 then
        // names the surviving Active holder, even after the voluntary removal appends one.
        let active = (FACTION, Kind::Guerrilla, State::Active);
        crate::game::cash::fixture::hold(&mut game, CAMAGUEY, active, 1);
        crate::game::cash::fixture::hold(&mut game, CAMAGUEY, active, 1);
        let cash_available = game.cash_available();

        for action in [
            "paid-rally:camaguey-province:base:1:holders:underground:1,active:1",
            "paid-rally:exchange:cash:1:directorio:active",
            "paid-rally:exchange:cash:2:directorio:active:1",
            "remove",
            "remove:camaguey-province:underground:1:holder:2:cash:directorio:active",
            "done-removal",
        ] {
            game.apply(action).unwrap();
        }

        let after = game.observe();
        let pending = after.paid_rally.unwrap().pending_exchange.unwrap();
        assert!(
            pending
                .holders
                .iter()
                .all(|holder| !holder.destination_obsolete)
        );
        let commit = after
            .choices
            .iter()
            .find(|choice| choice.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(commit.supported);
        game.submit(FACTION, after.revision, &commit.id).unwrap();

        let holders = &game.spaces[cam_idx].cash;
        assert_eq!(
            holders
                .iter()
                .map(|holder| (holder.piece(), holder.cash))
                .collect::<Vec<_>>(),
            [(active, 2), (active, 1), (active, 1)]
        );
        assert_eq!(game.cash_available(), cash_available);
        assert_eq!(game.cash_violation(), None);
    }

    #[test]
    fn removal_refuses_commit_when_the_exchange_also_returns_a_holder_in_the_recipient_group() {
        let (mut game, _) = camaguey_rally_with_cash(3, &[1, 1, 1]);
        crate::game::cash::fixture::hold(
            &mut game,
            CAMAGUEY,
            (FACTION, Kind::Guerrilla, State::Active),
            1,
        );
        // The real Active holder leaves in the exchange, so its slot 2 sees
        // Active holder 1 as the piece that received slot 1's Cash.
        for action in [
            "paid-rally:camaguey-province:base:1:holders:underground:1,active:1",
            "paid-rally:exchange:cash:1:directorio:active",
            "paid-rally:exchange:cash:2:directorio:active:1",
            "remove",
            "remove:camaguey-province:underground:1:holder:3:cash:directorio:active",
            "done-removal",
        ] {
            game.apply(action).unwrap();
        }

        let after = game.observe();
        let commit = after
            .choices
            .iter()
            .find(|choice| choice.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(!commit.supported);
        let pending = after.paid_rally.unwrap().pending_exchange.unwrap();
        assert!(!pending.holders[0].destination_obsolete);
        assert!(pending.holders[1].destination_obsolete);
    }

    /// The menu, destination submission, confirmation and its refusal, the space
    /// explanation and the On-commit items agree on each stage of a pending two-holder
    /// exchange, each in its own wording (#535).
    #[test]
    fn pending_exchange_stages_agree_across_menu_submission_and_confirmation() {
        const OPEN: &str =
            "paid-rally:camaguey-province:base:2:holders:underground:1,underground:2";
        let (mut game, _) = camaguey_rally_with_cash(2, &[1, 1, 2]);
        let space_name = game.space_named(CAMAGUEY).name.clone();
        game.apply(OPEN).unwrap();
        let actions = |game: &Game| -> Vec<String> {
            game.observe()
                .choices
                .iter()
                .map(|c| c.action().to_owned())
                .collect()
        };
        let commit_choice = |game: &Game| {
            game.observe()
                .choices
                .into_iter()
                .find(|c| c.action() == EXCHANGE_COMMIT)
        };
        let space_reason = |game: &Game| {
            game.observe()
                .space_reasons
                .into_iter()
                .find(|r| r.space == CAMAGUEY)
                .map(|r| r.reason)
                .unwrap()
        };
        // The destination submission and confirmation handlers, called directly so an
        // unoffered submission reaches them instead of the offered-choice refusal in `apply`.
        let submit = step;
        let confirm = |game: &Game| step(game, EXCHANGE_COMMIT);

        // Unassigned first slot: only its destinations are offered.
        let offered = actions(&game);
        assert!(offered.contains(&"paid-rally:exchange:cash:1:directorio:active".to_owned()));
        assert!(
            !offered
                .iter()
                .any(|a| a.starts_with("paid-rally:exchange:cash:2:"))
        );
        assert!(!offered.contains(&EXCHANGE_RECHOOSE.to_owned()));
        assert!(commit_choice(&game).is_none());
        assert_eq!(space_reason(&game), "Choose Cash destination.");
        assert_eq!(
            submit(&game, "paid-rally:exchange:cash:2:available"),
            Err("Choose the earlier holder's Cash destination first (R 4.5.2).".into())
        );
        let unassigned =
            "Choose a Cash destination for every returned holder before confirming (R 4.5.2).";
        assert_eq!(confirm(&game), Err(unassigned.into()));
        assert_eq!(
            game.exchange_refusal(EXCHANGE_COMMIT),
            Some(unassigned.into())
        );

        // The first returned holder's Cash makes a free Active Guerrilla a holder,
        // and the second slot is offered that new holder.
        game.apply("paid-rally:exchange:cash:1:directorio:active")
            .unwrap();
        let offered = actions(&game);
        assert!(offered.contains(&"paid-rally:exchange:cash:2:directorio:active:1".to_owned()));
        assert!(offered.contains(&EXCHANGE_RECHOOSE.to_owned()));
        assert!(commit_choice(&game).is_none());
        assert_eq!(space_reason(&game), "Choose Cash destination.");

        // Removing both free Active Guerrillas leaves the first destination missing
        // from the space without marking it, while the second slot is unassigned.
        let mut missing = game.clone();
        for action in [
            "remove",
            "remove:camaguey-province:active:2",
            "done-removal",
        ] {
            missing.apply(action).unwrap();
        }
        assert!(
            missing
                .operations
                .rally()
                .unwrap()
                .pending_exchange
                .as_ref()
                .unwrap()
                .holders
                .iter()
                .all(|h| !h.destination_obsolete)
        );
        let offered = actions(&missing);
        assert!(
            !offered
                .iter()
                .any(|a| a.starts_with("paid-rally:exchange:cash:"))
        );
        assert!(offered.contains(&EXCHANGE_RECHOOSE.to_owned()));
        let commit = commit_choice(&missing).unwrap();
        assert!(!commit.supported);
        assert!(commit.explanation.contains(&format!(
            "{space_name}: the chosen Cash destination for the 1st returned holder is no longer legal after a board change."
        )));
        assert_eq!(space_reason(&missing), "Cash destination obsolete.");
        let gone = format!(
            "{space_name}: the chosen Cash destination is no longer in the space. Change Cash destinations or cancel (R 4.5.2)."
        );
        assert_eq!(
            submit(&missing, "paid-rally:exchange:cash:2:available"),
            Err(gone.clone())
        );
        assert_eq!(confirm(&missing), Err(gone.clone()));
        assert_eq!(missing.exchange_refusal(EXCHANGE_COMMIT), Some(gone));
        assert!(submit(&missing, "paid-rally:exchange:cash:1:available").is_ok());

        // Fully assigned: confirmation is offered with every Cash movement.
        game.apply("paid-rally:exchange:cash:2:directorio:active:1")
            .unwrap();
        let commit = commit_choice(&game).unwrap();
        assert!(commit.supported);
        assert_eq!(space_reason(&game), "Confirm Base exchange.");
        assert_eq!(game.exchange_refusal(EXCHANGE_COMMIT), None);
        let mut committed = game.clone();
        committed.apply(EXCHANGE_COMMIT).unwrap();
        let items: Vec<String> = game
            .exchange_cash_items(&committed, EXCHANGE_COMMIT)
            .into_iter()
            .map(|item| item.text)
            .collect();
        assert_eq!(
            items,
            [
                format!(
                    "{space_name}: 1 Cash goes under Directorio's Guerrilla, Directorio owns it"
                ),
                format!(
                    "{space_name}: 1 Cash goes under Directorio's Guerrilla holding Cash, Directorio owns it"
                ),
            ]
        );

        // A Voluntary removal that appends a holder marks the second destination.
        for action in [
            "remove",
            "remove:camaguey-province:underground:1:holder:3:cash:directorio:active",
            "done-removal",
        ] {
            game.apply(action).unwrap();
        }
        let commit = commit_choice(&game).unwrap();
        assert!(!commit.supported);
        assert!(commit.explanation.contains(&format!(
            "{space_name}: the chosen Cash destination for the 2nd returned holder is no longer legal after a board change."
        )));
        assert_eq!(space_reason(&game), "Cash destination obsolete.");
        let marked = format!(
            "{space_name}: the chosen Cash destination for the 2nd returned holder is obsolete after a board change. Change Cash destinations or cancel (R 4.5.2)."
        );
        assert_eq!(confirm(&game), Err(marked.clone()));
        assert_eq!(game.exchange_refusal(EXCHANGE_COMMIT), Some(marked));
        // The second slot walks only the first, still-valid destination.
        assert!(submit(&game, "paid-rally:exchange:cash:2:directorio:active:2").is_ok());
        assert!(
            game.exchange_cash_items(&committed, EXCHANGE_COMMIT)
                .is_empty()
        );

        // A Voluntary removal of an Active holder marks the first slot's Active
        // recipient while the second slot is unassigned.
        let (mut marked, _) = camaguey_rally_with_cash(2, &[1, 1]);
        let active = (FACTION, Kind::Guerrilla, State::Active);
        crate::game::cash::fixture::hold(&mut marked, CAMAGUEY, active, 1);
        crate::game::cash::fixture::hold(&mut marked, CAMAGUEY, active, 1);
        for action in [
            OPEN,
            "paid-rally:exchange:cash:1:directorio:active:1",
            "remove",
            "remove:camaguey-province:active:1:holder:2:cash:available",
            "done-removal",
        ] {
            marked.apply(action).unwrap();
        }
        let pending = marked
            .operations
            .rally()
            .unwrap()
            .pending_exchange
            .as_ref()
            .unwrap();
        assert!(pending.holders[0].destination_obsolete);
        assert_eq!(pending.next_unassigned(), Some(1));
        let commit = commit_choice(&marked).unwrap();
        assert!(!commit.supported);
        assert!(commit.explanation.contains(&format!(
            "{space_name}: the chosen Cash destination for the 1st returned holder is no longer legal after a board change."
        )));
        assert_eq!(space_reason(&marked), "Cash destination obsolete.");
        let first_marked = format!(
            "{space_name}: the chosen Cash destination for the 1st returned holder is obsolete after a board change. Change Cash destinations or cancel (R 4.5.2)."
        );
        assert_eq!(
            submit(&marked, "paid-rally:exchange:cash:2:available"),
            Err(first_marked.clone())
        );
        assert_eq!(confirm(&marked), Err(first_marked));
    }

    /// A fully assigned exchange still checks payment before committing, and the
    /// commit notes warn when no Directorio Guerrilla stays after the exchange (#535).
    #[test]
    fn fully_assigned_exchange_checks_payment_and_warns_when_no_own_guerrilla_stays() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        // Directorio's only Guerrillas here become the two Underground holders the
        // exchange returns, and a Government Troop is added as a recipient that stays.
        let own: u8 = game.spaces[cam_idx]
            .pieces
            .iter()
            .filter(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .map(|p| p.count)
            .sum();
        game.spaces[cam_idx]
            .pieces
            .retain(|p| !(p.faction == FACTION && p.kind == Kind::Guerrilla));
        game.available
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count += own;
        let underground = Group {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            count: 2,
        };
        deploy(&mut game, cam_idx, underground);
        let troop = Group {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            count: 1,
        };
        deploy(&mut game, cam_idx, troop);
        for cash in [1, 2] {
            crate::game::cash::fixture::hold(
                &mut game,
                CAMAGUEY,
                (FACTION, Kind::Guerrilla, State::Underground),
                cash,
            );
        }
        let space_name = game.space_named(CAMAGUEY).name.clone();
        for action in [
            "paid-rally:camaguey-province:base:2:holders:underground:1,underground:2",
            "paid-rally:exchange:cash:1:available",
            "paid-rally:exchange:cash:2:available",
        ] {
            game.apply(action).unwrap();
        }
        assert!(game.exchange_notes().contains(&format!(
            "No Directorio Guerrilla stays in {space_name}: a transfer gives the Cash to another faction."
        )));

        game.resources[FACTION.index()] = 0;
        let view = game.observe();
        let commit = view
            .choices
            .iter()
            .find(|c| c.action() == EXCHANGE_COMMIT)
            .unwrap();
        assert!(!commit.supported);
        assert!(
            commit
                .explanation
                .contains("R 3.3.1. Needs 1 Directorio Resource.")
        );
        let reason = view
            .space_reasons
            .iter()
            .find(|r| r.space == CAMAGUEY)
            .map(|r| r.reason.as_str());
        assert_eq!(reason, Some("Needs 1 Directorio Resource."));
        let before = game.clone();
        assert_eq!(
            step(&game, EXCHANGE_COMMIT),
            Err("R 3.3.1. Needs 1 Directorio Resource.".into())
        );
        assert_eq!(game, before);

        game.resources[FACTION.index()] = 1;
        let reason = game
            .observe()
            .space_reasons
            .into_iter()
            .find(|r| r.space == CAMAGUEY)
            .map(|r| r.reason);
        assert_eq!(reason.as_deref(), Some("Confirm Base exchange."));
        game.apply(EXCHANGE_COMMIT).unwrap();
        assert_eq!(game.resources[FACTION.index()], 0);
        assert!(game.operations.rally().unwrap().pending_exchange.is_none());
    }

    /// Rule-fixture verification of all 6 R 2.3.6 inline Launder evaluation cases in paid Rally:
    /// 1. Own-faction Cash only -> inline `launder` supported after paying; Finish settles directly
    /// 2. Other-faction Cash only -> inline `launder` refused (own Cash only in #807; #808 adds other)
    /// 3. Both own + other faction Cash -> inline `launder` supported (uses own Cash)
    /// 4. No held Cash -> inline `launder` refused; direct finish
    /// 5. Zero payments with own Cash -> `launder` refused as PayFirst; Finish refused (#563)
    /// 6. Paid no-effect (`place:0` and `flip:0`) with own Cash -> inline `launder` supported
    #[test]
    fn r236_launder_evaluation_matrix_covers_all_six_cases() {
        let havana_idx = |g: &Game| g.spaces.iter().position(|s| s.id == "havana").unwrap();
        let cam_idx = |g: &Game| g.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();

        // Case 1: Own-faction Cash only (Directorio holds Cash in Camagüey).
        {
            let mut game = camaguey_rally();
            let idx = cam_idx(&game);
            game.spaces[idx].cash.push(CashHolder {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
            game.apply("paid-rally:matanzas:place:1").unwrap();
            let view = game.observe();
            let own = view
                .choices
                .iter()
                .find(|c| c.action() == launder::OPEN)
                .expect("inline Launder offered");
            assert!(own.supported);
            assert!(own.explanation.contains("2.3.6"));
            assert!(own.explanation.contains("Limited Operation"));
            // Finish Rally settles the card directly without laundering and preserves Cash.
            game.apply(FINISH).unwrap();
            let done = game.observe();
            assert!(done.eligibility.next_card.is_some());
            assert_eq!(done.cash_available, CASH_MARKERS - 1);
        }

        // Case 2: Other-faction Cash only (Government holds Cash in Havana) -> refused in #807.
        {
            let mut game = camaguey_rally();
            let idx = havana_idx(&game);
            game.spaces[idx].cash.push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            });
            game.apply("paid-rally:matanzas:place:1").unwrap();
            let view = game.observe();
            let launder = view
                .choices
                .iter()
                .find(|c| c.action() == launder::OPEN)
                .expect("Launder row listed");
            assert!(!launder.supported);
            assert_eq!(launder.refusal, Some(Refusal::Rules));
            assert!(
                launder
                    .explanation
                    .contains("No Directorio Guerrilla holds Cash")
            );
            game.apply(FINISH).unwrap();
            assert_eq!(game.observe().cash_available, CASH_MARKERS - 1);
            assert!(game.observe().eligibility.next_card.is_some());
        }

        // Case 3: Both own + other faction Cash -> own Cash opens inline Launder.
        {
            let mut game = camaguey_rally();
            let c_idx = cam_idx(&game);
            let h_idx = havana_idx(&game);
            game.spaces[c_idx].cash.push(CashHolder {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
            game.spaces[h_idx].cash.push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            });
            deploy(
                &mut game,
                h_idx,
                Group {
                    faction: Faction::Syndicate,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    count: 1,
                },
            );
            game.spaces[h_idx].cash.push(CashHolder {
                faction: Faction::Syndicate,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
            game.apply("paid-rally:matanzas:place:1").unwrap();
            let view = game.observe();
            assert!(
                view.choices
                    .iter()
                    .any(|c| c.action() == launder::OPEN && c.supported)
            );
            game.apply(FINISH).unwrap();
            assert_eq!(game.observe().cash_available, CASH_MARKERS - 3);
        }

        // Case 4: No held Cash -> Launder refused, direct finish.
        {
            let mut game = camaguey_rally();
            assert_eq!(game.cash_available(), CASH_MARKERS);
            game.apply("paid-rally:matanzas:place:1").unwrap();
            assert!(
                game.observe()
                    .choices
                    .iter()
                    .any(|c| c.action() == launder::OPEN && !c.supported)
            );
            game.apply(FINISH).unwrap();
            assert!(game.observe().eligibility.next_card.is_some());
        }

        // Case 5: Zero payments with own Cash -> `launder` refused as PayFirst, Finish refused (#563).
        {
            let mut game = camaguey_rally();
            let c_idx = cam_idx(&game);
            game.spaces[c_idx].cash.push(CashHolder {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
            let before = game.clone();
            let view = game.observe();
            assert!(view.choices.iter().any(|c| {
                c.action() == launder::OPEN && !c.supported && c.refusal == Some(Refusal::PayFirst)
            }));
            assert!(game.apply(FINISH).is_err());
            assert_eq!(game, before);
        }

        // Case 6: Paid no-effect (`place:0` and `flip:0`) with own Cash -> inline Launder opens.
        for procedure in [
            "paid-rally:camaguey-province:place:0",
            "paid-rally:camaguey-province:flip:0",
        ] {
            let mut game = camaguey_rally();
            let c_idx = cam_idx(&game);
            game.spaces[c_idx].cash.push(CashHolder {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
            game.apply(procedure).unwrap();
            let view = game.observe();
            assert!(
                view.choices
                    .iter()
                    .any(|c| c.action() == launder::OPEN && c.supported),
                "{procedure} paid 1 Resource and must open inline Launder"
            );
            game.apply(FINISH).unwrap();
            assert!(game.observe().eligibility.next_card.is_some());
        }
    }

    #[test]
    fn space_reason_reports_obsolete_pending_exchange_even_when_unassigned() {
        let mut game = camaguey_rally();
        let c_idx = game
            .spaces
            .iter()
            .position(|s| s.id == "camaguey-province")
            .unwrap();
        // Legal fixture: 3 Underground DR Guerrillas (2 Cash holders + 1 non-holder)
        // in Camagüey Province.
        game.available
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 1;
        game.spaces[c_idx]
            .pieces
            .iter_mut()
            .find(|p| {
                p.faction == FACTION && p.kind == Kind::Guerrilla && p.state == State::Underground
            })
            .unwrap()
            .count += 1;
        game.spaces[c_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        });
        game.spaces[c_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        let open_two = "paid-rally:camaguey-province:base:2:holders:underground:1,underground:2";
        game.apply(open_two).unwrap();

        // Case 1: Obsolete holder BEFORE any Cash destination is chosen (`next_unassigned() == Some(0)`).
        let mut obs_holder = game.clone();
        obs_holder.apply("remove").unwrap();
        let removal = "remove:camaguey-province:underground:1:holder:1:cash:available";
        // The removal of the holder of 2 Cash says once what it returns: the exchange that waits
        // moves nothing yet.
        let view = obs_holder.observe();
        let offered = view.choices.iter().find(|c| c.action() == removal).unwrap();
        let returned: Vec<&str> = (offered.on_commit().iter())
            .map(|item| item.text.as_str())
            .filter(|text| text.contains("Cash Available"))
            .collect();
        assert_eq!(returned, ["Cash Available 1 → 3"]);
        obs_holder.apply(removal).unwrap();
        obs_holder.apply("done-removal").unwrap();
        let view = obs_holder.observe();
        let pending = view
            .paid_rally
            .as_ref()
            .unwrap()
            .pending_exchange
            .as_ref()
            .unwrap();
        assert_eq!(pending.next_unassigned(), Some(0));
        let reason = view
            .space_reasons
            .iter()
            .find(|r| r.space == "camaguey-province")
            .map(|r| r.reason.as_str());
        assert_eq!(reason, Some("Pending exchange obsolete."));

        // Case 2: Obsolete slot-1 destination while slot 2 is STILL unassigned (`next_unassigned() == Some(1)`).
        let mut obs_dest = game.clone();
        obs_dest
            .apply("paid-rally:exchange:cash:1:directorio:underground")
            .unwrap();
        assert_eq!(
            obs_dest
                .operations
                .rally()
                .unwrap()
                .pending_exchange
                .as_ref()
                .unwrap()
                .next_unassigned(),
            Some(1)
        );
        obs_dest.apply("remove").unwrap();
        obs_dest
            .apply("remove:camaguey-province:underground:1")
            .unwrap();
        obs_dest.apply("done-removal").unwrap();
        let view = obs_dest.observe();
        let pending = view
            .paid_rally
            .as_ref()
            .unwrap()
            .pending_exchange
            .as_ref()
            .unwrap();
        assert_eq!(pending.next_unassigned(), Some(1));
        let reason = view
            .space_reasons
            .iter()
            .find(|r| r.space == "camaguey-province")
            .map(|r| r.reason.as_str());
        assert_eq!(reason, Some("Cash destination obsolete."));
    }

    #[test]
    fn paid_rally_uses_carried_faction_rather_than_card_number() {
        use crate::{
            faction_seats::{Player, View},
            reports::{Action, Reports},
        };

        // 1. Card 19 with carried `Faction::M26` (card-number lookup would pick Directorio):
        // eligibility, 2x recruitment ceiling, payment, Available Forces, action report,
        // transfer withdrawal, and faction-seat interruption note all follow `rally.faction`.
        let mut game = camaguey_rally();
        assert_eq!(game.current_card, 19);
        game.operations
            .set_steps(Steps::Rally(PaidRally::new(Faction::M26)));
        // The fixture hands card 19's Rally to 26July, so 26July has not yet acted on this
        // card: each faction completes one action per card (R 2.3), and the Manifesto is
        // Government's.
        game.event_executor = Some(Faction::Government);
        let opening = game.sequence.opening();
        game.sequence = super::Sequence::opened([true; 4]);
        game.sequence.set_opening(opening);
        game.resources[Faction::M26.index()] = 3;
        game.resources[Faction::Directorio.index()] = 0;

        let before = game.observe();
        assert_eq!(before.owner, Faction::M26);
        assert_eq!(before.executing, Some(Faction::M26));
        assert_eq!(before.operation, "26July executes Rally");
        assert!(
            before
                .space_reasons
                .iter()
                .any(|r| r.space == "la-habana" && r.reason == "Passive Support blocks Rally."),
            "26July must be blocked at Passive Support on card 19"
        );
        let recruit4 = before
            .choices
            .iter()
            .find(|c| c.action() == "paid-rally:sierra-maestra:place:4")
            .expect("26July 2x recruitment ceiling in Sierra Maestra");
        assert_eq!(recruit4.owner, Faction::M26);
        assert!(recruit4.supported);
        let preview = recruit4.preview.as_ref().expect("paid Rally preview");
        assert!(
            preview
                .resources
                .iter()
                .any(|r| r.faction == Faction::M26 && r.from == 3 && r.to == 2)
        );
        assert!(
            preview
                .placement_available_forces
                .iter()
                .any(|p| p.piece.faction == Faction::M26 && p.piece.count == 4)
        );

        let mut reports = Reports::new(&before);
        game.apply("paid-rally:sierra-maestra:place:4").unwrap();
        let paid = game.observe();
        assert_eq!(paid.resources[Faction::M26.index()], 2);
        assert_eq!(paid.resources[Faction::Directorio.index()], 0);
        reports.record(&paid);
        let all_reports = reports.all();
        let report = all_reports
            .iter()
            .rfind(|r| r.action == Action::PaidRally)
            .expect("paid Rally action report");
        assert_eq!(report.faction, Faction::M26);

        game.apply("transfer").unwrap();
        game.apply("ask:0:1").unwrap();
        let interrupted = game.observe();
        assert_eq!(interrupted.owner, Faction::Government);
        assert_eq!(interrupted.executing, Some(Faction::M26));
        assert!(
            interrupted
                .choices
                .iter()
                .any(|c| c.action() == actions::WITHDRAW && c.owner == Faction::M26 && c.supported)
        );
        let seat_view = View::of(
            &interrupted,
            all_reports,
            &[],
            Faction::Government,
            [Player::Human; 4],
        );
        assert!(
            seat_view
                .decision
                .note
                .contains("26July’s Rally remains open during this decision."),
            "{}",
            seat_view.decision.note
        );

        // 2. Card 22 with carried `Faction::Directorio` (card-number lookup would pick 26July):
        // Directorio rules allow Passive Support (`la-habana`) and block Active Opposition
        // (`sierra-maestra`).
        let (mut card22, _) = raul_cash_holder_fixture();
        assert_eq!(card22.current_card, 22);
        card22
            .operations
            .set_steps(Steps::Rally(PaidRally::new(Faction::Directorio)));
        card22.resources[Faction::Directorio.index()] = 2;
        card22.resources[Faction::M26.index()] = 0;
        let obs22 = card22.observe();
        assert_eq!(obs22.owner, Faction::Directorio);
        assert_eq!(obs22.executing, Some(Faction::Directorio));
        assert_eq!(obs22.operation, "Directorio executes Rally");
        assert!(
            obs22
                .space_reasons
                .iter()
                .any(|r| r.space == "sierra-maestra"
                    && r.reason == "Active Opposition blocks Rally.")
        );
        assert!(
            obs22
                .choices
                .iter()
                .any(|c| c.action() == "paid-rally:la-habana:place:1"
                    && c.owner == Faction::Directorio
                    && c.supported)
        );
    }

    #[test]
    fn pending_base_exchange_refuses_commit_when_another_faction_fills_the_last_slot() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                count: 1,
            },
        );
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        assert_eq!(game.cash_violation(), None);

        game.apply("paid-rally:camaguey-province:base:2:holders:underground:1")
            .unwrap();
        game.apply("paid-rally:exchange:cash:1:government:troops")
            .unwrap();
        let ready = game.observe();
        assert!(
            ready
                .choices
                .iter()
                .any(|c| c.action() == EXCHANGE_COMMIT && c.supported)
        );

        // Another faction fills the second ordinary Base slot before confirmation (R 1.4.2).
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: Faction::Government,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            },
        );

        let obs = game.observe();
        let reason = obs
            .space_reasons
            .iter()
            .find(|r| r.space == CAMAGUEY)
            .map(|r| r.reason.as_str());
        assert_eq!(reason, Some("Pending exchange obsolete."));
        let commit = obs
            .choices
            .iter()
            .find(|c| c.action() == EXCHANGE_COMMIT)
            .expect("obsolete commit choice stays visible with refusal");
        assert!(!commit.supported);
        assert!(
            commit
                .explanation
                .contains("2-Base stacking limit (R 1.4.2)"),
            "{}",
            commit.explanation
        );

        let snap = game.clone();
        let rev = obs.revision;
        let err = game
            .submit(FACTION, rev, &format!("{rev}:{EXCHANGE_COMMIT}"))
            .unwrap_err();
        assert!(err.contains("2-Base stacking limit (R 1.4.2)"), "{err}");
        assert_eq!(game, snap);
    }

    #[test]
    fn space_refusal_distinguishes_free_from_paid_used_space() {
        let game = Game::opening();
        let space = game.space_named("sierra-maestra");

        let mut free_rally = PaidRally::new(Faction::M26);
        free_rally.resolutions.push(RallyResolution {
            space: space.id.clone(),
            action: RallyAction::Place(1),
            paid: 0,
            cash_moves: vec![],
            carried_cash: 0,
        });
        assert_eq!(
            free_rally.space_refusal(space),
            Some("Free Rally was already resolved in Sierra Maestra (R 3.1).".into())
        );

        let mut paid_rally = PaidRally::new(Faction::M26);
        paid_rally.resolutions.push(RallyResolution {
            space: space.id.clone(),
            action: RallyAction::Place(1),
            paid: COST,
            cash_moves: vec![],
            carried_cash: 0,
        });
        assert_eq!(
            paid_rally.space_refusal(space),
            Some("Rally was already paid in Sierra Maestra (R 3.1).".into())
        );
    }
}
