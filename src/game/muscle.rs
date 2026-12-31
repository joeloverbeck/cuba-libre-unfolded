//! Syndicate's Muscle (R 4.1, 4.5.3; #558).
//!
//! Relocates 1 or 2 Government cubes from any spaces to one destination: Police to a City
//! with an open Casino, Troops to a Province with an open Casino or to an economic center.
//! No adjacency, Control or Support condition applies, and it costs nothing. It accompanies
//! Rally, March or Construct once, before, between or after executed spaces, in Profit's or
//! Bribe's place, and never a Limited Operation (R 2.3.5). [`SyndicateActivity`] holds its
//! state in the open Operation.
use super::construct::open_casino;
use super::*;

/// Opens Muscle mode from Rally's, March's or Construct's menu.
pub(crate) const USE: &str = "muscle";
/// Chooses the destination: `muscle:to:<space>`.
pub(crate) const TO: &str = "muscle:to:";
/// Sets how many cubes come from a space: `muscle:take:<space>:<count>`.
pub(crate) const TAKE: &str = "muscle:take:";
/// Takes a space out of the selection: `muscle:drop:<space>`.
pub(crate) const DROP: &str = "muscle:drop:";
pub(crate) const CHANGE_DESTINATION: &str = "muscle:change-destination";
pub(crate) const COMMIT: &str = "muscle:commit";
pub(crate) const LEAVE: &str = "muscle:leave";

const GOVERNMENT: Faction = Faction::Government;
const RULE: &str = "R 4.1, 4.5.3";
/// Muscle relocates 1 or 2 cubes (R 4.5.3).
const MAX_CUBES: u8 = 2;
/// The remedy for an empty selection's commit.
const TAKE_REMEDY: &str = "Choose cubes to move";
/// The remedy for a selected row, or one that a single selected space keeps out.
const DROP_REMEDY: &str = "Remove a space from Muscle's selection";
/// The remedy for a row of 2 cubes while two spaces are selected.
const DROP_BOTH_REMEDY: &str = "Remove both spaces from Muscle's selection";
/// The remedy for a selection that would leave the Operation no space to pay for.
const OTHER_CUBES_REMEDY: &str = "Choose other cubes to move";
/// The last part of the commit's explanation: the Special Activity is then used.
const USED: &str = "Muscle is then used for this action (R 4.1, 4.5.3)";

/// The cubes Muscle takes from one space.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CubesFrom {
    pub space: String,
    pub count: u8,
    /// Cash held by each Cash-holding cube selected from this space, sorted descending.
    pub cash: Vec<u8>,
}

impl CubesFrom {
    pub fn cash_total(&self) -> u8 {
        self.cash.iter().sum()
    }

    /// Choice action slug matching this origin selection (`muscle:take:<space>:<count>[:cash:<c>]`).
    #[cfg(feature = "tabletop")]
    pub(crate) fn take_action(&self) -> String {
        if self.cash.is_empty() {
            format!("{TAKE}{}:{}", self.space, self.count)
        } else {
            format!(
                "{TAKE}{}:{}:cash:{}",
                self.space,
                self.count,
                cash::cash_slug(&self.cash)
            )
        }
    }
}

/// One Muscle move: its destination and the cubes that go there, in map order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MuscleMove {
    pub destination: String,
    pub from: Vec<CubesFrom>,
}

impl MuscleMove {
    fn cubes(&self) -> u8 {
        self.from.iter().map(|from| from.count).sum()
    }

    fn cash_total(&self) -> u8 {
        self.from.iter().map(CubesFrom::cash_total).sum()
    }

    /// The selection from `space`, if any.
    fn selection(&self, space: &str) -> Option<&CubesFrom> {
        self.from.iter().find(|from| from.space == space)
    }

    /// The cubes selected from `space`.
    fn taken(&self, space: &str) -> u8 {
        self.selection(space).map_or(0, |from| from.count)
    }
}

/// Muscle in the Operation it accompanies: its destination, then its cubes, or done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MuscleState {
    SelectingDestination,
    SelectingCubes(MuscleMove),
    Committed(MuscleMove),
}

