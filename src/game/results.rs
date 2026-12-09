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

/// The box the action is recorded in, as one item, named as `GLOSSARY.md` names the
/// box: "Records Operation Only (R 2.3.4)", "Records Operation + Special Activity
/// (R 2.3.4)".
fn record_item(record: SequenceBox) -> ResultItem {
    ResultItem::new(format!("Records {} ({})", record.term(), record.rule()))
}

/// Card 20's 2nd Eligible Construct names no box in the rules: the rule note its
/// Finish and its ended panel state.
pub const CARD_20_CONSTRUCT_BOX: &str = "The 2nd Eligible's Construct takes the Operation + Special Activity box, with or without Profit (local policy; R 2.3.4).";

impl SequenceBox {
    /// The box an action was recorded in, as one done item, the past of what its
    /// commit says it records: "Recorded Operation Only (R 2.3.4)", the box named as
    /// `GLOSSARY.md` names it. The ended panel lists it (#365).
    pub fn recorded(self) -> ResultItem {
        ResultItem::new(format!("Recorded {} ({})", self.term(), self.rule()))
    }
}

impl ResourceChange {
    /// This change as one item: "Syndicate Resources 16 → 17".
    pub fn item(&self) -> ResultItem {
        resources_item(self)
    }
}

/// `faction`'s Eligibility for `card`, recorded before the card's adjustment, as one
/// item: "26July stays Eligible for card 18" after a Pass (R 2.3.3), or "26July
/// becomes Ineligible for card 18" after an Operation (R 2.3.7). Card 17's Pass lists
/// it on commit, and 26July's ended panel as done.
pub fn next_card_item(faction: Faction, eligible: bool, card: u8) -> ResultItem {
    let becomes = if eligible {
        "stays Eligible"
    } else {
        "becomes Ineligible"
    };
    ResultItem::new(format!("{} {becomes} for card {card}", faction.name()))
}

impl StandingChange {
    /// A standing and its margin that changed, as one item: "Syndicate 3 → 3 (margin
    /// -15 → -14)" (R 7.2).
    pub fn item(&self) -> ResultItem {
        ResultItem::new(format!(
            "{} {} → {} (margin {} → {})",
            self.faction.name(),
            self.score_from,
            self.score_to,
            self.margin_from,
            self.margin_to
        ))
    }
}

impl Flip {
    /// Pieces that changed face in `space_name`, as one item, worded as the space
    /// popovers word them (#362): "Havana: 2 26July Guerrillas Underground → Active".
    pub fn item(&self, space_name: &str) -> ResultItem {
        ResultItem::new(format!(
            "{space_name}: {} {}→ {}",
            pieces(self.faction, self.kind, State::Ordinary, self.count),
            face(self.from),
            face(self.to).trim_end()
        ))
    }
}

impl EligibilityRestriction {
    /// The restriction an Event on `card` recorded, as one item: "Card 17, Alberto
    /// Bayo, keeps 26July Ineligible through card 18, Pact of Caracas" (R 5.1).
    pub fn item(&self, card: u8) -> ResultItem {
        ResultItem::new(format!(
            "Card {card}, {}, keeps {} Ineligible through card {}, {}",
            title(card),
            self.faction.name(),
            self.through_card,
            title(self.through_card)
        ))
    }
}

impl Game {
    /// Pieces that change face in place, one item per space and group, as the space
    /// popovers word them (#362): "Havana: 2 26July Guerrillas Underground → Active"
    /// (Activate, R 1.4.3).
    fn flip_item(&self, f: &Flip) -> ResultItem {
        f.item(&self.space_named(&f.space).name)
    }

