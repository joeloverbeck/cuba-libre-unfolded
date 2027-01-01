//! What an Operation has done, step by step in the order it happened: what the panels list
//! under DONE while it is open and once it has ended (#813).
use super::launder::Launder;
use super::*;

/// One committed step of an Operation, including its Special Activity. The panels list
/// Syndicate's Profit, Muscle and Bribe separately after the Operation's own steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CommittedStep {
    Train(TrainResolution),
    TrainBase(TrainBaseOutcome),
    CivicAction(CivicActionOutcome),
    GarrisonPaid {
        paid: u8,
        /// How many groups have moved, or `None` while they are still plans.
        moves: Option<usize>,
    },
    GarrisonMove(GarrisonMove),
    GarrisonActivation(GarrisonActivation),
    GarrisonAssault(GarrisonAssaultOutcome),
    SweepPaid {
        paid: u8,
        destinations: Vec<String>,
        /// The same for its Troops.
        moves: Option<usize>,
    },
    SweepMove(SweepMove),
    SweepActivation(SweepActivation),
    Assault(AssaultResolution),
    Transport(TransportOutcome),
    AirStrike(AirStrikeOutcome),
    Reprisal(ReprisalOutcome),
    /// What March has paid for all its destinations so far (R 3.3.2), and whether the March is
    /// free (R 3.1.2).
    MarchPaid {
        paid: u8,
        free: bool,
    },
    MarchMove(Faction, march::MovingGroup),
    Terror(Faction, Resolved),
    /// A space that Attack has paid for, and what it has done there so far.
    Attack(Faction, AttackedSpace),
    Rally(Faction, RallyResolution),
    Construct(ConstructResolution),
    Infiltrate(infiltrate::Infiltrated),
    Subvert(subvert::Subverted),
    Assassinate(Assassination),
    Kidnap(Kidnap),
    Ransom(Ransom),
    /// The Cash marker that a Launder removed (R 2.3.6).
    Launder(LaunderedCash),
    /// A step of the free Operation that a Launder played.
    Laundered(Box<CommittedStep>),
    /// A space that an Operation has paid for ahead of a Launder and not resolved yet, and its
    /// cost.
    PaidAhead(String, u8),
    /// A March destination paid for ahead of a Launder that no Guerrilla entered before Finish.
    PaidUnused(String, u8),
}

