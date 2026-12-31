//! Cash on pieces being removed by another faction's action (R 4.5.2, 3.2.4, 4.2.2).
//!
//! When another faction's action removes one or more pieces holding Cash, each marker's owner
//! chooses before the pieces leave whether to transfer that marker to a surviving Guerrilla or
//! cube in the space (of any faction) or let it go. Pieces removed by the same action are
//! excluded as destinations. When no surviving Guerrilla or cube exists in the space, the owner
//! is not asked and the Cash is let go directly.
//!
//! Cash let go follows the action's [`LetGoPolicy`]: returned to Available (Air Strike) or
//! Seized onto a Government cube in the space chosen by Government (Assault and Garrison's free
//! Assault; auto-placed when only one distinct Government cube exists).
use super::{
    holder::{CashPlacement, Piece, cash_holders},
    leaving::{CashDestination, cash_words},
    pick::Pick,
};
use crate::game::*;

const CASH_TRANSFER: &str = "cash:transfer:";
const CASH_REMOVE: &str = "cash:remove";
const SEIZE: &str = "seize:";
/// Shared explanation suffix for Assault and Garrison free Assault plans that remove Cash holders.
pub(in crate::game) const SEIZE_CASH_NOTE: &str = " Before removal, its owner chooses where each Cash marker goes or lets Government seize it (R 3.2.4, 4.5.2).";

/// What happens to Cash that its owner lets go when another faction removes its piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LetGoPolicy {
    /// Cash returns to Cash Available (Air Strike, R 4.2.2, 4.5.2).
    Remove,
    /// Cash is placed with a Government cube in the space (Assault & Garrison Assault, R 3.2.4).
    Seize,
}

/// One piece group removed by the action, naming which Cash holders among it are removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemovedPick {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    pub count: u8,
    /// 1-based holder ordinals within this `(faction, kind, state)` group in the space.
    pub holders: Vec<u8>,
}

impl RemovedPick {
    pub(in crate::game) fn from_pick(pick: &Pick) -> Self {
        let (faction, kind, state) = pick.piece;
        Self {
            faction,
            kind,
            state,
            count: pick.count,
            holders: pick.holders.clone(),
        }
    }

    pub(in crate::game) fn as_pick(&self) -> Pick {
        Pick {
            piece: (self.faction, self.kind, self.state),
            count: self.count,
            holders: self.holders.clone(),
        }
    }

    pub(in crate::game) fn piece(&self) -> Piece {
        (self.faction, self.kind, self.state)
    }
}

/// One marker's choice by its owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MarkerChoice {
    /// Owner transferred this 1 Cash marker to a surviving piece in the walked space.
    Transfer(CashPlacement),
    /// Owner let this 1 Cash marker go (to Available or to Seizure).
    LetGo,
}

/// One committed Cash disposition from a removed piece, recorded on the action's outcome
/// for DONE, ON COMMIT, PieceLine and Action reports (R 4.5.2, 3.2.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashDisposition {
    /// Display name of the space.
    pub space: String,
    /// The faction whose removed piece held the Cash.
    pub owner: Faction,
    pub cash: u8,
    pub destination: CashDestination,
    /// True when the owner let the Cash go and Government Seized it (R 3.2.4).
    pub seized: bool,
}

impl CashDisposition {
    /// Single-line description used in DONE and ON COMMIT items.
    pub fn sentence(&self) -> String {
        if self.seized {
            format!(
                "{}: Seizure · {} placed {}",
                self.space,
                cash_words(self.cash),
                self.destination.words()
            )
        } else {
            format!(
                "{}: {} goes {}",
                self.space,
                cash_words(self.cash),
                self.destination.words()
            )
        }
    }

    /// As a drawn result item (D · Pieces first).
    pub fn done(&self) -> ResultItem {
        let mut line = PieceLine::cash(&self.space, self.cash, &self.destination);
        if self.seized {
            line = line.say("Seizure");
        }
        ResultItem::new(self.sentence()).drawn(line)
    }