/// What the table and the seats read of Muscle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MuscleView {
    /// Whether Muscle mode is open: the Operation waits while Syndicate chooses.
    pub mode: bool,
    pub committed: bool,
    pub destination: Option<String>,
    /// The kind of cube the destination takes, once it is chosen (R 4.5.3).
    pub kind: Option<Kind>,
    pub from: Vec<CubesFrom>,
    /// What the mode says while no cube is selected.
    pub unselected: Option<String>,
    /// What the committed Muscle did, as DONE lists it.
    pub done: Vec<ResultItem>,
}

/// "1 Police", "2 Troops".
pub(crate) fn cube_words(kind: Kind, count: u8) -> String {
    if kind == Kind::Police {
        format!("{count} Police")
    } else {
        sweep::troops_words(count)
    }
}

/// "Police" or "Troops", the two kinds of cube.
pub(crate) fn kind_name(kind: Kind) -> &'static str {
    if kind == Kind::Police {
        "Police"
    } else {
        "Troops"
    }
}

/// The kind of cube Muscle takes to `space`: Police to a City, Troops elsewhere (R 4.5.3).
fn cube_kind(space: &Space) -> Kind {
    if space.terrain == Terrain::City {
        Kind::Police
    } else {
        Kind::Troops
    }
}

/// Whether `space` can be Muscle's destination: an open Casino, or an economic center
/// (R 1.4.4, 4.5.3).
fn is_destination(space: &Space) -> bool {
    space.terrain == Terrain::EconomicCenter || open_casino(space)
}

fn movable(space: &Space, kind: Kind) -> u8 {
    total(&space.pieces, GOVERNMENT, kind).min(MAX_CUBES)
}

fn cube_with_cash_words(kind: Kind, count: u8, cash: u8) -> String {
    if cash == 0 {
        cube_words(kind, count)
    } else {
        format!("{} + {cash} Cash", cube_words(kind, count))
    }
}

impl Game {
    fn muscle(&self) -> Option<&MuscleState> {
        match self.syndicate_activity()? {
            SyndicateActivity::Muscle(state) => Some(state),
            _ => None,
        }
    }

    /// Whether Muscle mode is open: the Operation is paused while Syndicate chooses.
    pub(crate) fn muscle_mode(&self) -> bool {
        self.activity_operation_open()
            && matches!(
                self.muscle(),
                Some(MuscleState::SelectingDestination | MuscleState::SelectingCubes(_))
            )
    }

    fn muscle_selection(&self) -> Option<&MuscleMove> {
        match self.muscle()? {
            MuscleState::SelectingCubes(relocation) if self.muscle_mode() => Some(relocation),
            _ => None,
        }
    }

    pub(super) fn muscle_view(&self) -> Option<MuscleView> {
        if self.activity_operation() == Operation::Terror {
            return None;
        }
        // Kept once the Operation finishes, so the card's result can state it.
        let state = match self.syndicate_activity()? {
            SyndicateActivity::Unused => None,
            SyndicateActivity::Muscle(state) => Some(state),
            _ => return None,
        };
        let relocation = match state {
            Some(MuscleState::SelectingCubes(r) | MuscleState::Committed(r)) => Some(r),
            _ => None,
        };
        let committed = matches!(state, Some(MuscleState::Committed(_)));
        let kind = relocation.map(|r| cube_kind(self.space_named(&r.destination)));
        let mode = self.muscle_mode();
        Some(MuscleView {
            mode,
            committed,
            destination: relocation.map(|r| r.destination.clone()),
            kind,
            from: relocation.map_or(vec![], |r| r.from.clone()),
            unselected: kind
                .filter(|_| mode && relocation.is_some_and(|r| r.from.is_empty()))
                .map(|kind| {
                    format!(
                        "Selected · 1 or 2 {}: none yet. They may come from one space or two (R 4.5.3).",
                        kind_name(kind)
                    )
                }),
            done: relocation
                .filter(|_| committed)
                .map(|r| {
                    let lines = r.from.iter().map(|from| self.muscle_line(r, from));
                    ResultItem::new(format!("Muscle · {}", self.muscle_sentence(r)))
                        .drawn_as(lines.collect())
                })
                .into_iter()
                .collect(),
        })
    }

