//! #558: Syndicate's Muscle on *Alberto Bayo* (card 17), with its Rally and its Construct,
//! in every role card 17's Sequence of Play gives them (R 2.3.4–2.3.7, 4.1, 4.5.3).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - Muscle relocates 1 or 2 Police from any spaces to a City with an open Casino, or 1 or
//!   2 Troops to a Province with an open Casino or to an economic center (R 4.5.3).
//! - Havana holds 6 Troops and 4 Police, Camagüey City 1 and 2, Santiago de Cuba 2 and 1
//!   against 2 26July Guerrillas, and Las Villas 3 Troops. Havana, La Habana and Pinar del
//!   Río have one open Casino each, and Syndicate holds 15 Resources.
//! - Control is more pieces than all others together; economic centers have none (R 1.7).
//!   Construct needs Government or Syndicate Control (R 3.3.5).
use super::persistence::reseal;
use super::session::{act, refused, refused_action};
use cuba_libre_unfolded::{
    Choice, Faction, Kind, Observation, SequenceBox, SpecialActivity, Terrain, save::Session,
};
use std::path::{Path, PathBuf};
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

pub(super) const THREE_PASSES: [&str; 3] = ["pass", "directorio:pass", "government:pass"];
/// Muscle with one Police cube from each of two spaces to Havana, before its commit.
const TWO_ORIGINS: [&str; 4] = [
    "muscle",
    "muscle:to:havana",
    "muscle:take:camaguey-city:1",
    "muscle:take:santiago:1",
];

/// A saved match on card 17, which `card_17_bribe` plays too.
pub(super) struct Table {
    _dir: tempfile::TempDir,
    pub(super) path: PathBuf,
    pub(super) session: Session,
}

impl Table {
    /// Card 17 after `route`, with each action accepted through the checked session.
    pub(super) fn after(route: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let session = Session::create_seeded(&path, 5).unwrap();
        let mut table = Self {
            _dir: dir,
            path,
            session,
        };
        table.play(route);
        table
    }

    pub(super) fn play(&mut self, actions: &[&str]) {
        for action in actions {
            act(&mut self.session, action);
        }
    }

    pub(super) fn view(&self) -> Observation {
        self.session.game().observe()
    }

    /// Refused for Syndicate now, with the match, its save and `.previous` unchanged.
    pub(super) fn refuse(&mut self, action: &str) -> String {
        let revision = self.view().revision;
        refused_action(&mut self.session, &self.path, Syndicate, revision, action)
    }

    /// The match reopened from its save equals the one that wrote it.
    pub(super) fn reopens(&self) {
        assert_eq!(
            Session::open(&self.path, None).unwrap().game().observe(),
            self.view()
        );
    }

    fn cubes(&self, space: &str) -> (u8, u8) {
        cubes(&self.view(), space)
    }

    pub(super) fn control(&self, space: &str) -> Option<Faction> {
        spot(&self.view(), space).control()
    }

    /// Its save, rewritten as `format`'s, is refused by name, and the save and its previous
    /// record stay byte for byte (ADR 0003).
    pub(super) fn refuses_as_format(self, format: &str) {
        let Self {
            _dir,
            path,
            session,
        } = self;
        drop(session);
        let mut record: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        record["identity"]["format"] = serde_json::json!(format);
        std::fs::write(&path, reseal(&record)).unwrap();
        let files = |path: &Path| {
            [path.to_owned(), previous_path(path)].map(|file| std::fs::read(file).unwrap())
        };
        let before = files(&path);
        let Err(error) = Session::open(&path, None) else {
            panic!("a format-{format} save must be refused");
        };
        let error = error.to_string();
        assert!(
            error.contains(&format!("in format {format}; this build reads format 50")),
            "{error}"
        );
        assert_eq!(files(&path), before);
    }
}

pub(super) fn spot<'a>(view: &'a Observation, space: &str) -> &'a cuba_libre_unfolded::Space {
    view.spaces.iter().find(|s| s.id == space).unwrap()
}

