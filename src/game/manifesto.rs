//! The optional placements granted by Sierra Maestra Manifesto (card 19).
use super::*;

const PLACE: &str = "manifesto:place:";

/// Card 19's printed order (third-printing Playbook, p. 33).
pub(super) const CARD_19_ORDER: [Faction; 4] = printed_order(19);

/// The committed prefix of card 19's printed order. The first faction without
/// an outcome still owes its decision, even while a side decision is open.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifesto {
    outcomes: Vec<ManifestoOutcome>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ManifestoOutcome {
    Declined(Faction),
    Placed(ManifestoPlacement),
}

impl ManifestoOutcome {
    pub(crate) fn faction(&self) -> Faction {
        match self {
            Self::Declined(faction) => *faction,
            Self::Placed(placement) => placement.faction,
        }
    }

    /// A placement as a DONE item while the Event is in progress (spec #353,
    /// corrections item 13): "Santiago de Cuba · 26July placed 1 Underground
    /// Guerrilla + 1 Base". A decline changes no game state, so it is no result (the
    /// final review's W3): see [`ManifestoOutcome::declined_note`].
    #[cfg(feature = "tabletop")]
    pub(crate) fn done(&self, spaces: &[Space]) -> Option<ResultItem> {
        let Self::Placed(placement) = self else {
            return None;
        };
        let space = spaces
            .iter()
            .find(|space| space.id == placement.space)
            .map_or(placement.space.as_str(), |space| space.name.as_str());
        Some(ResultItem::new(format!(
            "{space} · {} placed {}",
            placement.faction.name(),
            placement.piece_description()
        )))
    }

    /// A decline as a rule note while the Event is in progress: "Government declined
    /// its placement."
    #[cfg(feature = "tabletop")]
    pub(crate) fn declined_note(&self) -> Option<String> {
        match self {
            Self::Declined(faction) => Some(format!("{} declined its placement.", faction.name())),
            Self::Placed(_) => None,
        }
    }
}

impl Manifesto {
    pub fn pending(&self) -> Option<Faction> {
        CARD_19_ORDER.get(self.outcomes.len()).copied()
    }

    pub fn complete(&self) -> bool {
        self.pending().is_none()
    }

    #[cfg(feature = "tabletop")]
    pub(crate) fn outcomes(&self) -> &[ManifestoOutcome] {
        &self.outcomes
    }

    /// Outcomes committed between two positions. Side decisions leave this
    /// prefix at the same length.
    pub(crate) fn outcomes_since(&self, before: Option<&Self>) -> &[ManifestoOutcome] {
        let told = before.map_or(0, |event| event.outcomes.len());
        self.outcomes.get(told..).unwrap_or_default()
    }

    pub(crate) fn placement_in_last_outcome(&self) -> Option<&ManifestoPlacement> {
        match self.outcomes.last()? {
            ManifestoOutcome::Placed(placement) => Some(placement),
            ManifestoOutcome::Declined(_) => None,
        }
    }

    pub(super) fn decline(&mut self) {
        let faction = self
            .pending()
            .expect("A checked decline has a pending faction");
        self.record(ManifestoOutcome::Declined(faction));
    }

    fn record(&mut self, outcome: ManifestoOutcome) {
        debug_assert_eq!(self.pending(), Some(outcome.faction()));
        self.outcomes.push(outcome);
    }

    /// Whether the pending decision is the Event's last.
    fn is_last(&self) -> bool {
        self.outcomes.len() + 1 == CARD_19_ORDER.len()
    }
}

/// Both seats show the documented lists derived from the same committed sequence.
pub(crate) fn serialize_observation<S: serde::Serializer>(
    event: &Option<Manifesto>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize, Default)]
    struct Observed<'a> {
        declines: Vec<Faction>,
        placements: Vec<&'a ManifestoPlacement>,
    }

    event
        .as_ref()
        .map(|event| {
            let mut seen = Observed::default();
            for outcome in &event.outcomes {
                match outcome {
                    ManifestoOutcome::Declined(faction) => seen.declines.push(*faction),
                    ManifestoOutcome::Placed(placement) => seen.placements.push(placement),
                }
            }
            seen
        })
        .serialize(serializer)
}

/// One committed mix from Available Forces in a single space.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestoPlacement {
    pub faction: Faction,
    pub space: String,
    pub pieces: Vec<Group>,
}

/// Available counts before and after a placement for one kind in the mix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AvailableForcesChange {
    pub piece: Group,
    pub from: u8,
    pub to: u8,
}