    /// Keeps an open Muscle selection consistent when Cash moves onto or off a Government cube
    /// of the moving kind: drops that origin from the selection so Syndicate re-selects with the
    /// new Cash holders.
    pub(in crate::game) fn muscle_follows(&mut self, moved: &cash::CashMoved) {
        let Some(mut relocation) = self.muscle_selection().cloned() else {
            return;
        };
        let kind = cube_kind(self.space_named(&relocation.destination));
        let is_moving = |f: Faction, k: Kind| f == GOVERNMENT && k == kind;
        let touches_from = is_moving(moved.from.faction, moved.from.kind);
        let touches_to = matches!(
            &moved.to,
            CashDestination::Holder(to) if is_moving(to.faction, to.kind)
        );
        if (touches_from || touches_to)
            && relocation.from.iter().any(|f| f.space == moved.from.space)
        {
            relocation.from.retain(|f| f.space != moved.from.space);
            self.set_syndicate_activity(SyndicateActivity::Muscle(MuscleState::SelectingCubes(
                relocation,
            )));
        }
    }

    /// The cubes that `relocation` moves from one of its origins, as a line of pieces.
    fn muscle_line(&self, relocation: &MuscleMove, from: &CubesFrom) -> PieceLine {
        let destination = self.space_named(&relocation.destination);
        let mut pieces = vec![Shown::cubes(cube_kind(destination), from.count)];
        let cash = from.cash_total();
        if cash > 0 {
            pieces.push(Shown::cash(cash));
        }
        PieceLine::new(&destination.name, pieces)
            .from(&self.space_named(&from.space).name)
            .say("Muscle")
    }

    /// "1 Police + 2 Cash from Camagüey City and 1 Police from Santiago de Cuba to Havana".
    fn muscle_sentence(&self, relocation: &MuscleMove) -> String {
        let destination = self.space_named(&relocation.destination);
        let kind = cube_kind(destination);
        let origins: Vec<String> = relocation
            .from
            .iter()
            .map(|from| {
                format!(
                    "{} from {}",
                    cube_with_cash_words(kind, from.count, from.cash_total()),
                    self.space_named(&from.space).name
                )
            })
            .collect();
        format!("{} to {}", results::either_and(&origins), destination.name)
    }

    /// Every relocation count pattern to `destination` the pieces allow (R 4.5.3): 1 or 2 cubes
    /// of its kind from another space, or 1 from each of two. Picks one valid Cash assignment per
    /// origin because carried Cash does not alter Control or early-Operation space legality.
    fn relocations_to(&self, destination: &Space) -> Vec<MuscleMove> {
        let kind = cube_kind(destination);
        let piece = (GOVERNMENT, kind, State::Ordinary);
        let origins: Vec<(&Space, u8)> = self
            .spaces
            .iter()
            .filter(|space| space.id != destination.id)
            .map(|space| (space, movable(space, kind)))
            .filter(|&(_, count)| count > 0)
            .collect();
        let entry = |space: &Space, count: u8| {
            let cash = cash::Pick::ways(space, piece, count)
                .into_iter()
                .next()
                .map_or_else(Vec::new, |pick| cash::pick_cash_amounts(space, &pick));
            CubesFrom {
                space: space.id.clone(),
                count,
                cash,
            }
        };
        let relocation = |from: &[(&Space, u8)]| MuscleMove {
            destination: destination.id.clone(),
            from: from
                .iter()
                .map(|&(space, count)| entry(space, count))
                .collect(),
        };
        let mut all = vec![];
        for (i, &(space, most)) in origins.iter().enumerate() {
            all.extend((1..=most).map(|count| relocation(&[(space, count)])));
            all.extend(
                origins[i + 1..]
                    .iter()
                    .map(|&(other, _)| relocation(&[(space, 1), (other, 1)])),
            );
        }
        all
    }

