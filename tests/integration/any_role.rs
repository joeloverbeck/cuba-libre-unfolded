//! What each faction may do on any card, read from its role and what was done before it
//! (R 2.3.2 to 2.3.7), from the printed standard set-up (#790). Expected results are worked
//! by hand from the Living Rules, the printed cards and the printed board, never taken from
//! the game's own output.
use super::{
    explore,
    random_play::Match,
    reports::assert_report,
    shuffled_deck::{deal, dealt, events, order, pass},
};
use cuba_libre_unfolded::{Choice, Faction, Kind, Refusal, SequenceBox, Start, State};
use std::collections::BTreeSet;

/// How many of a faction's pieces of this kind and state stand in a space.
pub(super) fn count(played: &Match, space: &str, piece: (Faction, Kind, State)) -> u8 {
    let space = played.now().spaces.iter().find(|s| s.id == space).unwrap();
    let alike = space
        .pieces
        .iter()
        .filter(|group| (group.faction, group.kind, group.state) == piece);
    alike.map(|group| group.count).sum()
}

pub(super) fn box_of(played: &Match, faction: Faction) -> Option<&'static str> {
    let eligibility = &played.now().eligibility;
    let recorded = match faction {
        Faction::Government => eligibility.government_box,
        Faction::M26 => eligibility.m26_box,
        Faction::Directorio => eligibility.directorio_box,
        Faction::Syndicate => eligibility.syndicate_box,
    };
    recorded.map(SequenceBox::name)
}

/// Whether `action` is offered now, and may be taken.
pub(super) fn open(played: &Match, action: &str) -> bool {
    let choices = &played.now().choices;
    choices.iter().any(|c| c.action() == action && c.supported)
}

pub(super) fn offered<'a>(played: &'a Match, action: &str) -> &'a Choice {
    let mut choices = played.now().choices.iter();
    choices.find(|c| c.action() == action).unwrap()
}

