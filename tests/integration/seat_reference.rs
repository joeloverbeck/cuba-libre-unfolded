//! The seat reference's Choices and Observation fields tables
//! (`docs/agents/seat.md`) against what the rules authority offers (#94, #398
//! retrospective). Agents name choices and observation fields from those tables;
//! a missing or stale entry can mislead them. The oracle is `Game::observe` at
//! every explored card 17 state and along checked paths through the Manifesto's
//! execution, all four declines and Directorio's resulting paid recruitment menu
//! on card 19, and on card 20 the action choice, The Twelve's shaded Event,
//! Syndicate's options and the return of a Cash holder on the played Havana tie
//! route, plus card 21 Fangio's unshaded and shaded Event paths.
//!
//! Not covered: states the explorer does not reach. It follows at most one Resource
//! transfer per path, of 1 or of the direction's limit, from the starts it names.
//! Card 18 visits the open Assault on the inherited board, with one paid space,
//! representative side choices, and an unfunded Limited Construct path. A family
//! appearing only in another state will fail the stale check if the table lists it.
use crate::explore::{self, Explored, parallel_chunks};
use cuba_libre_unfolded::{Choice, Faction, Game, Observation, TransferChoice};
use serde::{
    Serialize,
    ser::{self, SerializeMap, SerializeStruct},
};
use std::collections::BTreeSet;
use std::fmt;

