//! Which Operations, Special Activities and Events this build plays. Ordinary coverage
//! comes from the offered menus across cards 17–22. The free Rally and the Manifesto
//! Event use their own declarations of the factions that can execute them.
use super::*;
use std::sync::LazyLock;

/// One card on which a faction's Operation or Special Activity is offered as playable in
/// this build, together with any supported Special Activity offered alongside it there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayedOn {
    pub card: u8,
    /// Supported Special Activity that may accompany this Operation on `card` when the
    /// menu offers the Operation both with and without it (for example, Profit with
    /// Construct on card 20).
    pub optional_activity: Option<&'static str>,
}

/// Where this build lets a faction take an Operation or a Special Activity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Played {
    /// Cards whose offered menu lets the faction take this Operation or Special Activity
    /// in its turn, or via another option of that menu as Terror opens Kidnap.
    pub on_cards: Vec<PlayedOn>,
    /// Card whose unshaded Event conditionally grants this faction a free Rally in each
    /// space where it has a Base (R 5.1, 5.5).
    pub free_rally: Option<u8>,
}

fn opening_at_card(card: u8) -> Game {
    let mut game = Game::opening();
    game.current_card = card;
    game
}

/// Every offered action menu of this build paired with its faction and card number, in
/// card order. Read from `Game::opening()`'s own menu builders on a `Game` whose
/// `current_card` matches each menu's card, so `Played::of` stays derived from the rules
/// authority's choices without leaking card-17 state onto later cards.
static ACTION_MENUS: LazyLock<Vec<(Faction, u8, Vec<Choice>)>> = LazyLock::new(|| {
    let card_17 = opening_at_card(17);
    // Directorio's card-17 roles: 1st Eligible, and 2nd Eligible after Kidnap (#523).
    let mut card_17_directorio = card_17.card_17_first_choices(Faction::Directorio);
    card_17_directorio.extend(card_17.directorio_choices(true));
    let card_18 = opening_at_card(18);
    let mut card_18_syndicate = card_18.syndicate_choices();
    card_18_syndicate.push(card_18.limited_construct_choice());
    let card_19 = opening_at_card(19);
    let card_20 = opening_at_card(20);
    let card_21 = opening_at_card(21);
    let mut card_22 = opening_at_card(22);
    card_22.sequence.set_opening([false, true, true, true]);
    vec![
        (Faction::M26, 17, card_17.opening_choices()),
        (Faction::Directorio, 17, card_17_directorio),
        (
            Faction::Government,
            17,
            card_17.card_17_first_choices(Faction::Government),
        ),
        (
            Faction::Syndicate,
            17,
            card_17.card_17_first_choices(Faction::Syndicate),
        ),
        (Faction::Government, 18, card_18.government_choices()),
        (Faction::Syndicate, 18, card_18_syndicate),
        (Faction::M26, 19, card_19.manifesto_choices()),
        (
            Faction::Directorio,
            19,
            card_19.manifesto_directorio_choices(),
        ),
        (Faction::M26, 20, card_20.the_twelve_choices()),
        (Faction::Syndicate, 20, card_20.twelve_syndicate_choices()),
        (Faction::Government, 20, card_20.twelve_government_choices()),
        (Faction::Government, 21, card_21.fangio_choices()),
        (Faction::Directorio, 21, card_21.fangio_directorio_choices()),
        (Faction::M26, 22, card_22.raul_choices()),
        (Faction::Syndicate, 22, card_22.syndicate_options(false)),
    ]
});

fn option_matches_action(option: &Choice, action: &str) -> bool {
    option.action().rsplit(':').next() == Some(action)
        || (action == "construct" && option.action() == construct::LIMITED)
        || (action == "rally"
            && matches!(
                option.action(),
                paid_rally::LIMITED | paid_rally::SYNDICATE_LIMITED
            ))
        || (action == "profit" && option.action() == construct::CONSTRUCT_PROFIT)
}

fn paired_activity_name(option: &Choice) -> Option<&'static str> {
    (option.action() == construct::CONSTRUCT_PROFIT).then_some("Profit")
}

impl Played {
    /// Where this build plays `name`, an Operation or Special Activity of `faction`: an
    /// option that can be chosen, or that another of the menu opens, as Terror opens Kidnap,
    /// plus card 17's conditional free Rally grant when applicable.
    pub fn of(faction: Faction, name: &str) -> Self {
        let action = name.to_lowercase().replace(' ', "-");
        let mut on_cards = Vec::new();
        for (menu_faction, card, options) in ACTION_MENUS.iter() {
            if *menu_faction != faction {
                continue;
            }
            let playable = options.iter().any(|option| {
                option_matches_action(option, &action)
                    && (option.supported || !option.remedies.is_empty())
            });
            if playable {
                let optional_activity = options.iter().find_map(|option| {
                    let accompanies_this = option
                        .accompanies
                        .as_deref()
                        .is_some_and(|op| op.rsplit(':').next() == Some(action.as_str()));
                    (option.supported && accompanies_this)
                        .then(|| paired_activity_name(option))
                        .flatten()
                });
                on_cards.push(PlayedOn {
                    card: *card,
                    optional_activity,
                });
            }
        }
        let free_rally =
            (action == "rally" && rally::BENEFICIARIES.contains(&faction)).then_some(17);
        Self {
            on_cards,
            free_rally,
        }
    }

