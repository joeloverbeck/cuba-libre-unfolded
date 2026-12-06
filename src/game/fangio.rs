//! Card 21, *Fangio*:
//! - Unshaded (R 1.6, 5.2): "Shift a City 1 level toward Active Opposition, 2 levels
//!   if a 26July piece is there." Any 26July piece counts (Underground Guerrilla,
//!   Active Guerrilla, or 26July Base), bounded by Active Opposition (`-2`).
//!   Provinces and Economic Centers are excluded.
//! - After Government executes the Event, Government becomes Ineligible for card 22
//!   (R 2.3.7) and Directorio becomes 2nd Eligible (R 2.3.4) with Pass and Operation
//!   (with optional Special Activity) offered for inspection.
use super::*;

/// The executing faction: Government is 1st Eligible on card 21 after 26July and
/// Syndicate acted on card 20 (R 2.3.7).
pub(super) const EXECUTOR: Faction = CARD_21_ORDER[2];
pub(super) const SHIFT: &str = "fangio:shift:";

/// Fangio's Event on card 21 once Government selects a text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Fangio {
    Unshaded {
        #[serde(deserialize_with = "Option::deserialize")]
        shift: Option<FangioShift>,
    },
}

impl Fangio {
    pub(super) fn unshaded() -> Self {
        Self::Unshaded { shift: None }
    }

    pub fn text(&self) -> EventText {
        match self {
            Self::Unshaded { .. } => EventText::Unshaded,
        }
    }

    pub fn is_open(&self) -> bool {
        match self {
            Self::Unshaded { shift } => shift.is_none(),
        }
    }

    pub fn is_resolved(&self) -> bool {
        !self.is_open()
    }

    pub fn shift(&self) -> Option<&FangioShift> {
        match self {
            Self::Unshaded { shift } => shift.as_ref(),
        }
    }
}

/// The committed City shift of unshaded *Fangio* and any resulting standing changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FangioShift {
    pub space: String,
    pub from: i8,
    pub to: i8,
    pub has_m26: bool,
    pub standings: Vec<StandingChange>,
}

/// One qualifying City while unshaded *Fangio* is open, as the rules authority states it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FangioCity {
    pub space: String,
    pub population: u8,
    pub support: i8,
    pub support_level: &'static str,
    pub has_m26: bool,
    pub steps: i8,
    pub resulting_support: i8,
    pub resulting_level: &'static str,
    pub total_support_delta: i16,
    pub total_opposition_delta: i16,
}

/// What the observation tells of *Fangio*'s Event on card 21.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FangioView {
    pub text: EventText,
    /// Qualifying Cities while unshaded *Fangio* is open; empty once resolved.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cities: Vec<FangioCity>,
    /// The committed City shift once unshaded *Fangio* resolves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<FangioShift>,
}

impl FangioView {
    pub fn is_resolved(&self) -> bool {
        self.shift.is_some()
    }

    pub fn is_open(&self) -> bool {
        !self.is_resolved()
    }
}

/// Whether `space` contains any 26July piece: Underground Guerrilla, Active Guerrilla,
/// or 26July Base (card 21 unshaded).
pub(crate) fn has_m26_piece(space: &Space) -> bool {
    space
        .pieces
        .iter()
        .any(|piece| piece.faction == Faction::M26 && piece.count > 0)
}

/// How many levels unshaded *Fangio* shifts `space` toward Active Opposition before
/// clamping at Active Opposition (`-2`).
pub(crate) fn shift_steps(space: &Space) -> i8 {
    if has_m26_piece(space) { 2 } else { 1 }
}

/// The resulting support/opposition level after applying unshaded *Fangio* to `space`
/// (R 1.6.1, bounded by Active Opposition `-2`).
pub(crate) fn shifted_support(space: &Space) -> i8 {
    (space.support - shift_steps(space)).max(-2)
}

/// The City id an unshaded *Fangio* shift choice names, or `None` for another action.
pub fn shift_space(action: &str) -> Option<&str> {
    action.strip_prefix(SHIFT).filter(|s| !s.is_empty())
}

/// Whether `action` resolves *Fangio*'s open Event.
pub(crate) fn resolves(action: &str) -> bool {
    shift_space(action).is_some()
}

impl Game {
    pub(super) fn fangio_open(&self) -> bool {
        self.current_card == 21 && self.fangio.as_ref().is_some_and(Fangio::is_open)
    }

    pub(super) fn fangio_resolved(&self) -> bool {
        self.current_card == 21 && self.fangio.as_ref().is_some_and(Fangio::is_resolved)
    }

    pub(super) fn fangio_unshaded_open(&self) -> bool {
        self.current_card == 21 && matches!(self.fangio, Some(Fangio::Unshaded { shift: None }))
    }