impl ManifestoPlacement {
    fn id(&self) -> String {
        let kinds = self.pieces.iter().flat_map(|piece| {
            let token = match piece.kind {
                Kind::Troops => "troops",
                Kind::Police => "police",
                Kind::Guerrilla => "guerrilla",
                Kind::Base => "base",
                Kind::Casino => unreachable!("The Manifesto never places Casinos"),
            };
            std::iter::repeat_n(token, usize::from(piece.count))
        });
        format!(
            "{PLACE}{}:{}",
            self.space,
            kinds.collect::<Vec<_>>().join("-")
        )
    }

    pub(crate) fn label(&self) -> String {
        self.pieces
            .iter()
            .map(|piece| piece_words(piece, false))
            .collect::<Vec<_>>()
            .join(" + ")
    }

    pub(crate) fn piece_description(&self) -> String {
        self.pieces
            .iter()
            .map(|piece| piece_words(piece, true))
            .collect::<Vec<_>>()
            .join(" + ")
    }

    fn quantity(&self) -> u8 {
        self.pieces.iter().map(|piece| piece.count).sum()
    }
}

pub(crate) fn is_placement(action: &str) -> bool {
    action.starts_with(PLACE)
}

pub(crate) fn piece_words(piece: &Group, with_state: bool) -> String {
    let name = match (piece.kind, piece.count == 1) {
        (Kind::Troops, true) => "Troop",
        (Kind::Troops, false) => "Troops",
        (Kind::Police, true) => "Police cube",
        (Kind::Police, false) => "Police cubes",
        (Kind::Guerrilla, true) => "Guerrilla",
        (Kind::Guerrilla, false) => "Guerrillas",
        (Kind::Base, true) => "Base",
        (Kind::Base, false) => "Bases",
        (Kind::Casino, true) => "Casino",
        (Kind::Casino, false) => "Casinos",
    };
    let state = if with_state {
        match piece.state {
            State::Underground => "Underground ",
            State::Active => "Active ",
            State::Open => "open ",
            State::Closed => "closed ",
            State::Ordinary => "",
        }
    } else {
        ""
    };
    format!("{} {state}{name}", piece.count)
}

/// Every own piece qualifies, including a closed Casino.
pub(super) fn qualifying_pieces(space: &Space, faction: Faction) -> impl Iterator<Item = &Group> {
    space
        .pieces
        .iter()
        .filter(move |p| p.faction == faction && p.count > 0)
}

pub(crate) fn presence(space: &Space, faction: Faction) -> Option<String> {
    let pieces = qualifying_pieces(space, faction)
        .map(|p| piece_words(p, true))
        .collect::<Vec<_>>();
    (!pieces.is_empty()).then(|| format!("{} has {}", faction.name(), pieces.join(", ")))
}

impl Game {
    /// The rule notes under the Manifesto decline that ends the Event: it lists its box
    /// and its executor's Eligibility, and what its explanation says besides them stays a
    /// note. `None` for another step.
    pub(super) fn manifesto_rule_notes(
        &self,
        action: &str,
        owner: Faction,
        preview: &Preview,
    ) -> Option<Vec<String>> {
        (action == MANIFESTO_DECLINE && preview.records.is_some()).then(|| {
            vec![
                format!("{} places no pieces and spends no Resources.", owner.name()),
                self.manifesto_end(),
            ]
        })
    }

    /// What the Event's end leaves: the next faction's decision, or the card's end where the
    /// executor was 2nd Eligible or no other faction is left to act (R 2.3.4, 2.3.7).
    fn manifesto_end(&self) -> String {
        let executor = self.event_executor.expect("the Manifesto has an executor");
        let mut after = self.sequence.clone();
        after.record(executor, CardActionKind::Event(None));
        let next = (!after.settled(CARD_19_ORDER)).then(|| after.deciding(CARD_19_ORDER));
        match next.flatten() {
            Some(next) => format!(
                "The Event ends. {} has the {} choices.",
                next.name(),
                after.offered().role()
            ),
            None => format!("The Event ends. {} (R 2.3.7).", self.card_end()),
        }
    }

    /// What follows the pending decision: the next faction's, or the end of the Event.
    fn manifesto_handoff(&self, manifesto: &Manifesto) -> String {
        if manifesto.is_last() {
            let executor = self.event_executor.expect("the Manifesto has an executor");
            return format!(
                "{} stays Eligible. {}",
                executor.name(),
                self.manifesto_end()
            );
        }
        let next = CARD_19_ORDER[manifesto.outcomes.len() + 1];
        format!("{} decides next.", next.name())
    }

    /// The card's one text, for any faction that may execute the Event (R 2.3.4, 5.1).
    pub(super) fn manifesto_choice(&self, faction: Faction, role: &str) -> Choice {
        let name = faction.name();
        self.offer(
            turning::EVENT,
            "Event",
            true,
            "R 2.3.4, 5.1",
            Said::words(format!("{name} may execute the Event as {role}."))
                .cites()
                .then(format!(
                    "{MANIFESTO} {name} stays Eligible for the next card, and transfers and removes its own while others place (R 1.4.1, 1.5.1)."
                )),
        )
    }

