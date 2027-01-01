use super::*;
use crate::game::results::target_label;

const FACTION: Faction = Faction::Directorio;

pub(crate) const OPEN: &str = "directorio:assassinate";
pub(in crate::game) const PREFIX: &str = "directorio:assassinate:";
const RULE: &str = "R 1.4.5, 4.1, 4.4.3";
const CANCEL: &str = "directorio:assassinate:cancel";
const SELECT_SPACE: &str = "directorio:assassinate:space:";
const TARGET: &str = "directorio:assassinate:target:";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Assassinate {
    #[default]
    Available,
    ChoosingSpace,
    ChoosingTarget(String),
    Used(Assassination),
}

/// What an open Assassinate asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssassinatePhase {
    Space,
    Target,
}

/// One committed Assassinate and the disposition of its target's Cash (R 4.4.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Assassination {
    pub(crate) space: String,
    pub(crate) target: Group,
    pub(crate) cash: Vec<CashDisposition>,
}

impl Assassination {
    /// Assassinate as a DONE item: "Assassinate in Camagüey Province · removed 1 Government
    /// Troop" (R 1.4.5, 4.4.3).
    #[cfg(feature = "tabletop")]
    pub(crate) fn done(&self, space: &Space) -> ResultItem {
        let Group {
            faction,
            kind,
            state,
            ..
        } = self.target;
        let (did, line) = if kind == Kind::Casino {
            let line = PieceLine::closed(&space.name, 1);
            (format!("closed 1 {} Casino", faction.name()), line)
        } else {
            let removed = Shown::pieces(faction, kind, state, 1);
            (
                format!("removed 1 {}", target_label(faction, kind, state)),
                PieceLine::new(&space.name, [removed]).say("removed"),
            )
        };
        ResultItem::new(format!("Assassinate in {} · {did}", space.name))
            .drawn(line.say("Assassinate"))
    }

    pub(crate) fn effect(&self) -> String {
        let target = target_label(self.target.faction, self.target.kind, self.target.state);
        if self.target.kind == Kind::Casino {
            format!("The {target} closes in place.")
        } else {
            format!("The {target} returns to Available Forces.")
        }
    }
}

impl Terror {
    fn assassinate(&self) -> Option<&Assassinate> {
        match &self.activity {
            TerrorActivity::Assassinate(assassinate) => Some(assassinate),
            TerrorActivity::Kidnap(_) | TerrorActivity::Syndicate(_) => None,
        }
    }

    pub(in crate::game) fn assassination(&self) -> Option<&Assassination> {
        self.assassinate()?.outcome()
    }
}

impl Assassinate {
    pub(super) fn outcome(&self) -> Option<&Assassination> {
        match self {
            Self::Used(outcome) => Some(outcome),
            _ => None,
        }
    }

    pub(super) fn used_space(&self) -> Option<&str> {
        self.outcome().map(|outcome| outcome.space.as_str())
    }
}

fn enemy_piece(group: &Group) -> bool {
    group.faction != FACTION
        && group.count > 0
        && (group.kind != Kind::Casino || group.state == State::Open)
}

impl Game {
    /// The Assassinate of Directorio's Terror in progress.
    fn open_assassinate(&self) -> Option<&Assassinate> {
        self.operations.terror()?.assassinate()
    }

    pub(in crate::game) fn assassination(&self) -> Option<&Assassination> {
        self.open_assassinate()?.outcome()
    }

    pub(in crate::game) fn assassinate_phase(&self) -> Option<AssassinatePhase> {
        if self.cash_removal.is_some() {
            return None;
        }
        match self.open_assassinate()? {
            Assassinate::Available | Assassinate::Used(_) => None,
            Assassinate::ChoosingSpace => Some(AssassinatePhase::Space),
            Assassinate::ChoosingTarget(_) => Some(AssassinatePhase::Target),
        }
    }