    /// Every City on the map with its unshaded *Fangio* shift preview (R 1.6, card 21).
    /// Provinces and Economic Centers are excluded.
    pub(crate) fn fangio_cities(&self) -> Vec<FangioCity> {
        self.spaces
            .iter()
            .filter(|space| space.terrain == Terrain::City)
            .map(|space| {
                let has_m26 = has_m26_piece(space);
                let steps = shift_steps(space);
                let resulting_support = shifted_support(space);
                let before = space.opinion_contribution();
                let after = space.opinion_contribution_at(resulting_support);
                let total_support_delta = after.support - before.support;
                let total_opposition_delta = after.opposition - before.opposition;
                FangioCity {
                    space: space.id.clone(),
                    population: space.population,
                    support: space.support,
                    support_level: support_level(space.support),
                    has_m26,
                    steps,
                    resulting_support,
                    resulting_level: support_level(resulting_support),
                    total_support_delta,
                    total_opposition_delta,
                }
            })
            .collect()
    }

    pub(super) fn fangio_view(&self) -> Option<FangioView> {
        let event = self.fangio.as_ref().filter(|_| self.current_card == 21)?;
        Some(match event {
            Fangio::Unshaded { shift } => FangioView {
                text: EventText::Unshaded,
                cities: if shift.is_none() {
                    self.fangio_cities()
                } else {
                    vec![]
                },
                shift: shift.clone(),
            },
        })
    }

    /// Government's unshaded Event at the card 21 action choice: opening it commits
    /// nothing yet, and lets Government choose a City on the map.
    pub(super) fn fangio_unshaded_selection(&self) -> Choice {
        self.offer(
            "event:unshaded",
            "Event · unshaded",
            true,
            format!(
                "{FANGIO_UNSHADED} Government chooses a City on the map; choosing this text commits nothing yet (R 2.3.4, 5.2)."
            ),
        )
    }

    /// The choices that resolve open unshaded *Fangio*: one per City on the map.
    /// Provinces and Economic Centers are excluded. A City already at Active Opposition
    /// stays choosable (`effect: false`) with the rule note explaining why no shift occurs.
    pub(super) fn fangio_unshaded_resolutions(&self) -> Vec<Choice> {
        let ts_before = total_support(&self.spaces);
        let to_before = total_opposition(&self.spaces);
        self.fangio_cities()
            .into_iter()
            .map(|city| {
                let space = self.space_named(&city.space);
                let has_effect = city.resulting_support != city.support;
                let label = if has_effect {
                    format!(
                        "Shift {} · {} → {}",
                        space.name, city.support_level, city.resulting_level
                    )
                } else {
                    format!("{} · stays {}", space.name, city.support_level)
                };
                let ts_after = ts_before + city.total_support_delta;
                let to_after = to_before + city.total_opposition_delta;
                let explanation = if !has_effect {
                    format!(
                        "{} (Population {}): already at Active Opposition, so no shift is possible (R 1.6.1, 5.1.3). Total Support stays {ts_after}; Total Opposition stays {to_after}. Directorio is then 2nd Eligible (R 2.3.4).",
                        space.name, city.population
                    )
                } else {
                    let presence = if city.has_m26 && city.support - city.resulting_support == 1 {
                        "A 26July piece is here (2 levels), stopping at Active Opposition (1 level)"
                    } else if city.has_m26 {
                        "A 26July piece is here (2 levels)"
                    } else {
                        "No 26July piece is here (1 level)"
                    };
                    let totals = Self::fangio_totals_line(
                        city.population,
                        ts_before,
                        ts_after,
                        to_before,
                        to_after,
                    );
                    format!(
                        "{}: {} → {}. {presence}. {totals} Directorio is then 2nd Eligible (R 2.3.4).",
                        space.name, city.support_level, city.resulting_level
                    )
                };
                self.offer(&format!("{SHIFT}{}", space.id), label, true, explanation)
                    .at(&space.id, has_effect)
            })
            .collect()
    }

    fn fangio_totals_line(
        population: u8,
        ts_before: i16,
        ts_after: i16,
        to_before: i16,
        to_after: i16,
    ) -> String {
        let ts = if ts_before != ts_after {
            format!(
                "Total Support {ts_before} → {ts_after} ({:+})",
                ts_after - ts_before
            )
        } else {
            format!("Total Support stays {ts_after}")
        };
        let to = if to_before != to_after {
            format!(
                "Total Opposition {to_before} → {to_after} ({:+})",
                to_after - to_before
            )
        } else {
            format!("Total Opposition stays {to_after}")
        };
        format!("Population {population} (R 1.6.3): {ts}; {to}.")
    }

    /// Commits unshaded *Fangio*'s City shift, refusing non-Cities or closed states.
    pub(super) fn apply_fangio_shift(&mut self, action: &str) -> Result<(), String> {
        if !self.fangio_unshaded_open() || self.transfer.is_some() || self.removal.is_some() {
            return Err("Unshaded Fangio is not open.".into());
        }
        let space_id = shift_space(action).ok_or("This City shift is not legal.")?;
        let index = self
            .spaces
            .iter()
            .position(|s| s.id == space_id)
            .ok_or("Unknown space.")?;
        if self.spaces[index].terrain != Terrain::City {
            return Err(
                "Unshaded Fangio shifts a City only; Provinces and Economic Centers are excluded."
                    .into(),
            );
        }
        let before_standings = self.standings();
        let target = &mut self.spaces[index];
        let space = target.id.clone();
        let from = target.support;
        let has_m26 = has_m26_piece(target);
        let to = shifted_support(target);
        target.support = to;
        let standings = before_standings
            .into_iter()
            .zip(self.standings())
            .filter(|(was, is)| (was.score, was.margin) != (is.score, is.margin))
            .map(|(was, is)| StandingChange {
                faction: was.faction,
                score_from: was.score,
                score_to: is.score,
                margin_from: was.margin,
                margin_to: is.margin,
            })
            .collect();
        self.fangio = Some(Fangio::Unshaded {
            shift: Some(FangioShift {
                space,
                from,
                to,
                has_m26,
                standings,
            }),
        });
        Ok(())
    }