/// A choice's id family, as the table writes it without `<revision>:`. Only the
/// authority's own id parsers place a placeholder, so an id they do not parse stays
/// literal: `terror:kidnap`, a Special Activity listed at the action choice, has no
/// space and stays apart from `terror:<space>`.
fn family(choice: &Choice) -> String {
    if let Some(transfer) = choice.transfer() {
        return match transfer {
            TransferChoice::Give { .. } => "give:<faction>:<amount>",
            TransferChoice::Ask { .. } => "ask:<faction>:<amount>",
            TransferChoice::Authorize { .. } => "authorize:<amount>",
        }
        .into();
    }
    if choice.cash_destination().is_some() {
        return "remove:<space>:<group>:<n>:holder:<k>:cash:<destination>".into();
    }
    if choice.returns_holder() {
        return "remove:<space>:<group>:<n>:holder:<k>".into();
    }
    if choice.removal().is_some() {
        return "remove:<space>:<group>:<n>".into();
    }
    if choice.casino_closure().is_some() {
        return "close-casino:<space>:open-casino:<n>".into();
    }
    let action = choice.action();
    let march_family = match action.split(':').collect::<Vec<_>>().as_slice() {
        ["cash-transfer", _, _, _, _, "to", ..] => {
            Some("cash-transfer:<space>:<holder>:to:<receiver>")
        }
        ["cash-transfer", _, _, _, _] => Some("cash-transfer:<space>:<holder>"),
        ["march", "origin", _] => Some("march:origin:<space>"),
        ["march", "destination", _] => Some("march:destination:<space>"),
        ["march", "quantity", _, _] => Some("march:quantity:<face>:<count>"),
        ["march", "group", _, _] => Some("march:group:<underground>:<active>"),
        ["march", "undo", _] => Some("march:undo:<group>"),
        ["infiltrate", _, "remove"] => Some("infiltrate:<space>:remove"),
        ["infiltrate", _, "replace"] => Some("infiltrate:<space>:replace"),
        ["subvert", space] if *space != "cancel" => Some("subvert:<space>"),
        ["transport", "origin", _] => Some("transport:origin:<space>"),
        ["transport", "move", _, _] => Some("transport:move:<space>:<n>"),
        ["air-strike", "strike", _, _, _] => Some("air-strike:strike:<space>:<faction>:<target>"),
        ["muscle", "to", _] => Some("muscle:to:<space>"),
        ["muscle", "take", _, _] => Some("muscle:take:<space>:<n>"),
        ["muscle", "drop", _] => Some("muscle:drop:<space>"),
        ["bribe", "remove", _, _] => Some("bribe:remove:<space>:<piece>"),
        ["bribe", "flip", _, _] => Some("bribe:flip:<space>:<piece>"),
        ["bribe", "drop", "remove", _] => Some("bribe:drop:remove:<piece>"),
        ["bribe", "drop", "flip", _] => Some("bribe:drop:flip:<piece>"),
        ["reprisal", "space", _] => Some("reprisal:space:<space>"),
        ["reprisal", "here", _] => Some("reprisal:here:<space>"),
        ["reprisal", "move", _, _, _] => Some("reprisal:move:<space>:<faction>:<face>"),
        ["reprisal", "move", _, _, _, "cash", _] => {
            Some("reprisal:move:<space>:<faction>:<face>:cash:<n>")
        }
        ["directorio", "terror", space] if choice.space() == Some(*space) => {
            Some("directorio:terror:<space>")
        }
        ["train", "select", space] if choice.space() == Some(*space) => {
            Some("train:select:<space>")
        }
        ["train", "base", "space", space] if choice.space() == Some(*space) => {
            Some("train:base:space:<space>")
        }
        ["train", "base", "mix", _] => Some("train:base:mix:<mix>"),
        ["train", "base", "mix", _, "h", _] => Some("train:base:mix:<mix>:h:<spec>"),
        ["train", "base", "cash", ..] => Some("train:base:cash:<slot>:<destination>"),
        ["train", "civic", "space", space] if choice.space() == Some(*space) => {
            Some("train:civic:space:<space>")
        }
        ["garrison", "origin", space] if choice.space() == Some(*space) => {
            Some("garrison:origin:<space>")
        }
        ["garrison", "destination", space] if choice.space() == Some(*space) => {
            Some("garrison:destination:<space>")
        }
        ["garrison", "undo", _] => Some("garrison:undo:<group>"),
        ["garrison", "activate", space, _] if choice.space() == Some(*space) => {
            Some("garrison:activate:<space>:<plan>")
        }
        ["garrison", "assault", space, _] if choice.space() == Some(*space) => {
            Some("garrison:assault:<space>:<plan>")
        }
        ["sweep", "dest", "add", space] if choice.space() == Some(*space) => {
            Some("sweep:dest:add:<space>")
        }
        ["sweep", "dest", "remove", space] if choice.space() == Some(*space) => {
            Some("sweep:dest:remove:<space>")
        }
        ["sweep", "move", space] if choice.space() == Some(*space) => Some("sweep:move:<space>"),
        ["sweep", "origin", space] if choice.space() == Some(*space) => {
            Some("sweep:origin:<space>")
        }
        ["sweep", "undo", _] => Some("sweep:undo:<group>"),
        ["sweep", "activate", space, _] if choice.space() == Some(*space) => {
            Some("sweep:activate:<space>:<plan>")
        }
        _ => None,
    };
    if let Some(family) = march_family {
        return family.into();
    }

    if action
        .strip_prefix("terror:")
        .is_some_and(|space| choice.space() == Some(space))
    {
        return "terror:<space>".into();
    }
    // An Assault plan: the authority states its space, the id's second part.
    if action
        .strip_prefix("assault:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, _)| choice.space() == Some(space))
    {
        return "assault:<space>:<plan>".into();
    }
    if let Some((space, plan)) = action
        .strip_prefix("construct:")
        .and_then(|rest| rest.split_once(':'))
        && choice.space() == Some(space)
    {
        return format!("construct:<space>:{plan}");
    }
    if action
        .strip_prefix("manifesto:place:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, mix)| !mix.is_empty() && choice.space() == Some(space))
    {
        return "manifesto:place:<space>:<mix>".into();
    }
    if let Some((space, rest)) = action
        .strip_prefix("paid-rally:")
        .and_then(|rest| rest.split_once(':'))
        && choice.space() == Some(space)
    {
        if let Some((before_holders, _)) = rest.split_once(":holders:")
            && let Some(("base", count)) = before_holders.split_once(':')
            && count.parse::<u8>().is_ok()
        {
            return "paid-rally:<space>:base:<n>:holders:<spec>".into();
        }
        if let Some((procedure, count)) = rest.split_once(':')
            && matches!(procedure, "place" | "base" | "flip")
            && count.parse::<u8>().is_ok()
        {
            return format!("paid-rally:<space>:{procedure}:<n>");
        }
    }
    if action.starts_with("paid-rally:exchange:cash:") {
        return "paid-rally:exchange:cash:<slot>:<destination>".into();
    }
    if let Some((space, rest)) = action
        .strip_prefix("rally:")
        .and_then(|rest| rest.split_once(':'))
        && space != "beneficiary"
    {
        if rest == "flip" {
            return "rally:<space>:flip".into();
        }
        if let Some((procedure, count)) = rest.split_once(':')
            && matches!(procedure, "place" | "base")
            && count.parse::<u8>().is_ok()
        {
            return format!("rally:<space>:{procedure}:<n>");
        }
    }
    if action
        .strip_prefix("the-twelve:remove:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, mix)| !mix.is_empty() && choice.space() == Some(space))
    {
        return "the-twelve:remove:<space>:<mix>".into();
    }
    if action
        .strip_prefix("fangio:shift:")
        .is_some_and(|space| choice.space() == Some(space))
    {
        return "fangio:shift:<space>".into();
    }
    if action
        .strip_prefix("profit:place:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, _)| choice.space() == Some(space))
    {
        return "profit:place:<space>:<faction>:<group>[:<n>]".into();
    }
    if action.starts_with("profit:unselect:") {
        return "profit:unselect:<space>".into();
    }
    if action.starts_with("profit:close:") {
        return "profit:close:<space>:<item>".into();
    }
    if action
        .strip_prefix("fangio:shaded:open:")
        .is_some_and(|space| choice.space() == Some(space))
    {
        return "fangio:shaded:open:<space>".into();
    }
    if action
        .strip_prefix("fangio:shaded:cash:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, _)| choice.space() == Some(space))
    {
        return "fangio:shaded:cash:<space>:<faction>:<group>[:<n>]".into();
    }
    if action.starts_with("fangio:shaded:unselect:") {
        return "fangio:shaded:unselect:<space>".into();
    }
    action.into()
}

/// The families offered in `game`'s current state.
fn families(game: &Game) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    view_families(&game.observe(), &mut found);
    found
}

fn view_families(view: &Observation, out: &mut BTreeSet<String>) {
    for choice in &view.choices {
        let name = family(choice);
        if !out.contains(name.as_str()) {
            out.insert(name);
        }
    }
}

#[derive(Debug)]
struct KeyError(String);

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for KeyError {}

impl ser::Error for KeyError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

/// Captures top-level serialized object keys directly from `Serialize` without allocating
/// a `serde_json::Value` tree for nested field values.
struct TopLevelKeys<'a>(&'a mut BTreeSet<String>);

struct StructKeys<'a>(&'a mut BTreeSet<String>);

struct MapKeys<'a>(&'a mut BTreeSet<String>);

struct SingleKey<'a>(&'a mut BTreeSet<String>);