    /// The open Event's decisions, and its executor's own removal and transfer beside them
    /// whoever places (R 1.4.1, 1.5.1).
    pub(super) fn manifesto_menu(&self, manifesto: &Manifesto) -> Vec<Choice> {
        if self.removal.is_some() {
            return self.removal_menu();
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        let executor = self.executing().expect("the Manifesto has an executor");
        let mut choices = self.manifesto_decisions(manifesto);
        choices.extend(self.event_side_choices(executor).map(|mut choice| {
            choice.owner = executor;
            Self::label_with_owner(&mut choice);
            choice
        }));
        choices
    }

    pub(super) fn manifesto_base_limit(
        &self,
        space: &Space,
        faction: Faction,
    ) -> Option<&'static str> {
        (space.terrain != Terrain::EconomicCenter
            && space.ordinary_base_capacity() == 0
            && total(&self.available, faction, Kind::Base) > 0)
            .then_some("2 non-Casino Base slots full (R 1.4.2).")
    }

    fn manifesto_placements(&self, faction: Faction) -> Vec<ManifestoPlacement> {
        let available_groups: Vec<_> = self
            .available
            .iter()
            .filter(|g| g.faction == faction && g.kind != Kind::Casino && g.count > 0)
            .collect();
        let mut plans = Vec::new();
        for space in &self.spaces {
            if qualifying_pieces(space, faction).next().is_none() {
                continue;
            }
            let base_capacity = space.ordinary_base_capacity();
            let kinds: Vec<_> = available_groups
                .iter()
                .filter_map(|g| {
                    let count = if g.kind == Kind::Base {
                        g.count.min(base_capacity)
                    } else {
                        g.count
                    };
                    (count > 0).then_some((g.kind, count))
                })
                .collect();
            let placement = |pieces| ManifestoPlacement {
                faction,
                space: space.id.clone(),
                pieces,
            };
            for (i, &(first, available)) in kinds.iter().enumerate() {
                plans.push(placement(vec![group(faction, first, 1)]));
                if available >= 2 {
                    plans.push(placement(vec![group(faction, first, 2)]));
                }
                for &(second, _) in &kinds[i + 1..] {
                    plans.push(placement(vec![
                        group(faction, first, 1),
                        group(faction, second, 1),
                    ]));
                }
            }
        }
        // If anything can be done in full, R 5.1.3 does not permit selecting a lesser
        // effect. Compare all qualifying spaces because the Event leaves the space open.
        let most = plans
            .iter()
            .map(ManifestoPlacement::quantity)
            .max()
            .unwrap_or(0);
        plans.retain(|plan| plan.quantity() == most);
        plans
    }

    pub(super) fn manifesto_decisions(&self, manifesto: &Manifesto) -> Vec<Choice> {
        let faction = manifesto.pending().expect("the open Event has a decision");
        let after = self.manifesto_handoff(manifesto);
        let placements = self.manifesto_placements(faction);
        let no_placement = if placements.is_empty() {
            "No placement is possible from Available Forces in a qualifying space. "
        } else {
            ""
        };
        let mut choices = Vec::with_capacity(placements.len() + 1);
        for plan in placements {
            let space = self.spaces.iter().find(|s| s.id == plan.space).unwrap();
            let qualifies = presence(space, faction).expect("A placement needs own presence");
            let partial = if plan.quantity() == 1 {
                " Only one piece can be placed (R 5.1.3)."
            } else {
                ""
            };
            let stacking = self
                .manifesto_base_limit(space, faction)
                .map(|reason| format!(" {reason}"))
                .unwrap_or_default();
            choices.push(self.offer(
                &plan.id(),
                plan.label(),
                true,
                "R 5.1",
                format!("{}: {qualifies}. Place {} from Available Forces at no Resource cost.{partial}{stacking} {after}",
                    space.name, plan.piece_description()),
            ).at(&plan.space, true));
        }
        choices.push(self.offer(
            MANIFESTO_DECLINE,
            "Decline placement",
            true,
            "R 5.1",
            format!(
                "{no_placement}{} places no pieces and spends no Resources. {after}",
                faction.name()
            ),
        ));
        choices
    }

