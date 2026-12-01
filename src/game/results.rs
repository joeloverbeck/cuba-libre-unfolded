//! Results as items (spec #353): the rules authority states what an action has done,
//! or what a commit will do, as items in its own words. The interface lists the items
//! under DONE or ON COMMIT; it never splits a sentence into items.
use super::{Faction, Game, Kidnap, Kind, Preview, State, total};
use serde::Serialize;

/// One result of an action, worded by the rules authority: one step's result, such as
/// a paid Construct space ("Santiago de Cuba · paid 5 Resources · placed 1 closed
/// Casino"), or one effect of an outcome ("Open Casinos 3 → 0").
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ResultItem {
    pub text: String,
}

impl ResultItem {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

/// `count` pieces of one faction, kind and face, as an item names them: "2 Active
/// 26July Guerrillas", "1 Government Troop", "1 closed Syndicate Casino".
fn pieces(faction: Faction, kind: Kind, state: State, count: u8) -> String {
    let one = count == 1;
    let name = match kind {
        Kind::Troops if one => "Troop",
        Kind::Troops => "Troops",
        Kind::Police if one => "Police cube",
        Kind::Police => "Police cubes",
        Kind::Guerrilla if one => "Guerrilla",
        Kind::Guerrilla => "Guerrillas",
        Kind::Base if one => "Base",
        Kind::Base => "Bases",
        Kind::Casino if one => "Casino",
        Kind::Casino => "Casinos",
    };
    format!("{count} {}{} {name}", face(state), faction.name())
}

/// A face as an item names it before the faction, with its space.
fn face(state: State) -> &'static str {
    match state {
        State::Underground => "Underground ",
        State::Active => "Active ",
        State::Open => "open ",
        State::Closed => "closed ",
        State::Ordinary => "",
    }
}

/// A kind's plural, for the Available Forces item.
fn kinds(kind: Kind) -> &'static str {
    match kind {
        Kind::Troops => "Troops",
        Kind::Police => "Police cubes",
        Kind::Guerrilla => "Guerrillas",
        Kind::Base => "Bases",
        Kind::Casino => "Casinos",
    }
}

const KINDS: [Kind; 5] = [
    Kind::Troops,
    Kind::Police,
    Kind::Guerrilla,
    Kind::Base,
    Kind::Casino,
];
const STATES: [State; 5] = [
    State::Ordinary,
    State::Underground,
    State::Active,
    State::Open,
    State::Closed,
];

impl Game {
    /// What committing a previewed step does, one effect per item, each starting with
    /// a capital (spec #353): each Resource balance, the pieces placed and the
    /// Available Forces they come from, each flip, each return to Available, each
    /// Terror marker and support shift, each Control change, each standing, and where
    /// a returned holder's Cash goes. `preview` is the step's computed changes from
    /// `self` to `after`, the copy it was applied to. Margins print with an ASCII "-",
    /// as the standings do.
    pub(super) fn preview_items(
        &self,
        after: &Game,
        action: &str,
        preview: &Preview,
    ) -> Vec<ResultItem> {
        let name = |id: &str| {
            self.spaces
                .iter()
                .find(|s| s.id == id)
                .map_or(id.to_owned(), |s| s.name.clone())
        };
        let mut items: Vec<String> = preview
            .resources
            .iter()
            .map(|r| format!("{} Resources {} → {}", r.faction.name(), r.from, r.to))
            .collect();
        // Pieces placed: a kind whose number in a space grows, each face that grows.
        let mut placed = vec![];
        for (before, now) in self.spaces.iter().zip(&after.spaces) {
            for faction in Faction::ALL {
                for kind in KINDS {
                    let count = |space: &super::Space, state: Option<State>| -> u8 {
                        space
                            .pieces
                            .iter()
                            .filter(|p| p.faction == faction && p.kind == kind)
                            .filter(|p| state.is_none_or(|s| s == p.state))
                            .map(|p| p.count)
                            .sum()
                    };
                    if count(now, None) <= count(before, None) {
                        continue;
                    }
                    placed.push((faction, kind));
                    for state in STATES {
                        let (was, is) = (count(before, Some(state)), count(now, Some(state)));
                        if is > was {
                            items.push(format!(
                                "{}: {} placed",
                                before.name,
                                pieces(faction, kind, state, is - was)
                            ));
                        }
                    }
                }
            }
        }
        placed.sort_by_key(|&(f, k)| (f.index(), k as u8));
        placed.dedup();
        for (faction, kind) in placed {
            let (from, to) = (
                total(&self.available, faction, kind),
                total(&after.available, faction, kind),
            );
            if from != to {
                items.push(format!(
                    "{} {} Available {from} → {to}",
                    faction.name(),
                    kinds(kind)
                ));
            }
        }
        items.extend(preview.flips.iter().map(|f| {
            format!(
                "{}: {} {}→ {}",
                name(&f.space),
                pieces(f.faction, f.kind, State::Ordinary, f.count),
                face(f.from),
                face(f.to).trim_end()
            )
        }));
        items.extend(preview.removed.iter().map(|r| {
            format!(
                "{}: {} {} to Available",
                name(&r.space),
                pieces(r.faction, r.kind, r.state, r.count),
                if r.count == 1 { "returns" } else { "return" }
            )
        }));
        items.extend(
            preview
                .terror
                .iter()
                .map(|space| format!("{}: Terror marker placed", name(space))),
        );
        items.extend(
            preview
                .support
                .iter()
                .map(|s| format!("{}: {}", name(&s.space), s.label)),
        );
        let control =
            |c: Option<Faction>| c.map_or("none".to_owned(), |f| format!("{} Control", f.name()));
        items.extend(preview.control.iter().map(|c| {
            format!(
                "{}: {} → {}",
                name(&c.space),
                control(c.from),
                control(c.to)
            )
        }));
        items.extend(preview.standings.iter().map(|s| {
            format!(
                "{} {} → {} (margin {} → {})",
                s.faction.name(),
                s.score_from,
                s.score_to,
                s.margin_from,
                s.margin_to
            )
        }));
        let mut items: Vec<ResultItem> = items.into_iter().map(ResultItem::new).collect();
        items.extend(self.holder_return_items(after, action));
        items
    }
}

impl Kidnap {
    /// What the rolled Kidnap did, one Resource balance per item (R 4.3.3): the
    /// proceeds taken from Government and given to 26July.
    pub fn done(&self) -> Vec<ResultItem> {
        vec![
            ResultItem::new(format!(
                "Government Resources {} → {}",
                self.government_before,
                self.government_after()
            )),
            ResultItem::new(format!(
                "26July Resources {} → {}",
                self.m26_before,
                self.m26_after()
            )),
        ]
    }
}