impl<'a> SerializeStruct for StructKeys<'a> {
    type Ok = ();
    type Error = KeyError;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        _value: &T,
    ) -> Result<(), KeyError> {
        if !self.0.contains(key) {
            self.0.insert(key.to_owned());
        }
        Ok(())
    }

    fn end(self) -> Result<(), KeyError> {
        Ok(())
    }
}

impl<'a> SerializeMap for MapKeys<'a> {
    type Ok = ();
    type Error = KeyError;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), KeyError> {
        key.serialize(SingleKey(self.0))
    }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, _value: &T) -> Result<(), KeyError> {
        Ok(())
    }

    fn end(self) -> Result<(), KeyError> {
        Ok(())
    }
}

impl<'a> ser::Serializer for SingleKey<'a> {
    type Ok = ();
    type Error = KeyError;
    type SerializeSeq = ser::Impossible<(), KeyError>;
    type SerializeTuple = ser::Impossible<(), KeyError>;
    type SerializeTupleStruct = ser::Impossible<(), KeyError>;
    type SerializeTupleVariant = ser::Impossible<(), KeyError>;
    type SerializeMap = ser::Impossible<(), KeyError>;
    type SerializeStruct = ser::Impossible<(), KeyError>;
    type SerializeStructVariant = ser::Impossible<(), KeyError>;

    fn serialize_str(self, v: &str) -> Result<(), KeyError> {
        if !self.0.contains(v) {
            self.0.insert(v.to_owned());
        }
        Ok(())
    }

    fn serialize_bool(self, _: bool) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_i8(self, _: i8) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_i16(self, _: i16) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_i32(self, _: i32) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_i64(self, _: i64) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_u8(self, _: u8) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_u16(self, _: u16) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_u32(self, _: u32) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_u64(self, _: u64) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_f32(self, _: f32) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_f64(self, _: f64) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_char(self, _: char) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_none(self) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_unit(self) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
    ) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), KeyError> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStruct, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, KeyError> {
        Err(ser::Error::custom("expected string key"))
    }
}

