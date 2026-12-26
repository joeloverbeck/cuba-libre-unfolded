//! Launches an app with its evidence folder, and reads the Available Forces ledger's counts.
use super::*;

/// The drawn count beside a piece, as the seat reads its text.
pub(super) fn drawn_count(view: &Value, part: &str) -> String {
    part_of(view, &format!("{part}-count"))["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn part_of(view: &Value, name: &str) -> Value {
    view["table"]["available_forces"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("the ledger draws no {name}"))
        .clone()
}

/// Launches the app at `size`, its evidence in a fresh `prefix` directory under
/// `local/verification/<issue>` unless `CUBA_NATIVE_EVIDENCE` names another root.
pub(super) fn start(prefix: &str, issue: &str, size: &str) -> NativeRun {
    let mut app = unlaunched(prefix, issue);
    app.launch_size(size);
    app
}

/// The same run before its app is launched, for a save of the test's own.
pub(super) fn unlaunched(prefix: &str, issue: &str) -> NativeRun {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| format!("local/verification/{issue}").into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket = tempfile::tempdir().unwrap();
    let app = NativeRun {
        app: Native {
            cards: std::env::var_os("CUBA_TEST_CARDS")
                .expect("Set CUBA_TEST_CARDS")
                .into(),
            socket: socket.path().join("seat.sock"),
            save: root.join("task.json"),
            root,
            step: 0,
            live: false,
        },
        _socket: socket,
    };
    eprintln!("Native evidence: {}", app.root.display());
    app
}