/// The Government Troops and Police in `space`.
fn cubes(view: &Observation, space: &str) -> (u8, u8) {
    let count = |kind| {
        spot(view, space)
            .pieces
            .iter()
            .filter(|p| p.faction == Government && p.kind == kind)
            .map(|p| p.count)
            .sum()
    };
    (count(Kind::Troops), count(Kind::Police))
}

/// Every Government cube on the map: Muscle neither adds nor removes one.
fn all_cubes(view: &Observation) -> (u8, u8) {
    view.spaces
        .iter()
        .map(|s| cubes(view, &s.id))
        .fold((0, 0), |sum, here| (sum.0 + here.0, sum.1 + here.1))
}

pub(super) fn offered<'a>(view: &'a Observation, action: &str) -> &'a Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| {
            panic!(
                "`{action}` is listed: {:?}",
                view.choices.iter().map(Choice::action).collect::<Vec<_>>()
            )
        })
}

pub(super) fn supported(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

/// The rest of each supported action that starts with `prefix`, in map order.
pub(super) fn choices(view: &Observation, prefix: &str) -> Vec<String> {
    view.choices
        .iter()
        .filter(|c| c.supported)
        .filter_map(|c| c.action().strip_prefix(prefix))
        .map(str::to_owned)
        .collect()
}

pub(super) fn reason<'a>(view: &'a Observation, space: &str) -> &'a str {
    &view
        .space_reasons
        .iter()
        .find(|r| r.space == space)
        .unwrap()
        .reason
}

pub(super) fn on_commit(view: &Observation, action: &str) -> Vec<String> {
    offered(view, action)
        .preview
        .as_ref()
        .unwrap()
        .on_commit
        .iter()
        .map(|item| item.text.clone())
        .collect()
}

pub(super) fn economic_centers(view: &Observation) -> Vec<String> {
    view.spaces
        .iter()
        .filter(|s| s.terrain == Terrain::EconomicCenter)
        .map(|s| s.id.clone())
        .collect()
}

