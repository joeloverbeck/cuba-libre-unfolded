//! Where a game starts, and whether the rules allow it (ADR 0003, amendment of 2026-12-26).
//!
//! A start is the table as a card opens, before any faction has acted on it. It has no room
//! for an Operation, Event or question in progress, so a save cannot claim to start inside
//! one: play reaches those by decisions. What follows from the rest is not recorded either,
//! such as the Available Forces, which are the chart's pieces less those on the map.
use super::{
    cards::DECK_CARDS,
    cash::cash_breaches,
    results::{piece_name, pieces},
    *,
};

/// A game's starting position, deck included: what a save records and replays from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// The random state the game starts with. Every roll follows from it.
    pub random: u64,
    /// The cards played before the current one, in play order.
    pub played: Vec<u8>,
    pub current_card: u8,
    /// The draw deck from its top: the preview, then the face-down cards.
    pub draw_deck: Vec<u8>,
    /// The Eligibility the current card opens with, indexed like `Faction::ALL`.
    pub eligible: [bool; 4],
    /// Indexed like `Faction::ALL`.
    pub resources: [u8; 4],
    pub alliance: UsAlliance,
    /// On the track from 0 to 49 (R 1.8).
    pub aid: u8,
    /// The map's 13 spaces, in the map's order, as each stands.
    pub spaces: Vec<Space>,
}

/// The cards after card 17 in the prepared test position. Cards 20 and 21 are among them, which no
/// shuffled deck holds, so no deal can look like it.
const PREPARED_LINE: [u8; 6] = [18, 19, 20, 21, 22, 23];

impl Start {
    /// The printed standard set-up (Standard Deployment, p. 20) with the deck of this build
    /// shuffled from `seed`. The first card dealt opens the game, and the shuffle leaves the
    /// random state the game starts with.
    ///
    /// The deck holds the 46 Events whose play turns onto any other. Cards 20 and 21 still run
    /// on older code and stay out until #793, and the four Propaganda cards until their rounds
    /// are played.
    pub fn standard(seed: u64) -> Self {
        let mut random = SeededRandom::new(seed);
        let mut deck: Vec<u8> = (1..=EVENT_CARDS).filter(|&card| turns(card)).collect();
        random.shuffle(&mut deck);
        let current_card = deck.remove(0);
        Self {
            random: random.state(),
            played: vec![],
            current_card,
            draw_deck: deck,
            eligible: [true; 4],
            resources: [15, 10, 5, 15],
            alliance: UsAlliance::Firm,
            aid: 15,
            spaces: standard_map(),
        }
    }

    /// The prepared test position on card 17, with the random state `random`; the app opens a
    /// new match with [`Self::standard`]. The 26July forces have moved
    /// since the standard set-up, and Santiago has lost a Police.
    pub fn prepared(random: u64) -> Self {
        use Faction::*;
        use Kind::*;
        let mut spaces = standard_map();
        for space in &mut spaces {
            space.pieces = match space.id.as_str() {
                "santiago" => vec![
                    group(Government, Troops, 2),
                    group(Government, Police, 1),
                    group(M26, Guerrilla, 2),
                ],
                "la-habana" => vec![group(Syndicate, Casino, 1)],
                "oriente" => vec![group(M26, Guerrilla, 1)],
                "sierra-maestra" => vec![group(M26, Base, 1)],
                _ => continue,
            };
        }
        let mut draw_deck: Vec<u8> = (18..=24).collect();
        draw_deck.push(50);
        draw_deck.extend(25..=36);
        draw_deck.push(51);
        draw_deck.extend(37..=48);
        draw_deck.push(52);
        let mut played: Vec<u8> = (1..=12).collect();
        played.push(49);
        played.extend(13..=16);
        Self {
            random,
            played,
            current_card: 17,
            draw_deck,
            eligible: [true; 4],
            resources: [6, 0, 5, 15],
            alliance: UsAlliance::Firm,
            aid: 15,
            spaces,
        }
    }