impl<'a> ser::Serializer for TopLevelKeys<'a> {
    type Ok = ();
    type Error = KeyError;
    type SerializeSeq = ser::Impossible<(), KeyError>;
    type SerializeTuple = ser::Impossible<(), KeyError>;
    type SerializeTupleStruct = ser::Impossible<(), KeyError>;
    type SerializeTupleVariant = ser::Impossible<(), KeyError>;
    type SerializeMap = MapKeys<'a>;
    type SerializeStruct = StructKeys<'a>;
    type SerializeStructVariant = ser::Impossible<(), KeyError>;

    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, KeyError> {
        Ok(MapKeys(self.0))
    }

    fn serialize_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStruct, KeyError> {
        Ok(StructKeys(self.0))
    }

    fn serialize_bool(self, _: bool) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_i8(self, _: i8) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_i16(self, _: i16) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_i32(self, _: i32) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_i64(self, _: i64) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_u8(self, _: u8) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_u16(self, _: u16) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_u32(self, _: u32) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_u64(self, _: u64) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_f32(self, _: f32) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_f64(self, _: f64) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_char(self, _: char) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_str(self, _: &str) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_none(self) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_unit(self) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
    ) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), KeyError> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, KeyError> {
        Err(ser::Error::custom(
            "Observation must serialize as an object",
        ))
    }
}

fn view_observation_keys(view: &Observation, out: &mut BTreeSet<String>) {
    view.serialize(TopLevelKeys(out)).unwrap();
}

/// Collects items from every explored card 17 state and continuation path.
fn explored_items(extract: fn(&Observation, &mut BTreeSet<String>)) -> BTreeSet<String> {
    let mut items = BTreeSet::new();
    for Explored { nodes, .. } in explore::all_explored() {
        for chunk in parallel_chunks(nodes, BTreeSet::new, |acc, _, node| {
            extract(&node.game.observe(), acc);
        }) {
            items.extend(chunk);
        }
    }
    visit_continuations(|view| extract(view, &mut items));
    items
}