    fn assassination_block(&self, terror: &Terror, space: &Space) -> Option<&'static str> {
        self.assassination_block_with(terror, space, self.resources[FACTION.index()])
    }

    /// Why Assassinate cannot be used in `space` with `balance` Resources to pay for the
    /// Terror it accompanies there, or `None` where it can.
    fn assassination_block_with(
        &self,
        terror: &Terror,
        space: &Space,
        balance: u8,
    ) -> Option<&'static str> {
        if total(&space.pieces, FACTION, Kind::Guerrilla)
            <= total(&space.pieces, Faction::Government, Kind::Police)
        {
            Some("Guerrillas must outnumber Police")
        } else if !space.pieces.iter().any(enemy_piece) {
            Some("No removable enemy piece")
        } else if terror.used(&space.id) {
            None
        } else if underground(space, FACTION) == 0 {
            Some("No Underground Guerrilla")
        } else if terror.ahead.as_deref() != Some(space.id.as_str()) && cost(space) > balance {
            Some("Its Terror needs funding")
        } else {
            None
        }
    }

    pub(in crate::game) fn directorio_assassinate_offer(&self, limited: bool) -> Choice {
        let mut row = self.assassinate_offer(None, limited);
        row.accompanies = Some(format!("{}:{}", self.revision, DIRECTORIO_TERROR));
        row
    }

    pub(super) fn assassinate_offer(&self, terror: Option<&Terror>, limited: bool) -> Choice {
        if terror.is_some()
            && let Some(refused) = self.closed_by_launder(OPEN, "Assassinate · Special Activity")
        {
            return refused;
        }
        let available = terror
            .filter(|t| t.assassination().is_none() && !limited)
            .is_some_and(|t| {
                self.spaces
                    .iter()
                    .any(|space| self.assassination_block(t, space).is_none())
            });
        let mut choice = self.offer(OPEN, "Assassinate · Special Activity", available, RULE,
            if limited {
                "A Limited Operation takes no Special Activity (R 2.3.5)."
            } else if terror.is_some_and(|t| t.assassination().is_some()) {
                "Assassinate has already resolved."
            } else if terror.is_none() {
                "May accompany full Directorio Terror once. In a selected Terror space where Directorio Guerrillas outnumber Police, remove one enemy piece or close one open Casino and commandeer any removed Cash (R 4.4.3)."
            } else if available {
                "Select a Terror space where Directorio Guerrillas outnumber Police, then choose one enemy piece to remove or one open Casino to close."
            } else {
                "No qualifying Terror space with a removable enemy piece or an open Casino."
            })
            .refused_as(Refusal::Rules);
        // With the Resources that a transfer could bring, some space would qualify: in the
        // open Terror, or once Directorio chooses Terror as an Operation (R 4.4.3).
        let reach = self.balance_after_transfers(FACTION);
        let opened = Terror::open(FACTION);
        if !available
            && !limited
            && terror.is_none_or(|t| t.assassination().is_none())
            && self.spaces.iter().any(|space| {
                self.assassination_block_with(terror.unwrap_or(&opened), space, reach)
                    .is_none()
            })
        {
            if terror.is_some() {
                choice.needs_transfer();
            } else {
                choice = choice.after_step("Choose Terror");
            }
        }
        choice
    }

    pub(in crate::game) fn assassination_choices(&self) -> Option<Vec<Choice>> {
        let terror = self.operations.terror()?;
        let mut choices = match terror.assassinate()? {
            Assassinate::Available | Assassinate::Used(_) => return None,
            Assassinate::ChoosingSpace => self
                .spaces
                .iter()
                .map(|space| {
                    let blocked = self.assassination_block(terror, space);
                    self.offer(
                        &format!("{SELECT_SPACE}{}", space.id),
                        format!("Assassinate · {}", space.name),
                        blocked.is_none(),
                        RULE,
                        blocked.unwrap_or("Choose which enemy piece to remove or close here."),
                    )
                    .at(&space.id, true)
                })
                .collect(),
            Assassinate::ChoosingTarget(id) => self.assassination_targets(self.space_named(id)),
        };
        choices.push(self.offer(
            CANCEL,
            "Leave Assassinate",
            true,
            RULE,
            "Return to Terror without using Assassinate.",
        ));
        Some(choices)
    }

    /// What Assassinating `pick` in `space` does with its Cash.
    fn assassinated(&self, space: &Space, pick: Pick) -> CashRemoval {
        CashRemoval::new(
            space,
            CashQuestionAction::Assassinate,
            Some(FACTION),
            &[pick],
        )
    }

    fn assassination_targets(&self, space: &Space) -> Vec<Choice> {
        let mut choices = Vec::new();
        for group in space.pieces.iter().filter(|group| enemy_piece(group)) {
            let key = format!(
                "{TARGET}{}:{}",
                group.faction.slug(),
                removal_group(group.kind, group.state)
            );
            let target = target_label(group.faction, group.kind, group.state);
            let (verb, does) = if group.kind == Kind::Casino {
                (
                    "Close",
                    "The Casino stays in this space with its closed face up.",
                )
            } else {
                (
                    "Remove",
                    "Return one chosen enemy piece to its Available Forces.",
                )
            };
            for way in Pick::one(space, group.piece()) {
                let cash = way.pick.cash(space);
                let mut said = Said::words(does);
                if let Some(note) = self.assassinated(space, way.pick).foretold(space) {
                    said = said.then(note);
                }
                let id = format!("{key}{}", way.id);
                let take = self.offer(&id, format!("{verb} {target}"), true, RULE, said);
                choices.push(
                    take.picking_in_brief(way.words.as_deref())
                        .for_enemy(group, cash),
                );
            }
        }
        choices
    }

    pub(in crate::game) fn apply_assassinate(&mut self, action: &str) -> Result<(), String> {
        let assassinate = self
            .open_assassinate()
            .ok_or("Open Terror before Assassinate.")?;
        let next = match (assassinate, action) {
            (Assassinate::Available, OPEN) => Assassinate::ChoosingSpace,
            (Assassinate::ChoosingSpace | Assassinate::ChoosingTarget(_), CANCEL) => {
                Assassinate::Available
            }
            (Assassinate::ChoosingSpace, _) => Assassinate::ChoosingTarget(
                action
                    .strip_prefix(SELECT_SPACE)
                    .ok_or("Choose an Assassinate space.")?
                    .into(),
            ),
            (Assassinate::ChoosingTarget(id), _) => {
                let id = id.clone();
                let target = action.strip_prefix(TARGET);
                return self.assassinate(&id, target.ok_or("Choose an enemy piece.")?);
            }
            _ => return Err("Assassinate is unavailable.".into()),
        };
        self.set_assassinate(next);
        Ok(())
    }

    fn set_assassinate(&mut self, next: Assassinate) {
        self.operations
            .terror_mut()
            .expect("Assassinate accompanies Terror")
            .activity = TerrorActivity::Assassinate(next);
    }

    /// Removes or closes in the space `id` the piece that `target` names.
    fn assassinate(&mut self, id: &str, target: &str) -> Result<(), String> {
        const UNKNOWN: &str = "Unknown target.";
        let (piece, holder) = cash::split_holder(target);
        let (faction, piece) = piece.split_once(':').ok_or(UNKNOWN)?;
        let faction = Faction::ALL.into_iter().find(|f| f.slug() == faction);
        let faction = faction.ok_or("Unknown faction.")?;
        let (kind, state) = removal_piece(piece).ok_or("Unknown target piece.")?;
        if kind == Kind::Casino {
            let space = self.spaces.iter_mut().find(|space| space.id == id);
            space
                .ok_or("Unknown space.")?
                .close_casinos(1)
                .map_err(|_| "There is no open Casino to close.")?;
            self.used_assassinate(id, (faction, kind, state), vec![]);
            return Ok(());
        }
        let space = self.space_named(id);
        let pick = Pick::named(space, (faction, kind, state), holder).ok_or(UNKNOWN)?;
        let removal = self.assassinated(space, pick);
        self.remove_pieces(removal)
    }

    /// Finishes Assassinate once the piece has left with its Cash settled.
    pub(in crate::game) fn finish_assassinate(
        &mut self,
        removal: &CashRemoval,
        cash: Vec<CashDisposition>,
    ) {
        self.used_assassinate(&removal.space, removal.picks[0].piece(), cash);
    }

    fn used_assassinate(
        &mut self,
        space: &str,
        (faction, kind, state): cash::Piece,
        cash: Vec<CashDisposition>,
    ) {
        self.set_assassinate(Assassinate::Used(Assassination {
            space: space.to_owned(),
            target: Group {
                faction,
                kind,
                state,
                count: 1,
            },
            cash,
        }));
        self.operations.place_activity_after_its_steps();
    }
}
