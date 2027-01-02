//! What agents did that the human has not been told yet (#925): which action reports
//! (`reports`) the human is to be told, and when. How they are told is the caller's.
//!
//! An agent's action is told once it is complete, and partway through it when a decision
//! inside it is the human's, such as a giver's on a Resource transfer. The human's own
//! action is not told, whoever decides inside it. Each report starts where the one before
//! it, or the human's own action, ended, so nothing is told twice. A faction's action is
//! the human's from their first decision for it: what an agent did with one they took back
//! is told once they hand it over again undecided, or once agents end the action
//! themselves.
//!
//! None of this is in a save: what led to the position a match opens at is not told.
use crate::{Choice, Faction, Observation, reports::Report};

/// How far the human has been told of the match, and whose the untold actions are. A match
/// opens with [`Untold::from`]; the default only stands in before there is one.
#[derive(Debug, Default)]
pub struct Untold {
    /// The revision the last report told, or the human's own action so far, ended at.
    told: u64,
    /// The factions whose untold doings are the human's own: those they have decided for
    /// since they last took them back. All, as a match opens.
    theirs: [bool; 4],
    /// The decision that is the human's now, inside another faction's action, has had its
    /// report. A request the human set aside and takes up again is no new decision. A
    /// settled card waits for no faction's decision, so this never outlasts its card.
    announced: bool,
}

impl Untold {
    /// Nothing, as a match opens at `seen`.
    pub fn from(seen: &Observation) -> Self {
        Self {
            told: seen.revision,
            theirs: [true; 4],
            announced: false,
        }
    }

    /// What the human is to be told now that `decider`'s decision was committed and made
    /// `seen`, in order. `since` gives the reports of what followed a revision, and `plays`
    /// the factions the human plays, indexed like `Faction::ALL`.
    #[must_use = "each report is given once"]
    pub fn decided(
        &mut self,
        seen: &Observation,
        decider: Faction,
        since: impl FnOnce(u64) -> Vec<Report>,
        plays: [bool; 4],
    ) -> Vec<Report> {
        let human = plays[decider.index()];
        self.theirs[decider.index()] |= human;
        self.follow(seen, since(self.told), plays, human)
    }

    /// What the human is to be told now that they handed a faction over or took one back.
    #[must_use = "each report is given once"]
    pub fn seated(
        &mut self,
        seen: &Observation,
        since: impl FnOnce(u64) -> Vec<Report>,
        plays: [bool; 4],
    ) -> Vec<Report> {
        self.follow(seen, since(self.told), plays, false)
    }

    /// `human`: the human's decision led here.
    fn follow(
        &mut self,
        seen: &Observation,
        reports: Vec<Report>,
        plays: [bool; 4],
        human: bool,
    ) -> Vec<Report> {
        for (theirs, plays) in self.theirs.iter_mut().zip(plays) {
            *theirs &= plays;
        }
        let asked = plays[seen.owner.index()]
            && seen
                .choices
                .iter()
                .any(|c| c.supported && c.owner == seen.owner && !Choice::turns_the_card(c));
        if !asked {
            self.announced = false;
        }
        let mut untold = vec![];
        for report in reports {
            let plays = plays[report.faction.index()];
            // The human's own, whichever faction decided inside it, or ended by them.
            if plays && (self.theirs[report.faction.index()] || (report.complete && human)) {
                self.told = report.to_revision;
                continue;
            }
            // Of a faction just taken back, what its agent did waits to be told.
            if !report.complete && (plays || !asked || self.announced) {
                continue;
            }
            self.announced = !report.complete;
            self.told = report.to_revision;
            untold.push(report);
        }
        untold
    }
}
