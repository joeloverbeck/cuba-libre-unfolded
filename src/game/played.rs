//! Which Operations, Special Activities and Events this build plays. Ordinary coverage
//! comes from the menus offered: by role on every card but 18 to 22, which have their own.
//! The free Rally and the Manifesto Event use their own declarations of the factions that can
//! execute them.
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
    /// The roles in which every card but 18 to 22 offers it (R 2.3.4–5): "as 1st Eligible",
    /// "as 2nd Eligible after the Event" and "as a Limited Operation after an Operation".
    pub roles: Vec<&'static str>,
    /// Those of cards 18 to 22 whose offered menu lets the faction take this Operation or
    /// Special Activity in its turn.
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

/// What each faction is offered in each role on a card of the deck, at the opening. The card is
/// not *Alberto Bayo*, whose prepared position also opens the fixed Attack and Terror.
static ROLE_MENUS: LazyLock<Vec<(Faction, &'static str, Vec<Choice>)>> = LazyLock::new(|| {
    let game = opening_at_card(23);
    let roles = [
        ("as 1st Eligible", Offered::First),
        ("as 2nd Eligible after the Event", Offered::AfterEvent),
        (
            "as a Limited Operation after an Operation",
            Offered::AfterOperation,
        ),
    ];
    let menu = |faction| {
        let game = &game;
        roles.map(move |(role, offered)| (faction, role, game.role_menu(faction, offered)))
    };
    Faction::ALL.into_iter().flat_map(menu).collect()
});

/// The action menus of cards 18 to 22, each paired with its faction and card number, in card
/// order. Read from `Game::opening()`'s own menu builders on a `Game` whose `current_card`
/// matches each menu's card, so `Played::of` stays derived from the rules authority's choices.
static ACTION_MENUS: LazyLock<Vec<(Faction, u8, Vec<Choice>)>> = LazyLock::new(|| {
    let card_18 = opening_at_card(18);
    let mut card_18_syndicate = card_18.syndicate_choices();
    card_18_syndicate.push(card_18.limited_construct_choice());
    let card_19 = opening_at_card(19);
    let card_20 = opening_at_card(20);
    let card_21 = opening_at_card(21);
    let mut card_22 = opening_at_card(22);
    card_22.sequence.set_opening([false, true, true, true]);
    vec![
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

/// Whether `menu` has `action` in a row that this build plays, though the rules may refuse it
/// where the pieces stand now, as they refuse Assassinate where Police are too many.
fn offers(menu: &[Choice], action: &str) -> bool {
    menu.iter().any(|option| {
        option_matches_action(option, action) && option.refusal != Some(Refusal::NotBuilt)
    })
}

impl Played {
    /// Where this build plays `name`, an Operation or Special Activity of `faction`, plus card
    /// 17's conditional free Rally grant when applicable.
    pub fn of(faction: Faction, name: &str) -> Self {
        let action = name.to_lowercase().replace(' ', "-");
        let roles = ROLE_MENUS
            .iter()
            .filter(|(of, _, menu)| *of == faction && offers(menu, &action))
            .map(|(_, role, _)| *role)
            .collect();
        let mut on_cards = Vec::new();
        for (menu_faction, card, options) in ACTION_MENUS.iter() {
            if *menu_faction != faction {
                continue;
            }
            if offers(options, &action) {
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
            roles,
            on_cards,
            free_rally,
        }
    }
}

/// The factions that may execute `text` of the Event of `card` in this build.
/// Preserves existing card-face Event coverage on cards 17, 18, 19 and 21.
pub(super) fn event_by(card: u8, text: Option<EventText>) -> Vec<Faction> {
    if card == 19 {
        return vec![manifesto::EXECUTOR];
    }
    if card == 17 {
        // Whichever faction the card's roles leave it to (R 2.3.4).
        return Faction::ALL.to_vec();
    }
    if !matches!(card, 18 | 21) {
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

    /// An action is played in the roles in which the rules let its faction take it (R 2.3.4–5)
    /// on any card, a Special Activity in none that is Limited; and on those of cards 18 to 22
    /// whose own menus offer it.
    #[test]
    fn an_action_is_played_by_role_and_on_the_cards_with_a_menu_of_their_own() {
        const FULL: [&str; 2] = ["as 1st Eligible", "as 2nd Eligible after the Event"];
        const EVERY: [&str; 3] = [
            "as 1st Eligible",
            "as 2nd Eligible after the Event",
            "as a Limited Operation after an Operation",
        ];
        let on = |cards: &[(u8, Option<&'static str>)]| -> Vec<PlayedOn> {
            cards
                .iter()
                .map(|&(card, optional_activity)| PlayedOn {
                    card,
                    optional_activity,
                })
                .collect()
        };
        for (faction, name, roles, cards, free_rally) in [
            (
                Faction::Directorio,
                "Rally",
                &EVERY[..],
                &[(19, None), (21, None)][..],
                Some(17),
            ),
            (
                Faction::M26,
                "Rally",
                &EVERY[..],
                &[(22, None)][..],
                Some(17),
            ),
            (
                Faction::Syndicate,
                "Construct",
                &EVERY[..],
                &[(18, None), (20, Some("Profit")), (22, None)][..],
                None,
            ),
            (
                Faction::Syndicate,
                "Profit",
                &FULL[..],
                &[(20, None)][..],
                None,
            ),
            (Faction::M26, "Infiltrate", &FULL[..], &[][..], None),
            (Faction::Government, "Transport", &FULL[..], &[][..], None),
            // Fangio (card 21) lists Assault to inspect only.
            (
                Faction::Government,
                "Assault",
                &EVERY[..],
                &[(18, None)][..],
                None,
            ),
            // Not built yet: stage 2 of #785 brings Attack, and #791 brings 26July's March.
            (Faction::M26, "Attack", &[][..], &[][..], None),
            (Faction::M26, "March", &[][..], &[][..], None),
        ] {
            assert_eq!(
                Played::of(faction, name),
                Played {
                    roles: roles.to_vec(),
                    on_cards: on(cards),
                    free_rally,
                },
                "{faction:?} {name}"
            );
        }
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
