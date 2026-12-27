//! A faction's Pass (R 1.8, 2.3.3): what its preview and its commit state, for every
//! faction on every card, from one place. Its box comes from the Sequence of Play
//! projection (`Game::project_sequence`), and so do the next decision and the card's end,
//! except in the handoffs whose accepted wording [`Game::pass_handoff`] keeps: Syndicate
//! on cards 18, 20 and 22, Government on card 18 and 26July on card 22.
use super::{Faction, GOVERNMENT_PASS_INCOME, Game, Next, Preview, RESOURCE_CAP, titles::title};

impl Game {
    /// What a Pass's preview states besides its computed changes: whom it hands its role
    /// to, or that the card ends, then the Resource cap when the balance is already there.
    pub(super) fn pass_notes(&self, faction: Faction, after: &Game) -> Vec<String> {
        let mut notes = vec![self.pass_handoff(faction, after.next())];
        notes.extend(self.pass_cap_note(faction));
        notes
    }

    /// A Pass's handoff in the words each card's accepted text uses: Syndicate's 2nd
    /// Eligible Pass where this build stops at the next decision (cards 20 and 22),
    /// Government's 1st Eligible Pass on card 18 and 26July's on Raúl. Every other Pass
    /// states the next role, or the card's end (R 2.3.3, 2.3.7).
    fn pass_handoff(&self, faction: Faction, next: Option<Next>) -> String {
        let card = self.current_card;
        let name = faction.name();
        let ends = match self.next_card() {
            Some(next) => format!(
                "Card {card} ends after Eligibility is adjusted. {} stays in preview",
                title(next)
            ),
            None => format!("Card {card} ends, and no card is left to play: the game ends"),
        };
        match (faction, card) {
            (Faction::Syndicate, 20 | 22) => match self.syndicate_pass_successor() {
                Some(successor) => format!(
                    "Syndicate stays Eligible. {} becomes 2nd Eligible, and this build stops at its decision (R 2.3.3).",
                    successor.name()
                ),
                None => format!(
                    "Syndicate stays Eligible. {ends} (R 2.3.3, 2.3.7)."
                ),
            },
            (Faction::Syndicate, 18) => "Syndicate stays Eligible. Card 18 ends after Eligibility is adjusted. Card 19 stays in preview (R 2.3.3, 2.3.7).".into(),
            (Faction::Government, 18) => "Government stays Eligible for the next card. Syndicate now decides as 1st Eligible (R 2.3.3).".into(),
            (Faction::M26, 22) => format!(
                "26July stays Eligible for the next card. Syndicate becomes 1st Eligible on {} (R 2.3.3).",
                title(card)
            ),
            _ => match next {
                Some(next) => format!(
                    "{name} stays Eligible for the next card. {} becomes {} (R 2.3.3).",
                    next.faction.name(),
                    next.role,
                ),
                None => format!(
                    "{name} stays Eligible. {ends} (R 1.8, 2.3.3, 2.3.7)."
                ),
            },
        }
    }

    /// The rule notes under a Pass's ON COMMIT list: the Resource cap when the balance is
    /// already there, then its income and whom it hands its role to, or the card's end
    /// (R 1.8, 2.3.3, 2.3.7). The next decision is the preview's.
    pub(super) fn pass_rule_notes(&self, faction: Faction, preview: &Preview) -> Vec<String> {
        let income = if faction == Faction::Government {
            format!("{GOVERNMENT_PASS_INCOME} Resources")
        } else {
            "1 Resource".into()
        };
        let mut notes: Vec<String> = self.pass_cap_note(faction).into_iter().collect();
        notes.push(match &preview.next {
            Some(next) => format!(
                "Pass gains {income}, up to {RESOURCE_CAP}. {} becomes {} (R 1.8, 2.3.3).",
                next.faction.name(),
                next.role
            ),
            None => format!(
                "Pass gains {income}, up to {RESOURCE_CAP} (R 1.8, 2.3.3). Card {} then ends and {} (R 2.3.7).",
                self.current_card,
                if self.next_card().is_some() {
                    "Eligibility is adjusted"
                } else {
                    "the game with it: no card is left to play"
                }
            ),
        });
        notes
    }

    /// That `faction`'s balance is already at the Resource cap, so its Pass gains
    /// nothing (R 1.8).
    pub(super) fn pass_cap_note(&self, faction: Faction) -> Option<String> {
        (self.resources[faction.index()] == RESOURCE_CAP).then(|| {
            format!(
                "{} is already at the {RESOURCE_CAP}-Resource cap, so its balance stays at {RESOURCE_CAP} (R 1.8).",
                faction.name()
            )
        })
    }
}
