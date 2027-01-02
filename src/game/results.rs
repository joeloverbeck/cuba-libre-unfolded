//! Results as items (spec #353): the rules authority states what an action has done,
//! or what a commit will do, as items in its own words. The interface lists the items
//! under DONE or ON COMMIT; it never splits a sentence into items.
use super::cash::cash_words;
use super::piece_lines::{TO_AVAILABLE, share_lines};
use super::*;

/// One result of an action, worded by the rules authority: one step's result, such as
/// a paid Construct space ("Santiago de Cuba · paid 5 Resources · placed 1 closed
/// Casino"), or one effect of an outcome ("Open Casinos 3 → 0").
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ResultItem {
    pub text: String,
    /// How the interface draws it where it tells of pieces ([`Self::piece_lines`]). Not
    /// serialized: agents and the development seat read the words.
    #[serde(skip)]
    pub(super) lines: Option<Vec<PieceLine>>,
}

impl ResultItem {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            lines: None,
        }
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
    ResultItem::new(format!("{} ({})", record.records(), record.rule()))
}

impl SequenceBox {
    /// What a commit does with the box, without its rule: "Records Operation Only", or for a
    /// box of the 2nd Eligible that names no action of its own "Takes the Limited Operation or
    /// Event box".
    pub(super) fn records(self) -> String {
        if self.is_named_as_a_box() {
            format!("Takes the {} box", self.name())
        } else {
            format!("Records {}", self.name())
        }
    }

    /// The box an action was recorded in, as one done item, the past of what its
    /// commit says it records: "Recorded Operation Only (R 2.3.4)", the box named as
    /// `GLOSSARY.md` names it. The ended panel lists it (#365).
    pub fn recorded(self) -> ResultItem {
        let recorded = if self.is_named_as_a_box() {
            format!("Took the {} box", self.name())
        } else {
            format!("Recorded {}", self.name())
        };
        ResultItem::new(format!("{recorded} ({})", self.rule()))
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
        let piece = (self.faction, self.kind);
        let line = PieceLine::turned(space_name, piece, [self.from, self.to], self.count);
        ResultItem::new(format!(
            "{space_name}: {} {}→ {}",
            pieces(self.faction, self.kind, State::Ordinary, self.count),
            face(self.from),
            face(self.to).trim_end()
        ))
        .drawn(line.say(match self.to {
            State::Active => "Activated",
            State::Open => "opened",
            State::Closed => "closed",
            _ => "flipped Underground",
        }))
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
    /// selection's outcome and that Profit is then used. Every other step lists any
    /// Launder payment, its computed changes (`Game::preview_items`), movement and
    /// Cash-effect items, the combined Cash Available balance change once when Cash
    /// Available changes, the box recorded, the Eligibility the commit settles, and
    /// the restriction an Event that ends the card records (card 17's shaded text).
    /// The panels, the briefings, the space and piece popovers and the seats all read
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
        let mut items = Vec::new();
        // The marker of a Launder leaves before the cubes move.
        let spent = self.launder_payment(after).map(|(spent, item)| {
            items.push(item);
            spent
        });
        let moving = spent.as_ref().unwrap_or(self);
        items.extend(self.preview_items(moving, after, action, preview));
        items.extend(self.cash_transfer_items(action));
        items.extend(moving.garrison_commit_items(action));
        items.extend(moving.sweep_commit_items(action));
        items.extend(self.removed_cash_items(after));
        if action == fangio_shaded::COMMIT {
            items.extend(self.fangio_shaded_cash_items());
        }
        let [from, to] = [self.cash_available(), after.cash_available()];
        if from != to {
            items.push(cash_available_item(from, to));
        }
        if let Some(record) = preview.records {
            items.push(record_item(record));
        }
        items.extend(self.eligibility_items(after, preview));
        if action == "resolve-shaded"
            && let Some(restriction) = after.eligibility().event_restriction
        {
            // Card 17's shaded text: "26July Ineligible through next card" (R 5.1).
            items.push(restriction.item(self.current_card));
        }
        items
    }