/// The Construct route: after three Passes, 1 Police from each of two spaces goes to
/// Havana. Santiago is then 2 against 2, so Construct cannot pay there; Havana takes 5
/// Resources, the box names Muscle, and card 18 opens with the cubes where they went.
#[test]
fn police_from_two_spaces_protect_havana_before_construct_pays_there() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&["syndicate:construct"]);
    let open = table.view();
    assert!(supported(&open, "profit") && supported(&open, "muscle"));
    assert!(supported(&open, "construct:santiago:place"));
    let total = all_cubes(&open);

    table.play(&["muscle"]);
    let destinations = table.view();
    let mut expected = economic_centers(&destinations);
    assert_eq!(expected.len(), 3);
    expected.extend(["havana", "la-habana", "pinar-del-rio"].map(str::to_owned));
    expected.sort();
    let mut offered_to = choices(&destinations, "muscle:to:");
    offered_to.sort();
    assert_eq!(offered_to, expected);
    assert_eq!(
        reason(&destinations, "santiago"),
        "No open Casino (R 4.5.3)"
    );

    table.play(&["muscle:to:havana"]);
    let origins = table.view();
    // Police only, from any space that has some, and never from Havana itself.
    let mut from = choices(&origins, "muscle:take:");
    from.sort();
    assert_eq!(from, ["camaguey-city:1", "camaguey-city:2", "santiago:1"]);
    assert!(!supported(&origins, "muscle:commit"));

    table.play(&["muscle:take:camaguey-city:1", "muscle:take:santiago:1"]);
    let chosen = table.view();
    assert_eq!(all_cubes(&chosen), total);
    assert_eq!(cubes(&chosen, "havana"), (6, 4));
    let items = on_commit(&chosen, "muscle:commit");
    for item in [
        "Muscle moves 1 Police from Camagüey City (2 → 1)",
        "Muscle moves 1 Police from Santiago de Cuba (1 → 0)",
        "Havana: Government Police 4 → 6",
        "Santiago de Cuba: Government Control → none",
    ] {
        assert!(items.iter().any(|i| i == item), "{item}: {items:?}");
    }
    table.reopens();

    table.play(&["muscle:commit"]);
    let moved = table.view();
    assert_eq!(all_cubes(&moved), total);
    assert_eq!(cubes(&moved, "havana"), (6, 6));
    assert_eq!(cubes(&moved, "camaguey-city"), (1, 1));
    assert_eq!(cubes(&moved, "santiago"), (2, 0));
    assert_eq!(table.control("santiago"), None);
    assert_eq!(moved.resources[3], 15);
    assert_eq!(moved.special_activity.as_deref(), Some("Muscle"));
    table.reopens();
    table.refuse("construct:santiago:place");
    table.refuse("back-to-choice");
    // One Special Activity (R 4.1): neither is offered again.
    table.refuse("muscle");
    table.refuse("profit");

    table.play(&["construct:havana:place"]);
    assert_eq!(table.view().resources[3], 10);
    assert_eq!(
        offered(&table.view(), "end-construct")
            .preview
            .as_ref()
            .and_then(|p| p.records),
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    table.play(&["end-construct"]);
    let settled = table.view();
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    let recorded = settled.eligibility.card_actions.last().unwrap();
    assert_eq!(recorded.faction, Syndicate);
    assert_eq!(
        recorded.kind.special_activity(),
        Some(SpecialActivity::Muscle)
    );
    assert_eq!(
        settled
            .choices
            .iter()
            .map(Choice::action)
            .collect::<Vec<_>>(),
        ["advance-card"]
    );
    table.play(&["advance-card"]);
    let pact = table.view();
    assert_eq!(pact.current_card, 18);
    // Everyone but Syndicate Passed, so 26July, printed first, is 1st Eligible (R 2.3.3, 2.3.7).
    assert_eq!(pact.owner, M26);
    assert_eq!(pact.muscle, None);
    assert_eq!(cubes(&pact, "havana"), (6, 6));
    assert_eq!(cubes(&pact, "santiago"), (2, 0));
    table.reopens();
}

/// A closed Casino is nothing to protect: once Construct has placed one in Camagüey City,
/// Muscle still cannot move Police there (R 4.5.3).
#[test]
fn a_city_with_only_a_closed_casino_is_no_destination() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&[
        "syndicate:construct",
        "construct:camaguey-city:place",
        "muscle",
    ]);
    let view = table.view();
    assert!(!supported(&view, "muscle:to:camaguey-city"));
    assert_eq!(reason(&view, "camaguey-city"), "No open Casino (R 4.5.3)");
    table.refuse("muscle:to:camaguey-city");
}

/// A lone Troop ties La Habana's open Casino, so nobody Controls it and Construct cannot
/// pay there; two Troops give Government Control, so it can (R 1.7, 3.3.5). The same two
/// come from one space here.
#[test]
fn troops_to_la_habana_take_or_break_its_control() {
    for (take, control, payable) in [
        ("muscle:take:las-villas:1", None, false),
        ("muscle:take:las-villas:2", Some(Government), true),
    ] {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&["syndicate:construct"]);
        assert_eq!(table.control("la-habana"), Some(Syndicate));
        table.play(&["muscle", "muscle:to:la-habana"]);
        let mut from = choices(&table.view(), "muscle:take:");
        from.sort();
        // Troops only: Havana's and Las Villas's 2 of more, Camagüey City's single one.
        assert_eq!(
            from,
            [
                "camaguey-city:1",
                "havana:1",
                "havana:2",
                "las-villas:1",
                "las-villas:2",
                "santiago:1",
                "santiago:2"
            ]
        );
        table.play(&[take]);
        let changed = on_commit(&table.view(), "muscle:commit")
            .into_iter()
            .find(|item| item.starts_with("La Habana: Syndicate Control"));
        assert_eq!(
            changed.as_deref(),
            Some(match control {
                None => "La Habana: Syndicate Control → none",
                Some(_) => "La Habana: Syndicate Control → Government Control",
            }),
            "{take}"
        );
        table.play(&["muscle:commit"]);
        assert_eq!(table.control("la-habana"), control, "{take}");
        assert_eq!(
            supported(&table.view(), "construct:la-habana:place"),
            payable,
            "{take}"
        );
        assert!(supported(&table.view(), "construct:havana:place"));
    }
}