    /// The position after `relocation`, without committing it.
    fn after_muscle(&self, relocation: &MuscleMove) -> Result<Game, String> {
        let mut after = self.clone();
        after.relocate_cubes(relocation)?;
        Ok(after)
    }

    /// Why `relocation` cannot commit now, or `None` where it can: it moves at least one
    /// cube, and an unpaid Operation keeps a space it can pay for (local policy, #558).
    fn relocation_refusal(&self, relocation: &MuscleMove) -> Option<Said> {
        if relocation.from.is_empty() {
            return Some(
                format!(
                    "Choose 1 or 2 {} to move to {} on the map. To do nothing, leave Muscle mode (R 4.5.3).",
                    kind_name(cube_kind(self.space_named(&relocation.destination))),
                    self.space_named(&relocation.destination).name
                )
                .into(),
            );
        }
        match self.after_muscle(relocation) {
            Ok(after) => self.early_activity_refusal(&after, SpecialActivity::Muscle),
            Err(refusal) => Some(Said::words(refusal)),
        }
    }

    /// Why no relocation to `destination` can commit now, or `None` where one can.
    fn destination_refusal(&self, destination: &Space) -> Option<Said> {
        let mut refusal = Some(
            format!(
                "No other space has Government {} that Muscle can move (R 4.5.3).",
                kind_name(cube_kind(destination))
            )
            .into(),
        );
        for relocation in self.relocations_to(destination) {
            refusal = self.relocation_refusal(&relocation);
            if refusal.is_none() {
                break;
            }
        }
        refusal
    }

    /// Why Muscle cannot be used now, with whether a Resource transfer would change that.
    fn muscle_refusal(&self) -> Option<(Said, bool)> {
        if self.transfer.is_some() {
            return Some(("Finish the Resource transfer first.".into(), false));
        }
        let early = self.activity_before_payment();
        let balance = self.resources[Faction::Syndicate.index()];
        let max_balance = self.balance_after_transfers(Faction::Syndicate);
        // Muscle neither pays nor gains, so without an Operation's cost no relocation helps.
        if early {
            let cost = self.activity_cost();
            if balance < cost {
                let funded = self.syndicate_funded();
                let helps = max_balance >= cost && funded.muscle_refusal().is_none();
                let reason = Said::words(format!(
                    "Syndicate has {} and needs {} for {} first.",
                    resources(balance),
                    resources(cost),
                    self.activity_operation().name(),
                ))
                .then(self.early_activity_policy(SpecialActivity::Muscle));
                return Some((reason, helps));
            }
        }
        let mut refusal: Said =
            "No open Casino or economic center is on the map to protect (R 4.5.3).".into();
        for space in self.spaces.iter().filter(|space| is_destination(space)) {
            refusal = self.destination_refusal(space)?;
        }
        let helps =
            early && max_balance > balance && self.syndicate_funded().muscle_refusal().is_none();
        Some((refusal, helps))
    }

    /// "Use Muscle", while the Operation that carries it is open and has used no Special
    /// Activity.
    pub(super) fn use_muscle_choice(&self) -> Option<Choice> {
        if !self.syndicate_may_use(SpecialActivity::Muscle) {
            return None;
        }
        let refusal = self.muscle_refusal();
        let mut choice = self.offer(
            USE,
            "Use Muscle",
            refusal.is_none(),
            RULE,
            refusal.as_ref().map_or_else(
                || {
                    Said::words(format!(
                        "Open Muscle mode: {} pauses while Syndicate chooses on the map, then resumes. Move 1 or 2 Government cubes from any spaces: Police to a City with an open Casino, or Troops to a Province with an open Casino or to an economic center.",
                        self.activity_operation().name()
                    ))
                    .cites()
                    .then("Leaving Muscle mode does nothing.")
                },
                |(refusal, _)| refusal.clone(),
            ),
        )
        .refused_as(Refusal::Rules);
        if refusal.is_some_and(|(_, transfer_helps)| transfer_helps) {
            choice.needs_transfer();
        }
        Some(choice)
    }