    /// What committing a previewed step does, the one ON COMMIT list in the rules
    /// authority's words (spec #353), one effect per item. Profit's commit lists its
    /// selection's outcome and that Profit is then used. Every other step lists its
    /// computed changes (`Game::preview_items`), the box recorded, the Eligibility the
    /// commit settles, the restriction an Event that ends the card records (card 17's
    /// shaded text), then End Terror's Ineligibility for 26July (R 2.3.7) and the
    /// withdrawal of a pending Transfer request (local policy, #58). The panels, the
    /// briefings, the step tags, the space and piece popovers and the seats all read
    /// this list (`Preview::on_commit`).
    pub(super) fn on_commit(
        &self,
        after: &Game,
        preview: &Preview,
        action: &str,
    ) -> Vec<ResultItem> {
        if action == construct::PROFIT_COMMIT {
            return self.profit_commit_items();
        }
        let mut items = self.preview_items(after, action, preview);
        if action == fangio_shaded::COMMIT {
            items.extend(self.fangio_shaded_cash_items(after));
        }
        if let Some(record) = preview.records {
            items.push(record_item(record));
        }
        items.extend(self.eligibility_items(preview, action));
        if action == "resolve-shaded"
            && let Some(restriction) = after.eligibility().event_restriction
        {
            // Card 17's shaded text: "26July Ineligible through next card" (R 5.1).
            items.push(restriction.item(self.current_card));
        }
        if action == "end-terror" {
            // The wording the ended panel's DONE item uses (the final review's W4).
            items.push(next_card_item(Faction::M26, false, self.current_card + 1));
            if matches!(self.transfer, Some(Transfer::Authorizing { .. })) {
                items.push(ResultItem::new(
                    "The pending Transfer request is withdrawn (local policy, #58)",
                ));
            }
        }
        items
    }

    /// The Eligibility a commit that ends an action settles (R 2.3.3, 2.3.7): 26July's
    /// for the next card after its Pass; each faction's for the next card when
    /// the commit completes the card; and otherwise the acting faction's, Eligible
    /// after a Pass and Ineligible after an Operation.
    fn eligibility_items(&self, preview: &Preview, action: &str) -> Vec<ResultItem> {
        let next = self.current_card + 1;
        let card_end: Vec<ResultItem> = preview
            .next_card
            .iter()
            .flatten()
            .map(|r| r.item(self.draw_deck[0]))
            .collect();
        let item = |words: String| vec![ResultItem::new(words)];
        match action {
            "pass" if matches!(self.current_card, 17 | 22) => preview
                .m26_next_card
                .map(|eligible| vec![next_card_item(Faction::M26, eligible, next)])
                .unwrap_or_default(),
            // A Pass keeps its faction Eligible (R 2.3.3), for the next card, named as
            // every other Eligibility item names it (OPS-4 resume, item 8).
            "syndicate:pass"
                if self.current_card == 20
                    || (self.current_card == 22 && preview.next_card.is_none()) =>
            {
                vec![next_card_item(Faction::Syndicate, true, next)]
            }
            "directorio:pass" if preview.next_card.is_none() => {
                vec![next_card_item(Faction::Directorio, true, next)]
            }
            "syndicate:pass"
            | "directorio:pass"
            | paid_rally::FINISH
            | paid_rally::DECLINE_LAUNDER => card_end,
            "resolve-shaded" => {
                if !card_end.is_empty() {
                    card_end
                } else {
                    self.executing()
                        .map(|executor| vec![next_card_item(executor, false, next)])
                        .unwrap_or_default()
                }
            }
            // The free Rally's last step (or a no-Base beneficiary choice) completes
            // card 17's unshaded Event: card-end Eligibility if the card settles, else
            // the Event executor's Ineligibility for card 18 (R 2.3.7).
            a if a.starts_with("rally:") => {
                if !card_end.is_empty() {
                    card_end
                } else if preview.records.is_some() {
                    self.event_executor
                        .map(|executor| vec![next_card_item(executor, false, next)])
                        .unwrap_or_default()
                } else {
                    vec![]
                }
            }
            a if fangio::resolves(a) => vec![next_card_item(Faction::Government, false, next)],
            // 26July's Event ends with The Twelve's return or the Manifesto's last
            // placement: 26July's Eligibility for the next card (R 2.3.7; the
            // Manifesto keeps its executor Eligible).
            a if the_twelve::resolves(a)
                || manifesto::is_placement(a)
                || a == MANIFESTO_DECLINE =>
            {
                preview
                    .m26_next_card
                    .map(|eligible| vec![next_card_item(Faction::M26, eligible, next)])
                    .unwrap_or_default()
            }
            "government:pass" => vec![next_card_item(Faction::Government, true, next)],
            "end-assault" | fangio_shaded::COMMIT => {
                vec![next_card_item(Faction::Government, false, next)]
            }
            construct::FINISH if preview.records.is_none() => vec![],
            construct::FINISH if card_end.is_empty() => {
                item(format!("Syndicate becomes Ineligible for card {next}"))
            }
            construct::FINISH | construct::DECLINE_LAUNDER => card_end,
            _ => vec![],
        }
    }

