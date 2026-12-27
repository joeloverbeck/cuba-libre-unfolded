//! What each faction may do on any card, read from its role and what was done before it
//! (R 2.3.2 to 2.3.7), from the printed standard set-up (#790). Expected results are worked
//! by hand from the Living Rules, the printed cards and the printed board, never taken from
//! the game's own output.
use super::{
    random_play::Match,
    shuffled_deck::{dealt, order, pass},
};
use cuba_libre_unfolded::{Faction, Kind, SequenceBox, State};

/// How many of a faction's pieces of this kind and state stand in a space.
fn count(played: &Match, space: &str, piece: (Faction, Kind, State)) -> u8 {
    let space = played.now().spaces.iter().find(|s| s.id == space).unwrap();
    let alike = space
        .pieces
        .iter()
        .filter(|group| (group.faction, group.kind, group.state) == piece);
    alike.map(|group| group.count).sum()
}

fn box_of(played: &Match, faction: Faction) -> Option<&'static str> {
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
fn open(played: &Match, action: &str) -> bool {
    let choices = &played.now().choices;
    choices.iter().any(|c| c.action() == action && c.supported)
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
    assert!(!open(&played, "infiltrate"), "none in a Limited Operation");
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