fn visit_continuations(mut visit: impl FnMut(&Observation)) {
    let mut observe = |game: &Game| visit(&game.observe());
    let mut march_infiltrate = Game::opening_with_seed(19);
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
    ] {
        explore::choose(&mut march_infiltrate, action);
        observe(&march_infiltrate);
    }
    // #548: Subvert opens inside Directorio's Rally after 26July's Pass.
    let mut subvert = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:rally",
        "subvert",
        "subvert:camaguey-province",
    ] {
        explore::choose(&mut subvert, action);
        observe(&subvert);
    }
    // #559: a Guerrilla chosen for Bribe to flip; the explorer follows a removal.
    let mut bribe = Game::opening_with_seed(5);
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "bribe",
        "bribe:flip:santiago:26july-underground",
    ] {
        explore::choose(&mut bribe, action);
        observe(&bribe);
    }
    // #560: Cash under Syndicate's one Guerrilla in La Habana has no piece to go to.
    let mut stuck_cash = Game::opening_with_seed(5);
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "paid-rally:la-habana:place:1",
        "profit",
        "profit:place:la-habana:syndicate:underground",
        "profit:commit",
    ] {
        explore::choose(&mut stuck_cash, action);
        observe(&stuck_cash);
    }
    // #553: Transport opens inside Government's card-17 Operations (Train, Garrison, Sweep, Assault).
    let mut transport = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "transport",
        "transport:origin:havana",
        "transport:move:sierra-maestra:2",
    ] {
        explore::choose(&mut transport, action);
        observe(&transport);
    }
    // #554: Air Strike opens inside Government's card-17 Garrison, Sweep or Assault.
    let mut air_strike = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "air-strike",
        "air-strike:strike:sierra-maestra:26july:base",
    ] {
        explore::choose(&mut air_strike, action);
        observe(&air_strike);
    }
    // #555: Reprisal opens inside Government's card-17 Garrison, Sweep or Assault: a
    // space without Guerrillas commits on choosing it; one with Guerrillas asks for the
    // relocation.
    let mut reprisal_here = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "reprisal",
        "reprisal:here:las-villas",
    ] {
        explore::choose(&mut reprisal_here, action);
        observe(&reprisal_here);
    }
    let mut reprisal_move = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:garrison",
        "reprisal",
        "reprisal:space:santiago",
        "reprisal:change-space",
        "reprisal:space:santiago",
        "reprisal:move:sierra-maestra:26july:underground",
    ] {
        explore::choose(&mut reprisal_move, action);
        observe(&reprisal_move);
    }
    let mut camaguey_attack = Game::opening_with_seed(19);
    for action in [
        "rally",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
        "directorio:attack",
        "attack:camaguey-province",
        "attack:roll",
        "attack:guerrilla",
        "attack:finish",
    ] {
        explore::choose(&mut camaguey_attack, action);
        observe(&camaguey_attack);
    }
    let [mut opening, _] = explore::event_starts();
    observe(&opening);
    for action in ["resolve-shaded", "advance-card"] {
        explore::choose(&mut opening, action);
        observe(&opening);
    }
    let mut passed = opening.clone();
    explore::choose(&mut passed, "government:pass");
    observe(&passed);

    // An open Assault offers every unpaid space's plans at once (#169).
    let mut assault = opening;
    explore::choose(&mut assault, "government:assault");
    let root = assault.observe();
    observe(&assault);

    for actions in [&["transfer", "ask:1:1", "wait"][..], &["remove"]] {
        if root
            .choices
            .iter()
            .any(|choice| choice.action() == actions[0])
        {
            let mut side = assault.clone();
            for action in actions {
                explore::choose(&mut side, action);
                observe(&side);
            }
        }
    }
    // An unfunded Limited Construct: Syndicate holds less than its one space costs.
    let mut unfunded = assault.clone();
    for action in [
        "transfer",
        "ask:3:12",
        "authorize:12",
        "assault:havana:syndicate",
        "end-assault",
        "syndicate:limited-operation",
    ] {
        explore::choose(&mut unfunded, action);
        observe(&unfunded);
    }
    let mut construct = assault.clone();
    for action in [
        "assault:havana:syndicate",
        "end-assault",
        "syndicate:limited-operation",
        "construct:havana:open",
        "remove",
        "close-casino:pinar-del-rio:open-casino:1",
        "done-removal",
        "end-construct",
    ] {
        explore::choose(&mut construct, action);
        observe(&construct);
    }

    explore::choose(&mut assault, "assault:santiago:26july");
    observe(&assault);
    explore::choose(&mut assault, "end-assault");
    observe(&assault);
    explore::choose(&mut construct, "advance-card");
    observe(&construct);
    explore::choose(&mut construct, "m26:event");
    observe(&construct);
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
    ] {
        explore::choose(&mut construct, action);
        observe(&construct);
    }
    explore::choose(&mut construct, "directorio:rally");
    observe(&construct);
    for action in ["transfer", "give:0:1", "transfer", "ask:0:1"] {
        explore::choose(&mut construct, action);
        observe(&construct);
    }
    // A transfer commits no Rally (#531), so the request is withdrawn by going back,
    // and Directorio opens Rally again. Card 20 (#300): The Twelve's shaded Event, its
    // mixes and Syndicate's options.
    // Finish needs a paid space (#563): Directorio pays for Camagüey Province and
    // places nothing.
    for action in [
        "back-to-choice",
        "directorio:rally",
        "paid-rally:camaguey-province:place:0",
        "paid-rally:finish",
        "advance-card",
        "event:shaded",
    ] {
        explore::choose(&mut construct, action);
        observe(&construct);
    }
    let mix = construct.observe().choices[0].action().to_owned();
    explore::choose(&mut construct, &mix);
    observe(&construct);
    // Syndicate's Pass hands the 2nd Eligible role to Government (#344).
    let mut passed = construct.clone();
    explore::choose(&mut passed, "syndicate:pass");
    observe(&passed);
    // Construct with Profit, and Profit mode with a selection (#346).
    let mut profit = construct.clone();
    for action in ["syndicate:construct-profit", "profit"] {
        explore::choose(&mut profit, action);
        observe(&profit);
    }
    let place = profit
        .observe()
        .choices
        .iter()
        .find(|c| c.action().starts_with("profit:place:"))
        .unwrap()
        .action()
        .to_owned();
    explore::choose(&mut profit, &place);
    observe(&profit);
    // Profit's Close side and a selected +3 tag (#347).
    explore::choose(&mut profit, "profit:side:close");
    let tag = profit
        .observe()
        .choices
        .iter()
        .find(|c| c.action().starts_with("profit:close:"))
        .unwrap()
        .action()
        .to_owned();
    explore::choose(&mut profit, &tag);
    observe(&profit);
    // Card 20 Construct completion advances to card 21 Fangio (#399), then Government
    // executes either unshaded (#400) or shaded (#401) Fangio and hands play to Directorio.
    let mut card_21 = construct.clone();
    for action in [
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
    ] {
        explore::choose(&mut card_21, action);
        observe(&card_21);
    }
    let mut card_21_rally = card_21.clone();
    for action in [
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:rally",
        "paid-rally:havana:place:1",
        "paid-rally:finish",
    ] {
        explore::choose(&mut card_21_rally, action);
        observe(&card_21_rally);
    }
    let mut card_21_unshaded = card_21.clone();
    for action in [
        "event:unshaded",
        "transfer",
        "ask:2:1",
        "authorize:1",
        "remove",
        "done-removal",
        "fangio:shift:havana",
        "directorio:pass",
    ] {
        explore::choose(&mut card_21_unshaded, action);
        observe(&card_21_unshaded);
    }
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "remove",
        "remove:havana:troops:1",
        "done-removal",
        "fangio:shaded:commit",
    ] {
        explore::choose(&mut card_21, action);
        observe(&card_21);
    }
    let mut card_21_pass = card_21.clone();
    explore::choose(&mut card_21_pass, "directorio:pass");
    observe(&card_21_pass);
    // Card 22 (Raúl) after Directorio Passed on Fangio: 26July Rally -> Syndicate Pass ->
    // Directorio 2nd Eligible inspection handoff (with Cash held on the map).
    let mut card_22_handoff = card_21_pass;
    for action in ["advance-card", "rally"] {
        explore::choose(&mut card_22_handoff, action);
        observe(&card_22_handoff);
    }
    explore::finish_rally_placing_nothing(&mut card_22_handoff);
    observe(&card_22_handoff);
    explore::choose(&mut card_22_handoff, "syndicate:pass");
    observe(&card_22_handoff);
    // Walk paid Rally into pending Launder (own-faction Cash) and Finish without laundering.
    for action in [
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "paid-rally:decline-launder",
    ] {
        explore::choose(&mut card_21, action);
        observe(&card_21);
    }
    // Card 22 (Raúl) after Directorio rallied on Fangio: 26July Rally -> Syndicate Pass ->
    // single settlement (empty choices, Radio Rebelde in preview).
    let mut card_22_settled = card_21;
    for action in ["advance-card", "rally"] {
        explore::choose(&mut card_22_settled, action);
        observe(&card_22_settled);
    }
    explore::finish_rally_placing_nothing(&mut card_22_settled);
    observe(&card_22_settled);
    explore::choose(&mut card_22_settled, "syndicate:pass");
    observe(&card_22_settled);
    // Also visit other-faction Launder (`paid-rally:launder:other`) on card 21.
    let mut card_21_other_cash = construct;
    for action in [
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:government:troops",
        "profit:commit",
        "end-construct",
        "advance-card",
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "paid-rally:decline-launder",
    ] {
        explore::choose(&mut card_21_other_cash, action);
        observe(&card_21_other_cash);
    }
    visit_cash_transfer(&mut observe);
    visit_rally_cash_exchange(&mut observe);
    visit_raul_construct_launder(&mut observe);
    visit_train(&mut observe);
    visit_garrison(&mut observe);
    visit_sweep(&mut observe);
}