/// The Rally route: once Rally has placed a Guerrilla in La Habana, one Troop leaves
/// Syndicate in Control there, 2 against 1. Muscle comes between two paid spaces.
#[test]
fn a_troop_to_la_habana_between_rally_s_spaces_leaves_syndicate_in_control() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&[
        "syndicate:rally",
        "paid-rally:la-habana:place:1",
        "muscle",
        "muscle:to:la-habana",
        "muscle:take:havana:1",
    ]);
    assert!(
        !on_commit(&table.view(), "muscle:commit")
            .iter()
            .any(|item| item.contains("Control")),
    );
    table.play(&["muscle:commit"]);
    assert_eq!(table.cubes("la-habana"), (1, 0));
    assert_eq!(table.control("la-habana"), Some(Syndicate));
    // A space is already paid, so nothing is owed.
    assert!(supported(&table.view(), "paid-rally:finish"));
    table.play(&["paid-rally:havana:place:1", "paid-rally:finish"]);
    let settled = table.view();
    assert_eq!(settled.resources[3], 13);
    assert_eq!(
        settled
            .eligibility
            .card_actions
            .last()
            .unwrap()
            .kind
            .special_activity(),
        Some(SpecialActivity::Muscle)
    );
    table.reopens();
}

/// After its last paid space, Rally's Muscle takes a Troop from each of two spaces to
/// each economic center in turn, which has no Control (R 1.7, 4.5.3).
#[test]
fn troops_go_to_any_economic_center_after_rally_s_paid_space() {
    let centers = economic_centers(&Table::after(&[]).view());
    for center in centers {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&["syndicate:rally", "paid-rally:havana:place:1", "muscle"]);
        table.play(&[
            &format!("muscle:to:{center}"),
            "muscle:take:havana:1",
            "muscle:take:las-villas:1",
        ]);
        table.play(&["muscle:commit"]);
        assert_eq!(table.cubes(&center), (2, 0), "{center}");
        assert_eq!(table.cubes("havana"), (5, 4));
        assert_eq!(table.cubes("las-villas"), (2, 0));
        assert_eq!(table.control(&center), None);
        table.play(&["paid-rally:finish", "advance-card"]);
        assert_eq!(table.cubes(&center), (2, 0));
    }
}

