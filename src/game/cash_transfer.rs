//! Cash transfers on *Alberto Bayo* (card 17, #560). A Cash owner moves its Cash to another
//! Guerrilla or cube in the same space, of any faction, whose faction then owns it
//! (R 1.5.1, 4.5.2). It is each owner's own choice, whichever faction decides, at every
//! decision until the card settles, and each other owner is asked once when a faction
//! finishes a paid Rally or Construct (local policy, “Voluntary Cash transfers”). Cards 20 to
//! 22 list one inspection-only row instead (`Game::voluntary_cash_transfer_choice`).
//!
//! `cash-transfer:<space>:<holder>:to:<receiver>` names both pieces as `profit:place`
//! names a receiving piece. The receiver's ordinal among its group's holders is counted
//! once the moving Cash has left its holder.
use super::construct::{cash_holders, cash_words, without};
use super::*;

const PREFIX: &str = "cash-transfer:";
const TO: &str = ":to:";
const RULE: &str = "R 1.5.1, 4.5.2";
const NOT_THERE: &str =
    "That Cash, or another Guerrilla or cube as named to receive it, is not there (R 4.5.2).";
const UNCHANGED: &str = "The receiving piece is like the one that holds the Cash, so the transfer would change nothing (R 4.5.2).";
const CLOSED: &str = "This build plays Cash transfers on card 17 only, until the card settles (local policy; R 4.5.2).";
const ASSASSINATE_ASKS: &str =
    "Assassinate asks where the Cash of this piece goes; that answer comes first (R 4.4.3, 4.5.2).";
/// Keeps the Cash when a Finish asks its owner.
pub(crate) const KEEP: &str = "keep-cash";

/// The question a Finish puts to each other faction that could transfer Cash,
/// before card 17 settles (R 4.5.2; local policy, “Voluntary Cash transfers”): the factions
/// asked so far, the last of them deciding now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CashAsk {
    asked: Vec<Faction>,
}

/// "Syndicate has finished": the faction whose Finish opened the question still executes until
/// the last answer.
pub(crate) fn has_finished(executing: Option<Faction>) -> String {
    let name = executing.map_or("The executing faction", Faction::name);
    format!("{name} has finished")
}

/// What a Finish asks of a Cash owner.
pub(crate) fn asks(owner: Faction) -> String {
    format!("{} transfers its Cash or keeps it", owner.name())
}

/// Whether `action` transfers Cash, or names a holder whose Cash cannot be transferred.
pub(crate) fn is_transfer(action: &str) -> bool {
    action.starts_with(PREFIX)
}

/// Whether `action` is a Cash owner's commit: a transfer, or keeping the Cash when asked.
pub(crate) fn commits(action: &str) -> bool {
    is_transfer(action) || action == KEEP
}

/// One Cash transfer: the piece that held the Cash and the piece that receives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CashTransfer {
    pub from: CashPlacement,
    pub to: CashPlacement,
    pub cash: u8,
}

impl CashTransfer {
    /// The transfer as the preview, the seats and the reports state it: "Havana: 1 Cash
    /// goes from Government's Police to Directorio's Guerrilla (Underground), Directorio
    /// owns it", or "…, Government still owns it".
    pub fn sentence(&self, space: &str) -> String {
        format!(
            "{space}: {} goes from {} to {}, {}",
            cash_words(self.cash),
            piece(&self.from),
            piece(&self.to),
            self.ownership()
        )
    }

    /// Who owns the Cash afterwards (R 4.5.2).
    pub fn ownership(&self) -> String {
        let owner = self.to.faction.name();
        if self.from.faction == self.to.faction {
            format!("{owner} still owns it")
        } else {
            format!("{owner} owns it")
        }
    }
}

/// A piece by its faction, kind and face: "Directorio's Guerrilla (Underground)".
fn piece(at: &CashPlacement) -> String {
    format!(
        "{}'s {}{}",
        at.faction.name(),
        construct::holder_kind(at.kind),
        at.face_parenthetical()
    )
}

