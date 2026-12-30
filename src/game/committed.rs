//! What an Operation has done, step by step in the order it happened: what the panels list
//! under DONE while it is open and once it has ended (#813).
use super::*;

/// One step that a paid Rally, a March, an Attack or a Terror has committed, or 26July's Infiltrate
/// or Kidnap or Directorio's Subvert or Assassinate in it. The panels list Syndicate's Profit,
/// Muscle and Bribe after its Operation's own steps themselves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CommittedStep {
    /// What March has paid for all its destinations so far (R 3.3.2).
    MarchPaid(u8),
    MarchMove(Faction, march::MovingGroup),
    Terror(Faction, Resolved),
    /// A space that Attack has paid for, and what it has done there so far.
    Attack(Faction, AttackedSpace),
    Rally(Faction, RallyResolution),
    Infiltrate(infiltrate::Infiltrated),
    Subvert(subvert::Subverted),
    Assassinate(Assassination),
    Kidnap(Kidnap),
}

impl OperationInProgress {
    /// Its spaces, groups or resolved Terrors so far, without its Special Activity.
    fn own_steps(&self) -> Vec<CommittedStep> {
        match self.steps() {
            Steps::Rally(rally) => {
                let paid = rally.resolutions.iter().cloned();
                paid.map(|paid| CommittedStep::Rally(rally.faction, paid))
                    .collect()
            }
            Steps::March(march) => march
                .moved()
                .cloned()
                .map(|group| CommittedStep::MarchMove(march.faction(), group))
                .collect(),
            Steps::Terror(terror) => {
                let resolved = terror.resolved().iter().cloned();
                resolved
                    .map(|resolved| CommittedStep::Terror(terror.faction(), resolved))
                    .collect()
            }
            Steps::Attack(attack) => {
                let spaces = attack.spaces().iter().cloned();
                spaces
                    .map(|space| CommittedStep::Attack(attack.faction(), space))
                    .collect()
            }
            Steps::EventRally(_)
            | Steps::Train(_)
            | Steps::Garrison(_)
            | Steps::Sweep(_)
            | Steps::Assault(_)
            | Steps::Construct(_) => vec![],
        }
    }

    /// How many of its own steps it has taken.
    pub(super) fn steps_taken(&self) -> usize {
        self.own_steps().len()
    }

    /// 26July's committed Infiltrate or Kidnap, or Directorio's Subvert or Assassinate.
    fn activity_step(&self) -> Option<CommittedStep> {
        if let Steps::Terror(terror) = self.steps() {
            let kidnap = terror.kidnap().cloned().map(CommittedStep::Kidnap);
            let assassinated = || terror.assassination().cloned();
            return kidnap.or_else(|| assassinated().map(CommittedStep::Assassinate));
        }
        match self.activity()? {
            Activity::Infiltrate(infiltrate::Infiltrate::Used(done)) => {
                Some(CommittedStep::Infiltrate(done.clone()))
            }
            Activity::Subvert(subvert::Subvert::Used(done)) => {
                Some(CommittedStep::Subvert(done.clone()))
            }
            // Its space is still to be chosen.
            Activity::Infiltrate(_) | Activity::Subvert(_) => None,
            Activity::Transport(_) | Activity::AirStrike(_) | Activity::Reprisal(_) => None,
        }
    }

    /// Its steps so far, in the order it took them. What March has paid for all its
    /// destinations stands before its first group.
    fn committed_steps(&self) -> Vec<CommittedStep> {
        let mut steps = self.own_steps();
        if let Some(activity) = self.activity_step() {
            let after = self.activity_after().expect("a committed Special Activity");
            steps.insert(after.paid, activity);
        }
        if let Some(first) = steps
            .iter()
            .position(|step| matches!(step, CommittedStep::MarchMove(..)))
        {
            steps.insert(first, CommittedStep::MarchPaid(self.paid()));
        }
        steps
    }
}

impl Game {
    /// The steps of the card's newest Operation, open or finished.
    pub(super) fn committed_steps(&self) -> Vec<CommittedStep> {
        self.operations
            .newest_first()
            .next()
            .map_or_else(Vec::new, OperationInProgress::committed_steps)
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
        match self {
            Self::MarchPaid(paid) => ResultItem::new(format!("Paid {} total", resources(*paid))),
            Self::MarchMove(faction, group) => {
                let [origin, destination] = [space(&group.origin), space(&group.destination)];
                march::group_item(*faction, origin, destination, group.count)
            }
            Self::Terror(faction, terror) => terror_done(*faction, terror, space(&terror.space)),
            Self::Attack(faction, attacked) => {
                attacked.done(*faction, &space(&attacked.space).name)
            }
            Self::Rally(faction, paid) => paid.paid_done(&space(&paid.space).name, *faction),
            Self::Infiltrate(done) => done.done(space(&done.space)),
            Self::Subvert(done) => ResultItem::new(format!(
                "Subvert in {} · gained {} · now Neutral",
                space(&done.space).name,
                resources(done.gained)
            )),
            Self::Assassinate(done) => done.done(space(&done.space)),
            Self::Kidnap(roll) => roll.done(&space(&roll.space).name),
        }
    }
}

/// `faction`'s Terror in `space`, worded to take one drawn line (the owner's choice for #813,
/// 2026-12-27): what it paid, that it Activated 1 Guerrilla, its marker and the level now, such as
/// "Sierra Maestra · paid 1 · 1 Activated · marker · Passive Opposition", or in an economic center
/// what became of Sabotage: "Las Villas–Camagüey EC · paid 0 · 1 Activated · Sabotage marker"
/// (R 3.3.4). Nothing after a Terror in its Operation moves the level or the Sabotage there.
#[cfg(feature = "tabletop")]
fn terror_done(faction: Faction, terror: &Resolved, space: &Space) -> ResultItem {
    let center = space.terrain == Terrain::EconomicCenter;
    let marker = match terror.marker {
        true if center => "Sabotage marker",
        true => "marker",
        // In an economic center, a Terror that places no marker leaves Sabotage as it was.
        false if center && space.sabotage => "already Sabotaged",
        false => "no marker",
    };
    let level = (!center).then(|| support_level(space.support));
    let guerrilla = (faction, Kind::Guerrilla);
    let turned = [State::Underground, State::Active];
    let mut line = PieceLine::turned(&space.name, guerrilla, turned, 1).say(marker);
    line.words.extend(level.map(str::to_owned));
    let level = level.map_or_else(String::new, |level| format!(" · {level}"));
    let (name, paid) = (&space.name, terror.paid);
    ResultItem::new(format!(
        "{name} · paid {paid} · 1 Activated · {marker}{level}"
    ))
    .drawn(line.say(format!("paid {paid}")))
}