/// Every submission outside the rule, out of turn or at a stale revision is refused and
/// changes neither the match nor its files.
#[test]
fn a_direct_submission_outside_the_rule_changes_nothing() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&["syndicate:construct"]);
    // Before Muscle mode opens.
    for action in ["muscle:to:havana", "muscle:commit", "muscle:leave"] {
        table.refuse(action);
    }
    table.play(&["muscle"]);
    for action in [
        "muscle",                      // already open
        "muscle:to:santiago",          // a City without a Casino
        "muscle:to:las-villas",        // a Province without a Casino
        "muscle:to:nowhere",           // no such space
        "muscle:take:camaguey-city:1", // no destination yet
        "muscle:commit",
        "muscle:change-destination",
        // Construct waits while Muscle mode is open.
        "construct:havana:place",
        "end-construct",
        "transfer",
        "remove",
        "profit",
    ] {
        table.refuse(action);
    }
    table.play(&["muscle:to:havana"]);
    for action in [
        "muscle:commit",               // no cube
        "muscle:take:havana:1",        // the destination itself
        "muscle:take:las-villas:1",    // Troops, but no Police
        "muscle:take:camaguey-city:0", // no cube
        "muscle:take:camaguey-city:3", // more than 2, and more than it has
        "muscle:take:santiago:2",      // more than it has
        "muscle:take:nowhere:1",
        "muscle:take:camaguey-city:x",
        "muscle:drop:camaguey-city", // not selected
        "muscle:to:la-habana",       // the destination is chosen
    ] {
        table.refuse(action);
    }
    table.play(&["muscle:take:camaguey-city:2"]);
    // A third cube, or the selection again.
    assert!(
        table
            .refuse("muscle:take:santiago:1")
            .contains("at most 2 cubes")
    );
    table.refuse("muscle:take:camaguey-city:2");
    // One cube fewer from the same space makes room for the other.
    table.play(&["muscle:take:camaguey-city:1", "muscle:take:santiago:1"]);
    table.refuse("muscle:take:camaguey-city:2");
    let revision = table.view().revision;
    // Another faction, and Syndicate at a stale revision.
    for faction in [M26, Directorio, Government] {
        refused_action(
            &mut table.session,
            &table.path,
            faction,
            revision,
            "muscle:commit",
        );
    }
    refused(
        &mut table.session,
        &table.path,
        Syndicate,
        revision - 1,
        &format!("{}:muscle:commit", revision - 1),
    );
    table.play(&["muscle:drop:santiago"]);
    assert!(supported(&table.view(), "muscle:take:santiago:1"));
    table.play(&["muscle:commit"]);
    assert_eq!(table.cubes("havana"), (6, 5));
}

/// Opening Muscle or Profit and leaving it closes neither (R 4.1), and changing the
/// destination clears the cubes. A relocation partly chosen reopens as it was at each
/// step. Committing one closes the other.
#[test]
fn an_operation_takes_muscle_or_profit_and_leaving_either_closes_neither() {
    for (open, pay, finish) in [
        (
            "syndicate:rally",
            "paid-rally:havana:place:1",
            "paid-rally:finish",
        ),
        (
            "syndicate:construct",
            "construct:havana:place",
            "end-construct",
        ),
    ] {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open]);
        let before = table.view();
        for step in TWO_ORIGINS {
            table.play(&[step]);
            table.reopens();
        }
        table.play(&["muscle:change-destination"]);
        let again = table.view();
        assert_eq!(again.muscle.as_ref().unwrap().destination, None);
        assert_eq!(again.spaces, before.spaces);
        table.play(&["muscle:leave", "profit", "profit:leave"]);
        let left = table.view();
        assert_eq!(left.spaces, before.spaces);
        assert_eq!(left.special_activity, None);
        assert!(supported(&left, "muscle") && supported(&left, "profit"));
        // Nothing has committed, so Back is still open.
        assert!(supported(&left, "back-to-choice"));

        table.play(&[pay, "profit"]);
        let row = choices(&table.view(), "profit:place:havana:")[0].clone();
        table.play(&[&format!("profit:place:havana:{row}"), "profit:commit"]);
        table.refuse("muscle");
        assert_eq!(table.view().muscle, None);
        // The Cash's owner keeps it when Finish asks (#560).
        table.play(&[finish, "keep-cash"]);
        assert_eq!(
            table
                .view()
                .eligibility
                .card_actions
                .last()
                .unwrap()
                .kind
                .special_activity(),
            Some(SpecialActivity::Profit)
        );

        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open, pay]);
        table.play(&TWO_ORIGINS);
        table.play(&["muscle:commit"]);
        table.refuse("profit");
        assert_eq!(table.view().profit, None);
    }
}