/// A holder in `space`: where its Cash stands in `space.cash`, and the pieces that may
/// receive it.
struct Held {
    at: CashPlacement,
    index: usize,
    receivers: Vec<CashPlacement>,
    /// Whether another piece of the holder's own group there holds no Cash.
    alike: bool,
}

/// Every Cash holder in `space` with the pieces its Cash may go to: each other Guerrilla
/// or cube there (R 4.5.2). A piece of the holder's own group that holds no Cash is left
/// out: pieces of a group are alike, so that move would leave the position as it was.
fn held(space: &Space) -> Vec<Held> {
    cash_holders(space)
        .into_iter()
        .filter_map(|at| {
            let nth = usize::from(at.holder?) - 1;
            let index = space
                .cash
                .iter()
                .enumerate()
                .filter(|(_, held)| held.piece() == at.piece())
                .nth(nth)?
                .0;
            let group = space.pieces.iter().find(|g| g.piece() == at.piece())?;
            let (alike, receivers): (Vec<_>, Vec<_>) =
                cash_holders(&without(space, group, 1, index))
                    .into_iter()
                    .partition(|to| to.holder.is_none() && to.piece() == at.piece());
            Some(Held {
                at,
                index,
                receivers,
                alike: !alike.is_empty(),
            })
        })
        .collect()
}

/// The transfer that `action` names in `spaces`, with the holder's index in its space's
/// `cash`, or why the pieces there cannot make it.
fn named(spaces: &[Space], action: &str) -> Result<(usize, CashTransfer), &'static str> {
    let pieces = || {
        let (from, to) = action.strip_prefix(PREFIX)?.split_once(TO)?;
        let (id, from) = from.split_once(':')?;
        let from = CashPlacement::from_slug(id, from)?;
        let to = CashPlacement::from_slug(id, to)?;
        let space = spaces.iter().find(|s| s.id == id)?;
        let held = held(space).into_iter().find(|held| held.at == from)?;
        Some((space, held, to))
    };
    let (space, held, to) = pieces().ok_or(NOT_THERE)?;
    if held.receivers.contains(&to) {
        let cash = space.cash[held.index].cash;
        let from = held.at;
        Ok((held.index, CashTransfer { from, to, cash }))
    } else if held.alike && to.holder.is_none() && to.piece() == held.at.piece() {
        Err(UNCHANGED)
    } else {
        Err(NOT_THERE)
    }
}

/// The Cash transfer that `action` made from the position `before` it, or `None` for any
/// other decision.
pub(crate) fn transferred_cash(before: &[Space], action: &str) -> Option<CashTransfer> {
    let (_, transfer) = named(before, action).ok()?;
    Some(transfer)
}

/// The table's notice for a Cash owner's commit, or for the Finish that asks one: what
/// moved, or that the Cash stays, and who decides next where that is a Cash owner.
#[cfg(feature = "tabletop")]
pub(crate) fn notice(before: &Observation, after: &Observation, action: &str) -> Option<String> {
    let moved = transferred_cash(&before.spaces, action).map(|transfer| {
        let space = before
            .spaces
            .iter()
            .find(|space| space.id == transfer.from.space)
            .expect("the transfer's space");
        format!("{}.", transfer.sentence(&space.name))
    });
    let kept = || {
        let asked = before.cash_ask.filter(|_| action == KEEP)?;
        Some(format!("{} keeps its Cash.", asked.name()))
    };
    let next = after.cash_ask.map(|asked| {
        let opened = if before.cash_ask.is_none() {
            format!("{}. ", has_finished(after.executing))
        } else {
            String::new()
        };
        format!("{opened}{}.", asks(asked))
    });
    let settled = (before.cash_ask.is_some() && after.eligibility.next_card.is_some())
        .then(|| "Eligibility for card 18 recorded.".to_owned());
    let said: Vec<String> = [moved.or_else(kept), next, settled]
        .into_iter()
        .flatten()
        .collect();
    (!said.is_empty()).then(|| format!("{} Saved.", said.join(" ")))
}