/// Played card 17 Government Sweep routes (#552): visits destination add/remove,
/// adjacent Troop origin/quantity/cancel/undo, commit, Activation and Finish choice
/// families and `observation.sweep`.
fn visit_sweep(observe: &mut impl FnMut(&Game)) {
    let mut limited = Game::opening_with_seed(19);
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
        "government:sweep",
        "sweep:dest:add:camaguey-province",
        "sweep:dest:remove:camaguey-province",
        "sweep:dest:add:camaguey-province",
        "sweep:move:camaguey-province",
        "sweep:cancel-move",
        "sweep:move:camaguey-province",
        "sweep:origin:las-villas",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:remove",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:undo:0",
        "sweep:move:camaguey-province",
        "sweep:origin:las-villas",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:commit",
        "sweep:activate:camaguey-province:directorio=1",
        "sweep:finish",
    ] {
        explore::choose(&mut limited, action);
        observe(&limited);
    }
}

/// Played card 17 Government Garrison routes (#551): visits multi-origin move planning,
/// quantity adjustment, cancel/undo, flat-cost commit, all-EC Activation, optional free
/// Assault and Finish choice families and `observation.garrison`.
fn visit_garrison(observe: &mut impl FnMut(&Game)) {
    let mut limited = Game::opening_with_seed(19);
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
        "government:garrison",
        "garrison:origin:havana",
        "garrison:cancel-move",
        "garrison:origin:havana",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:remove",
        "garrison:quantity:troops:add",
        "garrison:quantity:police:add",
        "garrison:quantity:police:remove",
        "garrison:quantity:police:add",
        "garrison:plan-move",
        "garrison:undo:0",
        "garrison:origin:havana",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:add",
        "garrison:quantity:police:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        "garrison:activate:ec-oriente-sierra:m26=1",
        "garrison:assault:ec-oriente-sierra:m26=1",
        "garrison:finish",
    ] {
        explore::choose(&mut limited, action);
        observe(&limited);
    }
}