    /// Sentence for Action reports / newspaper articles.
    pub fn report_sentence(&self) -> String {
        match (&self.destination, self.seized) {
            (CashDestination::Available, _) => format!(
                "{} of {}'s Cash returned to Available.",
                cash_words(self.cash),
                self.owner.name()
            ),
            (CashDestination::Holder(to), true) => format!(
                "Seizure: Government placed {} {}.",
                cash_words(self.cash),
                to.under()
            ),
            (CashDestination::Holder(to), false) => format!(
                "{} transferred {} {}, {} owns it.",
                self.owner.name(),
                cash_words(self.cash),
                to.under(),
                to.faction.name()
            ),
        }
    }
}

/// Which action opened the pending Cash-removal question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CashQuestionAction {
    Assault,
    GarrisonAssault,
    AirStrike,
}

impl CashQuestionAction {
    pub fn name(self) -> &'static str {
        match self {
            Self::Assault => "Assault",
            Self::GarrisonAssault => "Garrison's free Assault",
            Self::AirStrike => "Air Strike",
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            Self::Assault => "R 3.2.4, 4.5.2",
            Self::GarrisonAssault => "R 3.2.2, 3.2.4, 4.5.2",
            Self::AirStrike => "R 4.2.2, 4.5.2",
        }
    }
}

/// Which stage the open Cash-removal question is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CashQuestionPhase {
    Owner,
    Seize,
}

/// Public observation view of an open Cash-removal question (R 4.5.2, 3.2.4, 4.2.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CashQuestionView {
    pub space: String,
    pub action: CashQuestionAction,
    pub phase: CashQuestionPhase,
    /// 1-based marker number currently being decided (for this owner or for Seizure).
    pub marker: u8,
    /// Total markers for this owner (or total seized markers for Government).
    pub total: u8,
}

/// Pending Cash disposal while another faction's action removes piece(s) holding Cash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashRemoval {
    pub space: String,
    pub policy: LetGoPolicy,
    /// Pieces being removed by this action (Guerrillas/cubes, with exact Cash-holder ordinals).
    pub picks: Vec<RemovedPick>,
    /// One entry per Cash marker held on `picks`, in canonical order.
    pub owners: Vec<Faction>,
    /// Owner decisions made so far (for `owners[0..decisions.len()]`).
    pub decisions: Vec<MarkerChoice>,
    /// Seizure placements made so far (for let-go markers once all owner decisions are made).
    pub seized: Vec<CashPlacement>,
}

/// Result of initiating a [`CashRemoval`] against `space`.
pub(in crate::game) enum CashRemovalStart {
    /// None of the removed pieces holds Cash.
    NoCash,
    /// All markers resolved automatically without asking (e.g., no other Guerrilla or cube in
    /// the space, R 4.5.2). Caller should commit immediately.
    Immediate(CashRemoval),
    /// At least one marker requires a player decision; caller stores the pending state.
    Pending(CashRemoval),
}

/// Deduplicated Cash-holding destinations in `walked`: at most one bare piece and at most one
/// representative holder per distinct held Cash amount within each `(Faction, Kind, State)` group.
fn distinct_destinations(
    walked: &Space,
    filter: impl Fn(&CashPlacement) -> bool,
) -> Vec<(CashPlacement, u8)> {
    let mut out = Vec::new();
    let mut seen: Vec<(Piece, u8)> = Vec::new();
    for to in cash_holders(walked) {
        if !filter(&to) {
            continue;
        }
        let holds = walked.held_by(&to);
        let key = (to.piece(), holds);
        if !seen.contains(&key) {
            seen.push(key);
            out.push((to, holds));
        }
    }
    out
}

fn owner_destinations(walked: &Space) -> Vec<(CashPlacement, u8)> {
    distinct_destinations(walked, |_| true)
}

fn seize_destinations(walked: &Space) -> Vec<(CashPlacement, u8)> {
    distinct_destinations(walked, |to| {
        to.faction == Faction::Government && matches!(to.kind, Kind::Troops | Kind::Police)
    })
}