    /// Muscle's row in a Limited Operation, which takes no Special Activity (R 2.3.5).
    pub(super) fn limited_muscle_choice(&self) -> Choice {
        self.offer(
            USE,
            "Use Muscle",
            false,
            "R 2.3.5, 4.1, 4.5.3",
            NO_LIMITED_ACTIVITY,
        )
        .refused_as(Refusal::Rules)
    }

    /// Muscle mode's choices: the destinations, or the origins with their quantities, the
    /// selection, the commit and the ways out.
    pub(super) fn muscle_choices(&self) -> Vec<Choice> {
        let mut choices = match self.muscle_selection() {
            None => self.destination_choices(),
            Some(relocation) => {
                let mut choices = self.origin_choices(relocation);
                let kind = cube_kind(self.space_named(&relocation.destination));
                for from in &relocation.from {
                    let name = &self.space_named(&from.space).name;
                    choices.push(self.offer(
                        &format!("{DROP}{}", from.space),
                        format!(
                            "{name} · {} ×",
                            cube_with_cash_words(kind, from.count, from.cash_total())
                        ),
                        true,
                        RULE,
                        format!(
                            "Remove {name} from Muscle's selection. Nothing moves until the commit."
                        ),
                    ));
                }
                choices.push(self.muscle_commit_choice(relocation));
                choices.push(self.offer(
                    CHANGE_DESTINATION,
                    "Change destination",
                    true,
                    RULE,
                    "Choose another destination. The selected cubes are cleared, and nothing moves.",
                ));
                choices
            }
        };
        choices.push(self.offer(
            LEAVE,
            "Leave Muscle mode · nothing done",
            true,
            RULE,
            format!(
                "Return to {} with nothing moved. Muscle stays unused.",
                self.activity_operation().name()
            ),
        ));
        choices
    }

    fn destination_choices(&self) -> Vec<Choice> {
        self.spaces
            .iter()
            .filter(|space| is_destination(space))
            .map(|space| {
                let refusal = self.destination_refusal(space);
                let kind = kind_name(cube_kind(space));
                self.offer(
                    &format!("{TO}{}", space.id),
                    format!("Move {kind} here"),
                    refusal.is_none(),
                    RULE,
                    refusal.unwrap_or_else(|| {
                        format!(
                            "Choose {} as Muscle's destination, then 1 or 2 Government {kind} from other spaces (R 4.5.3). Nothing moves until the commit.",
                            space.name
                        )
                        .into()
                    }),
                )
                .at(&space.id, true)
            })
            .collect()
    }

    /// Why `count` cubes (holding `cash`) cannot come from `space` now, with whether taking a
    /// space out of the selection would change that; `None` where they can.
    fn take_refusal(
        &self,
        relocation: &MuscleMove,
        space: &Space,
        count: u8,
        cash: &[u8],
    ) -> Option<(String, bool)> {
        let kind = cube_kind(self.space_named(&relocation.destination));
        let piece = (GOVERNMENT, kind, State::Ordinary);
        let selected = relocation.selection(&space.id);
        let here = selected.map_or(0, |from| from.count);
        let refuse = |reason: String, drop: bool| Some((reason, drop));
        if space.id == relocation.destination {
            refuse(
                "Muscle's cubes come from other spaces than its destination (R 4.5.3).".into(),
                false,
            )
        } else if count == 0 || count > MAX_CUBES {
            refuse(
                format!("Muscle moves 1 or {MAX_CUBES} cubes (R 4.5.3)."),
                false,
            )
        } else if total(&space.pieces, GOVERNMENT, kind) < count {
            refuse(
                format!(
                    "{} does not have {} to move (R 4.5.3).",
                    space.name,
                    cube_words(kind, count)
                ),
                false,
            )
        } else if let Err(err) = cash::take_with_cash(&mut space.clone(), piece, count, cash) {
            refuse(err, false)
        } else if selected.is_some_and(|from| from.count == count && from.cash == cash) {
            refuse(
                "Selected for Muscle. Remove it in the panel to choose again.".into(),
                true,
            )
        } else if relocation.cubes() - here + count > MAX_CUBES {
            refuse(
                format!(
                    "Muscle moves at most {MAX_CUBES} cubes. Remove some in the panel first (R 4.5.3)."
                ),
                true,
            )
        } else {
            None
        }
    }

