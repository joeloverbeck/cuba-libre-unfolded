//! A double click or a double Enter on a seat control is one press (#856). The control does
//! its work at once, and another takes its place and its focus: a client to start, **Take
//! back** or, where the strip stood, the panel's commit. For a moment the second half of
//! the double press does nothing there. What stands elsewhere, and F1 to F4, need no wait.
//!
//! A recovery that was pressed also keeps its place, for longer (`faction_seats`).
use super::choice::ACTIVATION_KEYS;
use super::*;

/// How long the second half of a double press may take. It is real time: a table that rests
/// runs no frames, and the development seat's clock stands still between two requests.
const DOUBLE_PRESS: Duration = Duration::from_millis(500);

/// The last press of a seat control.
#[derive(Clone, Copy, Debug)]
pub(super) struct SeatPress {
    /// Where the pressed control stood, in logical window pixels. `None` for a key, which
    /// presses whatever has focus.
    place: Option<Rect>,
    /// When the next press is one of its own again.
    until: Instant,
}

impl SeatPress {
    pub(super) fn click(place: Rect, now: Instant) -> Self {
        Self {
            place: Some(place),
            until: now + DOUBLE_PRESS,
        }
    }

    pub(super) fn key(now: Instant) -> Self {
        Self {
            place: None,
            until: now + DOUBLE_PRESS,
        }
    }

    /// Whether a click at `at` is the second half of this press.
    pub(super) fn is_doubled_at(self, at: Vec2, now: Instant) -> bool {
        now < self.until && self.place.is_some_and(|place| place.contains(at))
    }
}

/// Keep the second half of a double Enter from everything that reads the keyboard after
/// this. Whoever moves focus with Tab first means the next one.
pub(super) fn keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut ui: ResMut<Interface>) {
    let Some(press) = ui.seat_press.filter(|press| press.place.is_none()) else {
        return;
    };
    if keys.just_pressed(KeyCode::Tab) {
        ui.seat_press = None;
    } else if Instant::now() < press.until && keys.any_just_pressed(ACTIVATION_KEYS) {
        for key in ACTIVATION_KEYS {
            keys.clear_just_pressed(key);
        }
    }
}

/// A test's own time.
#[cfg(test)]
impl SeatPress {
    /// The second half may come however late.
    pub(super) fn lasts(&mut self) {
        self.until += Duration::from_secs(3600);
    }

    pub(super) fn is_over(&mut self) {
        self.until = Instant::now();
    }
}