/// An early Muscle leaves its Operation a space to pay for (local policy, #558): Finish
/// and Back are refused, the debt survives a reopen, a transfer keeps the cost, and the
/// first paid space ends it.
#[test]
fn an_early_muscle_owes_a_space_until_one_is_paid() {
    for (open, name, cost, pay, finish) in [
        (
            "syndicate:rally",
            "Rally",
            1,
            "paid-rally:havana:place:1",
            "paid-rally:finish",
        ),
        (
            "syndicate:construct",
            "Construct",
            5,
            "construct:havana:place",
            "end-construct",
        ),
    ] {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open]);
        table.play(&TWO_ORIGINS);
        let commit = offered(&table.view(), "muscle:commit").clone();
        assert!(
            commit
                .explanation
                .contains(&format!("{name} must then pay for a space before Finish")),
            "{}",
            commit.explanation
        );
        table.play(&["muscle:commit"]);
        table.reopens();
        let refusal = table.refuse(finish);
        assert!(
            refusal.contains(&format!("Muscle needs {name} in at least one space"))
                && refusal.contains("local policy, #558"),
            "{refusal}"
        );
        table.refuse("back-to-choice");
        table.play(&["transfer"]);
        let terms = |view: &Observation| {
            let t = view
                .transfer_terms
                .iter()
                .find(|t| t.giver == Syndicate && t.recipient == Government)
                .unwrap();
            (t.balance, t.reserved, t.limit)
        };
        assert_eq!(terms(&table.view()), (15, cost, 15 - cost));
        assert!(
            table.refuse("give:0:15").contains(&format!(
                "Muscle is committed, so {name} must still pay for a space"
            )),
            "{name}"
        );
        table.play(&["back", pay, "transfer"]);
        assert_eq!(terms(&table.view()), (15 - cost, 0, 15 - cost));
        table.play(&["back", finish]);
    }
}

/// Before the first paid space Muscle needs the Operation's cost: 1 Resource with Rally
/// and 5 with Construct. The refusal names the transfer that would help (local policy,
/// #558), and funding it makes Muscle available.
#[test]
fn an_early_muscle_is_refused_without_the_operation_s_cost() {
    for (open, give, held, ask) in [
        ("syndicate:rally", "give:0:15", 0, "ask:0:1"),
        ("syndicate:construct", "give:0:11", 4, "ask:0:1"),
    ] {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open, "transfer", give]);
        let short = table.view();
        assert_eq!(short.resources[3], held);
        let muscle = offered(&short, "muscle");
        assert!(!muscle.supported);
        assert_eq!(muscle.remedies, ["Request a Resource transfer"]);
        assert!(muscle.explanation.contains("local policy, #558"));
        table.refuse("muscle");
        // Performing the remedy makes Muscle available.
        table.play(&["transfer", ask, "authorize:1"]);
        assert_eq!(table.view().resources[3], held + 1);
        assert!(supported(&table.view(), "muscle"), "{open}");
    }
}

/// Every role after the 1st Eligible's Event takes Muscle in the Operation + Special
/// Activity box, whichever text it executed (R 2.3.4).
#[test]
fn muscle_accompanies_either_operation_after_each_event_text() {
    const SHADED: [&str; 4] = [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:pass",
    ];
    const UNSHADED: [&str; 5] = [
        "event:unshaded",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:place:4",
        "directorio:pass",
        "government:pass",
    ];
    for route in [&SHADED[..], &UNSHADED[..]] {
        for (open, pay, finish) in [
            (
                "syndicate:rally",
                "paid-rally:havana:place:1",
                "paid-rally:finish",
            ),
            (
                "syndicate:construct",
                "construct:havana:place",
                "end-construct",
            ),
        ] {
            let mut table = Table::after(route);
            table.play(&[open, pay]);
            table.play(&TWO_ORIGINS);
            table.play(&["muscle:commit"]);
            // Finish's explanation names the Muscle it records.
            let paid = table.view();
            let last = offered(&paid, finish);
            assert!(last.supported);
            assert!(
                last.explanation.contains("Muscle")
                    && !last.explanation.contains("without a Special Activity"),
                "{}",
                last.explanation
            );
            table.play(&[finish]);
            let settled = table.view();
            assert_eq!(
                settled.eligibility.syndicate_box,
                Some(SequenceBox::OperationWithSpecialActivity)
            );
            assert_eq!(
                settled
                    .eligibility
                    .card_actions
                    .last()
                    .unwrap()
                    .kind
                    .special_activity(),
                Some(SpecialActivity::Muscle)
            );
            assert_eq!(cubes(&settled, "havana"), (6, 6));
        }
    }
}