    /// The game at this start, at revision 0, or a text of what the rules do not allow in it
    /// (`breaches`).
    pub fn game(&self) -> Result<Game, String> {
        let breaches = self.breaches();
        if !breaches.is_empty() {
            return Err(breaches.join(" "));
        }
        // Every piece that is not on the map is Available (R 1.4.1).
        let available = INVENTORY
            .into_iter()
            .map(|(faction, kind, inventory)| {
                let pieces = self.spaces.iter().flat_map(|space| &space.pieces);
                group(faction, kind, inventory - total(pieces, faction, kind))
            })
            .collect();
        Ok(Game {
            revision: 0,
            resources: self.resources,
            spaces: self.spaces.clone(),
            random: self.random,
            held_ineligible: None,
            played: self.played.clone(),
            draw_deck: self.draw_deck.clone(),
            current_card: self.current_card,
            prepared: self.is_prepared(),
            sequence: Sequence::opened(self.eligible),
            manifesto: None,
            operations: Operations::default(),
            transfer: None,
            cash_ask: None,
            removal: None,
            action: ActionChoice::Open,
            effect: false,
            event: None,
            event_executor: None,
            the_twelve: None,
            fangio_shaded: None,
            fangio: None,
            alliance: self.alliance,
            aid: self.aid,
            available,
        })
    }

    /// What the rules do not allow in this start, each as a sentence, and what this build
    /// cannot play yet. The first wrong space of a map is named alone, since the other faults name
    /// the map's spaces.
    fn breaches(&self) -> Vec<String> {
        if let Some(breach) = self.map_breach() {
            return vec![breach];
        }
        let mut breaches: Vec<String> = self.spaces.iter().flat_map(group_breaches).collect();
        breaches.extend(self.chart_breaches());
        breaches.extend(self.spaces.iter().filter_map(stacking_breach));
        breaches.extend(cash_breaches(&self.spaces));
        breaches.extend(self.spaces.iter().flat_map(mark_breaches));
        breaches.extend(self.marker_breach());
        breaches.extend(self.resource_breaches());
        if self.aid > RESOURCE_CAP {
            breaches.push(format!(
                "Aid is at {}, and it is at most {RESOURCE_CAP} (R 1.8).",
                self.aid
            ));
        }
        breaches.extend(self.card_breaches());
        if !self.eligible.contains(&true) {
            breaches
                .push("No faction is Eligible, so nobody can act on the card (R 2.3.2).".into());
        }
        breaches.extend(self.unplayed_breach());
        breaches
    }

    /// The cards still to play that this build cannot turn. Cards 20 and 21 run on code that
    /// expects the play before them, so only the prepared line may hold them (#793 replaces it).
    /// The deck is checked here, once: a refusal at a later card would tell the players what lies
    /// face down, and so this one names no place in the deck.
    fn unplayed_breach(&self) -> Option<String> {
        let mut unplayed = self.draw_deck.iter().chain([&self.current_card]);
        (!self.is_prepared() && unplayed.any(|&card| !turns(card))).then(|| "This build plays cards 20 and 21 only where cards 17 to 23 follow in their order, and no Propaganda card, and this start still has such a card to play.".into())
    }

    /// Whether this is the prepared test position, whatever stands on its map: *Alberto Bayo* with
    /// the cards after it in their fixed order.
    fn is_prepared(&self) -> bool {
        self.current_card == 17 && self.draw_deck.starts_with(&PREPARED_LINE)
    }

    /// The 13 spaces stand in the map's order with what the map prints on them.
    fn map_breach(&self) -> Option<String> {
        let printed = standard_map();
        if self.spaces.len() != printed.len() {
            return Some(format!(
                "The recorded map has {} spaces, and the map has {}.",
                self.spaces.len(),
                printed.len()
            ));
        }
        let facts = |space: &Space| {
            let Space { id, name, .. } = space.clone();
            (id, name, space.terrain, space.population, space.economy)
        };
        self.spaces
            .iter()
            .zip(&printed)
            .position(|(recorded, printed)| facts(recorded) != facts(printed))
            .map(|at| {
                format!(
                    "Space {} of the recorded map is not {} as the map prints it.",
                    at + 1,
                    printed[at].name
                )
            })
    }

    /// The game has 20 markers for Terror and Sabotage together (R 3.3.4).
    fn marker_breach(&self) -> Option<String> {
        let on_space = |space: &Space| u32::from(space.terror) + u32::from(space.sabotage);
        let markers: u32 = self.spaces.iter().map(on_space).sum();
        (markers > u32::from(MARKER_SUPPLY)).then(|| {
            format!("{markers} Terror and Sabotage markers are on the map, and the game has {MARKER_SUPPLY} (R 3.3.4).")
        })
    }