impl Game {
    /// Whether Cash owners may transfer their Cash now: on card 17 until it settles.
    pub(super) fn cash_transfers_open(&self) -> bool {
        self.current_card == 17 && !self.card_17_settled()
    }

    /// Whether Assassinate asks where this holder's Cash goes. Its answers are the transfer, and
    /// one made beside them would leave the question without its Cash. Holders in one group are
    /// told apart by their order alone, so it covers the group.
    fn assassinate_asks_about(&self, held: &CashPlacement) -> bool {
        self.assassinated_holder()
            .is_some_and(|asked| asked.space == held.space && asked.piece() == held.piece())
    }

    /// Each Cash owner's transfers, whichever faction decides now: one choice for each
    /// piece that may receive a holder's Cash, or a refused one where no other Guerrilla
    /// or cube is in its space.
    pub(super) fn cash_transfer_choices(&self) -> Vec<Choice> {
        if !self.cash_transfers_open() {
            return vec![];
        }
        let mut choices = vec![];
        let effect = match self.executing().filter(|_| self.cash_ask.is_some()) {
            Some(finished) => format!(
                "It costs nothing, moves no piece and answers the question that {}'s Finish asks (local policy).",
                finished.name()
            ),
            None => {
                "It costs nothing, moves no piece and leaves the open decision as it is.".into()
            }
        };
        for space in &self.spaces {
            for held in held(space) {
                if self.assassinate_asks_about(&held.at) {
                    continue;
                }
                let from = format!("{PREFIX}{}:{}", space.id, held.at.slug());
                let label = format!(
                    "Transfer {}'s Cash in {}",
                    held.at.faction.name(),
                    space.name
                );
                let mut offer = |id: &str, label: String, supported, said: Said| {
                    let mut choice = self
                        .offer(id, label, supported, RULE, said)
                        .refused_as(Refusal::Rules);
                    choice.owner = held.at.faction;
                    choices.push(choice);
                };
                if held.receivers.is_empty() {
                    offer(
                        &from,
                        label,
                        false,
                        Said::words(format!(
                            "No other Guerrilla or cube is in {} to receive the Cash of {}.",
                            space.name,
                            piece(&held.at)
                        ))
                        .cites(),
                    );
                    continue;
                }
                for to in &held.receivers {
                    let transfer = CashTransfer {
                        from: held.at.clone(),
                        to: to.clone(),
                        cash: space.cash[held.index].cash,
                    };
                    offer(
                        &format!("{from}{TO}{}", to.slug()),
                        format!("{label} to {}", to.row_label()),
                        true,
                        Said::words(format!("{}.", transfer.sentence(&space.name)))
                            .cites()
                            .then(effect.clone()),
                    );
                }
            }
        }
        choices
    }

    /// The faction a Finish asks now whether to transfer its Cash or keep it.
    pub(crate) fn cash_asked(&self) -> Option<Faction> {
        self.cash_ask.as_ref()?.asked.last().copied()
    }

    /// What the faction asked at Finish may do: its transfers, or keep the Cash.
    pub(super) fn cash_ask_choices(&self, asked: Faction) -> Vec<Choice> {
        let mut choices: Vec<Choice> = self
            .cash_transfer_choices()
            .into_iter()
            .filter(|choice| choice.owner == asked)
            .collect();
        choices.push(self.offer(
            KEEP,
            "Keep the Cash",
            true,
            RULE,
            Said::words(format!("{} keeps its Cash where it is.", asked.name())).cites(),
        ));
        choices
    }

    /// The next faction to ask at a Finish: another faction that could transfer
    /// Cash and has not been asked.
    fn next_cash_owner(&self) -> Option<Faction> {
        let asked = self.cash_ask.as_ref().map_or(&[][..], |ask| &ask.asked);
        let executor = self.executing();
        self.cash_transfer_choices()
            .into_iter()
            .filter(|choice| choice.supported)
            .map(|choice| choice.owner)
            .find(|owner| Some(*owner) != executor && !asked.contains(owner))
    }