/// The Edition of Syndicate's action reports Muscle where it happened, between the paid
/// spaces, with each origin, its quantity and the destination.
#[test]
fn an_edition_reports_muscle_between_the_spaces_it_came_between() {
    use cuba_libre_unfolded::editions::Editions;
    let mut table = Table::after(&[]);
    let mut editions = Editions::from(&table.view());
    for action in THREE_PASSES
        .into_iter()
        .chain(["syndicate:construct", "construct:havana:place"])
        .chain(TWO_ORIGINS)
        .chain([
            "muscle:commit",
            "construct:las-villas:place",
            "end-construct",
        ])
    {
        let owner = offered(&table.view(), action).owner;
        table.play(&[action]);
        editions.decided(
            &table.view(),
            owner,
            |revision| table.session.reports_since(revision),
            [true, false, false, false],
        );
    }
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    let edition = editions
        .latest_first()
        .find(|e| e.report.faction == Syndicate)
        .expect("an Edition of Syndicate's action");
    let articles = &edition.report.articles;
    let titles: Vec<_> = articles.iter().map(|a| a.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Construct in Havana", "Muscle", "Construct in Las Villas"]
    );
    assert_eq!(
        articles[1].lines,
        [
            "Syndicate moved 1 Police from Camagüey City to Havana: Camagüey City 2 → 1.",
            "Syndicate moved 1 Police from Santiago de Cuba to Havana: Santiago de Cuba 1 → 0.",
            "Havana: Government Police 4 → 6.",
        ]
    );
}

/// After the 1st Eligible's Operation, with or without its Special Activity, Syndicate's
/// Limited Rally and Limited Construct take no Special Activity (R 2.3.5).
#[test]
fn limited_rally_and_limited_construct_refuse_muscle() {
    const TERROR: [&str; 8] = [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ];
    const KIDNAP: [&str; 7] = [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ];
    for route in [&TERROR[..], &KIDNAP[..]] {
        for (open, pay) in [
            ("syndicate:limited-rally", "paid-rally:havana:place:1"),
            ("syndicate:limited-operation", "construct:havana:place"),
        ] {
            let mut table = Table::after(route);
            table.play(&[open]);
            for paid in [false, true] {
                if paid {
                    table.play(&[pay]);
                }
                let view = table.view();
                assert_eq!(view.muscle, None);
                for id in ["muscle", "profit"] {
                    let row = offered(&view, id);
                    assert!(!row.supported);
                    assert_eq!(
                        row.explanation,
                        "A Limited Operation takes no Special Activity."
                    );
                    table.refuse(id);
                }
                table.refuse("muscle:to:havana");
            }
        }
    }
}

/// At card 17's action choice, Profit and Muscle each name Rally or Construct as their
/// remedy, and choosing either makes both available. One Construct row offers them.
#[test]
fn the_action_choice_names_the_operations_that_open_profit_and_muscle() {
    let mut table = Table::after(&THREE_PASSES);
    let menu = table.view();
    assert!(
        !menu
            .choices
            .iter()
            .any(|c| c.action() == "syndicate:construct-profit")
    );
    table.refuse("syndicate:construct-profit");
    for id in ["syndicate:profit", "syndicate:muscle"] {
        let row = offered(&table.view(), id).clone();
        assert!(!row.supported);
        assert_eq!(row.remedies, ["Choose Rally or Construct"]);
        assert!(
            !row.explanation.contains("inspection only"),
            "{}",
            row.explanation
        );
        table.refuse(id);
    }
    for open in ["syndicate:rally", "syndicate:construct"] {
        table.play(&[open]);
        assert!(supported(&table.view(), "profit") && supported(&table.view(), "muscle"));
        table.play(&["back-to-choice"]);
    }
}

/// A format-46 save, from before Muscle, is refused by name.
#[test]
fn a_format_46_save_is_refused_and_both_files_stay() {
    Table::after(&THREE_PASSES).refuses_as_format("46");
}