    fn resource_breaches(&self) -> impl Iterator<Item = String> + '_ {
        let held = Faction::ALL.into_iter().zip(self.resources);
        held.filter(|(_, held)| *held > RESOURCE_CAP)
            .map(|(faction, held)| {
                format!(
                    "{} has {held} Resources, and a faction has at most {RESOURCE_CAP} (R 1.8).",
                    faction.name()
                )
            })
    }

    /// Every card listed is one of the game's, and is listed once. Cards may be missing: the
    /// short game sets some aside (R 2.1).
    fn card_breaches(&self) -> Vec<String> {
        let mut cards: Vec<u8> = self.played.clone();
        cards.push(self.current_card);
        cards.extend(&self.draw_deck);
        cards.sort_unstable();
        let unknown = |card: u8| !(1..=DECK_CARDS).contains(&card);
        let mut breaches = vec![];
        for alike in cards.chunk_by(|a, b| a == b) {
            let card = alike[0];
            if unknown(card) {
                breaches.push(format!(
                    "Card {card} is not one of the game's {DECK_CARDS} cards."
                ));
            } else if alike.len() > 1 {
                let times = match alike.len() {
                    2 => "twice".to_owned(),
                    n => format!("{n} times"),
                };
                breaches.push(format!(
                    "Card {card} is listed {times}, and the game has one of each card."
                ));
            }
        }
        breaches
    }

    /// More pieces on the map than the Available Forces chart holds (R 1.4.1).
    fn chart_breaches(&self) -> Vec<String> {
        let mut on_map: Vec<(Faction, Kind, u32)> = vec![];
        for group in self.spaces.iter().flat_map(|space| &space.pieces) {
            let count = u32::from(group.count);
            match on_map
                .iter_mut()
                .find(|(faction, kind, _)| (*faction, *kind) == (group.faction, group.kind))
            {
                Some((_, _, total)) => *total += count,
                None => on_map.push((group.faction, group.kind, count)),
            }
        }
        on_map
            .into_iter()
            .filter(|&(faction, kind, count)| count > u32::from(inventory(faction, kind)))
            .map(|(faction, kind, count)| {
                let shown = u8::try_from(count).unwrap_or(u8::MAX);
                format!(
                    "{} {} on the map, and the game has {} (R 1.4.1).",
                    pieces(faction, kind, State::Ordinary, shown),
                    if count == 1 { "is" } else { "are" },
                    match inventory(faction, kind) {
                        0 => "none".to_owned(),
                        held => held.to_string(),
                    }
                )
            })
            .collect()
    }
}

/// Whether `card` turns onto any other card, and any other onto it.
fn turns(card: u8) -> bool {
    !is_scripted(card) && !is_propaganda(card)
}

/// The map as the Standard Deployment sets it up (p. 20): what each space prints, its
/// Support or Opposition and its pieces.
fn standard_map() -> Vec<Space> {
    use Faction::*;
    use Kind::*;
    use Terrain::*;
    let rows = [
        (
            "havana",
            "Havana",
            City,
            6,
            0,
            2,
            vec![
                group(Government, Troops, 6),
                group(Government, Police, 4),
                group(Directorio, Guerrilla, 2),
                group(Syndicate, Casino, 1),
            ],
        ),
        (
            "camaguey-city",
            "Camagüey City",
            City,
            1,
            0,
            1,
            vec![group(Government, Troops, 1), group(Government, Police, 2)],
        ),
        (
            "santiago",
            "Santiago de Cuba",
            City,
            1,
            0,
            0,
            vec![
                group(Government, Troops, 2),
                group(Government, Police, 2),
                group(M26, Guerrilla, 1),
            ],
        ),
        (
            "pinar-del-rio",
            "Pinar del Río",
            Forest,
            1,
            0,
            2,
            vec![group(Syndicate, Casino, 1)],
        ),
        (
            "la-habana",
            "La Habana",
            Grassland,
            1,
            0,
            1,
            vec![group(M26, Guerrilla, 1), group(Syndicate, Casino, 1)],
        ),
        ("matanzas", "Matanzas", Grassland, 1, 0, -1, vec![]),
        (
            "las-villas",
            "Las Villas",
            Mountain,
            2,
            0,
            0,
            vec![group(Government, Troops, 3)],
        ),
        (
            "camaguey-province",
            "Camagüey Province",
            Forest,
            1,
            0,
            -1,
            vec![group(Directorio, Guerrilla, 1)],
        ),
        ("oriente", "Oriente", Forest, 2, 0, -1, vec![]),
        (
            "sierra-maestra",
            "Sierra Maestra",
            Mountain,
            1,
            0,
            -2,
            vec![group(M26, Guerrilla, 2), group(M26, Base, 1)],
        ),
        (
            "ec-pinar-la-habana",
            "Pinar del Río–La Habana EC",
            EconomicCenter,
            0,
            3,
            0,
            vec![],
        ),
        (
            "ec-las-villas-camaguey",
            "Las Villas–Camagüey EC",
            EconomicCenter,
            0,
            3,
            0,
            vec![],
        ),
        (
            "ec-oriente-sierra",
            "Oriente–Sierra Maestra EC",
            EconomicCenter,
            0,
            2,
            0,
            vec![],
        ),
    ];
    rows.into_iter()
        .map(
            |(id, name, terrain, population, economy, support, pieces)| Space {
                id: id.into(),
                name: name.into(),
                terrain,
                population,
                economy,
                support,
                pieces,
                terror: 0,
                sabotage: false,
                cash: vec![],
            },
        )
        .collect()
}