    /// Why `space` is in its map state while unshaded *Fangio* is open.
    pub(super) fn fangio_space_reason(&self, space: &Space, _here: &[&Choice]) -> String {
        match space.terrain {
            Terrain::City => {
                let has_m26 = has_m26_piece(space);
                let to = shifted_support(space);
                if to == space.support {
                    "Active Opposition · no shift".into()
                } else if has_m26 && space.support - to == 1 {
                    "26July · 1 level → Active Opposition".into()
                } else if has_m26 {
                    format!("26July · 2 levels → {}", support_level(to))
                } else {
                    format!("No 26July · 1 level → {}", support_level(to))
                }
            }
            Terrain::Forest | Terrain::Grassland | Terrain::Mountain => {
                "Province · Fangio shifts a City".into()
            }
            Terrain::EconomicCenter => "Economic Center · not a City".into(),
        }
    }

    /// Rule notes for unshaded *Fangio* commit previews (separate from `ON COMMIT` changes).
    pub(super) fn fangio_notes(&self, after: &Game, action: &str) -> Vec<String> {
        let Some(space_id) = shift_space(action) else {
            return vec![];
        };
        let space = self.space_named(space_id);
        let has_m26 = has_m26_piece(space);
        let from = space.support;
        let to = shifted_support(space);
        let mut notes = vec![];
        if from == to {
            notes.push(
                "Already at Active Opposition: this City cannot shift further (R 1.6.1, 5.1.3)."
                    .into(),
            );
        } else if has_m26 && from - to == 1 {
            notes.push(
                "A 26July piece is here (2 levels), stopping at Active Opposition: shifts 1 level (R 1.6.1, 5.1.3)."
                    .into(),
            );
        } else if has_m26 {
            notes.push(
                "A 26July piece is here: shifts 2 levels toward Active Opposition (R 1.6, 5.2)."
                    .into(),
            );
        } else {
            notes.push(
                "No 26July piece is here: shifts 1 level toward Active Opposition (R 1.6, 5.2)."
                    .into(),
            );
        }
        let ts_before = total_support(&self.spaces);
        let ts_after = total_support(&after.spaces);
        let to_before = total_opposition(&self.spaces);
        let to_after = total_opposition(&after.spaces);
        notes.push(Self::fangio_totals_line(
            space.population,
            ts_before,
            ts_after,
            to_before,
            to_after,
        ));
        if from == to {
            notes.push("Standings stay as shown.".into());
        }
        notes.push("Directorio is then 2nd Eligible (R 2.3.4).".into());
        notes
    }

