use super::*;
use crate::game::{cash::destinations_after_return, results::target_label};

const FACTION: Faction = Faction::Directorio;

pub(in crate::game) const OPEN: &str = "directorio:assassinate";
pub(in crate::game) const PREFIX: &str = "directorio:assassinate:";
const RULE: &str = "R 1.4.5, 4.1, 4.4.3";
const CANCEL: &str = "directorio:assassinate:cancel";
const REMOVE_CASH: &str = "directorio:assassinate:cash:remove";
const CASH: &str = "directorio:assassinate:cash:";
const COMMANDEER: &str = "directorio:assassinate:commandeer:";
const SELECT_SPACE: &str = "directorio:assassinate:space:";
const TARGET: &str = "directorio:assassinate:target:";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Assassinate {
    #[default]
    Available,
    ChoosingSpace,
    ChoosingTarget(String),
    Cash(CashPlacement),
    Commandeer(CashPlacement),
    Used(Assassination),
}

/// What an open Assassinate asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AssassinatePhase {
    Space,
    Target,
    CashOwner,
    Commandeer,
}

/// One committed Assassinate and the disposition of its target's Cash (R 4.4.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Assassination {
    pub(crate) space: String,
    pub(crate) target: Group,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) cash: Option<ReturnedCash>,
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

    /// The Cash that the removed piece held, as an item of ON COMMIT and DONE, where another piece
    /// in the space received it (R 4.5.2).
    pub(crate) fn cash_item(&self) -> Option<ResultItem> {
        let cash = self.cash.as_ref()?;
        let line = PieceLine::cash(&cash.space, cash.cash, &cash.destination);
        Some(ResultItem::new(self.cash_effect()?).drawn(line))
    }

    pub(crate) fn effect(&self) -> String {
        let target = target_label(self.target.faction, self.target.kind, self.target.state);
        if self.target.kind == Kind::Casino {
            format!("The {target} closes in place.")
        } else {
            format!("The {target} returns to Available Forces.")
        }
    }

    pub(crate) fn cash_effect(&self) -> Option<String> {
        let cash = self.cash.as_ref()?;
        let CashDestination::Holder(to) = &cash.destination else {
            return None;
        };
        Some(format!(
            "{} owns {} Cash. It goes {}.",
            to.faction.name(),
            cash.cash,
            to.under()
        ))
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

/// `label`, a Cash holder's `target_label`, without the word "Guerrilla", which its face already
/// says: with it, an Underground one's commit button would not fit on one line (#849). A cube's
/// label stays as it is.
fn holder_label(label: &str) -> &str {
    label.trim_end_matches(" Guerrilla")
}

fn holder_selection(target: &CashPlacement) -> String {
    format!(
        "{}:{}:1:holder:{}",
        target.space,
        removal_group(target.kind, target.state),
        target.holder.expect("a pending Assassinate Cash holder"),
    )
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
        match self.open_assassinate()? {
            Assassinate::Available | Assassinate::Used(_) => None,
            Assassinate::ChoosingSpace => Some(AssassinatePhase::Space),
            Assassinate::ChoosingTarget(_) => Some(AssassinatePhase::Target),
            Assassinate::Cash(_) => Some(AssassinatePhase::CashOwner),
            Assassinate::Commandeer(_) => Some(AssassinatePhase::Commandeer),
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
        } else if cost(space) > balance {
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

    pub(in crate::game) fn assassination_owner(&self) -> Option<Faction> {
        let Assassinate::Cash(target) = self.open_assassinate()? else {
            return None;
        };
        Some(target.faction)
    }

    /// The removed piece whose Cash Assassinate asks about now: first its owner, then
    /// Directorio (R 4.4.3, 4.5.2).
    pub(in crate::game) fn assassinated_holder(&self) -> Option<&CashPlacement> {
        match self.open_assassinate()? {
            Assassinate::Cash(target) | Assassinate::Commandeer(target) => Some(target),
            _ => None,
        }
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
            Assassinate::Cash(target) => {
                let mut choices = self.assassination_cash_choices(target, false);
                choices.push(self.offer(
                    REMOVE_CASH,
                    "Remove the Cash",
                    true,
                    "R 4.4.3, 4.5.2",
                    "Directorio will place the removed Cash under one of its Guerrillas here.",
                ));
                return Some(choices);
            }
            Assassinate::Commandeer(target) => {
                return Some(self.assassination_cash_choices(target, true));
            }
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

    fn assassination_targets(&self, space: &Space) -> Vec<Choice> {
        let mut choices = Vec::new();
        for group in space.pieces.iter().filter(|group| enemy_piece(group)) {
            let key = format!(
                "{TARGET}{}:{}",
                group.faction.slug(),
                removal_group(group.kind, group.state)
            );
            let target = target_label(group.faction, group.kind, group.state);
            let held = space.holders_of(group.piece());
            if usize::from(group.count) > held.len() {
                let (verb, explanation) = if group.kind == Kind::Casino {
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
                let label = if held.is_empty() {
                    format!("{verb} {target}")
                } else {
                    format!("{verb} {target}, no Cash")
                };
                let take = self.offer(&key, label, true, RULE, explanation);
                choices.push(take.for_enemy(group, 0));
            }
            let holder = holder_label(&target);
            for (ordinal, cash) in (1..).zip(held) {
                choices.push(self.offer(&format!("{key}:{ordinal}"),
                    format!("Remove {holder} · Cash holder {ordinal}"), true, RULE,
                    "The Cash owner chooses to transfer or remove its Cash before the piece leaves (R 4.5.2).")
                    .for_enemy(group, cash));
            }
        }
        choices
    }

    fn assassination_cash_choices(&self, target: &CashPlacement, commandeer: bool) -> Vec<Choice> {
        destinations_after_return(&self.spaces, target.faction, &holder_selection(target))
            .into_iter()
            .filter_map(|destination| match destination {
                CashDestination::Holder(to) => Some(to),
                CashDestination::Available => None,
            })
            .filter(|to| !commandeer || to.faction == FACTION)
            .map(|to| {
                let prefix = if commandeer { COMMANDEER } else { CASH };
                let lead = if commandeer {
                    "Place Cash with"
                } else {
                    "Transfer Cash to"
                };
                let piece = target_label(to.faction, to.kind, to.state);
                let piece = match to.holder {
                    Some(n) => format!("{}, holder {n}", holder_label(&piece)),
                    None => piece,
                };
                self.offer(
                    &format!("{prefix}{}", to.slug()),
                    format!("{lead} {piece}"),
                    true,
                    "R 4.4.3, 4.5.2",
                    "Return the targeted piece to Available and move its Cash to this piece.",
                )
            })
            .collect()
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
            (Assassinate::ChoosingTarget(space), _) => {
                let id = action
                    .strip_prefix(TARGET)
                    .ok_or("Choose an enemy piece.")?;
                let (faction, piece) = id.split_once(':').ok_or("Unknown target.")?;
                let faction = Faction::ALL
                    .into_iter()
                    .find(|f| f.slug() == faction)
                    .ok_or("Unknown faction.")?;
                let space = space.clone();
                if piece.contains(':') {
                    Assassinate::Cash(
                        CashPlacement::from_slug(&space, id).ok_or("Unknown Cash holder.")?,
                    )
                } else {
                    if piece == "open-casino" {
                        self.spaces
                            .iter_mut()
                            .find(|target| target.id == space)
                            .ok_or("Unknown space.")?
                            .close_casinos(1)
                            .map_err(|_| "There is no open Casino to close.")?;
                    } else {
                        self.return_own_pieces(faction, &format!("{space}:{piece}:1"))?;
                    }
                    let (kind, state) = removal_piece(piece).ok_or("Unknown target piece.")?;
                    Assassinate::Used(Assassination {
                        space,
                        target: Group {
                            faction,
                            kind,
                            state,
                            count: 1,
                        },
                        cash: None,
                    })
                }
            }
            (Assassinate::Cash(target), REMOVE_CASH) => Assassinate::Commandeer(target.clone()),
            (Assassinate::Cash(target), _) | (Assassinate::Commandeer(target), _) => {
                let target = target.clone();
                let to = action
                    .strip_prefix(CASH)
                    .or_else(|| action.strip_prefix(COMMANDEER))
                    .ok_or("Choose who receives the Cash.")?;
                let selection = format!("{}:cash:{to}", holder_selection(&target));
                let cash = crate::game::returned_cash(
                    &self.spaces,
                    target.faction,
                    &format!("remove:{selection}"),
                )
                .ok_or("Unknown Cash disposition.")?;
                self.return_pieces_with_cash(target.faction, &selection)?;
                Assassinate::Used(Assassination {
                    space: target.space,
                    target: Group {
                        faction: target.faction,
                        kind: target.kind,
                        state: target.state,
                        count: 1,
                    },
                    cash: Some(cash),
                })
            }
            _ => return Err("Assassinate is unavailable.".into()),
        };
        self.operations
            .terror_mut()
            .expect("Assassinate accompanies Terror")
            .activity = TerrorActivity::Assassinate(next);
        if self.assassination().is_some() {
            self.operations.place_activity_after_its_steps();
        }
        Ok(())
    }
}
