//! A double click or a double Enter on a seat control is one press (#856). The control does
//! its work at once, and another may take its place or its focus: a client to start, **Take
//! back**, the panel's commit where the strip stood, or a transfer modal, which takes Enter.
//! For a moment that one does not take the second half: after a click, no click where the
//! pressed control stood, and after a key, no Enter or Space. F1 to F4 need no wait.
//!
//! A recovery that was pressed also keeps its place, for longer (`faction_seats`).
use super::choice::ACTIVATION_KEYS;
use super::*;

/// How long the second half of a double press may take. It is real time, since the
/// development seat's clock stands still between two requests.
const DOUBLE_PRESS: Duration = Duration::from_millis(500);

/// The last press of a seat control.
#[derive(Clone, Copy, Debug)]
pub(super) struct SeatPress {
    /// Where the clicked control stood, in logical window pixels. `None` for a key, which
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

    /// Whether a click at `at` is the second half of this one.
    pub(super) fn is_doubled_at(self, at: Vec2, now: Instant) -> bool {
        now < self.until && self.place.is_some_and(|place| place.contains(at))
    }

    /// Whether Enter or Space is the second half of this press of a key.
    fn is_doubled_by_key(self, now: Instant) -> bool {
        now < self.until && self.place.is_none()
    }
}

/// Keep the second half of a double Enter from everything that reads the keyboard after
/// this. Whoever moves focus with Tab first means the next one.
pub(super) fn keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut ui: ResMut<Interface>) {
    let now = Instant::now();
    if !ui.seat_press.is_some_and(|it| it.is_doubled_by_key(now)) {
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        ui.seat_press = None;
    } else if keys.any_just_pressed(ACTIVATION_KEYS) {
        for key in ACTIVATION_KEYS {
            keys.clear_just_pressed(key);
        }
    }
}

/// A test's own time.
#[cfg(test)]
impl SeatPress {
    /// Have the second half come in time, however slow the computer.
    pub(super) fn hold(&mut self) {
        self.until += Duration::from_secs(3600);
    }

    /// Have the next press come too late to be the second half.
    pub(super) fn end(&mut self) {
        self.until = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The second half comes within half a second: a click in the same place, or a key after
    /// a key.
    #[test]
    fn a_double_press_takes_less_than_half_a_second() {
        let pressed = Instant::now();
        let after = |milliseconds| pressed + Duration::from_millis(milliseconds);
        let click = SeatPress::click(Rect::new(100., 200., 290., 248.), pressed);
        let (inside, beside) = (Vec2::new(195., 224.), Vec2::new(300., 224.));
        assert!(click.is_doubled_at(inside, pressed));
        assert!(click.is_doubled_at(inside, after(499)));
        assert!(!click.is_doubled_at(inside, after(500)));
        assert!(!click.is_doubled_at(beside, pressed));
        assert!(!click.is_doubled_by_key(pressed));

        let key = SeatPress::key(pressed);
        assert!(key.is_doubled_by_key(after(499)));
        assert!(!key.is_doubled_by_key(after(500)));
        assert!(!key.is_doubled_at(inside, pressed));
    }
}