    fn origin_choices(&self, relocation: &MuscleMove) -> Vec<Choice> {
        let destination = self.space_named(&relocation.destination);
        let kind = cube_kind(destination);
        let piece = (GOVERNMENT, kind, State::Ordinary);
        let mut choices = vec![];
        for space in self
            .spaces
            .iter()
            .filter(|space| space.id != destination.id)
        {
            let has_cash = space.holds(GOVERNMENT, kind);
            for count in 1..=total(&space.pieces, GOVERNMENT, kind).min(MAX_CUBES) {
                for pick in cash::Pick::ways(space, piece, count) {
                    let cash = cash::pick_cash_amounts(space, &pick);
                    let action = if cash.is_empty() {
                        format!("{TAKE}{}:{count}", space.id)
                    } else {
                        format!("{TAKE}{}:{count}:cash:{}", space.id, cash::cash_slug(&cash))
                    };
                    let pick_words = has_cash.then(|| pick.words(space));
                    let cash_total: u8 = cash.iter().sum();
                    let cash_note = if cash_total > 0 {
                        format!(
                            " Carrying {cash_total} Cash (Government keeps ownership, R 4.5.2)."
                        )
                    } else {
                        String::new()
                    };
                    let refusal = self.take_refusal(relocation, space, count, &cash);
                    let mut row = self
                        .offer(
                            &action,
                            format!("Move {}", cube_words(kind, count)),
                            refusal.is_none(),
                            if cash_total > 0 {
                                "R 4.1, 4.5.3, 4.5.2"
                            } else {
                                RULE
                            },
                            refusal.as_ref().map_or_else(
                                || {
                                    Said::words(format!(
                                        "Select {} in {} to move to {} (R 4.5.3).{cash_note} Commit Muscle in the panel.",
                                        cube_with_cash_words(kind, count, cash_total),
                                        space.name,
                                        destination.name
                                    ))
                                },
                                |(refusal, _)| Said::words(refusal),
                            ),
                        )
                        .picking(pick_words.as_deref())
                        .at(&space.id, true);
                    if refusal.is_some_and(|(_, drop)| drop) {
                        let others = relocation
                            .from
                            .iter()
                            .filter(|f| f.space != space.id)
                            .count();
                        let remedy = if count == MAX_CUBES && others > 1 {
                            DROP_BOTH_REMEDY
                        } else {
                            DROP_REMEDY
                        };
                        row.remedies.push(remedy.to_owned());
                    }
                    choices.push(row);
                }
            }
        }
        choices
    }

    fn muscle_commit_choice(&self, relocation: &MuscleMove) -> Choice {
        let destination = self.space_named(&relocation.destination);
        let kind = cube_kind(destination);
        let label = if relocation.from.is_empty() {
            format!("Move {} to {}", kind_name(kind), destination.name)
        } else {
            format!(
                "Move {} to {}",
                cube_with_cash_words(kind, relocation.cubes(), relocation.cash_total()),
                destination.name
            )
        };
        let refusal = self.relocation_refusal(relocation);
        let mut choice = if let Some(refusal) = refusal {
            self.offer(COMMIT, label, false, RULE, refusal)
        } else {
            let owed = self
                .activity_before_payment()
                .then(|| self.activity_owed_note());
            let mut choice = self.offer(
                COMMIT,
                label,
                true,
                if relocation.cash_total() > 0 {
                    "R 4.1, 4.5.3, 4.5.2"
                } else {
                    RULE
                },
                [
                    Some(format!(
                        "At once: {}. {USED}.",
                        self.muscle_sentence(relocation)
                    )),
                    owed.clone(),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" "),
            );
            choice.rule_notes = owed.into_iter().collect();
            choice
        };
        if relocation.from.is_empty() {
            choice = choice.after_step(TAKE_REMEDY);
        } else if !choice.supported && self.destination_refusal(destination).is_none() {
            choice = choice.after_step(OTHER_CUBES_REMEDY);
        }
        choice
    }

