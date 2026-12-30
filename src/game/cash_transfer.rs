//! Cash transfers (#560). A Cash owner moves its Cash to another
//! Guerrilla or cube in the same space, of any faction, whose faction then owns it
//! (R 1.5.1, 4.5.2). It is each owner's own choice, whichever faction decides, at every
//! decision until the card settles, and each other owner is asked once when Syndicate
//! finishes an Operation or 26July or Directorio finishes a paid Rally (local policy,
//! “Voluntary Cash transfers”).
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
const REPEATS: &str = "Another transfer offered here leaves the same position: pieces of one kind and face are alike (R 4.5.2).";
const CLOSED: &str =
    "This build plays Cash transfers until the card settles (local policy; R 4.5.2).";
const ASSASSINATE_ASKS: &str =
    "Assassinate asks where the Cash of this piece goes; that answer comes first (R 4.4.3, 4.5.2).";
/// Keeps the Cash when a Finish asks its owner.
pub(crate) const KEEP: &str = "keep-cash";

/// The question a Finish puts to each other faction that could transfer Cash,
/// before the action ends (R 4.5.2; local policy, “Voluntary Cash transfers”): the factions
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

/// When the faction whose Finish asks has its answers: the 2nd Eligible may still act after
/// that, and ask again at its own Finish.
pub(crate) fn before_the_action_ends(executing: Option<Faction>) -> String {
    let name = executing.map_or("the executing faction", Faction::name);
    format!("before {name}'s action ends")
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

    /// The transfer as an ON COMMIT item: who holds the Cash and who receives it, whose
    /// faction then owns it.
    fn item(&self, space: &str) -> ResultItem {
        let held = [Shown::holder(&self.from), Shown::cash(self.cash)];
        ResultItem::new(self.sentence(space))
            .drawn(PieceLine::new(space, held).into_pieces([Shown::holder(&self.to)]))
    }

    /// The transfer as its commit states it, beside the lines that draw both pieces:
    /// "Transfer 2 Cash to Directorio Guerrilla".
    pub fn commit_words(&self) -> String {
        format!(
            "Transfer {} to {} {}",
            cash_words(self.cash),
            self.to.faction.name(),
            construct::holder_kind(self.to.kind)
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
pub(crate) struct Held {
    pub at: CashPlacement,
    pub cash: u8,
    index: usize,
    pub receivers: Vec<Receiver>,
    /// Receivers whose transfer would leave the position that an earlier one leaves.
    repeats: Vec<CashPlacement>,
    /// Whether another piece of the holder's own group there holds no Cash.
    pub alike: bool,
}

impl Held {
    /// The action that transfers this Cash to `to`, or without one the action that says why
    /// no piece can receive it.
    pub(crate) fn action(&self, to: Option<&Receiver>) -> String {
        let from = format!("{PREFIX}{}:{}", self.at.space, self.at.slug());
        match to {
            Some(to) => format!("{from}{TO}{}", to.at.slug()),
            None => from,
        }
    }
}

/// A piece that may receive a holder's Cash, with the Cash it holds already.
pub(crate) struct Receiver {
    pub at: CashPlacement,
    pub holds: u8,
}

impl Receiver {
    /// "Government Police", or "Government Police · holding 2 Cash": pieces of a group are
    /// alike but for their Cash, so the amount says which one is meant.
    pub(crate) fn label(&self) -> String {
        let piece = piece_label(&self.at);
        match self.holds {
            0 => piece,
            holds => format!("{piece} · holding {}", cash_words(holds)),
        }
    }
}

/// A piece's faction, kind and face, whether it holds Cash or not: "Government Police",
/// "Directorio Guerrilla · Underground".
fn piece_label(at: &CashPlacement) -> String {
    let bare = CashPlacement {
        holder: None,
        ..at.clone()
    };
    bare.row_label()
}

/// Every Cash holder in `space` with the pieces its Cash may go to: each other Guerrilla
/// or cube there (R 4.5.2). A piece of the holder's own group that holds no Cash is left
/// out: pieces of a group are alike, so that move would leave the position as it was. So is
/// a transfer that leaves the same position as one before it (#824).
pub(crate) fn held(space: &Space) -> Vec<Held> {
    let mut left: Vec<Vec<CashHolder>> = vec![];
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
            let beside = without(space, group, 1, index);
            let (alike, others): (Vec<_>, Vec<_>) = cash_holders(&beside)
                .into_iter()
                .partition(|to| to.holder.is_none() && to.piece() == at.piece());
            let (receivers, repeats): (Vec<_>, Vec<_>) = others.into_iter().partition(|to| {
                let after = holders_after(space, index, to);
                let new = !left.contains(&after);
                left.extend(new.then_some(after));
                new
            });
            let receiver = |at| Receiver {
                holds: held_by(&beside, &at),
                at,
            };
            Some(Held {
                at,
                cash: space.cash[index].cash,
                index,
                receivers: receivers.into_iter().map(receiver).collect(),
                repeats,
                alike: !alike.is_empty(),
            })
        })
        .collect()
}

/// The Cash that the piece `at` holds in `space`.
fn held_by(space: &Space, at: &CashPlacement) -> u8 {
    let mut group = space.cash.iter().filter(|held| held.piece() == at.piece());
    at.holder
        .and_then(|n| group.nth(usize::from(n) - 1))
        .map_or(0, |held| held.cash)
}

/// The holders in `space` once the Cash at `index` has gone to `to`. Holders of one group are
/// alike but for their Cash, so they stand in an order that does not tell which was which.
fn holders_after(space: &Space, index: usize, to: &CashPlacement) -> Vec<CashHolder> {
    let mut after = space.clone();
    let cash = after.cash.remove(index).cash;
    after.give_cash(to, cash);
    after.cash.sort_by_key(|held| {
        let (faction, kind, state) = held.piece();
        (faction.index(), kind as u8, state as u8, held.cash)
    });
    after.cash
}

/// The holder in `spaces` that `action` names, and the piece that it names to receive the Cash.
fn pieces_named(spaces: &[Space], action: &str) -> Option<(Held, CashPlacement)> {
    let (from, to) = action.strip_prefix(PREFIX)?.split_once(TO)?;
    let (id, from) = from.split_once(':')?;
    let from = CashPlacement::from_slug(id, from)?;
    let to = CashPlacement::from_slug(id, to)?;
    let space = spaces.iter().find(|s| s.id == id)?;
    let held = held(space).into_iter().find(|held| held.at == from)?;
    Some((held, to))
}

/// The transfer that `action` names in `spaces`, with the holder's index in its space's
/// `cash`, or why the pieces there cannot make it.
fn named(spaces: &[Space], action: &str) -> Result<(usize, CashTransfer), &'static str> {
    let (held, to) = pieces_named(spaces, action).ok_or(NOT_THERE)?;
    if held.receivers.iter().any(|receiver| receiver.at == to) {
        let (from, cash) = (held.at, held.cash);
        Ok((held.index, CashTransfer { from, to, cash }))
    } else if held.repeats.contains(&to) {
        Err(REPEATS)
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
        .then(|| after.settled_words());
    let said: Vec<String> = [moved.or_else(kept), next, settled]
        .into_iter()
        .flatten()
        .collect();
    (!said.is_empty()).then(|| format!("{} Saved.", said.join(" ")))
}

impl Game {
    /// Whether Cash owners may transfer their Cash now: on any card until it settles.
    pub(super) fn cash_transfers_open(&self) -> bool {
        !self.card_settled()
    }

    /// Whether Assassinate asks where this holder's Cash goes. Its answers are the transfer, and
    /// one made beside them would leave the question without its Cash. Holders in one group are
    /// told apart by their order alone, so it covers the group.
    fn assassinate_asks_about(&self, held: &CashPlacement) -> bool {
        self.assassinated_holder()
            .is_some_and(|asked| asked.space == held.space && asked.piece() == held.piece())
    }

    /// Each Cash owner's transfers, whichever faction decides now: one choice for each
    /// position that they can leave, or a refused one for a holder with no other Guerrilla
    /// or cube in its space, or only pieces like it. A holder whose every transfer repeats
    /// another's has none.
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
                let cash = held.cash;
                let label = format!(
                    "Transfer {} in {} from {}",
                    cash_words(cash),
                    space.name,
                    piece_label(&held.at)
                );
                let mut offer = |to: Option<&Receiver>, label: String, said: Said| {
                    let mut choice = self
                        .offer(&held.action(to), label, to.is_some(), RULE, said)
                        .refused_as(Refusal::Rules);
                    choice.owner = held.at.faction;
                    choices.push(choice);
                };
                if held.receivers.is_empty() && held.repeats.is_empty() {
                    let why = if held.alike {
                        format!(
                            "Only pieces like the one that holds the Cash are in {}, so a transfer would change nothing.",
                            space.name
                        )
                    } else {
                        format!(
                            "No other Guerrilla or cube is in {} to receive the Cash of {}.",
                            space.name,
                            piece(&held.at)
                        )
                    };
                    offer(None, label, Said::words(why).cites());
                    continue;
                }
                for to in &held.receivers {
                    let transfer = CashTransfer {
                        from: held.at.clone(),
                        to: to.at.clone(),
                        cash,
                    };
                    offer(
                        Some(to),
                        format!("{label} to {}", to.label()),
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
                " Before the action ends, {} (local policy; R 4.5.2).",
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
            items.push(transfer.item(space));
        }
        if action == KEEP
            && let Some(asked) = self.cash_asked()
        {
            items.push(ResultItem::new(format!("{} keeps its Cash", asked.name())));
        }
        if let Some(asked) = after.cash_asked() {
            items.push(ResultItem::new(format!(
                "{} {}",
                asks(asked),
                before_the_action_ends(after.executing())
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

    /// Ends a finished Syndicate Operation or a 26July/Directorio paid Rally: asks the next
    /// other faction that could transfer Cash and has not been asked, or records the Operation.
    /// Other Operations' Finish asks nobody.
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
            let refused = named(&self.spaces, action).err();
            if let Some(why) = refused.filter(|why| *why != REPEATS) {
                return Some(why.into());
            }
            // The transfer that a repeat repeats waits for the same answers as the repeat.
            let (held, _) = pieces_named(&self.spaces, action)?;
            if self.assassinate_asks_about(&held.at) {
                return Some(ASSASSINATE_ASKS.into());
            }
            let asked = self.cash_asked();
            if refused.is_some() && asked.is_none_or(|asked| asked == held.at.faction) {
                return Some(REPEATS.into());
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
        self.fangio_follows_transfer(&transfer);
        if self.cash_ask.is_some() {
            self.record_or_ask_cash_owner();
        }
        Ok(())
    }
}