/// The spec's hard first slice (#785, `FID-2`): four cards that nobody prepared, on which
/// each faction acts first once with a Special Activity of its own.
#[test]
fn four_unprepared_cards_cross_roles_boxes_actions_and_eligibility() {
    use Faction::*;
    use Kind::*;
    use State::*;
    // Rolando Masferrer (G D M S), Ambassador Smith (S G D M), Operation Fisherman (M G D S)
    // and Rodríguez Loeches (D G M S).
    let mut played = dealt(&[5, 40, 14, 26, 1]);
    assert_eq!(played.now().owner, Government);

    // Government Sweeps La Habana with 3 Troops from Havana for 2 Resources (US Alliance
    // Firm): 3 cubes Activate its 1 Guerrilla (R 3.2.3), which an Air Strike removes (4.2.2).
    played.play(&[
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:commit",
        "sweep:activate:la-habana:m26=1",
        "air-strike",
        "air-strike:strike:la-habana:26july:guerrilla",
        "sweep:finish",
    ]);
    assert_eq!(played.now().resources, [13, 10, 5, 15]);
    assert_eq!(count(&played, "la-habana", (M26, Guerrilla, Active)), 0);
    assert_eq!(
        count(&played, "la-habana", (Government, Troops, Ordinary)),
        3
    );
    assert_eq!(count(&played, "havana", (Government, Troops, Ordinary)), 3);
    assert_eq!(
        box_of(&played, Government),
        Some("Operation + Special Activity")
    );

    // Directorio, next in the printed order, may Pass, take a Limited Operation or the Event,
    // whose text is not built. Its Pass hands that offer to 26July (R 2.3.3, 2.3.4).
    let offer = ["Pass", "Limited Operation", "Event"];
    let next = |played: &Match| {
        let next = played.now().next.clone().unwrap();
        (next.faction, next.role, next.options)
    };
    let (faction, role, options) = next(&played);
    assert_eq!((faction, role.as_str()), (Directorio, "2nd Eligible"));
    assert_eq!(options, offer);
    played.play(&["directorio:pass"]);
    let (faction, role, options) = next(&played);
    assert_eq!((faction, role.as_str()), (M26, "2nd Eligible"));
    assert_eq!(options, offer);

    // 26July answers with a Limited Rally in Sierra Maestra: up to twice its 1 Base plus
    // twice Population 1 is 4 Guerrillas, for 1 Resource (R 2.3.5, 3.3.1).
    played.play(&["rally", "paid-rally:sierra-maestra:place:4"]);
    let infiltrate = offered(&played, "infiltrate");
    assert!(!infiltrate.supported && infiltrate.rule.contains("R 2.3.5"));
    assert!(
        !open(&played, "paid-rally:oriente:place:1"),
        "in just 1 space"
    );
    played.play(&["paid-rally:finish"]);
    assert_eq!(played.now().resources, [13, 9, 6, 15]);
    assert_eq!(
        count(&played, "sierra-maestra", (M26, Guerrilla, Underground)),
        6
    );
    // The board's "2nd Faction LimOp or Event" box, beside "1st Faction Op With Special
    // Activity".
    assert_eq!(box_of(&played, M26), Some("Limited Operation or Event"));
    assert_report(
        &played,
        &played.last(),
        "[M26 PaidRally, card 5 Rolando Masferrer, 2nd Eligible, recorded Limited Operation or Event, complete]
        [Sierra Maestra]
        26July executes Rally in Sierra Maestra
        26July Rallies in Sierra Maestra: 4 Underground Guerrillas are placed from Available Forces. 26July pays 1 Resource, 10 → 9.
        | Government | 13 | 16 | -2 |
        | M26 | 10 → 9 | 7 | -8 |
        | Directorio | 6 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |
        Available Forces: 26July Guerrillas: 12 → 8.
        Eligibility: 26July is in the Limited Operation or Event box. Card 40: Directorio and Syndicate Eligible, Government and 26July Ineligible.",
    );
    // Both executed, so both are Ineligible for the next card (R 2.3.7).
    assert_eq!(played.now().eligible, [false, false, true, true]);

    // Ambassador Smith: Syndicate, then Directorio, since the two between are Ineligible.
    played.play(&["advance-card"]);
    assert_eq!(played.now().owner, Syndicate);
    assert_eq!(played.now().eligibility.second, Some(Directorio));
    // Its Rally places 1 Guerrilla in Havana for 1 Resource, and its Bribe removes 2 of the 3
    // Troops in Las Villas for 3 (R 3.3.1, 4.5.4).
    played.play(&[
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "bribe",
        "bribe:remove:las-villas:troops",
        "bribe:remove:las-villas:troops",
        "bribe:commit",
        "paid-rally:finish",
    ]);
    assert_eq!(played.now().resources, [13, 9, 6, 11]);
    assert_eq!(
        count(&played, "havana", (Syndicate, Guerrilla, Underground)),
        1
    );
    assert_eq!(
        count(&played, "las-villas", (Government, Troops, Ordinary)),
        1
    );
    assert_eq!(
        box_of(&played, Syndicate),
        Some("Operation + Special Activity")
    );
    // Directorio's Limited March into La Habana, a Province with Support: its 1 Guerrilla and
    // the 3 cubes there exceed 3, so it turns Active (R 3.3.2).
    played.play(&[
        "directorio:march",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:quantity:0:1",
        "march:group:1:0",
        "march:finish",
    ]);
    assert_eq!(played.now().resources, [13, 9, 5, 11]);
    assert_eq!(
        count(&played, "la-habana", (Directorio, Guerrilla, Active)),
        1
    );
    assert_eq!(
        count(&played, "havana", (Directorio, Guerrilla, Underground)),
        1
    );
    assert_eq!(
        box_of(&played, Directorio),
        Some("Limited Operation or Event")
    );
    assert_eq!(played.now().eligible, [true, true, false, false]);

    // Operation Fisherman: 26July Rallies in Oriente for 1 Resource, and replaces 1 Police in
    // Santiago, which has no Support and an Underground Guerrilla (R 4.3.1).
    played.play(&[
        "advance-card",
        "rally",
        "paid-rally:oriente:place:1",
        "infiltrate",
        "infiltrate:santiago:replace",
        "paid-rally:finish",
    ]);
    assert_eq!(played.now().resources, [13, 8, 5, 11]);
    assert_eq!(
        count(&played, "santiago", (Government, Police, Ordinary)),
        1
    );
    assert_eq!(count(&played, "santiago", (M26, Guerrilla, Underground)), 2);
    assert_eq!(box_of(&played, M26), Some("Operation + Special Activity"));
    // Government's Limited Garrison: 2 Police from two Cities end in one economic center, for
    // 2 Resources in all (R 2.3.5, 3.2.2). It has no Guerrilla to Activate or Assault.
    played.play(&["government:garrison"]);
    for origin in ["havana", "camaguey-city"] {
        played.play(&[
            &format!("garrison:origin:{origin}"),
            "garrison:destination:ec-las-villas-camaguey",
            "garrison:quantity:police:add",
            "garrison:plan-move",
        ]);
    }
    played.play(&["garrison:commit-moves", "garrison:finish"]);
    assert_eq!(played.now().resources, [11, 8, 5, 11]);
    let center = "ec-las-villas-camaguey";
    assert_eq!(count(&played, center, (Government, Police, Ordinary)), 2);
    assert_eq!(
        box_of(&played, Government),
        Some("Limited Operation or Event")
    );
    assert_eq!(played.now().eligible, [false, false, true, true]);

    // Rodríguez Loeches: Directorio Rallies in Camagüey Province for 1 Resource and Subverts
    // it, which adds its Population 1 and sets it to Neutral (R 4.4.1).
    played.play(&[
        "advance-card",
        "directorio:rally",
        "paid-rally:camaguey-province:place:1",
        "subvert",
        "subvert:camaguey-province",
        "paid-rally:finish",
    ]);
    assert_eq!(played.now().resources, [11, 8, 5, 11]);
    let province = &played.now().spaces;
    let province = province.iter().find(|s| s.id == "camaguey-province");
    assert_eq!(province.unwrap().support, 0);
    // Syndicate Passes, and no Eligible faction follows it.
    played.play(&["syndicate:pass"]);
    assert_eq!(played.now().resources, [11, 8, 5, 12]);
    assert_eq!(played.now().eligible, [true, true, false, true]);

    // Armored Cars (G M D S): Directorio alone sits out.
    played.play(&["advance-card"]);
    for faction in order(1).into_iter().filter(|f| *f != Directorio) {
        assert_eq!(played.now().owner, faction);
        played.play(&[pass(faction)]);
    }
    assert!(played.now().ended);
}