    /// What resolving card 17's shaded Event will commit, told when choosing it, in
    /// one sentence that keeps every fact of `resolve`'s list (cleanup R3): the
    /// flips by space, each faction's Eligibility for card 18 (R 2.3.7) and the
    /// card's restriction, each faction with its reason. "Choosing it commits nothing
    /// yet. Resolving it then flips 1 Underground 26July Guerrilla in Santiago de Cuba
    /// and 1 in Oriente; ends card 17 with Government and Syndicate Eligible for card
    /// 18 (took no Operation or Event), 26July Ineligible (executed Terror) and
    /// Directorio Ineligible (executed the Event) (R 2.3.7); and keeps 26July
    /// Ineligible through card 18, Pact of Caracas (the card's text)."
    fn shaded_resolve_note(&self, opened: &Game, resolve: &Choice) -> String {
        let Some(preview) = &resolve.preview else {
            return "Choosing it commits nothing yet.".into();
        };
        let mut then = vec![];
        let flips: Vec<String> = preview
            .flips
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let name = &self.space_named(&f.space).name;
                if i == 0 {
                    format!("{} in {name}", pieces(f.faction, f.kind, f.from, f.count))
                } else {
                    format!("{} in {name}", f.count)
                }
            })
            .collect();
        if !flips.is_empty() {
            then.push(format!("flips {}", either_and(&flips)));
        }
        if let Some(next) = preview.next_card {
            // Factions grouped by status and reason, in the order first met: "Government
            // and Syndicate Eligible for card 18 (took no Operation or Event)".
            let mut groups: Vec<(bool, &str, Vec<String>)> = vec![];
            for r in &next {
                let reason = r.reason.text();
                match groups
                    .iter_mut()
                    .find(|(eligible, why, _)| *eligible == r.eligible && *why == reason)
                {
                    Some((_, _, names)) => names.push(r.faction.name().to_owned()),
                    None => groups.push((r.eligible, reason, vec![r.faction.name().to_owned()])),
                }
            }
            let said: Vec<String> = groups
                .iter()
                .enumerate()
                .map(|(i, (eligible, why, names))| {
                    let status = if *eligible { "Eligible" } else { "Ineligible" };
                    let card = if i == 0 {
                        format!(" for card {}", self.draw_deck[0])
                    } else {
                        String::new()
                    };
                    format!("{} {status}{card} ({why})", either_and(names))
                })
                .collect();
            then.push(format!(
                "ends card {} with {} (R 2.3.7)",
                self.current_card,
                either_and(&said)
            ));
        } else if let Some(next) = &preview.next {
            let executor = opened.executing().unwrap_or(self.owner());
            then.push(format!(
                "makes {} Ineligible for card {} (R 2.3.7) and leaves {} as {} (Pass or Operation with or without a Special Activity; R 2.3.4)",
                executor.name(),
                self.draw_deck[0],
                next.faction.name(),
                next.role
            ));
        }
        let mut resolved = opened.clone();
        if resolved.apply("resolve-shaded").is_ok()
            && let Some(r) = resolved.eligibility().event_restriction
        {
            then.push(format!(
                "keeps {} Ineligible through card {}, {} (the card's text)",
                r.faction.name(),
                r.through_card,
                title(r.through_card)
            ));
        }
        if then.is_empty() {
            return "Choosing it commits nothing yet.".into();
        }
        // Its clauses hold commas of their own, so semicolons part them.
        let joined = match then.as_slice() {
            [one] => one.clone(),
            [rest @ .., last] => format!("{}; and {last}", rest.join("; ")),
            [] => String::new(),
        };
        format!("Choosing it commits nothing yet. Resolving it then {joined}.")
    }

    /// The rule notes that follow a commit's ON COMMIT list (spec #353), for the
    /// choices whose commit ends an action: the Passes and Finish Assault, Construct
    /// and Rally; and for the card 17 shaded Event, whose activation may find no
    /// Underground Guerrilla. Profit's commit states its own. The explanation the held
    /// seats read states the same facts.
    pub(super) fn commit_notes(&self, choice: &mut Choice) {
        if !choice.rule_notes.is_empty() {
            return;
        }
        let Some(preview) = &choice.preview else {
            return;
        };
        let mut notes: Vec<String> = vec![];
        // A note a held seat reads in the preview too.
        let mut told_to_seats: Option<String> = None;
        match choice.action() {
            "syndicate:pass" => {
                if matches!(self.current_card, 17 | 22) {
                    notes.extend(self.pass_cap_note(Faction::Syndicate));
                }
                notes.push(match self.syndicate_pass_successor() {
                    Some(faction) => format!(
                        "Pass gains 1 Resource, up to {RESOURCE_CAP}. {} becomes 2nd Eligible (R 1.8, 2.3.3).",
                        faction.name()
                    ),
                    None => format!(
                        "Pass gains 1 Resource, up to {RESOURCE_CAP} (R 1.8, 2.3.3). Card {} then ends and Eligibility is adjusted (R 2.3.7).",
                        self.current_card
                    ),
                });
            }
            "directorio:pass" => {
                notes.extend(self.pass_cap_note(Faction::Directorio));
                if let Some(next) = &preview.next {
                    notes.push(format!(
                        "Pass gains 1 Resource, up to {RESOURCE_CAP}. {} becomes {} (R 1.8, 2.3.3).",
                        next.faction.name(),
                        next.role
                    ));
                } else {
                    notes.push(format!(
                        "Pass gains 1 Resource, up to {RESOURCE_CAP} (R 1.8, 2.3.3). Card {} then ends and Eligibility is adjusted (R 2.3.7).",
                        self.current_card
                    ));
                }
            }
            "government:pass" => {
                if self.current_card == 17 {
                    notes.extend(self.pass_cap_note(Faction::Government));
                }
                let role = preview
                    .next
                    .as_ref()
                    .map_or("1st Eligible", |n| n.role.as_str());
                notes.push(format!(
                    "Pass gains {GOVERNMENT_PASS_INCOME} Resources, up to {RESOURCE_CAP}. Syndicate becomes {role} (R 1.8, 2.3.3)."
                ));
            }
            "end-assault" => {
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
                if preview.records == Some(SequenceBox::OperationWithSpecialActivity) {
                    notes.push(CARD_20_CONSTRUCT_BOX.into());
                }
                if self.construct_paid().is_empty() {
                    notes.push(construct::EMPTY_FINISH_POLICY.into());
                }
            }
            construct::DECLINE_LAUNDER => {
                notes.push(self.construct_decline_note());
            }
            paid_rally::FINISH
                if self
                    .paid_rally
                    .as_ref()
                    .is_some_and(|r| r.resolutions.is_empty()) =>
            {
                notes.push("Finish without paying for a space. Earns no Pass income; committed side effects stand (local policy, #285).".into());
            }
            paid_rally::EXCHANGE_COMMIT => {
                notes.extend(self.paid_rally_exchange_notes());
            }
            paid_rally::DECLINE_LAUNDER => {
                notes.push(self.paid_rally_decline_note());
            }
            // The decline that ends the Manifesto lists its box and 26July's
            // Eligibility; what its explanation says besides them stays a note.
            MANIFESTO_DECLINE if preview.records.is_some() => {
                notes.push(format!(
                    "{} places no pieces and spends no Resources.",
                    choice.owner.name()
                ));
                notes.push("The Event ends. Directorio has the 2nd Eligible choices.".into());
            }
            "resolve-shaded" if self.current_card == 17 && preview.flips.is_empty() => {
                notes.push("No Underground 26July Guerrillas remain.".into());
            }
            "event:shaded" if self.current_card == 17 => {
                // Choosing the Event opens it and commits nothing of its own: its
                // results are Resolve shaded Event's, the next commit (the OPS-4
                // resume's item 1). They are told here as a rule note, in that
                // commit's own items.
                let mut opened = self.clone();
                if opened.apply("event:shaded").is_ok()
                    && let Some(resolve) = opened
                        .observe()
                        .choices
                        .into_iter()
                        .find(|c| c.action() == "resolve-shaded")
                {
                    let told = self.shaded_resolve_note(&opened, &resolve);
                    // A held seat reads the preview, not the rule notes: the same
                    // sentence goes in its notes, so both read the same facts.
                    told_to_seats = Some(told.clone());
                    notes.push(told);
                    notes.extend(resolve.rule_notes.iter().cloned());
                }
            }
            _ => {}
        }
        if let (Some(told), Some(preview)) = (told_to_seats, choice.preview.as_mut()) {
            preview.notes.push(told.into());
        }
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
            .map(|r| resources_item(r).text)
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
        items.extend(preview.standings.iter().map(|s| s.item().text));
        let mut items: Vec<ResultItem> = items.into_iter().map(ResultItem::new).collect();
        items.extend(self.holder_return_items(after, action));
        items.extend(self.paid_rally_exchange_cash_items(after, action));
        items
    }
}

/// "A", "A and B", "A, B and C".
pub(super) fn either_and(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
