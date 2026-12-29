use cuba_libre_unfolded::seat_wait::Seen;
use serde_json::{Value, json};

/// When the development seat's loop gives its driver the table back.
#[test]
fn seat_wait_returns_for_the_human_and_for_what_holds_a_choice() {
    let needs = |awaits: Value, holding: Value| {
        Seen::of(&json!({
            "observation": {"revision": 5},
            "table": {"faction_seats": {"awaits": awaits, "holding": holding}},
        }))
        .unwrap()
        .needs_the_seat()
    };
    assert!(!needs(json!("Directorio"), json!([])));
    assert!(needs(json!("Directorio"), json!(["an open popover"])));
    // The human decides, or only the card is left, or the build ends.
    assert!(needs(Value::Null, Value::Null));
    let other = json!({"observation": {"revision": 5}, "table": {}});
    assert_eq!(Seen::of(&other), None);
}