/// Each faction's Operations: those of this build, as 1st Eligible or after the Event and as a
/// Limited Operation, then those that wait for later tickets of #785 (R 3.2, 3.3).
fn operations(faction: Faction, limited: bool) -> [Vec<&'static str>; 2] {
    match (faction, limited) {
        (Faction::Government, _) => [
            vec![
                "government:train",
                "government:garrison",
                "government:sweep",
                "government:assault",
            ],
            vec![],
        ],
        (Faction::M26, _) => [vec!["rally", "march", "attack", "terror"], vec![]],
        (Faction::Directorio, false) => [
            vec![
                "directorio:rally",
                "directorio:march",
                "directorio:attack",
                "directorio:terror",
            ],
            vec![],
        ],
        (Faction::Directorio, true) => [
            vec![
                "directorio:limited-operation",
                "directorio:march",
                "directorio:attack",
                "directorio:terror",
            ],
            vec![],
        ],
        (Faction::Syndicate, false) => [
            vec!["syndicate:rally", "syndicate:construct"],
            vec!["syndicate:march", "syndicate:terror"],
        ],
        (Faction::Syndicate, true) => [
            vec!["syndicate:limited-rally", "syndicate:limited-operation"],
            vec!["syndicate:march", "syndicate:terror"],
        ],
    }
}