/// Played card 17 Government Train routes (#550): visits cube staging, Base exchange,
/// Civic Action and Finish choice families and `observation.train`.
fn visit_train(observe: &mut impl FnMut(&Game)) {
    let mut base_route = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:camaguey-city",
        "train:place:troops:add",
        "train:place:police:add",
        "train:place:confirm",
        "train:select:las-villas",
        "train:followup:base",
        "train:base:space:las-villas",
        "train:base:mix:2t",
        "train:finish",
    ] {
        explore::choose(&mut base_route, action);
        observe(&base_route);
    }
    let mut civic_route = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:train",
        "transfer",
        "ask:3:4",
        "authorize:4",
        "train:select:santiago",
        "train:place:confirm",
        "train:followup:civic-action",
        "train:civic:space:santiago",
        "train:civic:step",
        "train:finish",
    ] {
        explore::choose(&mut civic_route, action);
        observe(&civic_route);
    }
    // Also visit `train:place:cancel`, `train:base:cancel`, `train:civic:cancel`.
    let mut cancels = Game::opening_with_seed(19);
    for action in [
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:camaguey-city",
        "train:place:cancel",
        "train:select:camaguey-city",
        "train:place:confirm",
        "train:followup:base",
        "train:base:cancel",
        "train:followup:civic-action",
        "train:civic:cancel",
    ] {
        explore::choose(&mut cancels, action);
        observe(&cancels);
    }
}

/// Played card 22 Cash-bearing Limited Construct pending Launder (#481): visits
/// `construct:decline-launder`, `construct:launder:own`, `construct:launder:other`,
/// and `observation.construct_launder_pending`.
fn visit_raul_construct_launder(observe: &mut impl FnMut(&Game)) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = super::persistence::havana_tie(&dir.path().join("raul-launder.json"));
    for action in [
        "event:shaded",
        super::persistence::SPLIT,
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "end-construct",
        "advance-card",
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:pass",
        "advance-card",
        "rally",
    ] {
        super::session::act(&mut session, action);
        observe(session.game());
    }
    // Finish needs a paid space (#563): Sierra Maestra, placing nothing, funded by
    // Government when 26July has no Resource; Cash on the map opens R 2.3.6 Launder.
    let mut finish = Vec::new();
    if session.observe().resources[Faction::M26.index()] == 0 {
        finish.extend(["transfer", "ask:0:1", "authorize:1"]);
    }
    finish.extend(["paid-rally:sierra-maestra:place:0", "paid-rally:finish"]);
    for action in finish {
        super::session::act(&mut session, action);
        observe(session.game());
    }
    if session
        .observe()
        .choices
        .iter()
        .any(|c| c.action() == "paid-rally:decline-launder")
    {
        super::session::act(&mut session, "paid-rally:decline-launder");
        observe(session.game());
    }
    for action in [
        "syndicate:limited-operation",
        "construct:havana:place",
        "end-construct",
        "construct:decline-launder",
    ] {
        super::session::act(&mut session, action);
        observe(session.game());
    }
}

/// Played Base exchange with a Directorio Cash holder (#435): visits the
/// `:holders:<spec>`, `exchange:cash:<slot>:<destination>`, `exchange:rechoose`,
/// `exchange:cancel` and `exchange:commit` choice families on a played route.
fn visit_rally_cash_exchange(observe: &mut impl FnMut(&Game)) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = super::persistence::havana_tie(&dir.path().join("rally-cash.json"));
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:syndicate-underground-2",
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:directorio:underground",
        "profit:commit",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:rally",
        "paid-rally:havana:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:government:police",
        "paid-rally:exchange:rechoose",
        "paid-rally:exchange:cash:1:available",
        "paid-rally:exchange:commit",
    ] {
        super::session::act(&mut session, action);
        observe(session.game());
    }
}

