//! What an Operation has done, step by step in the order it happened: what the panels list
//! under DONE while it is open and once it has ended (#813).
use super::*;

/// One step that a Rally, a March or Directorio's Terror has committed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CommittedStep {
    /// What March has paid for all its destinations so far (R 3.3.2).
    MarchPaid(u8),
    MarchMove(march::MovingGroup),
    Terror(Resolved),
    Rally(RallyResolution),
    Subvert(subvert::Subverted),
    Assassinate(Assassination),
}

impl OperationInProgress {
    /// Its spaces, groups or resolved Terrors so far, without its Special Activity.
    fn own_steps(&self) -> Vec<CommittedStep> {
        match self.steps() {
            Steps::Rally(rally) => {
                let paid = rally.resolutions.iter().cloned();
                paid.map(CommittedStep::Rally).collect()
            }
            Steps::March(march) => march
                .moved()
                .cloned()
                .map(CommittedStep::MarchMove)
                .collect(),
            Steps::DirectorioTerror(terror) => {
                let resolved = terror.resolved().iter().cloned();
                resolved.map(CommittedStep::Terror).collect()
            }
            Steps::M26Terror(_)
            | Steps::Attack(_)
            | Steps::EventRally(_)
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

    /// Directorio's committed Subvert or Assassinate.
    fn activity_step(&self) -> Option<CommittedStep> {
        match (self.activity(), self.steps()) {
            (Some(Activity::Subvert(subvert::Subvert::Used(done))), _) => {
                Some(CommittedStep::Subvert(done.clone()))
            }
            (_, Steps::DirectorioTerror(terror)) => terror
                .assassination()
                .cloned()
                .map(CommittedStep::Assassinate),
            _ => None,
        }
    }

    /// What it has done so far, in the order it happened. What March has paid for all its
    /// destinations stands before its first group.
    fn committed_steps(&self) -> Vec<CommittedStep> {
        let mut steps = self.own_steps();
        if let Some(activity) = self.activity_step() {
            let after = self.activity_after().expect("a committed Special Activity");
            steps.insert(after.paid, activity);
        }
        if let Some(first) = steps
            .iter()
            .position(|step| matches!(step, CommittedStep::MarchMove(_)))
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
            Self::MarchMove(group) => ResultItem::new(format!(
                "{} → {} · {}",
                space(&group.origin).name,
                space(&group.destination).name,
                march::faces(group.count)
            )),
            Self::Terror(terror) => terror.done(space(&terror.space)),
            Self::Rally(paid) => paid.paid_done(&space(&paid.space).name),
            Self::Subvert(done) => ResultItem::new(format!(
                "Subvert in {} · gained {} · now Neutral",
                space(&done.space).name,
                resources(done.gained)
            )),
            Self::Assassinate(done) => done.done(space(&done.space)),
        }
    }
}