    /// Directorio's 2nd Eligible options on card 21 after Government executes *Fangio*
    /// (R 2.3.3–2.3.4): Pass settles card 21 and adjusts Eligibility for card 22 (*Raúl*),
    /// Rally without a Special Activity opens paid Rally on the map (R 3.1, 3.3.1), and
    /// March, Attack, Terror and Directorio's Special Activities stay offered for inspection.
    pub(super) fn fangio_directorio_choices(&self) -> Vec<Choice> {
        const INSPECT: &str = "This build offers inspection only.";
        let balance = self.resources[Faction::Directorio.index()];
        let after_pass = Self::directorio_pass_balance(balance);
        let inspect = |id: &str, label: &str, rule: &str| {
            self.offer(id, label, false, format!("{rule} {INSPECT}"))
        };
        vec![
            self.offer(
                "directorio:pass",
                "Pass",
                true,
                format!(
                    "Directorio gains 1 Resource up to {RESOURCE_CAP} ({balance} → {after_pass}) and stays Eligible. Finish card 21 and adjust Eligibility for card 22 (R 1.8, 2.3.3, 2.3.7)."
                ),
            ),
            self.offer(
                paid_rally::START,
                "Rally without a Special Activity",
                true,
                "R 3.3.1. Open Rally. Choose a City or Province at Neutral or Passive and inspect its recruitment, Base exchange or recovery before paying 1 Resource.",
            ),
            inspect(
                "directorio:march",
                "March · Operation",
                "R 3.3.2: move Directorio Guerrillas into adjacent spaces. Pay 1 Resource per final City or Province destination, or 0 for an economic center.",
            ),
            inspect(
                "directorio:attack",
                "Attack · Operation",
                "R 3.3.3: select spaces with a Directorio Guerrilla and an enemy piece; pay 1 Resource per space to Activate all Directorio Guerrillas there and roll to remove or close up to 2 enemy pieces.",
            ),
            inspect(
                "directorio:terror",
                "Terror · Operation",
                "R 3.3.4: select spaces with an Underground Directorio Guerrilla; pay 1 Resource per City or Province (0 for an economic center) to Activate 1 Guerrilla, place a Terror marker and shift toward Neutral (or Sabotage an economic center).",
            ),
            inspect(
                "directorio:subvert",
                "Subvert · Special Activity",
                "R 4.1, 4.4.1: with Rally or March, in 1 Directorio-Controlled Province, add its Population to Directorio Resources and set it to Neutral.",
            ),
            inspect(
                "directorio:ambush",
                "Ambush · Special Activity",
                "R 4.1, 4.3.2, 4.4.2: with Attack, in 1 Attack space with an Underground Directorio Guerrilla, Activate 1 Underground Guerrilla only, succeed automatically without rolling (remove the 2 enemy pieces normally), and place 1 Available Directorio Guerrilla Underground as if a \"1\" had been rolled.",
            ),
            inspect(
                "directorio:assassinate",
                "Assassinate · Special Activity",
                "R 4.1, 4.4.3: with Terror, in 1 Terror space where Directorio Guerrillas outnumber Police, remove or close any 1 enemy piece and commandeer any removed Cash.",
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::the_twelve::{HAVANA_TIE_ACTIONS, fixture::deploy};

    /// Played position at Government's card 21 opening after card 20 Construct.
    fn card_21_opening() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS.iter().copied().chain([
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
        ]) {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        assert_eq!(game.current_card, 21);
        game
    }

    fn choice(game: &Game, action: &str) -> Choice {
        game.observe()
            .choices
            .into_iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"))
    }

    fn submit(game: &mut Game, owner: Faction, action: &str) -> Result<(), String> {
        let rev = game.revision;
        game.submit(owner, rev, &format!("{rev}:{action}"))
            .map(|_| ())
    }

    fn standing(game: &Game, faction: Faction) -> (i16, i16) {
        let s = game
            .standings()
            .into_iter()
            .find(|s| s.faction == faction)
            .unwrap();
        (s.score, s.margin)
    }

    fn clear_m26_in(game: &mut Game, space_id: &str) {
        let space = game.spaces.iter_mut().find(|s| s.id == space_id).unwrap();
        for piece in space
            .pieces
            .iter_mut()
            .filter(|p| p.faction == Faction::M26)
        {
            game.available
                .iter_mut()
                .find(|a| a.faction == Faction::M26 && a.kind == piece.kind)
                .unwrap()
                .count += piece.count;
            piece.count = 0;
        }
        space.pieces.retain(|p| p.count > 0);
    }

    /// Worked oracle #1 & #2: Pop-1 City (`camaguey-city`) at Passive Support (+1):
    /// - Without any 26July piece: shifts 1 level to Neutral (0); Total Support -1,
    ///   Total Opposition unchanged.
    /// - With a 26July Underground Guerrilla, Active Guerrilla, or Base: shifts 2
    ///   levels to Passive Opposition (-1); Total Support -1, Total Opposition +1.
    #[test]
    fn pop_1_city_at_passive_support_with_and_without_26july_piece() {
        let base = card_21_opening();
        let cam = base.space_named("camaguey-city");
        assert_eq!(
            (cam.terrain, cam.population, cam.support),
            (Terrain::City, 1, 1)
        );
        assert!(!has_m26_piece(cam));

        // Case A: no 26July piece -> 1 level (+1 -> 0).
        let mut without = base.clone();
        let ts0 = total_support(&without.spaces);
        let to0 = total_opposition(&without.spaces);
        let govt0 = standing(&without, Faction::Government);
        let m26_0 = standing(&without, Faction::M26);

        submit(&mut without, Faction::Government, "event:unshaded").unwrap();
        // Opening commits nothing on the board yet.
        assert_eq!(without.spaces, base.spaces);
        let offered = without
            .fangio_cities()
            .into_iter()
            .find(|city| city.space == "camaguey-city")
            .unwrap();
        assert_eq!(
            (offered.total_support_delta, offered.total_opposition_delta),
            (-1, 0)
        );
        let c = choice(&without, "fangio:shift:camaguey-city");
        assert!(c.supported);
        assert_eq!(
            c.site.as_ref().map(|s| (s.space.as_str(), s.effect)),
            Some(("camaguey-city", true))
        );
        assert!(
            c.explanation
                .contains(&format!("Total Support {ts0} → {} (-1)", ts0 - 1)),
            "{}",
            c.explanation
        );
        assert!(
            c.explanation
                .contains(&format!("Total Opposition stays {to0}")),
            "{}",
            c.explanation
        );
        let preview = c.preview.as_ref().unwrap();
        assert_eq!(preview.support.len(), 1);
        assert_eq!((preview.support[0].from, preview.support[0].to), (1, 0));
        assert_eq!(preview.standings.len(), 1);
        assert_eq!(preview.standings[0].faction, Faction::Government);
        assert_eq!(
            (
                preview.standings[0].score_from,
                preview.standings[0].score_to,
                preview.standings[0].margin_from,
                preview.standings[0].margin_to,
            ),
            (govt0.0, govt0.0 - 1, govt0.1, govt0.1 - 1)
        );

        submit(
            &mut without,
            Faction::Government,
            "fangio:shift:camaguey-city",
        )
        .unwrap();
        assert_eq!(without.space_named("camaguey-city").support, 0);
        assert_eq!(total_support(&without.spaces), ts0 - 1);
        assert_eq!(total_opposition(&without.spaces), to0);
        assert_eq!(
            standing(&without, Faction::Government),
            (govt0.0 - 1, govt0.1 - 1)
        );
        assert_eq!(standing(&without, Faction::M26), m26_0);

        // Case B: with any 26July piece (Underground Guerrilla, Active Guerrilla, or Base)
        // -> 2 levels (+1 -> -1), Total Support -1, Total Opposition +1.
        for (kind, state) in [
            (Kind::Guerrilla, State::Underground),
            (Kind::Guerrilla, State::Active),
            (Kind::Base, State::Ordinary),
        ] {
            let mut with_m26 = base.clone();
            deploy(&mut with_m26, "camaguey-city", Faction::M26, kind, state, 1);
            let ts_b = total_support(&with_m26.spaces);
            let to_b = total_opposition(&with_m26.spaces);
            let govt_b = standing(&with_m26, Faction::Government);
            let m26_b = standing(&with_m26, Faction::M26);

            submit(&mut with_m26, Faction::Government, "event:unshaded").unwrap();
            let offered = with_m26
                .fangio_cities()
                .into_iter()
                .find(|city| city.space == "camaguey-city")
                .unwrap();
            assert_eq!(
                (offered.total_support_delta, offered.total_opposition_delta),
                (-1, 1)
            );
            let c = choice(&with_m26, "fangio:shift:camaguey-city");
            assert!(
                c.explanation
                    .contains(&format!("Total Support {ts_b} → {} (-1)", ts_b - 1)),
                "{}",
                c.explanation
            );
            assert!(
                c.explanation
                    .contains(&format!("Total Opposition {to_b} → {} (+1)", to_b + 1)),
                "{}",
                c.explanation
            );
            let preview = c.preview.as_ref().unwrap();
            assert_eq!((preview.support[0].from, preview.support[0].to), (1, -1));
            assert_eq!(preview.standings.len(), 2);
            assert_eq!(preview.standings[0].faction, Faction::Government);
            assert_eq!(
                (
                    preview.standings[0].score_from,
                    preview.standings[0].score_to,
                    preview.standings[0].margin_from,
                    preview.standings[0].margin_to,
                ),
                (govt_b.0, govt_b.0 - 1, govt_b.1, govt_b.1 - 1)
            );
            assert_eq!(preview.standings[1].faction, Faction::M26);
            assert_eq!(
                (
                    preview.standings[1].score_from,
                    preview.standings[1].score_to,
                    preview.standings[1].margin_from,
                    preview.standings[1].margin_to,
                ),
                (m26_b.0, m26_b.0 + 1, m26_b.1, m26_b.1 + 1)
            );

            submit(
                &mut with_m26,
                Faction::Government,
                "fangio:shift:camaguey-city",
            )
            .unwrap();
            assert_eq!(with_m26.space_named("camaguey-city").support, -1);
            assert_eq!(total_support(&with_m26.spaces), ts_b - 1);
            assert_eq!(total_opposition(&with_m26.spaces), to_b + 1);
            assert_eq!(
                standing(&with_m26, Faction::Government),
                (govt_b.0 - 1, govt_b.1 - 1)
            );
            assert_eq!(
                standing(&with_m26, Faction::M26),
                (m26_b.0 + 1, m26_b.1 + 1)
            );
        }
    }

    /// Worked oracle #3: Higher-population City (`havana`, Pop 6) at Active Support (+2).
    #[test]
    fn higher_population_city_havana_weights_standings_by_six() {
        let base = card_21_opening();
        let hav = base.space_named("havana");
        assert_eq!(
            (hav.terrain, hav.population, hav.support),
            (Terrain::City, 6, 2)
        );

        // Without 26July: +2 -> +1 (Total Support -6).
        let mut without = base.clone();
        clear_m26_in(&mut without, "havana");
        let ts0 = total_support(&without.spaces);
        let to0 = total_opposition(&without.spaces);
        let govt0 = standing(&without, Faction::Government);
        let m26_0 = standing(&without, Faction::M26);
        submit(&mut without, Faction::Government, "event:unshaded").unwrap();
        let offered = without
            .fangio_cities()
            .into_iter()
            .find(|city| city.space == "havana")
            .unwrap();
        assert_eq!(
            (offered.total_support_delta, offered.total_opposition_delta),
            (-6, 0)
        );
        let c = choice(&without, "fangio:shift:havana");
        assert!(
            c.explanation
                .contains(&format!("Total Support {ts0} → {} (-6)", ts0 - 6)),
            "{}",
            c.explanation
        );
        assert!(
            c.explanation
                .contains(&format!("Total Opposition stays {to0}")),
            "{}",
            c.explanation
        );
        let preview = c.preview.as_ref().unwrap();
        assert_eq!(preview.standings.len(), 1);
        assert_eq!(preview.standings[0].faction, Faction::Government);
        assert_eq!(
            (
                preview.standings[0].score_from,
                preview.standings[0].score_to,
                preview.standings[0].margin_from,
                preview.standings[0].margin_to,
            ),
            (govt0.0, govt0.0 - 6, govt0.1, govt0.1 - 6)
        );
        submit(&mut without, Faction::Government, "fangio:shift:havana").unwrap();
        assert_eq!(without.space_named("havana").support, 1);
        assert_eq!(total_support(&without.spaces), ts0 - 6);
        assert_eq!(total_opposition(&without.spaces), to0);
        assert_eq!(
            standing(&without, Faction::Government),
            (govt0.0 - 6, govt0.1 - 6)
        );
        assert_eq!(standing(&without, Faction::M26), m26_0);

        // With 26July: +2 -> 0 (Total Support -12).
        let mut with_m26 = base.clone();
        clear_m26_in(&mut with_m26, "havana");
        deploy(
            &mut with_m26,
            "havana",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        let ts1 = total_support(&with_m26.spaces);
        let to1 = total_opposition(&with_m26.spaces);
        let govt1 = standing(&with_m26, Faction::Government);
        let m26_1 = standing(&with_m26, Faction::M26);
        submit(&mut with_m26, Faction::Government, "event:unshaded").unwrap();
        let offered = with_m26
            .fangio_cities()
            .into_iter()
            .find(|city| city.space == "havana")
            .unwrap();
        assert_eq!(
            (offered.total_support_delta, offered.total_opposition_delta),
            (-12, 0)
        );
        let c = choice(&with_m26, "fangio:shift:havana");
        assert!(
            c.explanation
                .contains(&format!("Total Support {ts1} → {} (-12)", ts1 - 12)),
            "{}",
            c.explanation
        );
        assert!(
            c.explanation
                .contains(&format!("Total Opposition stays {to1}")),
            "{}",
            c.explanation
        );
        let preview = c.preview.as_ref().unwrap();
        assert_eq!(preview.standings.len(), 1);
        assert_eq!(preview.standings[0].faction, Faction::Government);
        assert_eq!(
            (
                preview.standings[0].score_from,
                preview.standings[0].score_to,
                preview.standings[0].margin_from,
                preview.standings[0].margin_to,
            ),
            (govt1.0, govt1.0 - 12, govt1.1, govt1.1 - 12)
        );
        submit(&mut with_m26, Faction::Government, "fangio:shift:havana").unwrap();
        assert_eq!(with_m26.space_named("havana").support, 0);
        assert_eq!(total_support(&with_m26.spaces), ts1 - 12);
        assert_eq!(total_opposition(&with_m26.spaces), to1);
        assert_eq!(
            standing(&with_m26, Faction::Government),
            (govt1.0 - 12, govt1.1 - 12)
        );
        assert_eq!(standing(&with_m26, Faction::M26), m26_1);
    }

    /// Worked oracle #4: One-level remainder — Passive Opposition (-1) with a 26July piece
    /// stops at Active Opposition (-2), adding 1 × Pop to Total Opposition.
    #[test]
    fn passive_opposition_with_26july_piece_stops_at_active_opposition() {
        let mut game = card_21_opening();
        // Santiago (Pop 1) is already at Passive Opposition (-1) with a 26July Guerrilla
        // on the played route! Verify that directly.
        let santiago = game.space_named("santiago");
        assert_eq!((santiago.population, santiago.support), (1, -1));
        assert!(has_m26_piece(santiago));

        let ts0 = total_support(&game.spaces);
        let to0 = total_opposition(&game.spaces);
        let m26_0 = standing(&game, Faction::M26);
        let govt_0 = standing(&game, Faction::Government);

        submit(&mut game, Faction::Government, "event:unshaded").unwrap();
        let offered = game
            .fangio_cities()
            .into_iter()
            .find(|city| city.space == "santiago")
            .unwrap();
        assert_eq!(
            (offered.total_support_delta, offered.total_opposition_delta),
            (0, 1)
        );
        let c = choice(&game, "fangio:shift:santiago");
        assert!(
            c.explanation.contains(&format!(
                "Total Support stays {ts0}; Total Opposition {to0} → {} (+1).",
                to0 + 1
            )),
            "{}",
            c.explanation
        );
        let preview = c.preview.as_ref().unwrap();
        assert_eq!((preview.support[0].from, preview.support[0].to), (-1, -2));
        assert_eq!(preview.standings.len(), 1);
        assert_eq!(preview.standings[0].faction, Faction::M26);
        assert_eq!(
            (
                preview.standings[0].score_from,
                preview.standings[0].score_to,
                preview.standings[0].margin_from,
                preview.standings[0].margin_to,
            ),
            (m26_0.0, m26_0.0 + 1, m26_0.1, m26_0.1 + 1)
        );
        assert!(
            preview
                .notes
                .iter()
                .any(|n| n.contains("stopping at Active Opposition")),
            "{:?}",
            preview.notes
        );

        submit(&mut game, Faction::Government, "fangio:shift:santiago").unwrap();
        assert_eq!(game.space_named("santiago").support, -2);
        assert_eq!(total_support(&game.spaces), ts0);
        assert_eq!(total_opposition(&game.spaces), to0 + 1);
        assert_eq!(standing(&game, Faction::Government), govt_0);
        assert_eq!(standing(&game, Faction::M26), (m26_0.0 + 1, m26_0.1 + 1));
    }

    /// Worked oracle #5: Already-maximal City (Active Opposition, -2) remains choosable
    /// with `effect: false`, emits no fake shift under ON COMMIT, states the rule note
    /// explaining why no movement occurs, and still resolves the Event to Directorio.
    #[test]
    fn already_active_opposition_city_keeps_rule_note_separate_from_on_commit() {
        let mut game = card_21_opening();
        game.spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap()
            .support = -2;
        let ts0 = total_support(&game.spaces);
        let to0 = total_opposition(&game.spaces);
        let standings0 = game.standings();

        submit(&mut game, Faction::Government, "event:unshaded").unwrap();
        let offered = game
            .fangio_cities()
            .into_iter()
            .find(|city| city.space == "santiago")
            .unwrap();
        assert_eq!(
            (offered.total_support_delta, offered.total_opposition_delta),
            (0, 0)
        );
        let c = choice(&game, "fangio:shift:santiago");
        assert!(
            c.explanation.contains(&format!(
                "Total Support stays {ts0}; Total Opposition stays {to0}."
            )),
            "{}",
            c.explanation
        );
        assert!(c.supported);
        assert_eq!(
            c.site.as_ref().map(|s| (s.space.as_str(), s.effect)),
            Some(("santiago", false))
        );
        let preview = c.preview.as_ref().unwrap();
        assert!(preview.support.is_empty(), "{:?}", preview.support);
        assert!(preview.standings.is_empty(), "{:?}", preview.standings);
        let on_commit: Vec<&str> = preview.on_commit.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(
            on_commit,
            [
                "Records Event (R 2.3.4)",
                "Government becomes Ineligible for card 22"
            ]
        );
        assert!(
            preview
                .notes
                .iter()
                .any(|n| n.contains("Already at Active Opposition")),
            "{:?}",
            preview.notes
        );

        submit(&mut game, Faction::Government, "fangio:shift:santiago").unwrap();
        assert_eq!(game.space_named("santiago").support, -2);
        assert_eq!(total_support(&game.spaces), ts0);
        assert_eq!(total_opposition(&game.spaces), to0);
        assert_eq!(game.standings(), standings0);
        assert_eq!(game.owner(), Faction::Directorio);
        assert_eq!(game.eligibility().government_box, Some(SequenceBox::Event));
    }

    /// Provinces and Economic Centers are excluded from choices and refused without mutation.
    /// Wrong-seat, repeated, and stale submissions are also refused without mutation.
    #[test]
    fn excludes_provinces_and_ecs_and_refuses_wrong_seat_repeated_and_stale() {
        let mut game = card_21_opening();
        let opening_rev = game.revision;
        // Wrong seat cannot open unshaded Fangio.
        let before = game.clone();
        assert!(submit(&mut game, Faction::Directorio, "event:unshaded").is_err());
        assert_eq!(game, before);

        submit(&mut game, Faction::Government, "event:unshaded").unwrap();
        let open_rev = game.revision;
        let seen = game.observe();
        let actions: Vec<&str> = seen.choices.iter().map(|c| c.action()).collect();
        assert_eq!(
            actions,
            [
                "fangio:shift:havana",
                "fangio:shift:camaguey-city",
                "fangio:shift:santiago",
                "transfer",
                "remove",
            ]
        );
        // Provinces and ECs are refused without mutation.
        let open_snap = game.clone();
        for forbidden in [
            "fangio:shift:la-habana",
            "fangio:shift:oriente",
            "fangio:shift:ec-pinar-la-habana",
            "fangio:shift:ec-oriente-sierra",
        ] {
            assert!(submit(&mut game, Faction::Government, forbidden).is_err());
            assert_eq!(game, open_snap);
        }
        // Wrong seat and stale revision during open Event are refused without mutation.
        assert!(submit(&mut game, Faction::Directorio, "fangio:shift:havana").is_err());
        assert!(
            game.submit(
                Faction::Government,
                opening_rev,
                &format!("{opening_rev}:event:unshaded")
            )
            .is_err()
        );
        assert_eq!(game, open_snap);

        // Single commit records Event and hands off to Directorio.
        submit(&mut game, Faction::Government, "fangio:shift:camaguey-city").unwrap();
        let after = game.observe();
        assert_eq!(after.owner, Faction::Directorio);
        assert_eq!(after.executing, None);
        assert_eq!(after.event_executor, Some(Faction::Government));
        assert_eq!(after.eligibility.government_box, Some(SequenceBox::Event));
        assert_eq!(
            after.cards.current.status,
            EventStatus::Resolved {
                faction: Faction::Government,
                text: EventText::Unshaded,
            }
        );
        let dr_actions: Vec<(&str, bool)> = after
            .choices
            .iter()
            .map(|c| (c.action(), c.supported))
            .collect();
        assert_eq!(
            dr_actions,
            [
                ("directorio:pass", true),
                ("directorio:rally", true),
                ("directorio:march", false),
                ("directorio:attack", false),
                ("directorio:terror", false),
                ("directorio:subvert", false),
                ("directorio:ambush", false),
                ("directorio:assassinate", false),
            ]
        );
        assert!(after.choices.iter().all(|c| c.owner == Faction::Directorio));

        // Repeated and stale submissions after handoff are refused without mutation.
        let handoff_snap = game.clone();
        assert!(
            game.submit(
                Faction::Government,
                open_rev,
                &format!("{open_rev}:fangio:shift:camaguey-city")
            )
            .is_err()
        );
        assert!(submit(&mut game, Faction::Government, "fangio:shift:havana").is_err());
        assert!(submit(&mut game, Faction::Directorio, "directorio:march").is_err());
        assert_eq!(game, handoff_snap);
    }

    /// Rule fixture (labelled separately from played routes): the accepted Fangio routes
    /// leave Directorio with 4 Resources, so the 49-Resource cap (R 1.8) is prepared here
    /// after both unshaded and shaded Fangio Events. Passing at 49 keeps the balance at 49,
    /// records Pass once, adjusts card 22 Eligibility once, and refuses repeat commits.
    #[test]
    fn directorio_pass_at_49_resource_cap_records_without_exceeding_49_from_both_events() {
        for shaded in [false, true] {
            let mut game = card_21_opening();
            if shaded {
                submit(&mut game, Faction::Government, "event:shaded").unwrap();
                submit(
                    &mut game,
                    Faction::Government,
                    "fangio:shaded:open:las-villas",
                )
                .unwrap();
                submit(
                    &mut game,
                    Faction::Government,
                    "fangio:shaded:cash:havana:directorio:underground",
                )
                .unwrap();
                submit(&mut game, Faction::Government, "fangio:shaded:commit").unwrap();
            } else {
                submit(&mut game, Faction::Government, "event:unshaded").unwrap();
                submit(&mut game, Faction::Government, "fangio:shift:havana").unwrap();
            }

            // Prepare the 49-Resource cap rule fixture on Directorio.
            game.resources[Faction::Directorio.index()] = RESOURCE_CAP;
            let before = game.observe();
            let mut reports = crate::reports::Reports::new(&before);
            let pass = choice(&game, "directorio:pass");
            assert!(pass.supported);
            assert!(
                pass.explanation.contains("(49 → 49)"),
                "{}",
                pass.explanation
            );
            let preview = pass.preview.as_ref().expect("capped Pass has preview");
            assert!(preview.resources.is_empty(), "{:?}", preview.resources);
            assert_eq!(preview.records, Some(SequenceBox::Pass));
            assert!(preview.next_card.is_some());
            assert!(
                pass.rule_notes
                    .iter()
                    .any(|n| n.contains("49") && n.contains("R 1.8")),
                "{:?}",
                pass.rule_notes
            );

            submit(&mut game, Faction::Directorio, "directorio:pass").unwrap();
            let after = game.observe();
            assert_eq!(after.resources[Faction::Directorio.index()], RESOURCE_CAP);
            assert_eq!(after.passed, [false, false, true, false]);
            assert_eq!(
                after.recorded_resources,
                [ResourceChange {
                    faction: Faction::Directorio,
                    from: RESOURCE_CAP,
                    to: RESOURCE_CAP,
                }]
            );
            assert_eq!(after.eligibility.directorio_box, Some(SequenceBox::Pass));
            assert_eq!(after.eligibility.eligible, [false, true, true, true]);
            assert!(after.card_21_complete());
            assert_eq!(after.choices.len(), 1);
            assert!(after.choices[0].supported);
            assert!(after.choices[0].turns_the_card());

            reports.record(&after, None);
            let report = reports.all().pop().unwrap();
            assert!(report.complete);
            assert_eq!(report.recorded, Some("Pass"));
            assert_eq!(
                report.summary.as_deref(),
                Some("Directorio receives 0 Resources, 49 → 49.")
            );

            // Repeated Pass after settle is refused without mutation.
            let settled_snap = game.clone();
            assert!(submit(&mut game, Faction::Directorio, "directorio:pass").is_err());
            assert_eq!(game, settled_snap);
        }
    }

    /// Directorio's inspection briefings on card 21 accurately state pinned Living Rules
    /// R 4.3.2 / R 4.4.2 (Ambush) and glossary terminology ("Terror marker").
    #[test]
    fn directorio_handoff_inspection_texts_match_rules_and_glossary() {
        let mut game = card_21_opening();
        submit(&mut game, Faction::Government, "event:unshaded").unwrap();
        submit(&mut game, Faction::Government, "fangio:shift:havana").unwrap();

        let ambush = choice(&game, "directorio:ambush");
        assert!(!ambush.supported);
        assert!(
            ambush
                .explanation
                .contains("Activate 1 Underground Guerrilla only"),
            "{}",
            ambush.explanation
        );
        assert!(
            ambush
                .explanation
                .contains("succeed automatically without rolling"),
            "{}",
            ambush.explanation
        );
        assert!(
            ambush.explanation.contains(
                "place 1 Available Directorio Guerrilla Underground as if a \"1\" had been rolled"
            ),
            "{}",
            ambush.explanation
        );
        assert!(
            !ambush.explanation.contains("without rolling or Activating"),
            "{}",
            ambush.explanation
        );

        let terror = choice(&game, "directorio:terror");
        assert!(!terror.supported);
        assert!(
            terror.explanation.contains("place a Terror marker"),
            "{}",
            terror.explanation
        );
    }
}