/// Concise piece label for Cash-disposal panel rows and commit buttons (fits one line at
/// `COMMIT_SIZE` as well as `LABEL_SIZE`, #849).
fn destination_words(to: &CashPlacement, holds: u8) -> String {
    let base = match (to.faction, to.kind, to.state) {
        (Faction::Government, Kind::Troops, _) => "Government Troop".to_owned(),
        (Faction::Government, Kind::Police, _) => "Government Police".to_owned(),
        (faction, Kind::Guerrilla, State::Active) => format!("{} Active", faction.name()),
        (faction, Kind::Guerrilla, _) => format!("{} Underground", faction.name()),
        _ => unreachable!("cash_holders only yields Guerrillas or Government cubes"),
    };
    if holds == 0 {
        base
    } else {
        format!("{base} ({holds} Cash)")
    }
}

/// Whether `action` (without revision prefix) is a Cash-disposal or Seizure answer under `prefix`.
pub(in crate::game) fn is_action(prefix: &str, action: &str) -> bool {
    action.strip_prefix(prefix).is_some_and(|rest| {
        rest == CASH_REMOVE || rest.starts_with(CASH_TRANSFER) || rest.starts_with(SEIZE)
    })
}

impl CashRemoval {
    /// Initiates Cash disposal for `picks` being removed from `space`.
    pub(in crate::game) fn start(
        space: &Space,
        policy: LetGoPolicy,
        picks: Vec<RemovedPick>,
    ) -> CashRemovalStart {
        let mut owners = Vec::new();
        for pick in &picks {
            for &k in &pick.holders {
                let held = space.held_by(&space.placement(pick.piece(), Some(k)));
                for _ in 0..held {
                    owners.push(pick.faction);
                }
            }
        }
        if owners.is_empty() {
            return CashRemovalStart::NoCash;
        }
        let mut removal = Self {
            space: space.id.clone(),
            policy,
            picks,
            owners,
            decisions: Vec::new(),
            seized: Vec::new(),
        };
        removal.auto_advance(space);
        if removal.is_ready() {
            CashRemovalStart::Immediate(removal)
        } else {
            CashRemovalStart::Pending(removal)
        }
    }

    fn let_go_count(&self) -> usize {
        self.decisions
            .iter()
            .filter(|choice| matches!(choice, MarkerChoice::LetGo))
            .count()
    }

    /// Whether every owner decision and any Seizure placement has been made.
    pub(in crate::game) fn is_ready(&self) -> bool {
        if self.decisions.len() < self.owners.len() {
            return false;
        }
        match self.policy {
            LetGoPolicy::Remove => true,
            LetGoPolicy::Seize => self.seized.len() >= self.let_go_count(),
        }
    }

    /// Advances past any step that has only one legal outcome: an owner with no surviving
    /// Guerrilla or cube in the space (Air Strike, AC 6), an Assault/Garrison owner step where
    /// the only surviving piece(s) are identical Government cubes and transferring vs Seizure
    /// cannot differ (last marker, or a single cube holding everything), or a Government Seizure
    /// with only one distinct cube in the space.
    fn auto_advance(&mut self, space: &Space) {
        loop {
            if self.decisions.len() < self.owners.len() {
                let walked = self.walked_space(space);
                let destinations = owner_destinations(&walked);
                if destinations.is_empty() {
                    self.decisions.push(MarkerChoice::LetGo);
                    continue;
                }
                if self.policy == LetGoPolicy::Seize
                    && destinations.len() == 1
                    && seize_destinations(&walked) == destinations
                    && (self.decisions.len() + 1 == self.owners.len()
                        || walked.count(destinations[0].0.piece()) == 1)
                {
                    self.decisions.push(MarkerChoice::LetGo);
                    continue;
                }
                break;
            }
            match self.policy {
                LetGoPolicy::Remove => break,
                LetGoPolicy::Seize => {
                    if self.seized.len() < self.let_go_count() {
                        let walked = self.walked_space(space);
                        let cubes = seize_destinations(&walked);
                        if cubes.len() == 1 {
                            self.seized.push(cubes.into_iter().next().unwrap().0);
                            continue;
                        }
                        debug_assert!(
                            !cubes.is_empty(),
                            "Assault Seizure requires a Government cube in {}",
                            space.id
                        );
                    }
                    break;
                }
            }
        }
    }