/// A removed holder's Cash and the voluntary transfer's inspection (#348), on the
/// played Havana tie route: Profit places Cash under Syndicate's Guerrilla in Havana,
/// then Syndicate manages its own pieces.
fn visit_cash_transfer(observe: &mut impl FnMut(&Game)) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = super::persistence::havana_tie(&dir.path().join("cash.json"));
    for action in super::persistence::holder_route(super::persistence::SPLIT)
        .into_iter()
        .chain(["remove:havana:underground:1:holder:1:cash:available"])
    {
        super::session::act(&mut session, action);
        observe(session.game());
    }
}

/// Parses the first-column backticked entries of a Markdown table in
/// `docs/agents/seat.md`, stripping `prefix` and rejecting duplicates.
fn documented_table(heading: &str, prefix: &str, label: &str) -> BTreeSet<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/agents/seat.md");
    let doc = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let table = doc
        .split_once(heading)
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("{path} has no {label} section"));
    let table = table.split("\n#").next().unwrap_or(table);
    let mut entries = BTreeSet::new();
    for row in table.lines().filter(|l| l.starts_with("| `")) {
        let first = row.split('|').nth(1).unwrap_or_default();
        for item in first.split('`').skip(1).step_by(2) {
            let entry = item
                .strip_prefix(prefix)
                .unwrap_or_else(|| panic!("{label} table entry `{item}` lacks `{prefix}`"));
            assert!(
                entries.insert(entry.to_owned()),
                "{label} table lists `{item}` twice"
            );
        }
    }
    assert!(
        !entries.is_empty(),
        "found no entries in {path}'s {label} table"
    );
    entries
}

#[test]
fn the_seat_reference_lists_every_offered_choice_family() {
    let offered = explored_items(view_families);
    let documented = documented_table("\n## Choices\n", "<revision>:", "Choices");
    let missing: Vec<_> = offered.difference(&documented).collect();
    let stale: Vec<_> = documented.difference(&offered).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "docs/agents/seat.md's Choices table differs from the offered choices.\n\
         Offered but not listed: {missing:?}\nListed but never offered: {stale:?}"
    );
}

#[test]
fn the_seat_reference_lists_every_observation_field() {
    let opening = Game::opening().observe();
    let expected: BTreeSet<String> = serde_json::to_value(&opening)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    let mut direct = BTreeSet::new();
    view_observation_keys(&opening, &mut direct);
    assert_eq!(direct, expected, "TopLevelKeys must match serde_json keys");

    let serialized = explored_items(view_observation_keys);
    let documented = documented_table(
        "\n### Observation fields\n",
        "observation.",
        "Observation fields",
    );
    let missing: Vec<_> = serialized.difference(&documented).collect();
    let stale: Vec<_> = documented.difference(&serialized).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "docs/agents/seat.md's Observation fields table differs from serialized Observation keys.\n\
         Serialized but not listed: {missing:?}\nListed but never serialized: {stale:?}"
    );
}

/// The reduction keeps `terror:kidnap` apart from `terror:<space>`, and places
/// Terror, transfer and authorization placeholders by the authority's own reading.
/// Removal ids are left to the table check, which reaches removal mode.
#[test]
fn choice_ids_reduce_to_their_table_families() {
    let mut game = Game::opening_with_seed(19);
    let opening = families(&game);
    assert!(opening.contains("terror:kidnap"), "{opening:?}");
    assert!(!opening.contains("terror:<space>"), "{opening:?}");
    explore::choose(&mut game, "terror");
    let terror = families(&game);
    assert!(terror.contains("terror:<space>"), "{terror:?}");
    assert!(terror.contains("kidnap"), "{terror:?}");
    explore::choose(&mut game, "transfer");
    let transfer = families(&game);
    assert!(transfer.contains("give:<faction>:<amount>"), "{transfer:?}");
    assert!(transfer.contains("ask:<faction>:<amount>"), "{transfer:?}");
    explore::choose(&mut game, &format!("ask:{}:1", Faction::Syndicate.index()));
    let deciding = families(&game);
    assert!(deciding.contains("authorize:<amount>"), "{deciding:?}");
    let mut unshaded = Game::opening_with_seed(5);
    explore::choose(&mut unshaded, "event:unshaded");
    explore::choose(&mut unshaded, "rally:beneficiary:26july");
    let rally = families(&unshaded);
    assert!(rally.contains("rally:<space>:place:<n>"), "{rally:?}");
}