impl OperationInProgress {
    /// What the Operation itself has committed, without its Special Activity.
    fn own_steps(&self) -> Vec<CommittedStep> {
        match self.steps() {
            Steps::Rally(rally) => {
                let resolved = rally
                    .resolutions
                    .iter()
                    .cloned()
                    .map(|paid| CommittedStep::Rally(rally.faction, paid));
                let ahead = rally
                    .ahead
                    .iter()
                    .map(|space| CommittedStep::PaidAhead(space.clone(), paid_rally::COST));
                resolved.chain(ahead).collect()
            }
            Steps::March(march) => {
                let moved = march
                    .moved()
                    .cloned()
                    .map(|group| CommittedStep::MarchMove(march.faction(), group));
                let finished = self.is_finished();
                let ahead = march.paid_ahead_unmoved().map(|space| {
                    if finished {
                        CommittedStep::PaidUnused(space.to_owned(), 1)
                    } else {
                        CommittedStep::PaidAhead(space.to_owned(), 1)
                    }
                });
                moved.chain(ahead).collect()
            }
            Steps::Terror(terror) => {
                let resolved = terror
                    .resolved()
                    .iter()
                    .cloned()
                    .map(|resolved| CommittedStep::Terror(terror.faction(), resolved));
                let ahead = terror
                    .ahead
                    .iter()
                    .map(|space| CommittedStep::PaidAhead(space.clone(), 1));
                resolved.chain(ahead).collect()
            }
            Steps::Attack(attack) => {
                let spaces = attack.spaces().iter().cloned();
                spaces
                    .map(|space| CommittedStep::Attack(attack.faction(), space))
                    .collect()
            }
            Steps::Construct(construct) => {
                let paid = construct
                    .paid()
                    .iter()
                    .cloned()
                    .map(CommittedStep::Construct);
                let ahead = construct
                    .ahead
                    .iter()
                    .map(|space| CommittedStep::PaidAhead(space.clone(), CONSTRUCT_COST));
                paid.chain(ahead).collect()
            }
            Steps::Train(train) => {
                let mut steps: Vec<_> = train
                    .paid
                    .iter()
                    .cloned()
                    .map(CommittedStep::Train)
                    .collect();
                match &train.follow_up {
                    train::TrainFollowUp::None => {}
                    train::TrainFollowUp::Base(base) => {
                        steps.push(CommittedStep::TrainBase(base.clone()))
                    }
                    train::TrainFollowUp::CivicAction(civic) => {
                        steps.push(CommittedStep::CivicAction(civic.clone()))
                    }
                }
                // What it has paid besides the spaces it has Trained in.
                if let train::TrainPhase::PlacingCubes {
                    space, paid: true, ..
                } = &train.phase
                {
                    let trained: u8 = train.paid.iter().map(|paid| paid.paid).sum();
                    steps.push(CommittedStep::PaidAhead(
                        space.clone(),
                        self.paid() - trained,
                    ));
                }
                steps
            }
            Steps::Garrison(garrison) => {
                let Some(paid) = garrison.paid else {
                    return vec![]; // Moves are still plans.
                };
                let mut steps = vec![CommittedStep::GarrisonPaid {
                    paid,
                    moves: garrison.moved.then_some(garrison.moves.len()),
                }];
                if !garrison.moved {
                    return steps; // Moves are still plans.
                }
                steps.extend(
                    garrison
                        .moves
                        .iter()
                        .cloned()
                        .map(CommittedStep::GarrisonMove),
                );
                steps.extend(
                    garrison
                        .activations
                        .iter()
                        .cloned()
                        .map(CommittedStep::GarrisonActivation),
                );
                steps.extend(
                    garrison
                        .assault_outcome
                        .clone()
                        .map(CommittedStep::GarrisonAssault),
                );
                steps
            }
            Steps::Sweep(sweep) => {
                let Some(paid) = sweep.paid else {
                    return vec![];
                };
                let mut steps = vec![CommittedStep::SweepPaid {
                    paid,
                    destinations: sweep.destinations.clone(),
                    moves: sweep.moved.then_some(sweep.moves.len()),
                }];
                if !sweep.moved {
                    return steps;
                }
                steps.extend(sweep.moves.iter().cloned().map(CommittedStep::SweepMove));
                steps.extend(
                    sweep
                        .activations
                        .iter()
                        .cloned()
                        .map(CommittedStep::SweepActivation),
                );
                steps
            }
            Steps::Assault(assault) => {
                let resolved = assault.paid.iter().cloned().map(CommittedStep::Assault);
                let ahead = assault.ahead.iter().map(|space| {
                    let resolved: u8 = assault.paid.iter().map(|paid| paid.paid).sum();
                    CommittedStep::PaidAhead(space.clone(), self.paid() - resolved)
                });
                resolved.chain(ahead).collect()
            }
            Steps::EventRally(_) => vec![],
        }
    }

    /// How many of its own steps it has taken.
    pub(super) fn steps_taken(&self) -> usize {
        self.own_steps().len()
    }