    /// The space after removing `self.picks` and applying all Cash decisions recorded so far.
    pub(in crate::game) fn walked_space(&self, space: &Space) -> Space {
        let mut after = space.clone();
        for pick in &self.picks {
            after
                .take(&pick.as_pick())
                .expect("pending CashRemoval pick exists in space");
        }
        for decision in &self.decisions {
            if let MarkerChoice::Transfer(to) = decision {
                after.give_cash(to, 1);
            }
        }
        for to in &self.seized {
            after.give_cash(to, 1);
        }
        after
    }

    /// Who decides the current Cash-removal step.
    pub(in crate::game) fn owner(&self) -> Faction {
        if let Some(&owner) = self.owners.get(self.decisions.len()) {
            owner
        } else {
            Faction::Government
        }
    }

    /// Public view of the current question step.
    pub(in crate::game) fn view(&self, action: CashQuestionAction) -> CashQuestionView {
        if let Some(&owner) = self.owners.get(self.decisions.len()) {
            let done_for_owner = self.owners[..self.decisions.len()]
                .iter()
                .filter(|&&f| f == owner)
                .count() as u8;
            let total_for_owner = self.owners.iter().filter(|&&f| f == owner).count() as u8;
            CashQuestionView {
                space: self.space.clone(),
                action,
                phase: CashQuestionPhase::Owner,
                marker: done_for_owner + 1,
                total: total_for_owner,
            }
        } else {
            CashQuestionView {
                space: self.space.clone(),
                action,
                phase: CashQuestionPhase::Seize,
                marker: self.seized.len() as u8 + 1,
                total: self.let_go_count() as u8,
            }
        }
    }

    /// Offered choices for the current Cash-removal step.
    pub(in crate::game) fn choices(
        &self,
        game: &Game,
        prefix: &str,
        rule: &'static str,
        action_kind: CashQuestionAction,
    ) -> Vec<Choice> {
        let space = game.space_named(&self.space);
        let walked = self.walked_space(space);
        let view = self.view(action_kind);
        let marker_tag = if view.total > 1 {
            format!(" (marker {} of {})", view.marker, view.total)
        } else {
            String::new()
        };
        let mut choices = Vec::new();
        match view.phase {
            CashQuestionPhase::Owner => {
                let owner = self.owner();
                for (to, holds) in owner_destinations(&walked) {
                    let action = format!("{prefix}{CASH_TRANSFER}{}", to.slug());
                    let label = format!("Transfer Cash to {}", destination_words(&to, holds));
                    let ownership = if to.faction == owner {
                        format!("{} still owns it", owner.name())
                    } else {
                        format!("{} owns it", to.faction.name())
                    };
                    let explanation = format!(
                        "{}{marker_tag}: transfer 1 Cash {}{}, {ownership}, before {} removes the piece ({rule}).",
                        space.name,
                        to.under(),
                        to.face_parenthetical(),
                        action_kind.name()
                    );
                    choices.push(game.offer(&action, label, true, rule, explanation));
                }
                let (remove_label, remove_explanation) = match self.policy {
                    LetGoPolicy::Remove => (
                        "Remove Cash to Available",
                        format!(
                            "{}{marker_tag}: let 1 Cash go; it returns to Cash Available ({rule}).",
                            space.name
                        ),
                    ),
                    LetGoPolicy::Seize => (
                        "Let Cash go · Government seizes it",
                        format!(
                            "{}{marker_tag}: let 1 Cash go; Government places it with a Government cube in {} by Seizure ({rule}).",
                            space.name, space.name
                        ),
                    ),
                };
                choices.push(game.offer(
                    &format!("{prefix}{CASH_REMOVE}"),
                    remove_label,
                    true,
                    rule,
                    remove_explanation,
                ));
            }
            CashQuestionPhase::Seize => {
                for (to, holds) in seize_destinations(&walked) {
                    let action = format!("{prefix}{SEIZE}{}", to.slug());
                    let label = format!("Seize Cash with {}", destination_words(&to, holds));
                    let explanation = format!(
                        "{}{marker_tag}: place 1 seized Cash {}; Government owns it ({rule}).",
                        space.name,
                        to.under()
                    );
                    choices.push(game.offer(&action, label, true, rule, explanation));
                }
            }
        }
        choices
    }