/// Groups that stand for no pieces, that are listed twice, or whose pieces cannot lie that way
/// up: a Guerrilla is Underground or Active and a Casino open or closed (R 1.4.3, 1.4.4).
fn group_breaches(space: &Space) -> Vec<String> {
    let name = &space.name;
    let words = |group: &Group, state| piece_name(group.faction, group.kind, state, false);
    let mut breaches = vec![];
    for (at, group) in space.pieces.iter().enumerate() {
        let fits = match group.kind {
            Kind::Guerrilla => matches!(group.state, State::Underground | State::Active),
            Kind::Casino => matches!(group.state, State::Open | State::Closed),
            _ => group.state == State::Ordinary,
        };
        if !fits {
            breaches.push(format!(
                "{name} records {} as {:?}, which they cannot be (R 1.4.3, 1.4.4).",
                words(group, State::Ordinary),
                group.state
            ));
        } else if group.count == 0 {
            breaches.push(format!(
                "{name} lists a group of no {}.",
                words(group, group.state)
            ));
        } else if space.pieces[..at]
            .iter()
            .any(|g| g.piece() == group.piece())
        {
            breaches.push(format!(
                "{name} lists its {} twice.",
                words(group, group.state)
            ));
        }
    }
    breaches
}

/// Support has five levels, and an economic center none (R 1.6.1). Terror lies in Cities and
/// Provinces, and Sabotage in economic centers (R 3.3.4).
fn mark_breaches(space: &Space) -> Vec<String> {
    let (name, support) = (&space.name, space.support);
    let economic_center = space.terrain == Terrain::EconomicCenter;
    let mut breaches = vec![];
    if economic_center && support != 0 {
        breaches.push(format!(
            "{name} records Support at {support}, and an economic center has none (R 1.6.1)."
        ));
    } else if !(-2..=2).contains(&support) {
        breaches.push(format!(
            "{name} records Support at {support}, and the levels run from -2, Active Opposition, to 2, Active Support (R 1.6.1)."
        ));
    }
    if economic_center && space.terror > 0 {
        breaches.push(format!(
            "{name} has a Terror marker, and Terror lies only in a City or Province (R 3.3.4)."
        ));
    }
    if !economic_center && space.sabotage {
        breaches.push(format!(
            "{name} has a Sabotage marker, and Sabotage lies only in an economic center (R 3.3.4)."
        ));
    }
    breaches
}

/// More than 2 Bases or 2 Casinos in a City or Province, or any in an economic center
/// (R 1.4.2). The Bases of Government, 26July and Directorio count together. The Sinatra
/// Event may put a third Casino in Havana, which this build does not play.
fn stacking_breach(space: &Space) -> Option<String> {
    let of = |kind| -> u32 {
        let groups = space.pieces.iter().filter(|group| group.kind == kind);
        groups.map(|group| u32::from(group.count)).sum()
    };
    let (bases, casinos) = (of(Kind::Base), of(Kind::Casino));
    let name = &space.name;
    if space.terrain == Terrain::EconomicCenter {
        return (bases + casinos > 0).then(|| {
            format!("{name} holds a Base or Casino, and an economic center holds none (R 1.4.2).")
        });
    }
    if space.id == "havana" && bases <= 2 && casinos == 3 {
        return Some("Havana holds 3 Casinos, which only the Sinatra Event allows (R 1.4.2), and this build does not play from there yet.".into());
    }
    let held = match (bases > 2, casinos > 2) {
        (false, false) => return None,
        (true, false) => format!("{bases} Bases"),
        (false, true) => format!("{casinos} Casinos"),
        (true, true) => format!("{bases} Bases and {casinos} Casinos"),
    };
    Some(format!(
        "{name} holds {held}, and a City or Province holds at most 2 of each (R 1.4.2)."
    ))
}