    /// Moves `relocation`'s cubes and any carried Cash (keeping Government ownership), checked
    /// whole before any moves.
    fn relocate_cubes(&mut self, relocation: &MuscleMove) -> Result<(), String> {
        let mut checked = MuscleMove {
            destination: relocation.destination.clone(),
            from: vec![],
        };
        for from in &relocation.from {
            let space = self
                .spaces
                .iter()
                .find(|space| space.id == from.space)
                .ok_or("Unknown Muscle origin.")?;
            if let Some((refusal, _)) = self.take_refusal(&checked, space, from.count, &from.cash) {
                return Err(refusal);
            }
            checked.from.push(from.clone());
        }
        let index = |spaces: &[Space], id: &str| {
            spaces
                .iter()
                .position(|space| space.id == id)
                .ok_or("Unknown Muscle space.")
        };
        let mut spaces = self.spaces.clone();
        let to = index(&spaces, &relocation.destination)?;
        let kind = cube_kind(&spaces[to]);
        let piece = (GOVERNMENT, kind, State::Ordinary);
        for from in &relocation.from {
            let at = index(&spaces, &from.space)?;
            let carried = cash::take_with_cash(&mut spaces[at], piece, from.count, &from.cash)?;
            spaces[to].put(piece, from.count, &carried);
        }
        self.spaces = spaces;
        Ok(())
    }

    pub(super) fn apply_muscle(&mut self, action: &str) -> Result<(), String> {
        if action == USE {
            if self.use_muscle_choice().is_none_or(|c| !c.supported) {
                return Err("Muscle cannot be used now.".into());
            }
            self.set_syndicate_activity(SyndicateActivity::Muscle(
                MuscleState::SelectingDestination,
            ));
            return Ok(());
        }
        if !self.muscle_mode() {
            return Err("Muscle mode is not open.".into());
        }
        let selection = self.muscle_selection().cloned();
        let state = match (action, selection) {
            (LEAVE, _) => SyndicateActivity::Unused,
            (CHANGE_DESTINATION, Some(_)) => {
                SyndicateActivity::Muscle(MuscleState::SelectingDestination)
            }
            (COMMIT, Some(relocation)) => {
                if let Some(refusal) = self.relocation_refusal(&relocation) {
                    return Err(refusal.words_alone());
                }
                self.relocate_cubes(&relocation)?;
                self.operations.mark_side_effect();
                SyndicateActivity::Muscle(MuscleState::Committed(relocation))
            }
            (_, None) if let Some(id) = action.strip_prefix(TO) => {
                let space = self
                    .spaces
                    .iter()
                    .find(|space| space.id == id && is_destination(space))
                    .ok_or("Muscle's destination needs an open Casino or is an economic center (R 1.4.4, 4.5.3).")?;
                if let Some(refusal) = self.destination_refusal(space) {
                    return Err(refusal.words_alone());
                }
                SyndicateActivity::Muscle(MuscleState::SelectingCubes(MuscleMove {
                    destination: id.to_owned(),
                    from: vec![],
                }))
            }
            (_, Some(mut relocation)) if let Some(rest) = action.strip_prefix(TAKE) => {
                let (base, cash) = match rest.split_once(":cash:") {
                    Some((base, slug)) => (base, cash::parse_cash_slug(slug)?),
                    None => (rest, vec![]),
                };
                let (id, count) = base
                    .rsplit_once(':')
                    .and_then(|(id, count)| Some((id, count.parse::<u8>().ok()?)))
                    .ok_or("Unknown Muscle origin choice.")?;
                let space = self
                    .spaces
                    .iter()
                    .find(|space| space.id == id)
                    .ok_or("Unknown Muscle origin.")?;
                if let Some((refusal, _)) = self.take_refusal(&relocation, space, count, &cash) {
                    return Err(refusal);
                }
                relocation.from.retain(|from| from.space != id);
                relocation.from.push(CubesFrom {
                    space: id.to_owned(),
                    count,
                    cash,
                });
                relocation
                    .from
                    .sort_by_key(|from| self.spaces.iter().position(|s| s.id == from.space));
                SyndicateActivity::Muscle(MuscleState::SelectingCubes(relocation))
            }
            (_, Some(mut relocation)) if let Some(id) = action.strip_prefix(DROP) => {
                if relocation.taken(id) == 0 {
                    return Err("That space is not in Muscle's selection.".into());
                }
                relocation.from.retain(|from| from.space != id);
                SyndicateActivity::Muscle(MuscleState::SelectingCubes(relocation))
            }
            _ => return Err("Unsupported Muscle decision.".into()),
        };
        self.set_syndicate_activity(state);
        Ok(())
    }