/// The menu holds what `faction` may do as R 2.3.4 leaves it: a Pass, the Event if `event`, and
/// its Operations. What this build does not play is refused as not built.
fn assert_menu(played: &Match, faction: Faction, limited: bool, event: bool) {
    let seen = played.now();
    let at = format!("{:?} on card {}", played.decisions, seen.current_card);
    assert_eq!(seen.owner, faction, "{at}");
    let of = |keep: &dyn Fn(&&Choice) -> bool| -> BTreeSet<&str> {
        // An owner may hand over its Cash at any decision (R 4.5.2): that is no action of the turn.
        let action = |c: &&Choice| !c.action().starts_with("cash-transfer:");
        let own = (seen.choices.iter())
            .filter(|c| c.owner == faction)
            .filter(action);
        own.filter(keep).map(Choice::action).collect()
    };
    let [built, unbuilt] = operations(faction, limited);
    let mut expected = BTreeSet::from([pass(faction)]);
    expected.extend(&built);
    if event {
        // The Events that this build plays: both texts of 17 and 21, the one of 19, and the
        // shaded one of 20.
        expected.extend(match seen.current_card {
            17 | 21 => &["event:unshaded", "event:shaded"][..],
            19 => &["event"],
            20 => &["event:shaded"],
            _ => &[],
        });
    }
    assert_eq!(of(&|c| c.supported), expected, "{at}");
    // Kidnap waits for the Terror that it accompanies.
    let activities: &[&str] = match faction {
        Faction::M26 if !limited => &["terror:kidnap"],
        _ => &[],
    };
    let refused: BTreeSet<&str> = of(&|c| c.refusal == Some(Refusal::NotBuilt))
        .into_iter()
        .filter(|action| !action.contains("event"))
        .collect();
    let unbuilt = unbuilt.iter().chain(activities).copied();
    assert_eq!(refused, unbuilt.collect(), "{at}");
    // An Event that is not built keeps its rows, refused.
    let has_event = seen.choices.iter().any(|c| c.action().starts_with("event"));
    assert_eq!(has_event, event, "{at}");
    // A Limited Operation has no Special Activity (R 2.3.5).
    if limited {
        assert!(seen.choices.iter().all(|c| c.accompanies.is_none()), "{at}");
    }
}

/// An Operation of `faction` in the standard set-up, and a Special Activity for it. The Finish
/// comes last.
fn operation(faction: Faction) -> [Vec<&'static str>; 3] {
    match faction {
        // Troops sweep nothing: the space is paid for, and holds no enemy to Activate.
        Faction::Government => [
            vec![
                "government:sweep",
                "sweep:dest:add:las-villas",
                "sweep:commit",
            ],
            vec![
                "air-strike",
                "air-strike:strike:sierra-maestra:26july:guerrilla",
            ],
            vec!["sweep:finish"],
        ],
        Faction::M26 => [
            vec!["rally", "paid-rally:oriente:place:1"],
            vec!["infiltrate", "infiltrate:santiago:replace"],
            vec!["paid-rally:finish"],
        ],
        Faction::Directorio => [
            vec!["directorio:rally", "paid-rally:camaguey-province:place:1"],
            vec!["subvert", "subvert:camaguey-province"],
            vec!["paid-rally:finish"],
        ],
        Faction::Syndicate => [
            vec!["syndicate:rally", "paid-rally:havana:place:1"],
            vec![
                "bribe",
                "bribe:remove:las-villas:troops",
                "bribe:remove:las-villas:troops",
                "bribe:commit",
            ],
            vec!["paid-rally:finish"],
        ],
    }
}

/// On every card any faction can be 1st or 2nd Eligible, as the printed order and the Passes
/// before it make it (R 2.3.2, 2.3.3). What it may do comes from that role and from what the
/// 1st Eligible did (R 2.3.4), and a faction that replaces one that Passed gets the same.
#[test]
fn every_card_offers_each_faction_what_its_role_and_the_action_before_it_leave() {
    let cards: Vec<u8> = events().collect();
    explore::parallel(&cards, |_, &card| {
        let order = order(card);
        for passed in 0..4 {
            let mut first = dealt(&[card, if card == 1 { 2 } else { 1 }]);
            for faction in &order[..passed] {
                assert_menu(&first, *faction, false, true);
                first.play(&[pass(*faction)]);
            }
            let executor = order[passed];
            assert_menu(&first, executor, false, true);
            let mut leads = vec![];
            let [operation, activity, finish] = operation(executor);
            leads.push((true, false, [&operation[..], &finish].concat()));
            // Sierra Maestra has no Active Guerrilla for Government's Air Strike.
            if executor != Faction::Government {
                let whole = [&operation[..], &activity, &finish].concat();
                leads.push((true, true, whole));
            }
            // After the Event, any Operation, and no Event.
            match card {
                17 => leads.push((false, false, vec!["event:shaded", "resolve-shaded"])),
                19 => leads.push((
                    false,
                    false,
                    [&["event"][..], &["manifesto:decline"; 4]].concat(),
                )),
                // Havana and Sierra Maestra have the most Guerrillas, 2 each.
                20 => leads.push((
                    false,
                    false,
                    vec![
                        "event:shaded",
                        "the-twelve:remove:havana:directorio-underground-1",
                    ],
                )),
                21 => {
                    leads.push((
                        false,
                        false,
                        vec!["event:unshaded", "fangio:shift:camaguey-city"],
                    ));
                    // Two of the three spaces with a Casino hold a Guerrilla or cube.
                    leads.push((
                        false,
                        false,
                        vec![
                            "event:shaded",
                            "fangio:shaded:cash:havana:government:police",
                            "fangio:shaded:cash:la-habana:26july:underground",
                            "fangio:shaded:commit",
                        ],
                    ));
                }
                _ => {}
            }
            for (limited, event, lead) in leads {
                let mut second = first.clone();
                second.play(&lead);
                for faction in &order[passed + 1..] {
                    assert_menu(&second, *faction, limited, event);
                    let role = &second.now().next.as_ref().unwrap().role;
                    assert_eq!(role, "2nd Eligible");
                    second.play(&[pass(*faction)]);
                }
                assert!(second.now().eligibility.next_card.is_some(), "{lead:?}");
            }
        }
    });
}