    /// A Special Activity only becomes a step when it commits.
    fn activity_step(&self) -> Option<CommittedStep> {
        if let Steps::Terror(terror) = self.steps() {
            let kidnap = terror.kidnap().cloned().map(CommittedStep::Kidnap);
            let ransom = terror.ransom().cloned().map(CommittedStep::Ransom);
            let assassinated = terror.assassination().cloned();
            let assassinated = assassinated.map(CommittedStep::Assassinate);
            return kidnap.or(ransom).or(assassinated);
        }
        match self.activity()? {
            Activity::Infiltrate(infiltrate::Infiltrate::Used(done)) => {
                Some(CommittedStep::Infiltrate(done.clone()))
            }
            Activity::Subvert(subvert::Subvert::Used(done)) => {
                Some(CommittedStep::Subvert(done.clone()))
            }
            Activity::Transport(transport::Transport::Used(done)) => {
                Some(CommittedStep::Transport(done.clone()))
            }
            Activity::AirStrike(air_strike::AirStrike::Used(done)) => {
                Some(CommittedStep::AirStrike(done.clone()))
            }
            Activity::Reprisal(reprisal::Reprisal::Used(done)) => {
                Some(CommittedStep::Reprisal(done.clone()))
            }
            Activity::Infiltrate(infiltrate::Infiltrate::Selecting)
            | Activity::Subvert(subvert::Subvert::Selecting)
            | Activity::Transport(
                transport::Transport::SelectingOrigin
                | transport::Transport::SelectingDestination { .. },
            )
            | Activity::AirStrike(
                air_strike::AirStrike::Selecting | air_strike::AirStrike::ResolvingCash,
            )
            | Activity::Reprisal(
                reprisal::Reprisal::SelectingSpace | reprisal::Reprisal::Relocating { .. },
            ) => None,
        }
    }

    /// Its steps so far, in the order it took them, with those of the `free` Operation that its
    /// Launder played. What March has paid for all its destinations stands before its first group.
    fn committed_steps(&self, free: Option<&OperationInProgress>) -> Vec<CommittedStep> {
        let mut steps = self.own_steps();
        if let Some(Launder::Spent(cash)) = self.launder() {
            let after = self.activity_after().expect("a spent Launder");
            let at = after.step_count(self.steps()).min(steps.len());
            let played = free.map_or_else(Vec::new, |free| free.committed_steps(None));
            let played = played
                .into_iter()
                .map(Box::new)
                .map(CommittedStep::Laundered);
            let laundered = [CommittedStep::Launder(cash.clone())]
                .into_iter()
                .chain(played);
            steps.splice(at..at, laundered);
        } else if let Some(activity) = self.activity_step() {
            let after = self.activity_after().expect("a committed Special Activity");
            let at = after.step_count(self.steps()).min(steps.len());
            steps.insert(at, activity);
        }
        if let Some(first) = steps
            .iter()
            .position(|step| matches!(step, CommittedStep::MarchMove(..)))
        {
            steps.insert(
                first,
                CommittedStep::MarchPaid {
                    paid: self.paid(),
                    free: self.free(),
                },
            );
        }
        steps
    }
}

impl OperationProgress {
    /// Number of committed steps before the Special Activity or Launder (R 2.3.6, 4.1).
    fn step_count(self, steps: &Steps) -> usize {
        // Garrison and Sweep commit all moves with their one payment (R 3.2.2–3).
        let after_moves = |moves: usize| {
            if self.paid == 0 {
                0
            } else if self.before_moves {
                1
            } else {
                1 + moves + self.activations
            }
        };
        match steps {
            // Civic Action stays one step from the moment it begins.
            Steps::Train(_) => self.paid + usize::from(self.follow_up),
            Steps::Garrison(g) => after_moves(g.moves.len()) + usize::from(self.follow_up),
            Steps::Sweep(s) => after_moves(s.moves.len()),
            Steps::March(m) => {
                if self.before_moves && !m.has_moved() {
                    m.paid_ahead_unmoved().count()
                } else {
                    self.paid
                }
            }
            Steps::Assault(_)
            | Steps::Rally(_)
            | Steps::Terror(_)
            | Steps::Attack(_)
            | Steps::Construct(_) => self.paid,
            Steps::EventRally(_) => {
                unreachable!("no separate activity or Launder step")
            }
        }
    }
}

impl Game {
    /// Where the Cash of the pieces that the card's newest Operation, or its Event, removed has gone so
    /// far.
    fn removed_cash(&self) -> Vec<CashDisposition> {
        let steps = self.committed_steps();
        let of_steps = steps.iter().flat_map(CommittedStep::removed_cash);
        let others = self.bribed_cash().iter().chain(self.twelve_cash());
        of_steps.chain(others).cloned().collect()
    }