    /// Whether `action` is one of Muscle's decisions.
    pub(super) fn is_muscle_action(action: &str) -> bool {
        matches!(action, USE | LEAVE | COMMIT | CHANGE_DESTINATION)
            || [TO, TAKE, DROP]
                .iter()
                .any(|prefix| action.starts_with(prefix))
    }

    /// Why each space is in its map state in Muscle mode (#170).
    pub(super) fn muscle_reason(&self, space: &Space) -> String {
        let Some(relocation) = self.muscle_selection() else {
            return if !is_destination(space) {
                "No open Casino (R 4.5.3)".into()
            } else if self.destination_refusal(space).is_some() {
                "Muscle cannot move cubes here".into()
            } else {
                format!("Muscle can move {} here", kind_name(cube_kind(space)))
            };
        };
        let kind = cube_kind(self.space_named(&relocation.destination));
        let here = total(&space.pieces, GOVERNMENT, kind);
        let selected = relocation.selection(&space.id);
        if space.id == relocation.destination {
            "Muscle's destination".into()
        } else if let Some(from) = selected {
            format!(
                "Selected · {}",
                cube_with_cash_words(kind, from.count, from.cash_total())
            )
        } else if here == 0 {
            format!("No {} (R 4.5.3)", kind_name(kind))
        } else if relocation.cubes() == MAX_CUBES {
            format!("{MAX_CUBES} cubes selected")
        } else {
            format!("{} here to move", cube_words(kind, here))
        }
    }

    /// Muscle's ON COMMIT items: each origin with its quantity, then the destination. The
    /// Control and standings that change follow from the preview.
    pub(super) fn muscle_commit_items(&self, action: &str) -> Vec<ResultItem> {
        let Some(relocation) = self.muscle_selection().filter(|_| action == COMMIT) else {
            return vec![];
        };
        let destination = self.space_named(&relocation.destination);
        let kind = cube_kind(destination);
        let there = total(&destination.pieces, GOVERNMENT, kind);
        relocation
            .from
            .iter()
            .map(|from| {
                let space = self.space_named(&from.space);
                let here = total(&space.pieces, GOVERNMENT, kind);
                let counts = format!("({here} → {})", here - from.count);
                let mut line = self.muscle_line(relocation, from);
                line.from = Some(format!("{} {counts}", space.name));
                ResultItem::new(format!(
                    "Muscle moves {} from {} {counts}",
                    cube_with_cash_words(kind, from.count, from.cash_total()),
                    space.name
                ))
                .drawn(line)
            })
            .chain([ResultItem::new(format!(
                "{}: Government {} {there} → {}",
                destination.name,
                kind_name(kind),
                there + relocation.cubes()
            ))])
            .collect()
    }

    /// The commit's notes: what moved, Government ownership of any carried Cash, and whether the
    /// Operation still owes a space.
    pub(super) fn muscle_notes(&self, after: &Game) -> Vec<String> {
        let Some(relocation) = self.muscle_selection() else {
            return vec![];
        };
        let mut notes = vec![format!(
            "Syndicate moves {} (R 4.5.3).",
            self.muscle_sentence(relocation)
        )];
        if relocation.cash_total() > 0 {
            notes.push("Carried Cash moves with its cube and stays Government's (R 4.5.2).".into());
        }
        if after.activity_owing_space().is_some() {
            notes.push(self.activity_owed_note());
        }
        notes
    }
}

#[cfg(test)]
pub(super) mod tests;