    /// Applies one Cash-removal or Seizure choice and auto-advances any subsequent forced steps.
    pub(in crate::game) fn apply(
        &mut self,
        space: &Space,
        prefix: &str,
        action: &str,
    ) -> Result<(), String> {
        let rest = action
            .strip_prefix(prefix)
            .ok_or("Unknown Cash disposal choice.")?;
        let walked = self.walked_space(space);
        if self.decisions.len() < self.owners.len() {
            if rest == CASH_REMOVE {
                self.decisions.push(MarkerChoice::LetGo);
            } else if let Some(slug) = rest.strip_prefix(CASH_TRANSFER) {
                let target = CashPlacement::from_slug(&self.space, slug)
                    .ok_or("Unknown Cash destination.")?;
                let destinations = owner_destinations(&walked);
                if !destinations.iter().any(|(to, _)| to == &target) {
                    return Err(
                        "That piece is not a surviving Guerrilla or cube offered to receive the Cash (R 4.5.2)."
                            .into(),
                    );
                }
                self.decisions.push(MarkerChoice::Transfer(target));
            } else {
                return Err("Choose where the Cash goes, or let it go (R 4.5.2).".into());
            }
        } else if self.policy == LetGoPolicy::Seize && self.seized.len() < self.let_go_count() {
            let slug = rest
                .strip_prefix(SEIZE)
                .ok_or("Choose a Government cube to receive the seized Cash (R 3.2.4).")?;
            let target =
                CashPlacement::from_slug(&self.space, slug).ok_or("Unknown Government cube.")?;
            let destinations = seize_destinations(&walked);
            if !destinations.iter().any(|(to, _)| to == &target) {
                return Err(
                    "That Government cube is not offered for Seizure in this space (R 3.2.4)."
                        .into(),
                );
            }
            self.seized.push(target);
        } else {
            return Err("No Cash disposal decision is pending.".into());
        }
        self.auto_advance(space);
        Ok(())
    }

    /// Commits all piece removals in `self.picks` and all decided Cash transfers/removals/seizures
    /// onto `space`, returning the ordered [`CashDisposition`] outcomes.
    ///
    /// Caller is responsible for returning the removed pieces (`self.picks`) to `game.available`
    /// and removing any non-Cash-holding Bases / closing any Casinos.
    pub(in crate::game) fn commit(&self, space: &mut Space) -> Vec<CashDisposition> {
        debug_assert!(self.is_ready(), "CashRemoval::commit before ready");
        for pick in &self.picks {
            space
                .take(&pick.as_pick())
                .expect("committed CashRemoval pick exists in space");
        }
        let mut outcomes: Vec<CashDisposition> = Vec::new();
        let mut let_go_owners: Vec<Faction> = Vec::new();
        // First apply all owner transfers in decision order, matching `walked_space` identically.
        for (&owner, decision) in self.owners.iter().zip(&self.decisions) {
            match decision {
                MarkerChoice::Transfer(to) => {
                    space.give_cash(to, 1);
                    outcomes.push(CashDisposition {
                        space: space.name.clone(),
                        owner,
                        cash: 1,
                        destination: CashDestination::Holder(to.clone()),
                        seized: false,
                    });
                }
                MarkerChoice::LetGo => {
                    let_go_owners.push(owner);
                }
            }
        }
        // Then apply all let-go markers: to Available (merged per owner) or Seized onto cubes.
        match self.policy {
            LetGoPolicy::Remove => {
                for owner in let_go_owners {
                    if let Some(last) = outcomes.last_mut()
                        && last.owner == owner
                        && last.destination == CashDestination::Available
                        && !last.seized
                    {
                        last.cash += 1;
                    } else {
                        outcomes.push(CashDisposition {
                            space: space.name.clone(),
                            owner,
                            cash: 1,
                            destination: CashDestination::Available,
                            seized: false,
                        });
                    }
                }
            }
            LetGoPolicy::Seize => {
                debug_assert_eq!(let_go_owners.len(), self.seized.len());
                for (owner, to) in let_go_owners.into_iter().zip(&self.seized) {
                    space.give_cash(to, 1);
                    outcomes.push(CashDisposition {
                        space: space.name.clone(),
                        owner,
                        cash: 1,
                        destination: CashDestination::Holder(to.clone()),
                        seized: true,
                    });
                }
            }
        }
        outcomes
    }
}