    /// The Eligibility a commit settles (R 2.3.3, 2.3.7), from the Sequence of Play
    /// projection on any card: each faction's for the next card when the commit
    /// completes the card; otherwise, when it completes a faction's action, that
    /// faction's: Eligible after a Pass or an Event that keeps its executor Eligible,
    /// Ineligible after an Operation or another Event.
    fn eligibility_items(&self, after: &Game, preview: &Preview) -> Vec<ResultItem> {
        // After the last card nothing is left to be Eligible for.
        let Some(card) = self.preview_card() else {
            return vec![];
        };
        if let Some(results) = preview.next_card {
            return results.iter().map(|r| r.item(card)).collect();
        }
        self.completed_action(after)
            .map(|done| {
                vec![next_card_item(
                    done.faction,
                    after.eligible_next_card(done.faction),
                    card,
                )]
            })
            .unwrap_or_default()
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
                        self.for_preview_card()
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
                "makes {} Ineligible{} (R 2.3.7) and leaves {} as {} (Pass or Operation with or without a Special Activity; R 2.3.4)",
                executor.name(),
                self.for_preview_card(),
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
    /// choices whose commit ends an action. The Pass, Assault, paid Rally, Cash transfer
    /// and Manifesto families each state their own (`pass_rule_notes`,
    /// `assault_rule_notes`, `rally_commit_rule_notes`, `cash_transfer_rule_notes`,
    /// `manifesto_rule_notes`); card 17's shaded Event, whose activation may find no
    /// Underground Guerrilla, is stated here. Profit's commit states its own. After them comes the
    /// Cash that stays with the pieces which the commit turns (R 4.5.2). The explanation and preview
    /// that the held seats read state the same facts.
    pub(super) fn commit_notes(&self, choice: &mut Choice) {
        let Some(preview) = &choice.preview else {
            return;
        };
        // The Cash that turns with its pieces, last.
        let notes = preview.notes.iter();
        let carried = notes.filter(|note| note.kind == NoteKind::CarriedCash);
        let carried: Vec<String> = carried.map(|note| note.text.clone()).collect();
        if !choice.rule_notes.is_empty() {
            choice.rule_notes.extend(carried);
            return;
        }
        let mut notes: Vec<String> = vec![];
        // A note a held seat reads in the preview too.
        let mut told_to_seats: Option<String> = None;
        let action = choice.action();
        if let Some(faction) = Faction::from_pass_action(action) {
            notes = self.pass_rule_notes(faction, preview);
        } else if action == assault::FINISH {
            notes = self.assault_rule_notes(preview);
        } else if self.launder_pays(action) {
            notes.push(self.launder_note());
        } else if let Some(rally) = self.rally_commit_rule_notes(action) {
            notes = rally;
        } else if let Some(manifesto) = self.manifesto_rule_notes(action, choice.owner, preview) {
            notes = manifesto;
        } else if attack::is_ambush(action) {
            // What follows the Guerrilla that it Activates.
            notes.extend(self.ambush_note());
        } else if action.starts_with(attack::REMOVE) {
            notes.extend(preview.notes.iter().map(|note| note.text.clone()));
        } else if action == "resolve-shaded" && preview.flips.is_empty() {
            notes.push("No Underground 26July Guerrillas remain.".into());
        } else if action == "event:shaded" {
            // Card 17's: choosing the Event opens it and commits nothing of its own
            // (the shaded Events of cards 20 and 21 preview nothing). Its results are
            // Resolve shaded Event's, the next commit (the OPS-4 resume's item 1). They
            // are told here as a rule note, in that commit's own items.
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
        if let (Some(told), Some(preview)) = (told_to_seats, choice.preview.as_mut()) {
            preview.notes.push(told.into());
        }
        notes.extend(carried);
        choice.rule_notes = notes;
    }
}

/// The pieces that go back to Available from `space`: "Las Villas: 2 Underground Directorio
/// Guerrillas return to Available".
pub(super) fn returned_item(
    space: &str,
    faction: Faction,
    kind: Kind,
    state: State,
    count: u8,
) -> ResultItem {
    let returned = pieces(faction, kind, state, count);
    let verb = if count == 1 { "returns" } else { "return" };
    let shown = Shown::pieces(faction, kind, state, count);
    ResultItem::new(format!("{space}: {returned} {verb} to Available"))
        .drawn(PieceLine::new(space, [shown]).say(TO_AVAILABLE))
}

/// `faction`'s pieces of one kind and face that a commit places in `space`: "Las Villas: 2
/// Underground Directorio Guerrillas placed".
fn placed_item(space: &str, faction: Faction, kind: Kind, state: State, count: u8) -> ResultItem {
    let shown = Shown::pieces(faction, kind, state, count);
    let placed = pieces(faction, kind, state, count);
    ResultItem::new(format!("{space}: {placed} placed"))
        .drawn(PieceLine::new(space, [shown]).say("placed"))
}

/// Whether `action` replaces `returned` with a piece of `faction` and `kind` that it places in
/// the same space: Troops or Police with a Government Base (R 3.2.1), Guerrillas with their
/// faction's (R 3.3.1), or by Infiltrate a cube with a 26July Guerrilla (R 4.3.1).
fn replaces(action: &str, returned: &Returned, faction: Faction, kind: Kind) -> bool {
    match kind {
        Kind::Base => returned.faction == faction && returned.kind != Kind::Base,
        Kind::Guerrilla => infiltrate::replaces(action),
        _ => false,
    }
}

/// `cash` that leaves a removed holder in `space`: under the piece that receives it, whose
/// faction then owns it, or back in Available (R 4.5.2).
pub(super) fn cash_item(space: &str, cash: u8, to: &CashDestination) -> ResultItem {
    let words = format!("{space}: {} goes {}", cash_words(cash), to.words());
    ResultItem::new(words).drawn(PieceLine::cash(space, cash, to))
}

/// The Cash Available that a commit changes: "Cash Available 4 → 3".
fn cash_available_item(from: u8, to: u8) -> ResultItem {
    ResultItem::new(format!("Cash Available {from} → {to}"))
}

/// `count` pieces of one faction, kind and face, as an item names them: "2 Active
/// 26July Guerrillas", "1 Government Troop", "1 closed Syndicate Casino".
pub(super) fn pieces(faction: Faction, kind: Kind, state: State, count: u8) -> String {
    format!("{count} {}", piece_name(faction, kind, state, count == 1))
}

/// What [`pieces`] calls them, without their number.
pub(super) fn piece_name(faction: Faction, kind: Kind, state: State, one: bool) -> String {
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
    format!("{}{} {name}", face(state), faction.name())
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
        moving: &Game,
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
        let mut items: Vec<ResultItem> = preview.resources.iter().map(resources_item).collect();
        items.extend(
            moving
                .march_commit_items(action)
                .into_iter()
                .chain(self.transport_commit_items(after, action))
                .chain(self.air_strike_commit_items(after, action))
                .chain(self.reprisal_commit_items(after, action))
                .chain(self.muscle_commit_items(action)),
        );
        let board = items.len();
        // Pieces placed: a kind whose number in a space grows, each face that grows. Those
        // that replace others share the line that draws what they replaced.
        let mut placed = vec![];
        let mut drawn: Vec<&Returned> = vec![];
        for (before, now) in self.spaces.iter().zip(&after.spaces) {
            for faction in Faction::ALL {
                for kind in KINDS {
                    if self.moves(action, faction, kind) {
                        continue;
                    }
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
                    // What turns in the same commit has a line of its own, as an Ambush's does.
                    let turned = |face: fn(&Flip) -> State, state: State| -> u8 {
                        let flips = preview.flips.iter().filter(|flip| {
                            flip.space == before.id && (flip.faction, flip.kind) == (faction, kind)
                        });
                        let flips = flips.filter(|flip| face(flip) == state);
                        flips.map(|flip| flip.count).sum()
                    };
                    for state in STATES {
                        let was = count(before, Some(state)) + turned(|flip| flip.to, state)
                            - turned(|flip| flip.from, state);
                        let is = count(now, Some(state));
                        if is <= was {
                            continue;
                        }
                        let item = placed_item(&before.name, faction, kind, state, is - was);
                        let replaced: Vec<&Returned> = (preview.removed.iter())
                            .filter(|r| r.space == before.id)
                            .filter(|r| replaces(action, r, faction, kind))
                            .collect();
                        items.push(if replaced.is_empty() {
                            item
                        } else {
                            let shown = replaced
                                .iter()
                                .map(|r| Shown::pieces(r.faction, r.kind, r.state, r.count));
                            let line = PieceLine::new(&before.name, shown)
                                .into_pieces([Shown::pieces(faction, kind, state, is - was)]);
                            drawn.extend(replaced);
                            item.drawn(match kind {
                                Kind::Guerrilla => line.say("Infiltrate"),
                                _ => line,
                            })
                        });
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
                items.push(ResultItem::new(format!(
                    "{} {} Available {from} → {to}",
                    faction.name(),
                    kinds(kind)
                )));
            }
        }
        items.extend(preview.flips.iter().map(|f| self.flip_item(f)));
        items.extend(preview.removed.iter().map(|r| {
            let item = returned_item(&name(&r.space), r.faction, r.kind, r.state, r.count);
            if drawn.contains(&r) {
                item.drawn_as(vec![])
            } else {
                item
            }
        }));
        if self.air_strike_outcome().is_none() && after.air_strike_outcome().is_some() {
            // Its own item, before these, draws the piece that it removes or closes.
            for item in &mut items[board..] {
                item.lines = item.lines.as_ref().map(|_| vec![]);
            }
        }
        share_lines(&mut items[board..]);
        let mut told: Vec<String> = (preview.terror.iter())
            .map(|space| format!("{}: Terror marker placed", name(space)))
            .collect();
        told.extend(
            self.spaces
                .iter()
                .zip(&after.spaces)
                .filter(|(before, now)| before.terror > now.terror)
                .map(|(_, now)| format!("{}: Terror marker removed", now.name)),
        );
        told.extend(
            self.spaces
                .iter()
                .zip(&after.spaces)
                .filter(|(before, now)| !before.sabotage && now.sabotage)
                .map(|(_, now)| format!("{}: Sabotage marker placed", now.name)),
        );
        told.extend(
            preview
                .support
                .iter()
                .map(|s| format!("{}: {}", name(&s.space), s.label)),
        );
        let control =
            |c: Option<Faction>| c.map_or("none".to_owned(), |f| format!("{} Control", f.name()));
        told.extend(preview.control.iter().map(|c| {
            format!(
                "{}: {} → {}",
                name(&c.space),
                control(c.from),
                control(c.to)
            )
        }));
        items.extend(told.into_iter().map(ResultItem::new));
        items.extend(preview.standings.iter().map(StandingChange::item));
        items.extend(self.holder_return_items(action));
        items.extend(self.exchange_cash_items(after, action));
        items.extend(self.train_base_cash_items(after, action));
        items
    }
}

/// An enemy piece as its removal names it: "Government Troop".
pub(super) fn target_label(faction: Faction, kind: Kind, state: State) -> String {
    let piece = match (kind, state) {
        (Kind::Troops, _) => "Troop",
        (Kind::Police, _) => "Police",
        (Kind::Base, _) => "Base",
        (Kind::Casino, State::Open) => "open Casino",
        (Kind::Casino, _) => "closed Casino",
        (Kind::Guerrilla, State::Active) => "Active Guerrilla",
        (Kind::Guerrilla, _) => "Underground Guerrilla",
    };
    format!("{} {piece}", faction.name())
}

/// "A", "A and B", "A, B and C".
pub(super) fn either_and(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