/// The box that each 2nd Eligible action takes is the one beside the 1st Eligible's on the
/// printed board, whoever acts: "2nd Faction LimOp" beside "Op Only", "2nd Faction LimOp or
/// Event" beside "Op With Special Activity", and "2nd Faction Op, May add Special Activity"
/// beside "Event" (R 2.3.4).
#[test]
fn a_2nd_eligible_action_goes_in_the_box_beside_the_1st_eligible_s() {
    let start = |first: Faction, second: Faction| Start {
        // The two act on *Alberto Bayo* alone: the others are Ineligible.
        eligible: std::array::from_fn(|i| [first, second].map(Faction::index).contains(&i)),
        ..deal(&[17, 1])
    };
    let printed = order(17);
    for (i, &first) in printed.iter().enumerate() {
        for &second in &printed[i + 1..] {
            let mut event_first = Match::at(start(first, second).game().unwrap());
            event_first.play(&["event:shaded", "resolve-shaded"]);
            assert_eq!(box_of(&event_first, first), Some("Event"));
            let [operation, activity, finish] = operation(second);
            let mut plain = event_first.clone();
            plain.play(&[&operation[..], &finish].concat());
            assert_eq!(box_of(&plain, second), Some("Operation after the Event"));
            if second != Faction::Government {
                let mut whole = event_first.clone();
                whole.play(&[&operation[..], &activity, &finish].concat());
                assert_eq!(box_of(&whole, second), Some("Operation after the Event"));
            }

            // 26July's Infiltrate and Directorio's Subvert open the Event to the 2nd Eligible.
            // Government's Air Strike has no Active Guerrilla to remove in this position.
            if first != Faction::Government {
                let [operation, activity, finish] = self::operation(first);
                let mut after = Match::at(start(first, second).game().unwrap());
                after.play(&[&operation[..], &activity, &finish].concat());
                assert_eq!(box_of(&after, first), Some("Operation + Special Activity"));
                after.play(&["event:shaded", "resolve-shaded"]);
                assert_eq!(box_of(&after, second), Some("Limited Operation or Event"));
            }
        }
    }
}

/// R 1.5.1: Resources move between factions only while one of them executes an Operation,
/// Special Activity or Event, and that one opens the transfer (local policy, "Who opens a
/// Resource transfer").
#[test]
fn only_the_executing_faction_opens_a_transfer_on_any_card() {
    let mut openers = [false; 4];
    for game in explore::shuffled() {
        let seen = game.observe();
        for choice in &seen.choices {
            if !matches!(choice.action(), "transfer" | "executor:transfer") {
                continue;
            }
            let executors = [seen.executing, seen.also_executing];
            assert!(
                executors.contains(&Some(choice.owner)),
                "{:?} on card {}: {}",
                choice.owner,
                seen.current_card,
                seen.operation
            );
            openers[choice.owner.index()] = true;
        }
    }
    assert_eq!(openers, [true; 4], "each faction opened one somewhere");
}