    /// What Finish's explanation says of the question it opens, if it opens one.
    pub(super) fn cash_ask_note(&self) -> String {
        self.next_cash_owner().map_or(String::new(), |owner| {
            format!(
                " Before the card settles, {} (local policy; R 4.5.2).",
                asks(owner)
            )
        })
    }

    /// What a commit does with owned Cash, one effect per item: a transfer or keeping the
    /// Cash, then the question it opens for another owner.
    pub(super) fn cash_transfer_items(&self, after: &Game, action: &str) -> Vec<ResultItem> {
        let mut items = vec![];
        if let Some(transfer) = transferred_cash(&self.spaces, action) {
            let space = &self.space_named(&transfer.from.space).name;
            items.push(ResultItem::new(transfer.sentence(space)));
        }
        if action == KEEP
            && let Some(asked) = self.cash_asked()
        {
            items.push(ResultItem::new(format!("{} keeps its Cash", asked.name())));
        }
        if let Some(asked) = after.cash_asked() {
            items.push(ResultItem::new(format!(
                "{} before card 17 settles",
                asks(asked)
            )));
        }
        items
    }

    /// The preview notes of a Cash owner's commit: that the card ends, where it answers
    /// the last question. `None` for any other action.
    pub(super) fn cash_transfer_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        if !commits(action) {
            return None;
        }
        let settles = self.cash_ask.is_some() && after.card_adjustment().is_some();
        Some(settles.then(|| self.card_ends_note()).into_iter().collect())
    }

    /// The rule notes under a Cash owner's ON COMMIT list: why the Operation that the last
    /// answer records takes its box after an Event. `None` for any other action.
    pub(super) fn cash_transfer_rule_notes(
        &self,
        action: &str,
        preview: &Preview,
    ) -> Option<Vec<String>> {
        commits(action).then(|| self.syndicate_box_note(preview).into_iter().collect())
    }

    /// Ends the finished paid Rally or Construct: asks the next other faction that could
    /// transfer Cash and has not been asked, or records the Operation. Only card 17 asks, and
    /// the other Operations' Finish asks nobody.
    pub(super) fn record_or_ask_cash_owner(&mut self) {
        let next = self.next_cash_owner();
        let ask = self.cash_ask.take();
        if let Some(owner) = next {
            let mut ask = ask.unwrap_or_default();
            ask.asked.push(owner);
            self.cash_ask = Some(ask);
        } else {
            self.finish_operation();
        }
    }

    /// Why a Cash transfer or, while a Cash owner is asked, any other decision is not
    /// offered.
    pub(super) fn cash_transfer_refusal(&self, action: &str) -> Option<String> {
        if is_transfer(action) {
            if !self.cash_transfers_open() {
                return Some(CLOSED.into());
            }
            match named(&self.spaces, action) {
                Err(why) => return Some(why.into()),
                Ok((_, transfer)) if self.assassinate_asks_about(&transfer.from) => {
                    return Some(ASSASSINATE_ASKS.into());
                }
                Ok(_) => {}
            }
        }
        self.cash_asked().map(|asked| {
            format!(
                "{}. First, {} (local policy; R 4.5.2).",
                has_finished(self.executing()),
                asks(asked)
            )
        })
    }

    /// Moves the Cash the checked transfer `action` names. Nothing else changes, except
    /// that it answers the owner asked at Finish.
    pub(super) fn apply_cash_transfer(&mut self, action: &str) -> Result<(), String> {
        let (index, transfer) = named(&self.spaces, action)?;
        let space = self
            .spaces
            .iter_mut()
            .find(|s| s.id == transfer.from.space)
            .expect("the named holder's space");
        let cash = space.cash.remove(index).cash;
        space.give_cash(&transfer.to, cash);
        if self.cash_ask.is_some() {
            self.record_or_ask_cash_owner();
        }
        Ok(())
    }
}