    /// The roles in which card 17 (*Alberto Bayo*) offers `name` to `faction`, read from
    /// that card's menu for each role at the opening (R 2.3.4–5): "1st Eligible", "2nd
    /// Eligible after an Event" and "a Limited Operation after an Operation". An option
    /// counts when it is supported there or refused with a remedy that can make it so,
    /// such as a Resource transfer. Empty for 26July, which is 1st Eligible on card 17
    /// by the card's order.
    pub fn card_17_roles(faction: Faction, name: &str) -> Vec<&'static str> {
        if faction == Faction::M26 {
            return vec![];
        }
        let action = name.to_lowercase().replace(' ', "-");
        let game = Game::opening();
        let after_operation = CardActionKind::OperationOnly(Operation::Terror);
        [
            ("1st Eligible", game.card_17_first_choices(faction)),
            (
                "2nd Eligible after an Event",
                game.card_17_second_choices(faction, CardActionKind::Event(None)),
            ),
            (
                "a Limited Operation after an Operation",
                game.card_17_second_choices(faction, after_operation),
            ),
        ]
        .into_iter()
        .filter(|(_, menu)| {
            menu.iter().any(|option| {
                option_matches_action(option, &action)
                    && (option.supported || !option.remedies.is_empty())
            })
        })
        .map(|(role, _)| role)
        .collect()
    }
}

/// The factions that may execute `text` of the Event of `card` in this build.
/// Preserves existing card-face Event coverage on cards 17, 18, 19 and 21.
pub(super) fn event_by(card: u8, text: Option<EventText>) -> Vec<Faction> {
    if card == 19 {
        return vec![manifesto::EXECUTOR];
    }
    if !matches!(card, 17 | 18 | 21) {
        return Vec::new();
    }
    Faction::ALL
        .into_iter()
        .filter(|faction| {
            ACTION_MENUS.iter().any(|(menu_faction, on, options)| {
                menu_faction == faction
                    && *on == card
                    && options
                        .iter()
                        .any(|option| option.supported && option.event_text() == Some(text))
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn played_of_reports_paid_rally_construct_with_optional_profit_and_negative_controls() {
        assert_eq!(
            Played::of(Faction::Directorio, "Rally"),
            Played {
                on_cards: vec![
                    PlayedOn {
                        card: 17,
                        optional_activity: None,
                    },
                    PlayedOn {
                        card: 19,
                        optional_activity: None,
                    },
                    PlayedOn {
                        card: 21,
                        optional_activity: None,
                    },
                ],
                free_rally: Some(17),
            }
        );
        assert_eq!(
            Played::of(Faction::M26, "Rally"),
            Played {
                on_cards: vec![
                    PlayedOn {
                        card: 17,
                        optional_activity: None,
                    },
                    PlayedOn {
                        card: 22,
                        optional_activity: None,
                    },
                ],
                free_rally: Some(17),
            }
        );
        assert_eq!(
            Played::of(Faction::Syndicate, "Construct"),
            Played {
                on_cards: vec![
                    // Card 17's 1st Eligible menu (#525).
                    PlayedOn {
                        card: 17,
                        optional_activity: Some("Profit"),
                    },
                    PlayedOn {
                        card: 18,
                        optional_activity: None,
                    },
                    PlayedOn {
                        card: 20,
                        optional_activity: Some("Profit"),
                    },
                    PlayedOn {
                        card: 22,
                        optional_activity: None,
                    },
                ],
                free_rally: None,
            }
        );
        assert_eq!(
            Played::of(Faction::Syndicate, "Profit"),
            Played {
                on_cards: vec![
                    PlayedOn {
                        card: 17,
                        optional_activity: None,
                    },
                    PlayedOn {
                        card: 20,
                        optional_activity: None,
                    },
                ],
                free_rally: None,
            }
        );
        // Card 17 (#524) and card 18 play Government's Assault. Negative control: Fangio
        // (card 21) lists it as inspection-only.
        assert_eq!(
            Played::of(Faction::Government, "Assault"),
            Played {
                on_cards: vec![
                    PlayedOn {
                        card: 17,
                        optional_activity: None,
                    },
                    PlayedOn {
                        card: 18,
                        optional_activity: None,
                    },
                ],
                free_rally: None,
            }
        );
    }

    #[test]
    fn event_by_preserves_existing_card_face_event_coverage() {
        assert_eq!(
            event_by(17, Some(EventText::Unshaded)),
            vec![
                Faction::Government,
                Faction::M26,
                Faction::Directorio,
                Faction::Syndicate,
            ]
        );
        assert_eq!(
            event_by(17, Some(EventText::Shaded)),
            vec![
                Faction::Government,
                Faction::M26,
                Faction::Directorio,
                Faction::Syndicate,
            ]
        );
        assert_eq!(event_by(18, None), Vec::<Faction>::new());
        assert_eq!(event_by(19, None), vec![Faction::M26]);
        assert_eq!(event_by(20, Some(EventText::Shaded)), Vec::<Faction>::new());
        assert_eq!(
            event_by(21, Some(EventText::Unshaded)),
            vec![Faction::Government]
        );
        assert_eq!(
            event_by(21, Some(EventText::Shaded)),
            vec![Faction::Government]
        );
        assert_eq!(
            event_by(22, Some(EventText::Unshaded)),
            Vec::<Faction>::new()
        );
    }
}