/// Cash moves with its piece (R 4.5.2), which this build's March does not play yet. So a March
/// of both Directorio Guerrillas in Havana is refused, with that reason, on a card where
/// Syndicate's Profit gave one of them Cash a moment before. Once Directorio hands the Cash to
/// a Police cube there, the same March is open.
#[test]
fn an_action_that_cash_blocks_is_refused_with_that_reason_on_an_unprepared_card() {
    // Anastasia prints Syndicate, Directorio, Government, 26July.
    let mut played = dealt(&[45, 1]);
    played.play(&[
        "syndicate:construct",
        "profit",
        "profit:place:havana:directorio:underground",
        "profit:commit",
        "construct:havana:place",
        "end-construct",
        "keep-cash",
        "directorio:march",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0",
    ]);
    let finish = offered(&played, "march:finish");
    assert!(!finish.supported);
    assert!(
        finish.explanation.contains("holds Cash, and this build")
            && finish.explanation.contains("R 4.5.2"),
        "{}",
        finish.explanation
    );
    assert_eq!(finish.remedies, ["Directorio transfers its Cash there"]);
    played.play(&[
        "cash-transfer:havana:directorio:underground:1:to:government:police",
        "march:finish",
    ]);
    let there = (Faction::Directorio, Kind::Guerrilla, State::Underground);
    assert_eq!(count(&played, "havana", there), 0);
    assert_eq!(count(&played, "la-habana", there), 2);
}

/// R 4.5.2: "The owner may transfer the Cash to another Guerrilla or cube in the same space at
/// any time". So at every decision of a card, whichever faction takes it, each owner is offered
/// each other group of cubes or Guerrillas beside its holder, and nobody else's Cash. Within a
/// group only a piece that holds Cash itself makes a difference, since the others are alike.
#[test]
fn an_owner_may_hand_over_its_cash_at_every_decision_on_any_card() {
    let group = |faction: Faction, kind: Kind, state: State| {
        let group = match (kind, state) {
            (Kind::Troops, _) => "troops",
            (Kind::Police, _) => "police",
            (Kind::Guerrilla, State::Underground) => "underground",
            (Kind::Guerrilla, State::Active) => "active",
            _ => return None,
        };
        Some(format!("{}:{group}", faction.slug()))
    };
    let mut cards = BTreeSet::new();
    for game in explore::shuffled() {
        let view = game.observe();
        if view.spaces.iter().all(|space| space.cash.is_empty()) {
            continue;
        }
        let mut expected = BTreeSet::new();
        let mut choices = view.choices.iter().filter(|c| c.supported);
        let open = choices.any(|c| c.action() != "advance-card");
        for space in view.spaces.iter().filter(|_| open) {
            let to = |holder: &str| -> Vec<String> {
                let held = space.cash.iter();
                let held = held.filter_map(|p| group(p.faction, p.kind, p.state));
                let several = held.filter(|held| held == holder).count() > 1;
                let groups = space.pieces.iter();
                let groups = groups.filter_map(|p| group(p.faction, p.kind, p.state));
                groups.filter(|to| to != holder || several).collect()
            };
            for held in &space.cash {
                if view.cash_ask.is_some_and(|asked| asked != held.faction) {
                    continue;
                }
                let from = group(held.faction, held.kind, held.state).unwrap();
                for to in to(&from) {
                    expected.insert((held.faction.name(), space.id.clone(), from.clone(), to));
                }
            }
        }
        let offered: BTreeSet<_> = (view.choices.iter())
            .filter(|c| c.supported)
            .filter_map(|c| {
                let (from, to) = c
                    .action()
                    .strip_prefix("cash-transfer:")?
                    .split_once(":to:")?;
                let mut parts = from.split(':');
                let mut next = || parts.next().unwrap();
                let (space, faction, piece) = (next(), next(), next());
                let from = format!("{faction}:{piece}");
                // A piece that holds Cash already is named with how much.
                let to = to.split(':').take(2).collect::<Vec<_>>().join(":");
                Some((c.owner.name(), space.to_owned(), from, to))
            })
            .collect();
        assert_eq!(
            offered, expected,
            "card {}: {}",
            view.current_card, view.operation
        );
        if !offered.is_empty() {
            cards.insert(view.current_card);
        }
    }
    assert!(cards.len() > 10, "{cards:?}");
}