    /// Where the Cash of the pieces that a commit removes goes, as ON COMMIT items: what `after`
    /// has recorded besides this position, and the Cash Available if any returned there.
    pub(super) fn removed_cash_items(&self, after: &Game) -> Vec<ResultItem> {
        let mut went = after.removed_cash();
        for before in self.removed_cash() {
            if let Some(at) = went.iter().position(|item| *item == before) {
                went.remove(at);
            }
        }
        let mut items: Vec<ResultItem> = went.iter().map(CashDisposition::done).collect();
        let returned = |item: &CashDisposition| item.destination == CashDestination::Available;
        if went.iter().any(returned) || !self.launder_items(after).is_empty() {
            let [from, to] = [self.cash_available(), after.cash_available()];
            items.push(results::cash_available_item(from, to));
        }
        items
    }

    /// The steps of the card's newest Operation, open or finished. While a Launder's free one is
    /// open, they are those of the Operation that it interrupts, with its own among them.
    pub(super) fn committed_steps(&self) -> Vec<CommittedStep> {
        let newest = self.operations.newest_first().next();
        let first = self.operations.waiting().or(newest);
        first.map_or_else(Vec::new, |first| {
            first.committed_steps(self.operations.laundered_by(first))
        })
    }
}

impl CommittedStep {
    /// Where the Cash of the pieces that it removed went (R 4.5.2).
    pub(crate) fn removed_cash(&self) -> &[CashDisposition] {
        match self {
            Self::GarrisonAssault(done) => &done.cash,
            Self::Assault(paid) => &paid.cash,
            Self::AirStrike(strike) => &strike.cash,
            Self::Infiltrate(done) => &done.cash,
            Self::Assassinate(done) => &done.cash,
            Self::Attack(_, attacked) => match &attacked.result {
                Some(result) => &result.cash,
                None => &[],
            },
            Self::Laundered(step) => step.removed_cash(),
            _ => &[],
        }
    }
}

