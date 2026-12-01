//! Results as items (spec #353): the rules authority states what an action has done,
//! or what a commit will do, as items in its own words. The interface lists the items
//! under DONE or ON COMMIT; it never splits a sentence into items.
use super::*;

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

impl CardEndEligibility {
    /// This faction's Eligibility for `card` once the current card ends (R 2.3.7), as
    /// one item: "Syndicate · Ineligible for card 19 · executed Construct". The card's
    /// completion preview lists the four on commit, and its ended panel as done.
    pub fn item(&self, card: u8) -> ResultItem {
        let status = if self.eligible {
            "Eligible"
        } else {
            "Ineligible"
        };
        ResultItem::new(format!(
            "{} · {status} for card {card} · {}",
            self.faction.name(),
            self.reason.text()
        ))
    }
}

/// A Resource change as one item: "Syndicate Resources 16 → 17".
fn resources_item(change: &ResourceChange) -> ResultItem {
    ResultItem::new(format!(
        "{} Resources {} → {}",
        change.faction.name(),
        change.from,
        change.to
    ))
}

/// The box the action is recorded in, as one item, worded as the execution panel's
/// step tags word it (#361): "Records Operation Only (R 2.3.4)".
fn record_item(record: SequenceBox) -> ResultItem {
    ResultItem::new(format!("Records {} ({})", record.name(), record.rule()))
}

impl Game {
    /// Pieces that change face in place, one item per space and group, as the space
    /// popovers word them (#362): "Havana: 2 26July Guerrillas Underground → Active"
    /// (Activate, R 1.4.3).
    pub(super) fn flip_items(&self, flips: &[Flip]) -> Vec<ResultItem> {
        flips.iter().map(|flip| self.flip_item(flip)).collect()
    }

    fn flip_item(&self, f: &Flip) -> ResultItem {
        ResultItem::new(format!(
            "{}: {} {}→ {}",
            self.space_named(&f.space).name,
            pieces(f.faction, f.kind, State::Ordinary, f.count),
            face(f.from),
            face(f.to).trim_end()
        ))
    }

    /// What committing `choice` does, as items, and the rule notes that follow them
    /// (spec #353), for the choices whose commit ends an action or resolves the card
    /// 17 Event: the Passes, Finish Assault, Construct and Rally, and the shaded
    /// Alberto Bayo's activation. The items come from the
    /// choice's preview, which applies it to a copy of the match. The explanation the
    /// held seats read states the same facts. Profit's commit states its own items.
    pub(super) fn state_commit(&self, choice: &mut Choice) {
        if !choice.on_commit.is_empty() {
            return;
        }
        let Some(preview) = &choice.preview else {
            return;
        };
        let action = choice.action();
        let next = self.current_card + 1;
        let mut items: Vec<ResultItem> = vec![];
        let mut notes: Vec<String> = vec![];
        let changes = |items: &mut Vec<ResultItem>| {
            items.extend(preview.resources.iter().map(resources_item));
        };
        let recorded = |items: &mut Vec<ResultItem>| {
            if let Some(record) = preview.records {
                items.push(record_item(record));
            }
        };
        let eligibility = |items: &mut Vec<ResultItem>| {
            if let Some(results) = preview.next_card {
                items.extend(results.iter().map(|r| r.item(self.draw_deck[0])));
            }
        };
        match action {
            "pass" if self.current_card == 17 => {
                changes(&mut items);
                recorded(&mut items);
                match preview.m26_next_card {
                    Some(true) => items.push(ResultItem::new(format!(
                        "26July stays Eligible for card {next}"
                    ))),
                    Some(false) => items.push(ResultItem::new(format!(
                        "26July becomes Ineligible for card {next}"
                    ))),
                    None => {}
                }
            }
            "syndicate:pass" => {
                changes(&mut items);
                recorded(&mut items);
                eligibility(&mut items);
                if self.current_card == 20 {
                    items.push(ResultItem::new("Syndicate stays Eligible"));
                    notes.push(format!(
                        "Pass gains 1 Resource, up to {RESOURCE_CAP}. Government becomes 2nd Eligible (R 1.8, 2.3.3)."
                    ));
                } else {
                    notes.push(format!(
                        "Pass gains 1 Resource, up to {RESOURCE_CAP} (R 1.8, 2.3.3). Card {} then ends and Eligibility is adjusted (R 2.3.7).",
                        self.current_card
                    ));
                }
            }
            "government:pass" => {
                changes(&mut items);
                recorded(&mut items);
                items.push(ResultItem::new(
                    "Government stays Eligible for the next card",
                ));
                notes.push(format!(
                    "Pass gains {GOVERNMENT_PASS_INCOME} Resources, up to {RESOURCE_CAP}. Syndicate becomes 1st Eligible (R 1.8, 2.3.3)."
                ));
            }
            "end-assault" => {
                recorded(&mut items);
                let balance = self.resources[Faction::Government.index()];
                if self.assault_paid().is_empty() {
                    notes.push("No spaces selected. A zero-space Assault costs nothing and earns no Pass Resources (local policy).".into());
                } else {
                    notes.push(format!("Government has {} left.", resources(balance)));
                }
                notes.push(
                    "Syndicate then has Pass or Limited Operation as 2nd Eligible (R 2.3.4)."
                        .into(),
                );
            }
            construct::FINISH => {
                recorded(&mut items);
                if preview.next_card.is_some() {
                    eligibility(&mut items);
                } else {
                    items.push(ResultItem::new(format!(
                        "Syndicate becomes Ineligible for card {next}"
                    )));
                }
                if preview.records == Some(SequenceBox::OperationWithSpecialActivity) {
                    notes.push("The 2nd Eligible's Construct takes the Operation + Special Activity box, with or without Profit (local policy; R 2.3.4).".into());
                }
                if self.construct_paid().is_empty() {
                    notes.push(construct::EMPTY_FINISH_POLICY.into());
                }
            }
            paid_rally::FINISH => {
                eligibility(&mut items);
                if self
                    .paid_rally
                    .as_ref()
                    .is_some_and(|r| r.resolutions.is_empty())
                {
                    notes.push("Finish without paying for a space. Committed side effects stand (local policy, #285).".into());
                }
            }
            "resolve-shaded" | "event:shaded" if self.current_card == 17 => {
                items.extend(self.flip_items(&preview.flips));
                if preview.flips.is_empty() {
                    notes.push("No Underground 26July Guerrillas remain.".into());
                }
            }
            _ => return,
        }
        choice.on_commit = items;
        choice.rule_notes = notes;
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
        items.extend(preview.flips.iter().map(|f| self.flip_item(f).text));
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
