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
    /// Pieces that change face in place, one item per space: "Havana · 2 Underground
    /// Guerrillas → Active" (Activate, R 1.4.3).
    pub(super) fn flip_items(&self, flips: &[Flip]) -> Vec<ResultItem> {
        flips
            .iter()
            .map(|flip| {
                let face = |state: State| match state {
                    State::Underground => "Underground",
                    State::Active => "Active",
                    State::Open => "open",
                    State::Closed => "closed",
                    State::Ordinary => "",
                };
                let kind = match (flip.kind, flip.count) {
                    (Kind::Guerrilla, 1) => "Guerrilla",
                    (Kind::Guerrilla, _) => "Guerrillas",
                    (Kind::Casino, 1) => "Casino",
                    (Kind::Casino, _) => "Casinos",
                    (Kind::Base, 1) => "Base",
                    (Kind::Base, _) => "Bases",
                    (Kind::Police, _) => "Police",
                    (Kind::Troops, _) => "Troops",
                };
                ResultItem::new(format!(
                    "{} · {} {} {kind} → {}",
                    self.space_named(&flip.space).name,
                    flip.count,
                    face(flip.from),
                    face(flip.to)
                ))
            })
            .collect()
    }

    /// What committing `choice` does, as items, and the rule notes that follow them
    /// (spec #353), for the choices whose commit ends an action or resolves the card
    /// 17 Event: the Passes, Finish Assault, Construct and Rally, the Manifesto's
    /// decline, and the shaded Alberto Bayo's activation. The items come from the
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