    pub(super) fn apply_manifesto_placement(&mut self, action: &str) -> Result<(), String> {
        let faction = self.owner();
        let plan = self
            .manifesto_placements(faction)
            .into_iter()
            .find(|p| p.id() == action)
            .ok_or("The placement is no longer legal.")?;
        let space = self.spaces.iter_mut().find(|s| s.id == plan.space).unwrap();
        for piece in &plan.pieces {
            let available = self
                .available
                .iter_mut()
                .find(|g| g.faction == faction && g.kind == piece.kind)
                .expect("A checked placement has this group in Available Forces");
            available.count -= piece.count;
            if let Some(on_map) = space
                .pieces
                .iter_mut()
                .find(|g| g.faction == faction && g.kind == piece.kind && g.state == piece.state)
            {
                on_map.count += piece.count;
            } else {
                space.pieces.push(piece.clone());
            }
        }
        self.manifesto
            .as_mut()
            .expect("Manifesto decision")
            .record(ManifestoOutcome::Placed(plan));
        Ok(())
    }

    pub(super) fn manifesto_available_forces_preview(
        &self,
        after: &Game,
    ) -> Vec<AvailableForcesChange> {
        let plan = after
            .manifesto
            .as_ref()
            .and_then(Manifesto::placement_in_last_outcome)
            .expect("The preview resolved a placement");
        plan.pieces
            .iter()
            .map(|piece| AvailableForcesChange {
                piece: piece.clone(),
                from: total(&self.available, plan.faction, piece.kind),
                to: total(&after.available, plan.faction, piece.kind),
            })
            .collect()
    }

    pub(super) fn manifesto_space_reason(&self, space: &Space, here: &[&Choice]) -> String {
        let faction = self.owner();
        if !here.is_empty() {
            if self.manifesto_base_limit(space, faction).is_some() {
                "Both Base slots full (R 1.4.2).".into()
            } else {
                "Placement available here.".into()
            }
        } else if qualifying_pieces(space, faction).next().is_some() {
            "No legal mix fits here.".into()
        } else {
            format!("{} has no piece here.", faction.name())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R 5.1.3 carries out only what is possible. In this diagnostic position,
    /// one or zero of the six Syndicate Guerrillas are Available, and Havana's
    /// Casino is the only piece it has there.
    #[test]
    fn manifesto_places_only_what_is_available() {
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:pass",
            "advance-card",
            turning::EVENT,
            MANIFESTO_DECLINE,
            MANIFESTO_DECLINE,
        ] {
            game.apply(action).unwrap();
        }
        let faction = Faction::Syndicate;
        for available in [1, 0] {
            let mut game = game.clone();
            game.spaces
                .iter_mut()
                .find(|s| s.id == "la-habana")
                .unwrap()
                .pieces
                .push(group(faction, Kind::Guerrilla, 6 - available));
            game.available
                .iter_mut()
                .find(|g| g.faction == faction && g.kind == Kind::Guerrilla)
                .unwrap()
                .count = available;
            let before = game.observe();
            let mut declined = game.clone();
            declined.apply(MANIFESTO_DECLINE).unwrap();
            let after_decline = declined.observe();
            assert_eq!(after_decline.owner, Faction::Government);
            assert_eq!(after_decline.spaces, before.spaces);
            assert_eq!(after_decline.available, before.available);
            assert_eq!(after_decline.standings, before.standings);

            let refused = format!(
                "{}:manifesto:place:havana:guerrilla-guerrilla",
                before.revision
            );
            assert!(game.submit(faction, before.revision, &refused).is_err());
            assert_eq!(game.observe(), before);
            if available == 0 {
                assert_eq!(
                    before
                        .choices
                        .iter()
                        .filter(|c| c.owner == faction)
                        .map(Choice::action)
                        .collect::<Vec<_>>(),
                    [MANIFESTO_DECLINE]
                );
                continue;
            }

            let havana = before
                .choices
                .iter()
                .filter(|c| c.space() == Some("havana"))
                .collect::<Vec<_>>();
            assert_eq!(havana.len(), 1);
            assert_eq!(havana[0].label, "1 Guerrilla");
            assert!(
                havana[0]
                    .explanation
                    .contains("Only one piece can be placed")
            );
            assert_eq!(
                havana[0]
                    .preview
                    .as_ref()
                    .unwrap()
                    .placement_available_forces,
                [AvailableForcesChange {
                    piece: group(faction, Kind::Guerrilla, 1),
                    from: 1,
                    to: 0
                },]
            );
            game.submit(faction, before.revision, &havana[0].id)
                .unwrap();
            let after = game.observe();
            let city = after.spaces.iter().find(|s| s.id == "havana").unwrap();
            assert_eq!(total(&city.pieces, faction, Kind::Guerrilla), 1);
            assert_eq!(total(&city.pieces, faction, Kind::Casino), 1);
            assert_eq!(city.control(), Some(Faction::Government));
            assert_eq!(total(&after.available, faction, Kind::Guerrilla), 0);
            assert_eq!(after.standings, before.standings);
            assert_eq!(after.owner, Faction::Government);
        }
    }
}