#[cfg(feature = "tabletop")]
impl CommittedStep {
    /// The step as a DONE item (spec #353).
    pub(crate) fn done(&self, spaces: &[Space]) -> ResultItem {
        let space = |id: &str| {
            spaces
                .iter()
                .find(|space| space.id == id)
                .expect("a committed step is on the map")
        };
        let name = |id: &str| space(id).name.as_str();
        match self {
            Self::Train(paid) => paid.done(name(&paid.space)),
            Self::TrainBase(base) => base.done(name(&base.space)),
            Self::CivicAction(civic) => civic.done(name(&civic.space)),
            Self::GarrisonPaid { paid, moves } => {
                let opening = payment::paid_opening(*paid);
                ResultItem::new(match (moves, paid) {
                    (Some(0), _) => format!("{opening} · moved 0 cubes"),
                    (_, 0) => "Free Garrison".into(),
                    _ => format!("{opening} total"),
                })
            }
            Self::GarrisonMove(group) => group.done(name(&group.origin), name(&group.destination)),
            Self::GarrisonActivation(act) => act.done(name(&act.space)),
            Self::GarrisonAssault(assault) => assault.done(name(&assault.space)),
            Self::SweepPaid {
                paid,
                destinations,
                moves,
            } => {
                let names: Vec<_> = destinations.iter().map(|id| name(id)).collect();
                let effect = if *moves == Some(0) {
                    " · moved 0 Troops"
                } else {
                    ""
                };
                let paid = match paid {
                    0 => "Free Sweep".into(),
                    paid => payment::paid_opening(*paid),
                };
                ResultItem::new(format!("{paid} ({}){effect}", names.join(", ")))
            }
            Self::SweepMove(group) => group.done(name(&group.origin), name(&group.destination)),
            Self::SweepActivation(act) => act.done(name(&act.space)),
            Self::Assault(paid) => paid.done(),
            Self::Transport(moved) => moved.done(name(&moved.origin), name(&moved.destination)),
            Self::AirStrike(strike) => strike.done(name(&strike.space)),
            Self::Reprisal(reprisal) => {
                let destination = reprisal
                    .relocated
                    .as_ref()
                    .map(|moved| name(&moved.destination));
                reprisal.done(name(&reprisal.space), destination)
            }
            Self::MarchPaid { paid, free } => ResultItem::new(if *free {
                "Free March".into()
            } else {
                format!("Paid {} total", resources(*paid))
            }),
            Self::MarchMove(faction, group) => {
                let [origin, destination] = [space(&group.origin), space(&group.destination)];
                march::group_item(*faction, origin, destination, group.count, &group.cash)
            }
            Self::Terror(faction, terror) => terror_done(*faction, terror, space(&terror.space)),
            Self::Attack(faction, attacked) => {
                attacked.done(*faction, &space(&attacked.space).name)
            }
            Self::Rally(faction, paid) => paid.paid_done(&space(&paid.space).name, *faction),
            Self::Construct(paid) => paid.done(&space(&paid.space).name),
            Self::Infiltrate(done) => done.done(space(&done.space)),
            Self::Subvert(done) => ResultItem::new(format!(
                "Subvert in {} · gained {} · now Neutral",
                space(&done.space).name,
                resources(done.gained)
            )),
            Self::Assassinate(done) => done.done(space(&done.space)),
            Self::Kidnap(roll) => roll.done(&space(&roll.space).name),
            Self::Ransom(ransom) => ransom.done(&space(ransom.space()).name),
            Self::Launder(cash) => cash.item(name(&cash.from.space)),
            Self::Laundered(step) => step.done(spaces),
            Self::PaidAhead(id, paid) => ResultItem::new(format!(
                "{} · paid {} · not resolved yet",
                name(id),
                resources(*paid)
            )),
            Self::PaidUnused(id, paid) => ResultItem::new(format!(
                "{} · paid {} · no Guerrilla moved in",
                name(id),
                resources(*paid)
            )),
        }
    }
}

/// `faction`'s Terror in `space`, worded to take one drawn line (the owner's choice for #813,
/// 2026-12-27): what it paid, that it Activated 1 Guerrilla, its marker and the level recorded
/// immediately after that Terror, such as "Sierra Maestra · paid 1 · 1 Activated · marker ·
/// Passive Opposition", or in an economic center what became of Sabotage: "Las Villas–Camagüey EC ·
/// paid 0 · 1 Activated · Sabotage marker" (R 3.3.4). `terror.support` preserves this step's level
/// even if a Launder's free Terror later shifts the same space again (R 2.3.6).
#[cfg(feature = "tabletop")]
fn terror_done(faction: Faction, terror: &Resolved, space: &Space) -> ResultItem {
    let center = space.terrain == Terrain::EconomicCenter;
    let paid_words = if !center && terror.paid == 0 {
        "free".to_owned()
    } else {
        format!("paid {}", terror.paid)
    };
    if terror.activated == 0 {
        return ResultItem::new(format!(
            "{} · {paid_words} · no Underground Guerrilla left",
            space.name
        ));
    }
    let marker = match terror.marker {
        true if center => "Sabotage marker",
        true => "marker",
        // In an economic center, a Terror that places no marker leaves Sabotage as it was.
        false if center && space.sabotage => "already Sabotaged",
        false => "no marker",
    };
    let level = (!center).then(|| support_level(terror.support));
    let guerrilla = (faction, Kind::Guerrilla);
    let turned = [State::Underground, State::Active];
    let mut line = PieceLine::turned(&space.name, guerrilla, turned, terror.activated).say(marker);
    line.words.extend(level.map(str::to_owned));
    let level = level.map_or_else(String::new, |level| format!(" · {level}"));
    let name = &space.name;
    ResultItem::new(format!(
        "{name} · {paid_words} · {} Activated · {marker}{level}",
        terror.activated
    ))
    .drawn(line.say(paid_words))
}

#[cfg(test)]
mod tests;
