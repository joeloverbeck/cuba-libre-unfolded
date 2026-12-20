#![cfg(feature = "tabletop")]
//! Real application/seat/client regression. Requires the accepted local card faces.
// Not unused: `longest` takes these from its includer, through `super::`.
use cuba_libre_unfolded::{Faction, Game};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// The longest actions' seed: its Kidnap die is a 3.
const SEED: u64 = 5;

#[path = "native/assault.rs"]
mod assault;
#[path = "native/assault_map.rs"]
mod assault_map;
#[path = "native/assault_side.rs"]
mod assault_side;
#[path = "native/available_forces.rs"]
mod available_forces;
#[path = "native/card_17_air_strike.rs"]
mod card_17_air_strike;
#[path = "native/card_17_attack.rs"]
mod card_17_attack;
#[path = "native/card_17_construct.rs"]
mod card_17_construct;
#[path = "native/card_17_directorio_rally.rs"]
mod card_17_directorio_rally;
#[path = "native/card_17_garrison.rs"]
mod card_17_garrison;
#[path = "native/card_17_infiltrate.rs"]
mod card_17_infiltrate;
#[path = "native/card_17_limited.rs"]
mod card_17_limited;
#[path = "native/card_17_march.rs"]
mod card_17_march;
#[path = "native/card_17_rally.rs"]
mod card_17_rally;
#[path = "native/card_17_reprisal.rs"]
mod card_17_reprisal;
#[path = "native/card_17_subvert.rs"]
mod card_17_subvert;
#[path = "native/card_17_sweep.rs"]
mod card_17_sweep;
#[path = "native/card_17_terror.rs"]
mod card_17_terror;
#[path = "native/card_17_train.rs"]
mod card_17_train;
#[path = "native/card_17_transport.rs"]
mod card_17_transport;
#[path = "native/card_advance.rs"]
mod card_advance;
#[path = "native/card_piles.rs"]
mod card_piles;
#[path = "native/card_tag.rs"]
mod card_tag;
#[path = "native/cash_transfer.rs"]
mod cash_transfer;
#[path = "native/construct.rs"]
mod construct;
#[path = "native/construct_transfers.rs"]
mod construct_transfers;
#[path = "native/faction_seats.rs"]
mod faction_seats;
#[path = "native/fangio_rally.rs"]
mod fangio_rally;
#[path = "native/fangio_shaded.rs"]
mod fangio_shaded;
#[path = "native/fangio_side.rs"]
mod fangio_side;
#[path = "native/focus_mark.rs"]
mod focus_mark;
#[path = "native/force_travel.rs"]
mod force_travel;
#[path = "native/havana_negotiation.rs"]
mod havana_negotiation;
#[path = "support/inspection_only.rs"]
mod inspection_only;
#[path = "support/longest.rs"]
mod longest;
#[path = "native/main_view.rs"]
mod main_view;
#[path = "native/manifesto_havana.rs"]
mod manifesto_havana;
#[path = "native/map_keys.rs"]
mod map_keys;
#[path = "native/marker_supply.rs"]
mod marker_supply;
#[path = "native/newspaper.rs"]
mod newspaper;
#[cfg(feature = "occupancy-review")]
#[path = "native/occupancy_review.rs"]
mod occupancy_review;
#[path = "native/piece_flips.rs"]
mod piece_flips;
#[path = "native/pile_tags.rs"]
mod pile_tags;
#[path = "native/proclamation_composer.rs"]
mod proclamation_composer;
#[path = "native/proclamation_reader.rs"]
mod proclamation_reader;
#[path = "native/rally.rs"]
mod rally;
#[path = "native/save_quit.rs"]
mod save_quit;
#[path = "native/seat_controls.rs"]
mod seat_controls;
#[path = "native/space_reason.rs"]
mod space_reason;
#[path = "native/syndicate_card_20.rs"]
mod syndicate_card_20;
#[test]
fn session_log_rejects_the_historical_dither_warning() {
    let line = "\x1b[2m2026-11-17T08:00:15.950912Z\x1b[0m \x1b[33m WARN\x1b[0m \x1b[2mbevy_core_pipeline::tonemapping\x1b[0m\x1b[2m:\x1b[0m Camera 406v0 has `Tonemapping::None` with `DebandDither::Enabled`, so dithering has no effect. Use `Tonemapping::Linear` to keep dithering, or set `DebandDither::Disabled`.";
    assert!(unexpected_record(line, false));
    assert!(unexpected_record(line, true));
}

#[test]
fn session_log_checks_the_level_field() {
    assert!(unexpected_record(
        "2026-11-17T08:00:15Z ERROR renderer: failed",
        false
    ));
    assert!(unexpected_record("WARN renderer: failed", false));
    assert!(!unexpected_record(
        "2026-11-17T08:00:15Z INFO renderer: ERROR count is zero",
        false
    ));
}

#[test]
fn software_vulkan_accepts_only_the_exact_adapter_warning() {
    let warning = concat!(
        "\x1b[2m2026-11-27T09:38:10.665544Z\x1b[0m \x1b[33m WARN\x1b[0m ",
        "bevy_render::renderer: The selected adapter is using a driver that only supports software rendering. ",
        "This is likely to be very slow. See https://bevy.org/learn/errors/b0006/",
    );
    assert!(unexpected_record(warning, false));
    assert!(!unexpected_record(warning, true));
    assert!(unexpected_record(
        "WARN bevy_render::renderer: renderer failed",
        true
    ));
    assert!(unexpected_record(&warning.replace("WARN", "ERROR"), true));
    assert!(unexpected_record(
        &warning.replace("bevy_render::renderer", "other::renderer"),
        true
    ));
    assert!(unexpected_record(
        &format!("{warning} Additional detail."),
        true
    ));
}

/// #314: after a settled reply, an `observe` or a second `settle` with no request
/// between panics before it reaches the seat; `table` and `settled_table` read that
/// reply instead, and `again` names why a further settle is needed.
#[test]
fn a_read_after_a_settled_reply_panics() {
    let evidence = tempfile::tempdir().unwrap();
    let sockets = tempfile::tempdir().unwrap();
    for op in ["observe", "settle"] {
        let mut app = Native {
            root: evidence.path().into(),
            cards: PathBuf::new(),
            save: PathBuf::new(),
            socket: sockets.path().join("seat.sock"),
            step: 0,
            session: Default::default(),
            settled: Some(json!({"table": {"settled": true}})),
        };
        let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app.request(json!({ "op": op }), true);
        }))
        .unwrap_err();
        let message = refused.downcast_ref::<String>().unwrap();
        assert!(
            message.starts_with(&format!("#314: `{op}` after")),
            "{message}"
        );
        assert_eq!(app.step, 0, "nothing was sent");
        // The table is read from the settled reply, with no request.
        assert_eq!(app.table()["table"]["settled"], true);
        assert_eq!(app.settled_table()["table"]["settled"], true);
        assert_eq!(app.step, 0, "nothing was sent");
    }
}

/// #367: a capture's full reply carries the whole settled table, so it is the table
/// later reads return, and a read after it is refused as one after a settle is. A
/// request that can change the table, or a capture of an unsettled one, ends that.
#[test]
fn a_settled_capture_reply_is_the_table_until_a_real_action() {
    let evidence = tempfile::tempdir().unwrap();
    let sockets = tempfile::tempdir().unwrap();
    let mut app = Native {
        root: evidence.path().into(),
        cards: PathBuf::new(),
        save: PathBuf::new(),
        socket: sockets.path().join("seat.sock"),
        step: 0,
        session: Default::default(),
        settled: Some(json!({"table": {"settled": true, "water_frame": 1}})),
    };
    let captured = json!({"table": {"settled": true, "water_frame": 2}});
    app.received("capture", true, captured.clone());
    assert_eq!(
        app.table(),
        captured,
        "the capture's table, not the settle's"
    );
    assert_eq!(app.settled_table(), captured);
    for op in ["observe", "settle"] {
        let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app.request(json!({ "op": op }), true);
        }))
        .unwrap_err();
        let message = refused.downcast_ref::<String>().unwrap();
        assert!(
            message.starts_with(&format!("#314: `{op}` after")),
            "{message}"
        );
    }
    assert_eq!(app.step, 0, "nothing was sent");
    // An unsettled capture leaves no table to reuse, nor does an action.
    app.received("capture", true, json!({"table": {"settled": false}}));
    assert_eq!(app.settled, None);
    app.received("capture", true, captured);
    app.received("point", true, json!({"table": {"settled": true}}));
    assert_eq!(app.settled, None, "a point can change the table");
}

#[test]
fn a_failing_test_keeps_the_log_of_its_app() {
    let evidence = tempfile::tempdir().unwrap();
    let kept = evidence.path().join("007-failed-runtime.log");
    let fixture = |log: &str| {
        let sockets = tempfile::tempdir().unwrap();
        let run = NativeRun {
            app: Native {
                root: evidence.path().into(),
                cards: PathBuf::new(),
                save: PathBuf::new(),
                socket: sockets.path().join("seat.sock"),
                step: 7,
                session: Default::default(),
                settled: None,
            },
            _socket: sockets,
        };
        std::fs::write(run.runtime_log(), log).unwrap();
        run
    };
    drop(fixture("why it ended"));
    assert!(!kept.exists(), "a passing test keeps no log");
    std::panic::catch_unwind(|| {
        let _run = fixture("why it ended");
        panic!("the test fails");
    })
    .unwrap_err();
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), "why it ended");

    let path_report = format!("Native app runtime log: {}", kept.display());
    let renderer_error = "ERROR bevy_render::error_handler: Caught rendering error: Out of Memory";
    assert_eq!(
        fixture(renderer_error).retain_failure_report().unwrap(),
        path_report
    );
    let renderer_exit =
        "ERROR bevy_render::error_handler: Quitting the application due to OutOfMemory RenderError";
    assert_eq!(
        fixture(renderer_exit).retain_failure_report().unwrap(),
        format!("{path_report}\nNative app exited after a renderer out-of-memory error.")
    );
    assert_eq!(std::fs::read_to_string(kept).unwrap(), renderer_exit);
}

fn start_quit_counter(
    socket: &Path,
) -> (
    std::sync::Arc<std::sync::atomic::AtomicUsize>,
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    std::thread::JoinHandle<()>,
) {
    use std::{
        io::Write as _,
        os::unix::net::UnixListener,
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
    };
    let listener = UnixListener::bind(socket).unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let hits_bg = Arc::clone(&hits);
    let stop_bg = Arc::clone(&stop);
    let handle = std::thread::spawn(move || {
        while let Ok((mut stream, _)) = listener.accept() {
            if stop_bg.load(Ordering::SeqCst) {
                break;
            }
            hits_bg.fetch_add(1, Ordering::SeqCst);
            let _ = stream.write_all(b"{\"status\":\"exited\"}\n");
        }
    });
    (hits, stop, handle)
}

fn stop_quit_counter(
    socket: &Path,
    stop: &std::sync::atomic::AtomicBool,
    handle: std::thread::JoinHandle<()>,
) {
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    let _ = std::os::unix::net::UnixStream::connect(socket);
    handle.join().unwrap();
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else {
        "<non-string panic>".to_owned()
    }
}

#[test]
fn late_unexpected_warning_or_error_fails_with_session_path_line_and_diagnostic() {
    use std::{io::Write as _, sync::mpsc, time::Duration};

    let evidence = tempfile::tempdir().unwrap();
    let sockets = tempfile::tempdir().unwrap();
    let adapter_log = evidence.path().join("adapters.log");
    let mut app = Native {
        root: evidence.path().into(),
        cards: PathBuf::new(),
        save: PathBuf::new(),
        socket: sockets.path().join("seat.sock"),
        step: 1,
        session: Default::default(),
        settled: None,
    };

    // Case 1: late colorized WARN written strictly after exit trigger and before close,
    // even when the log path is unlinked before the harness reads the held descriptor.
    let runtime = app.runtime_log();
    let mut writer = std::fs::File::create(&runtime).unwrap();
    writeln!(
        writer,
        "2026-12-20T12:00:00.000000Z  INFO bevy_render::renderer: AdapterInfo {{ name: \"GPU-1\" }}"
    )
    .unwrap();
    writer.flush().unwrap();
    app.session.start(&runtime);
    let (tx, rx) = mpsc::channel();
    let runtime_bg = runtime.clone();
    let late_warn = "\x1b[2m2026-12-20T12:00:01.000000Z\x1b[0m \x1b[33m WARN\x1b[0m \x1b[2mbevy_render::view\x1b[0m\x1b[2m:\x1b[0m late shutdown warning";
    let handle = std::thread::spawn(move || {
        rx.recv().unwrap();
        writeln!(writer, "{late_warn}").unwrap();
        writer.flush().unwrap();
        // Unlink before closing: the harness holds the original open inode and must still read it.
        std::fs::remove_file(&runtime_bg).unwrap();
        drop(writer);
    });
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        app.finish_session_with(
            "save-quit:click",
            Duration::from_secs(5),
            false,
            Some(&adapter_log),
            |_| {
                tx.send(()).unwrap();
                ExitOutcome::Exited(())
            },
        );
    }))
    .unwrap_err();
    handle.join().unwrap();
    let msg = panic_message(err);
    assert!(msg.contains("session 1 (save-quit:click)"), "{msg}");
    assert!(msg.contains("001-s01-quit-runtime.log:2:"), "{msg}");
    assert!(msg.contains("late shutdown warning"), "{msg}");
    let retained = evidence.path().join("001-s01-quit-runtime.log");
    assert!(
        std::fs::read_to_string(&retained)
            .unwrap()
            .contains("late shutdown warning")
    );

    // Case 2: software_vulkan=true allows SOFTWARE_RENDERER_WARNING, while ERROR still fails.
    let mut writer = std::fs::File::create(&runtime).unwrap();
    app.session.start(&runtime);
    let (tx, rx) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        rx.recv().unwrap();
        writeln!(
            writer,
            "2026-12-20T12:00:02.000000Z  WARN {SOFTWARE_RENDERER_WARNING}"
        )
        .unwrap();
        writer.flush().unwrap();
        drop(writer);
    });
    app.finish_session_with(
        "quit",
        Duration::from_secs(5),
        true,
        Some(&adapter_log),
        |_| {
            tx.send(()).unwrap();
            ExitOutcome::Exited(())
        },
    );
    handle.join().unwrap();

    std::fs::remove_file(&runtime).unwrap();
    let mut writer = std::fs::File::create(&runtime).unwrap();
    app.session.start(&runtime);
    let (tx, rx) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        rx.recv().unwrap();
        writeln!(
            writer,
            "2026-12-20T12:00:03.000000Z  WARN {SOFTWARE_RENDERER_WARNING}"
        )
        .unwrap();
        writeln!(
            writer,
            "2026-12-20T12:00:03.100000Z ERROR cuba_libre: late fatal error"
        )
        .unwrap();
        writer.flush().unwrap();
        drop(writer);
    });
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        app.finish_session_with(
            "quit",
            Duration::from_secs(5),
            true,
            Some(&adapter_log),
            |_| {
                tx.send(()).unwrap();
                ExitOutcome::Exited(())
            },
        );
    }))
    .unwrap_err();
    handle.join().unwrap();
    let msg = panic_message(err);
    assert!(msg.contains("session 3 (quit)"), "{msg}");
    assert!(msg.contains("-s03-quit-runtime.log:2:"), "{msg}");
    assert!(msg.contains("late fatal error"), "{msg}");
}

#[test]
fn clean_quit_and_relaunch_retains_distinct_checked_logs_and_records_adapters_once() {
    use std::{io::Write as _, sync::mpsc, time::Duration};

    let evidence = tempfile::tempdir().unwrap();
    let sockets = tempfile::tempdir().unwrap();
    let adapter_log = evidence.path().join("adapters.log");
    let mut app = Native {
        root: evidence.path().into(),
        cards: PathBuf::new(),
        save: PathBuf::new(),
        socket: sockets.path().join("seat.sock"),
        step: 0,
        session: Default::default(),
        settled: None,
    };
    let runtime = app.runtime_log();

    for (index, exit_kind) in [(1usize, "save-quit:enter"), (2usize, "quit")] {
        if runtime.exists() {
            std::fs::remove_file(&runtime).unwrap();
        }
        let mut writer = std::fs::File::create(&runtime).unwrap();
        app.session.start(&runtime);
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            rx.recv().unwrap();
            writeln!(
                writer,
                "2026-12-20T12:00:0{index}.000000Z  INFO bevy_render::renderer: AdapterInfo {{ name: \"GPU-{index}\" }}"
            )
            .unwrap();
            writeln!(
                writer,
                "2026-12-20T12:00:0{index}.500000Z  INFO session-{index}-clean"
            )
            .unwrap();
            writer.flush().unwrap();
            drop(writer);
        });
        app.finish_session_with(
            exit_kind,
            Duration::from_secs(5),
            false,
            Some(&adapter_log),
            |_| {
                tx.send(()).unwrap();
                ExitOutcome::Exited(())
            },
        );
        handle.join().unwrap();
    }

    let log1 = std::fs::read_to_string(evidence.path().join("000-s01-quit-runtime.log")).unwrap();
    let log2 = std::fs::read_to_string(evidence.path().join("001-s02-quit-runtime.log")).unwrap();
    assert!(log1.contains("session-1-clean") && !log1.contains("session-2-clean"));
    assert!(log2.contains("session-2-clean") && !log2.contains("session-1-clean"));
    let adapters = std::fs::read_to_string(&adapter_log).unwrap();
    let lines: Vec<_> = adapters.lines().collect();
    assert_eq!(lines.len(), 2, "{adapters}");
    assert!(lines[0].contains("GPU-1") && lines[1].contains("GPU-2"));
}

#[test]
fn session_close_timeout_and_ignored_watch_fail_clearly_without_second_quit() {
    use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
    use std::{io::Write as _, sync::atomic::Ordering, time::Duration};

    let evidence = tempfile::tempdir().unwrap();
    let sockets = tempfile::tempdir().unwrap();
    let socket = sockets.path().join("seat.sock");
    let (hits, stop, listener_handle) = start_quit_counter(&socket);

    // Timeout while writer stays open: fails clearly, retains best-effort failure log on
    // unwind, and does NOT send a second quit because the session already exited.
    let err = std::panic::catch_unwind(|| {
        let mut app = Native {
            root: evidence.path().into(),
            cards: PathBuf::new(),
            save: PathBuf::new(),
            socket: socket.clone(),
            step: 3,
            session: Default::default(),
            settled: None,
        };
        let runtime = app.runtime_log();
        let mut held_writer = std::fs::File::create(&runtime).unwrap();
        writeln!(held_writer, "still-open-log").unwrap();
        held_writer.flush().unwrap();
        app.session.start(&runtime);
        app.finish_session_with(
            "save-quit:click",
            Duration::from_millis(80),
            false,
            None,
            |_| ExitOutcome::Exited(()),
        );
        drop(held_writer);
    })
    .unwrap_err();
    stop_quit_counter(&socket, &stop, listener_handle);

    let msg = panic_message(err);
    assert!(msg.contains("session 1 (save-quit:click)"), "{msg}");
    assert!(msg.contains("still open at shutdown"), "{msg}");
    assert!(msg.contains("003-s01-quit-runtime.log"), "{msg}");
    assert_eq!(
        hits.load(Ordering::SeqCst),
        0,
        "an already-exited session must not receive a second quit"
    );
    let partial = std::fs::read_to_string(evidence.path().join("004-failed-runtime.log")).unwrap();
    assert!(partial.contains("still-open-log"), "{partial}");

    // Watch removed (IGNORED) before CLOSE_WRITE fails clearly.
    let watched = sockets.path().join("ignored.log");
    std::fs::write(&watched, "line\n").unwrap();
    let close = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).unwrap();
    let wd = inotify::add_watch(&close, &watched, WatchFlags::CLOSE_WRITE).unwrap();
    inotify::remove_watch(&close, wd).unwrap();
    let target = evidence.path().join("009-s01-quit-runtime.log");
    let err = std::panic::catch_unwind(|| {
        wait_for_close_write(&close, "session 1 (quit)", &target, Duration::from_secs(1));
    })
    .unwrap_err();
    let msg = panic_message(err);
    assert!(msg.contains("session 1 (quit)"), "{msg}");
    assert!(msg.contains("IGNORED"), "{msg}");
    assert!(msg.contains("009-s01-quit-runtime.log"), "{msg}");
}

#[test]
fn native_session_lifecycle_enforces_explicit_finish_guards_and_missed_exits() {
    use std::{io::Write as _, sync::atomic::Ordering, time::Duration};

    let evidence = tempfile::tempdir().unwrap();
    let sockets = tempfile::tempdir().unwrap();
    let socket = sockets.path().join("seat.sock");
    let (hits, stop, listener_handle) = start_quit_counter(&socket);

    // 1. Dropping an unlaunched Native is a no-op and sends no quit.
    drop(Native {
        root: evidence.path().into(),
        cards: PathBuf::new(),
        save: PathBuf::new(),
        socket: socket.clone(),
        step: 0,
        session: Default::default(),
        settled: None,
    });
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    // 2. Missed/refused exit leaves the session live, double-launch panics, and finishing
    // cleanly leaves Drop as a no-op with 0 quit connections.
    {
        let mut app = Native {
            root: evidence.path().into(),
            cards: PathBuf::new(),
            save: PathBuf::new(),
            socket: socket.clone(),
            step: 0,
            session: Default::default(),
            settled: None,
        };
        let runtime = app.runtime_log();
        let writer = std::fs::File::create(&runtime).unwrap();
        app.session.start(&runtime);
        let outcome =
            app.finish_session_with("save-quit", Duration::from_secs(1), false, None, |_| {
                ExitOutcome::StillLive("refused")
            });
        assert_eq!(outcome, "refused");
        assert!(app.session.live.is_some());
        assert!(!app.session.live.as_ref().unwrap().exited);
        assert!(!evidence.path().join("000-s01-quit-runtime.log").exists());

        let double_launch = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app.launch_as_is("1920x1280");
        }))
        .unwrap_err();
        let msg = panic_message(double_launch);
        assert!(msg.contains("session 1 is still live"), "{msg}");

        app.finish_session_with("save-quit", Duration::from_secs(2), false, None, |_| {
            drop(writer);
            ExitOutcome::Exited(())
        });
        assert!(app.session.live.is_none());
    }
    assert_eq!(
        hits.load(Ordering::SeqCst),
        0,
        "a cleanly finished Native must not send a second quit on drop"
    );

    // 3. Dropping a live Native on normal return runs best-effort quit and panics.
    let err = std::panic::catch_unwind(|| {
        let mut app = Native {
            root: evidence.path().into(),
            cards: PathBuf::new(),
            save: PathBuf::new(),
            socket: socket.clone(),
            step: 10,
            session: Default::default(),
            settled: None,
        };
        let runtime = app.runtime_log();
        let mut writer = std::fs::File::create(&runtime).unwrap();
        writeln!(writer, "live-at-return").unwrap();
        writer.flush().unwrap();
        app.session.start(&runtime);
    })
    .unwrap_err();
    let msg = panic_message(err);
    assert!(msg.contains("session 1 still live"), "{msg}");
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // 4. Panicking while a session is live sends 1 best-effort quit and retains failure log
    // without double-panicking.
    let err = std::panic::catch_unwind(|| {
        let mut app = Native {
            root: evidence.path().into(),
            cards: PathBuf::new(),
            save: PathBuf::new(),
            socket: socket.clone(),
            step: 20,
            session: Default::default(),
            settled: None,
        };
        let runtime = app.runtime_log();
        let mut writer = std::fs::File::create(&runtime).unwrap();
        writeln!(writer, "live-during-panic").unwrap();
        writer.flush().unwrap();
        app.session.start(&runtime);
        panic!("boom");
    })
    .unwrap_err();
    assert_eq!(panic_message(err), "boom");
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert!(
        std::fs::read_to_string(evidence.path().join("020-failed-runtime.log"))
            .unwrap()
            .contains("live-during-panic")
    );

    stop_quit_counter(&socket, &stop, listener_handle);
}

/// The opening's inspection-only option component (`option:<INSPECTION_ONLY>`).
fn inspection_only_option() -> String {
    format!("option:{}", inspection_only::INSPECTION_ONLY)
}

/// The inspection-only action is offered, and every choice of it is unsupported. A
/// regression that captures or commits that option as a refusal checks this first, so it
/// fails here, by name, once the option becomes playable.
fn assert_inspection_only(app: &mut Native) {
    let action = inspection_only::INSPECTION_ONLY;
    let table = app.table();
    let supported: Vec<bool> = table["observation"]["choices"]
        .as_array()
        .expect("choices")
        .iter()
        .filter(|c| {
            c["id"]
                .as_str()
                .and_then(|id| id.split_once(':').map(|(_, action)| action))
                .is_some_and(|a| a == action)
        })
        .map(|c| c["supported"] == true)
        .collect();
    assert!(!supported.is_empty(), "{action} is not offered");
    assert!(
        supported.iter().all(|s| !s),
        "{action} became playable: change `tests/support/inspection_only.rs`"
    );
}

/// Pins the inspection-only option once `assert_inspection_only` holds.
fn activate_inspection_only(app: &mut Native) {
    assert_inspection_only(app);
    app.activate(&inspection_only_option(), 0);
}

/// A settled card 17 offers only the human's advance to Pact of Caracas (#545).
#[track_caller]
fn assert_only_advance(observation: &Value) {
    let offered = observation["choices"].as_array().unwrap();
    assert_eq!(offered.len(), 1, "{offered:?}");
    assert!(
        offered[0]["id"]
            .as_str()
            .unwrap()
            .ends_with(":advance-card"),
        "{offered:?}"
    );
}

fn choice_part<'a>(view: &'a Value, name: &str) -> &'a Value {
    view["table"]["choice_parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("missing choice panel part: {name}"))
}

/// The transfer modal's drawn parts as the seat reports them (`table.transfer.parts`).
/// Presence and absence checks read this list; the readers below find one part.
fn transfer_parts(view: &Value) -> &[Value] {
    view["table"]["transfer"]["parts"].as_array().unwrap()
}

/// The named transfer modal part. Panics if it is not drawn.
fn drawn_transfer_part<'a>(view: &'a Value, name: &str) -> &'a Value {
    transfer_parts(view)
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("{name} not drawn"))
}

/// The named transfer modal part's text.
fn transfer_part<'a>(view: &'a Value, name: &str) -> &'a str {
    drawn_transfer_part(view, name)["text"].as_str().unwrap()
}

/// The panel's DONE list as the seat reports it (`table.result_lists`): the
/// authority's items in order, however they break. Empty when none is drawn.
fn done_items(view: &Value) -> Vec<String> {
    view["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|list| list["part"] == "results-label:done")
        .map_or_else(Vec::new, |list| {
            assert_eq!(list["kind"], "done-result", "{list}");
            list["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item.as_str().unwrap().to_owned())
                .collect()
        })
}

/// A rule note's words as drawn, its lines rejoined, after checking its kind.
fn note_words(view: &Value, name: &str) -> String {
    let part = choice_part(view, name);
    assert_eq!(part["line_kind"], "rule-note", "{part}");
    part["text"].as_str().unwrap().replace('\n', " ")
}

/// The open briefing tag is drawn on the lines it was broken into: its values
/// ([`assert_briefing_values_fit`]) and its title beside its rule reference
/// ([`assert_briefing_title_clear`]).
fn assert_briefing_lines_fit(view: &Value) {
    assert_briefing_values_fit(view);
    assert_briefing_title_clear(view);
}

/// No value or result item of the open AC-B briefing is drawn on more lines than it
/// was broken into:
/// a line too wide for its box would wrap again and strand a word (#166's playtest).
/// A line of plain text is 20 reference pixels and one with emblems 18 (the emblem
/// spans do not carry the text's line height), so fewer than nine broken lines cannot
/// take as much height as one more drawn line.
fn assert_briefing_values_fit(view: &Value) {
    let reference = view["table"]["viewport"][1].as_f64().unwrap() / 1280.;
    let values: Vec<_> = view["table"]["choice_parts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| {
            let part = p["part"].as_str().unwrap();
            part.starts_with("briefing-value:") || part.starts_with("briefing-result:")
        })
        .collect();
    assert!(!values.is_empty(), "no briefing is open");
    for value in values {
        let bounds = rect_of(&value["bounds"]);
        let text = value["text"].as_str().unwrap();
        let height = (bounds[3] - bounds[1]) / reference;
        let broken = text.lines().count() as f64;
        assert!(broken < 9.);
        assert!(
            (18. * broken - 1.0..=20. * broken + 1.0).contains(&height),
            "{}: {broken} lines drawn {height:.1} reference px high: {text:?}",
            value["part"]
        );
    }
}

/// The briefing tag's frame units per reference pixel (`choice::fig::SCALE`: the
/// FigCraft frame is the 1920 × 1280 reference × 2.7).
const BRIEFING_FRAME: f64 = 2.7;
/// A title line, `fig::TITLE_LINE` (71 frame units).
const TITLE_LINE: f64 = 71. / BRIEFING_FRAME;
/// From the title's last line to the separator, `fig::GAP` (27 frame units).
const TITLE_TO_SEPARATOR: f64 = 27. / BRIEFING_FRAME;
/// The reference's top below the title's, `fig::RULE_REF_TOP` (13 frame units).
const RULE_REF_TOP: f64 = 13. / BRIEFING_FRAME;
/// The title's column ends this far before the reference, `fig::TITLE_GAP` (21.6
/// frame units, 8 reference px).
const TITLE_GAP: f64 = 21.6 / BRIEFING_FRAME;
/// The reference is set at `fig::RULE_REF_SIZE`, 37.8 frame units (14 reference px),
/// in Bevy's default line height of 1.2 × the size: one line is 16.8 reference px
/// high and two 33.6. A box under 25 holds one line.
const RULE_REF_ONE_LINE: f64 = 25.;

/// The open briefing's title is drawn on the lines it was broken into beside its rule
/// reference (#355): [`TITLE_LINE`] a line, with the reference on its first line,
/// still one line high, the separator a title line lower for each line the title
/// adds, and every title letter at least [`TITLE_GAP`] left of the reference's first
/// letter. The letters' extents are the parts' `ink`; a letter's ink lies inside its
/// advance, so the drawn gap can exceed the measured one by a side bearing, and the
/// check allows one pixel for rounding.
fn assert_briefing_title_clear(view: &Value) {
    let reference = view["table"]["viewport"][1].as_f64().unwrap() / 1280.;
    let frame = |part: &str| rect_of(&choice_part(view, part)["bounds"]).map(|v| v / reference);
    let title = choice_part(view, "briefing-title");
    let text = title["text"].as_str().unwrap();
    let lines = text.lines().count() as f64;
    let [_, top, _, bottom] = frame("briefing-title");
    let line = TITLE_LINE;
    assert!(
        (bottom - top - line * lines).abs() <= 1.,
        "title {text:?}: {lines} lines drawn {:.1} reference px high",
        bottom - top
    );
    let [_, separator, ..] = frame("briefing-separator");
    assert!(
        (separator - top - (line * lines + TITLE_TO_SEPARATOR)).abs() <= 1.,
        "{text:?}: separator {:.1} below the title",
        separator - top
    );
    let parts = view["table"]["choice_parts"].as_array().unwrap();
    if parts.iter().any(|p| p["part"] == "briefing-rule-ref") {
        let [_, rule_top, _, rule_bottom] = frame("briefing-rule-ref");
        assert!((rule_top - top - RULE_REF_TOP).abs() <= 1., "{text:?}");
        assert!(
            rule_bottom - rule_top < RULE_REF_ONE_LINE,
            "the reference wraps: {text:?}"
        );
        let ink = |part: &str| rect_of(&choice_part(view, part)["ink"]).map(|v| v / reference);
        let [.., title_right, _] = ink("briefing-title");
        let [rule_left, ..] = ink("briefing-rule-ref");
        assert!(
            title_right + TITLE_GAP <= rule_left + 1.,
            "{text:?} ends at {title_right:.1}, {:.1} reference px before its reference",
            rule_left - title_right
        );
    }
}

const SOFTWARE_RENDERER_WARNING: &str = concat!(
    "bevy_render::renderer: The selected adapter is using a driver that only supports software rendering. ",
    "This is likely to be very slow. See https://bevy.org/learn/errors/b0006/",
);

fn unexpected_record(line: &str, software_vulkan: bool) -> bool {
    let plain = anstream::adapter::strip_str(line).to_string();
    let record = plain.trim_start();
    // Bevy tracing records start with an ISO timestamp followed by their level.
    let record = match record.split_once(char::is_whitespace) {
        Some((timestamp, rest)) if timestamp.ends_with('Z') && timestamp.contains('T') => {
            rest.trim_start()
        }
        _ => record,
    };
    let (level, diagnostic) = record
        .split_once(char::is_whitespace)
        .unwrap_or((record, ""));
    match level {
        "WARN" => !software_vulkan || diagnostic.trim_start() != SOFTWARE_RENDERER_WARNING,
        "ERROR" => true,
        _ => false,
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained handoff captures"]
fn native_directorio_previews_the_inherited_kidnap_handoff() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-118"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("directorio-handoff-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        save: root.join("task.json"),
        socket: socket.path().join("seat.sock"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Directorio handoff evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    app.choose("kidnap");
    app.roll();
    app.choose("terror:santiago");
    let before = app.table()["observation"].clone();
    app.choose("end-terror");
    let handoff = app.table();
    let position = &handoff["observation"];
    let revision = position["revision"].as_u64().unwrap();
    assert_eq!(position["owner"], "Directorio");
    assert_eq!(position["next"]["role"], "2nd Eligible");
    assert_eq!(
        position["next"]["options"],
        json!(["Pass", "Limited Operation", "Event"])
    );
    for key in ["spaces", "available", "resources", "resolved", "kidnap"] {
        assert_eq!(position[key], before[key], "{key}");
    }
    let die = position["kidnap"]["die"].as_u64().unwrap();
    assert_eq!(position["resources"], json!([6 - die, die - 1, 5, 15]));
    assert_eq!(position["resolved"], json!([{"space":"santiago","paid":1}]));
    app.capture("directorio-handoff");

    // Kidnap earns both Event texts as well as Directorio's Limited Operations.
    let choices = position["choices"].as_array().unwrap();
    assert_eq!(choices.len(), 7);
    assert!(choices.iter().all(|choice| choice["owner"] == "Directorio"));
    assert!(choices.iter().any(|choice| {
        choice["id"] == format!("{revision}:directorio:attack") && choice["supported"] == true
    }));
    let saved = std::fs::read(&app.save).unwrap();
    for (option, expected) in [
        (
            "event:unshaded",
            "26July or DR free Rallies in each space it has a Base (as if spaces Neutral).",
        ),
        (
            "event:shaded",
            "All 26July Guerrillas Active. 26July Ineligible through next card.",
        ),
    ] {
        app.activate(&format!("option:{option}"), revision);
        let shown = app.table();
        assert_eq!(shown["table"]["briefing"]["option"], option);
        let contents = tag_text(&shown["table"]["briefing"]);
        assert!(contents.contains(expected), "{contents}");
        assert!(contents.contains("Kidnap"), "{contents}");
        assert_eq!(shown["observation"], *position);
        assert_eq!(std::fs::read(&app.save).unwrap(), saved);
        app.capture(option.replace(':', "-").as_str());
    }
    app.activate("option:directorio:terror", revision);
    let terror = app.table();
    assert_eq!(terror["observation"], *position);
    assert!(tag_text(&terror["table"]["briefing"]).contains("cannot take a Special Activity"));
    choice_part(&terror, "section:event");
    assert!(choices.iter().any(|choice| {
        choice["id"] == format!("{revision}:directorio:terror") && choice["supported"] == true
    }));
    let shown = app.point("option:directorio:pass");
    assert_eq!(shown["table"]["briefing"]["option"], "directorio:pass");
    let contents = tag_text(&shown["table"]["briefing"]);
    assert!(
        contents.contains("Directorio Resources 5 → 6")
            && contents.contains("Directorio stays Eligible for card 18"),
        "{contents}"
    );
    assert!(
        !contents.contains("execution is outside this task"),
        "{contents}"
    );
    assert_eq!(shown["observation"], *position);
    let shown = app.point("option:directorio:limited-operation");
    assert_eq!(
        shown["table"]["briefing"]["option"],
        "directorio:limited-operation"
    );
    let contents = tag_text(&shown["table"]["briefing"]);
    assert!(
        contents.contains("Choose one Neutral or Passive City or Province")
            && contents.contains("No Special Activity"),
        "{contents}"
    );
    assert_eq!(shown["observation"], *position);
    let shown = app.point("option:directorio:march");
    let contents = tag_text(&shown["table"]["briefing"]);
    assert!(
        contents.contains("one final destination") && !contents.contains("inspection only"),
        "{contents}"
    );
    assert_eq!(shown["observation"], *position);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.quit();
    app.launch_size("3840x2160");
    let restarted = app.observe();
    assert_eq!(restarted["observation"], *position);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    construct::choose_row(&mut app, "directorio:terror");
    let paid = app.pick("havana", "directorio:terror:havana");
    let choice = |action: &str| {
        paid["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["id"]
                    .as_str()
                    .is_some_and(|id| id.split_once(':').is_some_and(|(_, seen)| seen == action))
            })
            .unwrap()
    };
    assert_eq!(
        choice("directorio:terror:camaguey-province")["supported"],
        false
    );
    assert_eq!(choice("directorio:assassinate")["supported"], false);
    assert_eq!(
        paid["observation"]["resources"][Faction::Directorio as usize],
        4
    );
    let parts = paid["table"]["choice_parts"].as_array().unwrap();
    assert!(!parts.iter().any(|part| part["part"] == "section:event"));
    assert_eq!(
        choice_part(&paid, "pill:directorio:assassinate-label")["text"],
        "INSPECT"
    );
    let row_top = rect_of(&choice_part(&paid, "option:directorio:assassinate")["bounds"])[1];
    for name in [
        "directorio-terror-map-line",
        "results-label:done",
        "directorio-terror-done:havana",
    ] {
        let line = choice_part(&paid, name);
        assert!(rect_of(&line["bounds"])[3] < row_top, "{line}");
    }
    app.capture("limited-terror-paid");
    let assassinate = app.point("option:directorio:assassinate");
    assert_eq!(
        assassinate["table"]["briefing"]["option"],
        "directorio:assassinate"
    );
    assert!(
        tag_text(&assassinate["table"]["briefing"])
            .contains("A Limited Operation takes no Special Activity")
    );
    app.capture("limited-assassinate-refusal");
    let revision = app.revision();
    app.activate("option:directorio:assassinate", revision);
    let pinned = app.settled_table();
    assert_eq!(
        choice_part(&pinned, "choice-commit-label")["text"],
        "Inspection only"
    );
    assert_eq!(pinned["observation"], paid["observation"]);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], paid["observation"]);
    construct::choose_row(&mut app, "directorio:terror:finish");
    let settled = app.settled_table();
    assert_eq!(
        settled["observation"]["eligibility"]["directorio_box"],
        "LimitedOperation"
    );
    assert!(
        settled["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| {
                row["id"]
                    .as_str()
                    .is_some_and(|id| id.ends_with(":advance-card"))
                    && row["supported"] == true
            })
    );
    app.capture("limited-terror-settled");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained shaded Event captures"]
fn native_shaded_event_activates_26july_and_adjusts_card_end_eligibility() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-119"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("shaded-event-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        save: root.join("task.json"),
        socket: socket.path().join("seat.sock"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Shaded Event evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    app.choose("transfer");
    app.choose("ask:2:2");
    app.choose("authorize:2");
    app.choose("terror:santiago");
    app.choose("terror:oriente");
    app.choose("kidnap");
    app.roll();
    app.choose("end-terror");

    let guerrillas = |position: &Value, space: &str| {
        position["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == space)
            .unwrap()["pieces"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["faction"] == "M26" && p["kind"] == "Guerrilla")
            .map(|p| {
                (
                    p["state"].as_str().unwrap().to_owned(),
                    p["count"].as_u64().unwrap(),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = app.table()["observation"].clone();
    let revision = before["revision"].as_u64().unwrap();
    let saved_before = std::fs::read(&app.save).unwrap();
    assert_eq!(before["owner"], "Directorio");
    assert_eq!(
        guerrillas(&before, "santiago"),
        [("Active".into(), 1), ("Underground".into(), 1)].into()
    );
    assert_eq!(
        guerrillas(&before, "oriente"),
        [("Active".into(), 1)].into()
    );
    let choice = before["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == format!("{revision}:event:shaded"))
        .unwrap();
    assert_eq!(choice["supported"], true);
    // Choosing the Event flips nothing; its preview's note tells what Resolve shaded
    // Event will flip (OPS-4 resume, item 1).
    assert_eq!(choice["preview"]["flips"], json!([]));
    assert!(
        choice["preview"]["notes"]
            .to_string()
            .contains("Resolving it then flips 1 Underground 26July Guerrilla in Santiago de Cuba"),
        "{}",
        choice["preview"]
    );
    app.activate("option:event:shaded", revision);
    let preview = app.table();
    let shown = tag_text(&preview["table"]["briefing"]);
    assert!(
        shown.contains("Santiago") && shown.contains("Underground"),
        "{shown}"
    );
    assert!(shown.contains("Ineligible through next card"), "{shown}");
    let die = before["kidnap"]["die"].as_u64().unwrap();
    let proceeds = before["kidnap"]["proceeds"].as_u64().unwrap();
    let kidnap = format!(
        "Kidnap rolled {die} and took {proceeds} Resource{} from Government.",
        if proceeds == 1 { "" } else { "s" }
    );
    assert!(
        shown.contains("Terror in Santiago de Cuba, Oriente · paid 2 Resources.")
            && shown.contains(&kidnap),
        "{shown}"
    );
    app.capture("shaded-preview");
    app.activate("option:event:shaded", revision);
    assert_eq!(app.table()["observation"], before);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved_before);

    app.activate("option:event:shaded", revision);
    let commit =
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:event:shaded")});
    app.request(commit.clone(), true);
    app.request(json!({"op":"settle"}), true);
    let committed = app.table();
    assert_eq!(
        committed["table"]["notice"],
        "Directorio chose the shaded Event. Resolve it to apply its effects. Saved."
    );
    assert_eq!(committed["observation"]["spaces"], before["spaces"]);
    assert_eq!(committed["observation"]["finished"], true);
    assert!(committed["observation"]["eligibility"]["next_card"].is_null());
    assert!(committed["observation"]["eligibility"]["event_restriction"].is_null());
    // The pending flips are the panel's ON COMMIT items (#360).
    let flip = choice_part(&committed, "shaded-activation:1");
    assert_eq!(
        flip["text"], "Santiago de Cuba: 1 26July Guerrilla Underground → Active",
        "missing pending flip on the panel"
    );
    assert_eq!(flip["line_kind"], "on-commit-result");
    app.capture("shaded-chosen");
    app.activate("option:resolve-shaded", revision + 1);
    app.choose("resolve-shaded");
    let resolved = app.table();
    assert_eq!(
        resolved["table"]["notice"],
        "Shaded Event resolved. Eligibility for card 18 recorded. Saved."
    );
    let after = &resolved["observation"];
    assert_eq!(after["revision"], revision + 2);
    assert_eq!(guerrillas(after, "santiago"), [("Active".into(), 2)].into());
    assert_eq!(guerrillas(after, "oriente"), [("Active".into(), 1)].into());
    assert!(after["spaces"].as_array().unwrap().iter().all(|space| {
        !guerrillas(after, space["id"].as_str().unwrap()).contains_key("Underground")
    }));
    for key in [
        "available",
        "resources",
        "map_piece_count",
        "available_piece_count",
        "standings",
        "resolved",
        "kidnap",
        "current_card",
        "preview_card",
        "played_cards",
        "draw_count",
    ] {
        assert_eq!(after[key], before[key], "{key}");
    }
    assert_eq!(after["eligible"], json!([true, false, false, true]));
    assert_eq!(
        after["eligibility"]["event_restriction"],
        json!({"faction":"M26","through_card":18})
    );
    let choices = after["choices"].as_array().unwrap();
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0]["id"], format!("{}:advance-card", revision + 2));
    assert_eq!(choices[0]["supported"], true);
    let track = &resolved["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], true);
    assert_eq!(track["ineligible"], json!(["M26", "Directorio"]));
    // #365: the ended panel lists the activations, card 18's Eligibility and the
    // restriction under DONE, in the authority's words.
    let done = done_items(&resolved);
    assert!(
        done.iter()
            .any(|d| d.starts_with("Santiago de Cuba: ") && d.ends_with("Underground → Active")),
        "{done:?}"
    );
    for item in [
        "Government · Eligible for card 18 · took no Operation or Event",
        "26July · Ineligible for card 18 · executed Terror",
        "Directorio · Ineligible for card 18 · executed the Event",
        "Syndicate · Eligible for card 18 · took no Operation or Event",
        "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas",
    ] {
        assert!(done.iter().any(|d| d == item), "{item}: {done:?}");
    }
    assert_eq!(
        done.last().map(String::as_str),
        Some("Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas")
    );
    app.capture("card-end-eligibility");
    let saved_after = std::fs::read(&app.save).unwrap();
    app.request(commit.clone(), false);
    assert_eq!(app.observe()["observation"], *after);
    app.request(
        json!({"op":"activate","revision":revision + 2,"choice":format!("{}:event:shaded", revision + 2)}),
        false,
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], *after);
    app.request(commit, false);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved_after);
    app.quit();
}

fn seat_failure(request: &Value, stdout: &[u8]) -> String {
    let reply: Value = match serde_json::from_slice(stdout) {
        Ok(reply) => reply,
        Err(error) => return format!("seat reply could not be decoded: {error}"),
    };
    let error = reply["error"].as_str().unwrap_or("seat reply has no error");
    let target = ["choice", "component", "focused"]
        .into_iter()
        .find_map(|field| request[field].as_str());
    let revision_bound_name = target
        .and_then(|name| name.strip_prefix("option:"))
        .zip(reply["revision"].as_u64())
        .map(|(name, revision)| format!("{revision}:{name}"));
    let controls = reply["table"]["controls"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|control| {
            let name = control["name"].as_str()?;
            let choice = control["choice"].as_bool()?;
            let option_match = choice && revision_bound_name.as_deref() == Some(name);
            (Some(name) == target || option_match).then(|| json!({"name": name, "choice": choice}))
        })
        .collect::<Vec<_>>();
    format!("{error}\nmatching controls: {}", Value::Array(controls))
}

#[test]
fn seat_failure_shows_the_targeted_choice() {
    let reply = json!({
        "revision": 40,
        "error": "target not shown",
        "table": {"controls": [
            {"name": "39:back-to-choice", "choice": true},
            {"name": "40:back-to-choice", "choice": true},
            {"name": "40:finish", "choice": true}
        ]}
    });
    for request in [
        json!({"op": "activate", "component": "option:back-to-choice"}),
        json!({"op": "activate", "component": "40:back-to-choice"}),
        json!({"op": "key", "key": "Enter", "focused": "40:back-to-choice"}),
    ] {
        let diagnostic = seat_failure(&request, &serde_json::to_vec(&reply).unwrap());
        let (error, controls) = diagnostic.split_once("\nmatching controls: ").unwrap();
        assert_eq!(error, "target not shown");
        assert_eq!(
            serde_json::from_str::<Value>(controls).unwrap(),
            json!([{"name": "40:back-to-choice", "choice": true}])
        );
    }
}

struct LiveSession {
    number: usize,
    log: std::fs::File,
    exited: bool,
}

#[derive(Default)]
struct SessionTracker {
    /// Total successful seat sessions launched on this `Native` (1-based session numbers).
    count: usize,
    /// Currently open seat session, if launched and not yet finished.
    live: Option<LiveSession>,
}

impl SessionTracker {
    #[track_caller]
    fn ensure_idle(&self, action: &str) {
        if let Some(live) = &self.live {
            panic!(
                "session {} is still live (exited={}) before {action}; finish it before starting another",
                live.number, live.exited
            );
        }
    }

    #[track_caller]
    fn start(&mut self, runtime_log: &Path) -> usize {
        self.ensure_idle("launch");
        let log = open_runtime_log(runtime_log).unwrap_or_else(|error| {
            panic!(
                "cannot open runtime log {} for launched session: {error}",
                runtime_log.display()
            )
        });
        self.count += 1;
        let number = self.count;
        self.live = Some(LiveSession {
            number,
            log,
            exited: false,
        });
        number
    }
}

enum ExitOutcome<T> {
    Exited(T),
    StillLive(T),
}

fn open_runtime_log(path: &Path) -> std::io::Result<std::fs::File> {
    use rustix::fs::{CWD, Mode, OFlags, openat};
    let fd = openat(
        CWD,
        path,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(std::io::Error::from)?;
    let file = std::fs::File::from(fd);
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other(format!(
            "{} is not a regular file",
            path.display()
        )));
    }
    Ok(file)
}

fn same_inode(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    (a.dev(), a.ino()) == (b.dev(), b.ino())
}

fn arm_close_watch(
    runtime: &Path,
    expected_log: &std::fs::File,
    session_label: &str,
) -> rustix::fd::OwnedFd {
    use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
    let expected = expected_log.metadata().unwrap_or_else(|error| {
        panic!("{session_label}: cannot inspect held runtime log: {error}")
    });
    let before = std::fs::symlink_metadata(runtime).unwrap_or_else(|error| {
        panic!(
            "{session_label}: runtime log {} missing before arming close watch: {error}",
            runtime.display()
        )
    });
    assert!(
        before.is_file() && same_inode(&before, &expected),
        "{session_label}: runtime log {} no longer matches the launched session's file before arming close watch",
        runtime.display()
    );
    let close = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)
        .unwrap_or_else(|error| panic!("{session_label}: inotify init failed: {error}"));
    inotify::add_watch(&close, runtime, WatchFlags::CLOSE_WRITE).unwrap_or_else(|error| {
        panic!(
            "{session_label}: cannot watch {} for CLOSE_WRITE: {error}",
            runtime.display()
        )
    });
    let after = std::fs::symlink_metadata(runtime).unwrap_or_else(|error| {
        panic!(
            "{session_label}: runtime log {} missing after arming close watch: {error}",
            runtime.display()
        )
    });
    assert!(
        after.is_file() && same_inode(&after, &expected),
        "{session_label}: runtime log {} changed while arming close watch",
        runtime.display()
    );
    close
}

fn wait_for_close_write(
    close: &rustix::fd::OwnedFd,
    session_label: &str,
    retained: &Path,
    timeout: std::time::Duration,
) {
    use rustix::{
        event::{PollFd, PollFlags, Timespec, poll},
        fs::inotify::{self, ReadFlags},
        io::Errno,
    };
    let deadline = std::time::Instant::now() + timeout;
    let mut buffer = [std::mem::MaybeUninit::uninit(); 512];
    loop {
        let now = std::time::Instant::now();
        if now >= deadline {
            panic!(
                "{session_label}: seat stderr still open at shutdown after {}s (retained target: {})",
                timeout.as_secs_f32(),
                retained.display()
            );
        }
        let remaining = deadline - now;
        let wait = Timespec {
            tv_sec: remaining.as_secs() as i64,
            tv_nsec: remaining.subsec_nanos() as i64,
        };
        let mut pending = [PollFd::new(close, PollFlags::IN)];
        let ready = match poll(&mut pending, Some(&wait)) {
            Ok(ready) => ready,
            Err(Errno::INTR) => continue,
            Err(error) => {
                panic!(
                    "{session_label}: poll for CLOSE_WRITE failed ({}): {error}",
                    retained.display()
                );
            }
        };
        if ready == 0 {
            panic!(
                "{session_label}: seat stderr still open at shutdown after {}s (retained target: {})",
                timeout.as_secs_f32(),
                retained.display()
            );
        }
        let revents = pending[0].revents();
        assert!(
            revents.contains(PollFlags::IN),
            "{session_label}: unexpected poll revents {revents:?} waiting for CLOSE_WRITE ({})",
            retained.display()
        );
        let mut events = inotify::Reader::new(close, &mut buffer);
        loop {
            match events.next() {
                Ok(event) => {
                    let flags = event.events();
                    if flags.contains(ReadFlags::CLOSE_WRITE) {
                        return;
                    }
                    if flags.contains(ReadFlags::QUEUE_OVERFLOW) {
                        panic!(
                            "{session_label}: inotify queue overflowed before CLOSE_WRITE ({})",
                            retained.display()
                        );
                    }
                    if flags.contains(ReadFlags::IGNORED) {
                        panic!(
                            "{session_label}: runtime log watch ended (IGNORED) before CLOSE_WRITE ({})",
                            retained.display()
                        );
                    }
                }
                Err(Errno::AGAIN) => break,
                Err(Errno::INTR) => continue,
                Err(error) => {
                    panic!(
                        "{session_label}: incomplete or failed inotify read waiting for CLOSE_WRITE ({}): {error}",
                        retained.display()
                    );
                }
            }
        }
    }
}

fn read_complete_log(log: &mut std::fs::File, session_label: &str) -> Vec<u8> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    log.seek(SeekFrom::Start(0))
        .unwrap_or_else(|error| panic!("{session_label}: cannot rewind runtime log: {error}"));
    let expected_len = log
        .metadata()
        .unwrap_or_else(|error| panic!("{session_label}: cannot size runtime log: {error}"))
        .len();
    let mut bytes = Vec::with_capacity(expected_len as usize);
    log.read_to_end(&mut bytes)
        .unwrap_or_else(|error| panic!("{session_label}: cannot read runtime log: {error}"));
    assert_eq!(
        bytes.len() as u64,
        expected_len,
        "{session_label}: incomplete runtime log read ({} of {expected_len} bytes)",
        bytes.len()
    );
    bytes
}

fn write_distinct_log(retained: &Path, bytes: &[u8], session_label: &str) {
    use std::io::Write as _;
    let mut file = std::fs::File::create_new(retained).unwrap_or_else(|error| {
        panic!(
            "{session_label}: cannot create distinct retained log {}: {error}",
            retained.display()
        )
    });
    file.write_all(bytes).unwrap_or_else(|error| {
        panic!(
            "{session_label}: incomplete write to retained log {}: {error}",
            retained.display()
        )
    });
    file.flush().unwrap_or_else(|error| {
        panic!(
            "{session_label}: cannot flush retained log {}: {error}",
            retained.display()
        )
    });
}

fn check_retained_log(session_label: &str, retained: &Path, log: &str, software_vulkan: bool) {
    for (index, line) in log.lines().enumerate() {
        assert!(
            !unexpected_record(line, software_vulkan),
            "{session_label}: {}:{}: {line}",
            retained.display(),
            index + 1
        );
    }
}

struct Native {
    root: PathBuf,
    cards: PathBuf,
    socket: PathBuf,
    save: PathBuf,
    step: usize,
    session: SessionTracker,
    /// The last reply, while it is a settled table and no request since could change
    /// it: the #314 guard (`Native::request`) and what `Native::table` reads.
    settled: Option<Value>,
}

/// Why the table can change after a settled reply when this harness has sent no
/// request since (#314): the only reason to settle again.
#[derive(Clone, Copy, Debug)]
enum Again {
    /// Another driver acted on the table: an agent session's command (`cuba-player`),
    /// `cuba-tools seat-wait`, or requests a test sends itself, such as typed text.
    /// The app takes them up only while frames run, so a settle is needed.
    OtherDriver,
    /// Real time passed that the app's seat clocks read, such as a session's silence
    /// (#367): the table shows it only once frames run.
    Elapsed,
}

/// Copy the observed adapter line to this runner invocation's timing directory.
fn record_app_adapter(log: &str) -> std::io::Result<()> {
    let path = std::env::var_os("CUBA_NATIVE_APP_ADAPTER_LOG").map(PathBuf::from);
    record_app_adapter_to(log, path.as_deref())
}

fn record_app_adapter_to(log: &str, path: Option<&Path>) -> std::io::Result<()> {
    use std::io::Write;

    if let Some(path) = path
        && let Some(line) = log
            .lines()
            .find(|line| line.contains("bevy_render::renderer") && line.contains("AdapterInfo {"))
    {
        let record = format!("{line}\n");
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?
            .write_all(record.as_bytes())?;
    }
    Ok(())
}

impl Native {
    /// Where the detached app writes its log: beside the socket.
    fn runtime_log(&self) -> PathBuf {
        let mut log = self.socket.as_os_str().to_owned();
        log.push(".log");
        log.into()
    }

    fn retain_failure_report(&self) -> std::io::Result<String> {
        self.retain_failure_report_from(None)
    }

    fn retain_failure_report_from(
        &self,
        open_log: Option<&mut std::fs::File>,
    ) -> std::io::Result<String> {
        use std::io::{Read as _, Seek as _, SeekFrom};
        let kept = self
            .root
            .join(format!("{:03}-failed-runtime.log", self.step));
        if let Some(file) = open_log {
            file.seek(SeekFrom::Start(0))?;
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            std::fs::write(&kept, &bytes)?;
        } else {
            std::fs::copy(self.runtime_log(), &kept)?;
        }
        let mut report = format!("Native app runtime log: {}", kept.display());
        if let Ok(bytes) = std::fs::read(kept) {
            let log = String::from_utf8_lossy(&bytes);
            if log.lines().any(|line| {
                line.contains("bevy_render::error_handler")
                    && line.contains("Quitting the application due to OutOfMemory RenderError")
            }) {
                report.push_str("\nNative app exited after a renderer out-of-memory error.");
            }
            let _ = record_app_adapter(&log);
        }
        Ok(report)
    }

    #[track_caller]
    fn spawn_seat(&mut self, args: &[&str], label: &str) -> Vec<u8> {
        self.session.ensure_idle(label);
        self.settled = None;
        let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
            .args(args)
            .output()
            .unwrap();
        std::fs::write(
            self.root.join(format!("{}-launch.stdout", self.step)),
            &output.stdout,
        )
        .unwrap();
        std::fs::write(
            self.root.join(format!("{}-launch.stderr", self.step)),
            &output.stderr,
        )
        .unwrap();
        self.step += 1;
        assert!(
            output.status.success(),
            "{label}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        self.session.start(&self.runtime_log());
        output.stdout
    }

    fn launch(&mut self) {
        self.launch_size("1920x1280");
    }
    /// Launches the app, on a save of a known die when there is none yet: a regression
    /// whose steps follow a Kidnap roll then passes or fails alike on every run. In #179
    /// one passed until the die rolled 1.
    fn launch_size(&mut self, size: &str) {
        let previous = unfolded_record_replacement::previous_path(&self.save);
        if !self.save.exists() && !previous.exists() {
            use cuba_libre_unfolded::save::Session;
            drop(Session::create_seeded(&self.save, Session::KIDNAP_ROLLS_1).unwrap());
        }
        self.launch_as_is(size);
    }
    /// Launches the app on the save as it is: with none, the app creates its own and
    /// draws its seed.
    #[track_caller]
    fn launch_as_is(&mut self, size: &str) {
        let cards = self.cards.to_str().unwrap().to_owned();
        let save = self.save.to_str().unwrap().to_owned();
        let socket = self.socket.to_str().unwrap().to_owned();
        let players = self
            .socket
            .with_file_name("players.sock")
            .to_str()
            .unwrap()
            .to_owned();
        self.spawn_seat(
            &[
                "--cards",
                &cards,
                "--save",
                &save,
                "--agent-seat",
                "--seat-size",
                size,
                "--socket",
                &socket,
                "--player-socket",
                &players,
            ],
            "launch",
        );
    }
    /// Launches the app in recovery mode (`--recover-from`) through the same session
    /// lifecycle and runtime-log tracking as an ordinary launch.
    #[track_caller]
    fn launch_recovered_seat(
        &mut self,
        source: &Path,
        size: Option<&str>,
        with_player_socket: bool,
    ) -> Vec<u8> {
        let cards = self.cards.to_str().unwrap().to_owned();
        let save = self.save.to_str().unwrap().to_owned();
        let source = source.to_str().unwrap().to_owned();
        let socket = self.socket.to_str().unwrap().to_owned();
        let players = self
            .socket
            .with_file_name("players.sock")
            .to_str()
            .unwrap()
            .to_owned();
        let mut args = vec![
            "--cards",
            &cards,
            "--save",
            &save,
            "--recover-from",
            &source,
            "--agent-seat",
        ];
        if let Some(size) = size {
            args.extend(["--seat-size", size]);
        }
        args.extend(["--socket", &socket]);
        if with_player_socket {
            args.extend(["--player-socket", &players]);
        }
        self.spawn_seat(&args, "recovery")
    }
    /// Launches the app in `--occupancy-review` mode through the same session lifecycle
    /// and runtime-log tracking as an ordinary launch.
    #[cfg(feature = "occupancy-review")]
    #[track_caller]
    fn launch_occupancy_review(&mut self, case: &str, size: &str) -> Vec<u8> {
        let cards = self.cards.to_str().unwrap().to_owned();
        let socket = self.socket.to_str().unwrap().to_owned();
        self.spawn_seat(
            &[
                "--cards",
                &cards,
                "--occupancy-review",
                case,
                "--agent-seat",
                "--seat-size",
                size,
                "--socket",
                &socket,
            ],
            "occupancy review",
        )
    }
    /// Sends one seat request and returns its reply.
    ///
    /// The #314 guard: every full reply carries the whole observation and table, so
    /// once a reply is a settled table, an `observe` or another `settle` before any
    /// request that can change it only repeats that reply. Evidence reads the table
    /// from the reply of the request that settled it (`native-tests.md`), so such a
    /// read panics here. [`Native::again`] is the one route past it, with its reason.
    #[track_caller]
    fn request(&mut self, request: Value, success: bool) -> Value {
        let op = request["op"].as_str().unwrap_or_default().to_owned();
        if self.settled.is_some() && matches!(op.as_str(), "observe" | "settle") {
            panic!(
                "#314: `{op}` after a settled reply with no request between only repeats \
                 that reply; read the table from the reply of the request that settled it \
                 (`Native::table`), or name why it changed with `Native::again`"
            );
        }
        let reply = self.send(&request, success);
        self.received(&op, success, reply)
    }
    /// Keeps `reply` for the guard while it is a settled table that no request since
    /// can have changed: a settle's, an advance's or a capture's, whose full reply
    /// carries the table drawn (#367). Any other request can change the table.
    fn received(&mut self, op: &str, success: bool, reply: Value) -> Value {
        if matches!(op, "settle" | "advance" | "capture")
            && success
            && reply["table"]["settled"] == true
        {
            assert_status_reason_fits(&reply);
            self.settled = Some(reply.clone());
        } else {
            self.settled = None;
        }
        reply
    }
    /// The table now, without repeating a request (#314): the last reply when it is a
    /// settled one (a settle's, an advance's or a capture's), otherwise an `observe`.
    #[track_caller]
    fn table(&mut self) -> Value {
        match &self.settled {
            Some(reply) => reply.clone(),
            None => self.observe(),
        }
    }
    /// The table settled, without repeating a settle (#314): the last reply when it is
    /// a settled one (a settle's, an advance's or a capture's), otherwise a settle's.
    #[track_caller]
    fn settled_table(&mut self) -> Value {
        match &self.settled {
            Some(reply) => reply.clone(),
            None => self.request(json!({"op":"settle"}), true),
        }
    }
    /// Another driver is to act on the table, or time has passed, which this harness's
    /// last reply does not show: the next read or settle sends its request.
    fn outside(&mut self, why: Again) {
        let (Again::OtherDriver | Again::Elapsed) = why;
        self.settled = None;
    }
    /// Settles the table again after a settled reply, for a change no request of this
    /// harness made (#314), and returns the settle's reply.
    #[track_caller]
    fn again(&mut self, why: Again) -> Value {
        self.outside(why);
        self.request(json!({"op":"settle"}), true)
    }
    fn send(&mut self, request: &Value, success: bool) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
            .args(["seat", self.socket.to_str().unwrap(), &request.to_string()])
            .output()
            .unwrap();
        let response_path = self.root.join(format!("{:03}-response.jsonl", self.step));
        let request_path = self.root.join(format!("{:03}-request.json", self.step));
        std::fs::write(&response_path, &output.stdout).unwrap();
        std::fs::write(&request_path, serde_json::to_vec(request).unwrap()).unwrap();
        self.step += 1;
        assert_eq!(
            output.status.success(),
            success,
            "request {request}: {}\nrequest file: {}\nresponse file: {}\n{}",
            seat_failure(request, &output.stdout),
            request_path.display(),
            response_path.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!(
                "could not decode seat reply {}: {error}",
                response_path.display()
            )
        })
    }
    #[track_caller]
    fn observe(&mut self) -> Value {
        self.request(json!({"op":"observe"}), true)
    }
    fn point(&mut self, component: &str) -> Value {
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        self.request(
            json!({"op":"point","revision":revision,"component":component}),
            true,
        );
        self.request(json!({"op":"settle"}), true)
    }
    /// Activates `component` at `revision` and returns the reply of the settle that
    /// follows, which carries the whole table (#314).
    fn activate(&mut self, component: &str, revision: u64) -> Value {
        self.request(
            json!({"op":"activate","revision":revision,"component":component}),
            true,
        );
        self.request(json!({"op":"settle"}), true)
    }
    /// Submits `action` through its control. At the action choice (#69) an option is
    /// committed by pinning its row and then pressing the commit, as a player does.
    /// Returns the reply of the last request, a settle, which carries the table (#314).
    fn choose(&mut self, action: &str) -> Value {
        let mut view = self.table();
        let mut revision = view["observation"]["revision"].as_u64().unwrap();
        if view["observation"]["action"] == "Open" && matches!(action, "pass" | "terror") {
            if view["table"]["choice"]["pinned"] != action {
                self.activate(&format!("option:{action}"), revision);
            }
            view = self.table();
            assert_eq!(view["table"]["choice"]["pinned"], action, "pinned");
            revision = view["observation"]["revision"].as_u64().unwrap();
        }
        // During Terror a step is committed by pinning its row and then pressing the
        // commit at the panel's foot (EX-A, #84). Opening a pending request's decision
        // is the commit's default, so a pinned withdrawal is unpinned first.
        let terror =
            view["observation"]["action"] == "Terror" && view["observation"]["finished"] == false;
        // A Terror target is a map space, chosen on the map only (#171).
        if terror && let Some(space) = action.strip_prefix("terror:") {
            return self.pick(space, action);
        }
        // So is the space of an Assault plan (#169): `assault:<space>:<plan>`.
        if view["observation"]["executing"] == "Government"
            && let Some((space, _)) = action
                .strip_prefix("assault:")
                .and_then(|rest| rest.split_once(':'))
        {
            return self.pick(space, action);
        }
        let pinned = view["table"]["choice"]["pinned"].clone();
        if terror && is_step(action) && pinned != action {
            self.activate(&format!("step:{action}"), revision);
            let view = self.table();
            assert_eq!(view["table"]["choice"]["pinned"], action, "pinned");
        } else if terror && action == "reopen" && pinned.is_string() && pinned != "transfer" {
            self.activate(&format!("step:{}", pinned.as_str().unwrap()), revision);
        }
        // A transfer's amount and, while composing, its counterpart and direction are
        // set in the modal before its button submits them (#71).
        let parts: Vec<&str> = action.split(':').collect();
        let amount = match parts[..] {
            [verb @ ("give" | "ask"), other, n] => {
                let key = ["government", "26july", "directorio", "syndicate"]
                    [other.parse::<usize>().unwrap()];
                self.activate(&format!("transfer:tab:{key}"), revision);
                self.activate(&format!("transfer:direction:{verb}"), revision);
                Some(n)
            }
            ["authorize", n] => Some(n),
            _ => None,
        };
        if let Some(n) = amount {
            self.type_amount(n);
        }
        self.request(
            json!({"op":"activate","revision":revision,"choice":format!("{revision}:{action}")}),
            true,
        );
        self.request(json!({"op":"settle"}), true)
    }
    /// Commits `action` in `space` as a player does on the map (#171, #169): a click
    /// on the space opens its popover, a click on the row chooses it when another row
    /// is chosen, and the popover's one button commits it. An open tag over the map, or
    /// another space's popover, is closed first with Escape, and a pointer resting on
    /// a step moves to the panel's commit, so no step's tag covers the space. Returns
    /// the reply of the last settle.
    fn pick(&mut self, space: &str, action: &str) -> Value {
        let view = self.table();
        let revision = view["observation"]["revision"].as_u64().unwrap();
        let other =
            view["table"]["popover"].is_object() && view["table"]["popover"]["space"] != space;
        if !view["table"]["briefing"].is_null() || other {
            self.request(json!({"op":"key","revision":revision,"key":"Escape"}), true);
            self.request(json!({"op":"settle"}), true);
        }
        if !self.table()["table"]["briefing"].is_null() {
            // Assault's panel is the action-choice panel, whose commit has its name.
            self.point(if view["observation"]["executing"] == "Government" {
                "choice-commit"
            } else {
                "execution-commit"
            });
        }
        let view = self.table();
        assert!(
            view["table"]["briefing"].is_null(),
            "{}",
            view["table"]["briefing"]
        );
        if view["table"]["popover"]["space"] != space {
            self.activate(&format!("space:{space}"), revision);
        }
        let id = format!("{revision}:{action}");
        let row = |view: &Value| -> Value {
            view["table"]["popover"]["card"]["rows"]
                .as_array()
                .unwrap_or_else(|| panic!("no popover on {space}: {}", view["table"]))
                .iter()
                .find(|r| r["choice"] == id.as_str())
                .unwrap_or_else(|| panic!("{space}'s popover lists no {id}: {}", view["table"]))
                .clone()
        };
        if row(&self.table())["chosen"] != true {
            self.activate(&format!("popover:row:{action}"), revision);
        }
        let chosen = row(&self.table());
        assert_eq!(chosen["chosen"], true, "{chosen}");
        assert!(chosen["button"].is_string(), "{chosen}");
        // The commit's settle waits for the hover dwell where the card was.
        let committed = self.activate("popover:commit", revision);
        assert_eq!(
            committed["observation"]["revision"].as_u64().unwrap(),
            revision + 1,
            "{action} committed by {space}'s popover"
        );
        committed
    }
    /// Rests the pointer on a step's row during Terror and returns the tag it opens
    /// (EX-A, #84): its title, each entry with its remedy chips, and its rules line.
    fn tag(&mut self, step: &str, capture: &str) -> String {
        self.point(&format!("step:{step}"));
        let view = self.table();
        let shown = &view["table"]["briefing"];
        assert_eq!(shown["option"], step, "{}", view["table"]);
        self.capture(capture);
        tag_text(shown)
    }
    /// Pins a step that cannot be taken now and presses the disabled commit; returns
    /// the refusal it reports. Nothing is submitted.
    fn refuse(&mut self, step: &str) -> String {
        let view = self.table();
        let revision = view["observation"]["revision"].as_u64().unwrap();
        if view["table"]["choice"]["pinned"] != step {
            self.activate(&format!("step:{step}"), revision);
        }
        self.activate("execution-commit", revision);
        let view = self.table();
        let notice = view["table"]["notice"].as_str().unwrap().to_owned();
        // #174: a refusal is drawn on the notice slip, word for word.
        assert_eq!(view["table"]["slip"]["kind"], "refusal");
        assert_eq!(view["table"]["slip"]["text"], notice.as_str());
        notice
    }
    /// Types an amount into the transfer modal's field: clears it, then the digits.
    fn type_amount(&mut self, digits: &str) {
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        for _ in 0..2 {
            self.request(
                json!({"op":"key","key":"Backspace","revision":revision}),
                true,
            );
        }
        for digit in digits.chars() {
            self.request(
                json!({"op":"key","key":digit.to_string(),"revision":revision}),
                true,
            );
        }
        self.request(json!({"op":"settle"}), true);
        assert_eq!(
            self.table()["table"]["transfer"]["state"]["entry"],
            digits,
            "typed amount"
        );
    }
    /// Removes `n` of a 26July group through removal mode's real route (#73): a click
    /// on the piece opens its popover, the stepper sets the quantity and Remove
    /// commits the authority's choice for that quantity. `group` is `space:group` as
    /// removal ids name it.
    fn remove(&mut self, group: &str, n: u8) {
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        // As a player would: rest on the piece, then click it.
        self.point(&format!("piece:{}", piece(group)));
        self.activate(&format!("piece:{}", piece(group)), revision);
        for _ in 1..n {
            self.activate("popover:quantity:plus", revision);
        }
        let popover = self.table()["table"]["popover"].clone();
        assert_eq!(popover["piece"], group, "{popover}");
        assert_eq!(
            popover["card"]["rows"][0]["choice"],
            format!("{revision}:remove:{group}:{n}"),
            "{popover}"
        );
        // The commit's settle waits for the hover dwell where the card was.
        let committed = self.activate("popover:commit", revision);
        assert_eq!(
            committed["observation"]["revision"].as_u64().unwrap(),
            revision + 1
        );
    }
    /// Rolls the opened Kidnap, lets the die land, and closes it with Continue so the
    /// panel offers the Terror choices again (#74).
    fn roll(&mut self) {
        self.choose("kidnap:roll");
        let revision = self.table()["observation"]["revision"].as_u64().unwrap();
        self.activate("kidnap-die:continue", revision);
    }
    fn capture(&mut self, name: &str) {
        self.request(
            json!({"op":"capture","path":self.root.join(format!("{name}.png"))}),
            true,
        );
    }
    /// Step the seat's clock `steps` steps of 16,666,667 ns with no input. The reply
    /// takes every step asked for and leaves the table settled.
    fn advance(&mut self, steps: u32) -> Value {
        let advanced = self.request(json!({"op":"advance","steps":steps}), true);
        assert_eq!(advanced["steps"], steps, "{advanced}");
        assert_eq!(
            advanced["table"]["settled"], true,
            "advancing never holds the table: {advanced}"
        );
        advanced
    }
    #[track_caller]
    fn finish_session_with<T>(
        &mut self,
        exit_kind: &str,
        timeout: std::time::Duration,
        software_vulkan: bool,
        adapter_log: Option<&Path>,
        trigger: impl FnOnce(&mut Self) -> ExitOutcome<T>,
    ) -> T {
        let session_number = self
            .session
            .live
            .as_ref()
            .unwrap_or_else(|| panic!("no live session to finish ({exit_kind})"))
            .number;
        let session_label = format!("session {session_number} ({exit_kind})");
        let runtime = self.runtime_log();
        // Hold the original open log and arm the close watch before triggering exit.
        let close = {
            let live = self.session.live.as_ref().unwrap();
            arm_close_watch(&runtime, &live.log, &session_label)
        };
        let value = match trigger(self) {
            ExitOutcome::StillLive(value) => return value,
            ExitOutcome::Exited(value) => value,
        };
        self.settled = None;
        if let Some(live) = self.session.live.as_mut() {
            live.exited = true;
        }
        let retained = self.root.join(format!(
            "{:03}-s{:02}-quit-runtime.log",
            self.step, session_number
        ));
        self.step += 1;
        wait_for_close_write(&close, &session_label, &retained, timeout);
        let bytes = {
            let live = self.session.live.as_mut().unwrap();
            read_complete_log(&mut live.log, &session_label)
        };
        write_distinct_log(&retained, &bytes, &session_label);
        self.session.live = None;
        let log = String::from_utf8_lossy(&bytes);
        record_app_adapter_to(&log, adapter_log).unwrap();
        check_retained_log(&session_label, &retained, &log, software_vulkan);
        value
    }

    #[track_caller]
    fn finish_session<T>(
        &mut self,
        exit_kind: &str,
        trigger: impl FnOnce(&mut Self) -> ExitOutcome<T>,
    ) -> T {
        let software_vulkan =
            std::env::var_os("CUBA_NATIVE_SOFTWARE_VULKAN").is_some_and(|value| value == "1");
        let adapter_log = std::env::var_os("CUBA_NATIVE_APP_ADAPTER_LOG").map(PathBuf::from);
        self.finish_session_with(
            exit_kind,
            std::time::Duration::from_secs(30),
            software_vulkan,
            adapter_log.as_deref(),
            trigger,
        )
    }

    #[track_caller]
    fn quit_by_request(&mut self, exit_kind: &str, request: Value) -> Value {
        self.finish_session(exit_kind, |app| {
            let reply = app.request(request, true);
            if reply["status"] == "exited" {
                ExitOutcome::Exited(reply)
            } else {
                ExitOutcome::StillLive(reply)
            }
        })
    }

    #[track_caller]
    fn quit(&mut self) {
        self.finish_session("quit", |app| {
            app.request(json!({"op":"quit"}), true);
            ExitOutcome::Exited(())
        });
    }
}
/// A step of the EX-A execution panel, which commits only after its row is pinned.
fn is_step(action: &str) -> bool {
    matches!(
        action,
        "kidnap" | "transfer" | "remove" | "end-terror" | "back-to-choice"
    )
}
/// A shown tag's words: title, entries (with their chips) and rules line.
fn tag_text(shown: &Value) -> String {
    let mut words = vec![shown["title"].as_str().unwrap_or_default().to_owned()];
    for entry in shown["entries"].as_array().into_iter().flatten() {
        let chips = entry["chips"]
            .as_array()
            .map(|c| {
                c.iter()
                    .map(|c| c.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(" · ")
            })
            .unwrap_or_default();
        // A result list (spec #353) gives its items, each as the authority words it.
        let items = entry["items"]
            .as_array()
            .map(|i| {
                i.iter()
                    .map(|i| i.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .unwrap_or_default();
        words.push(format!(
            "{}: {}{}{}",
            entry["label"].as_str().unwrap(),
            entry["text"].as_str().unwrap().replace('\n', " "),
            items,
            chips
        ));
    }
    words.push(shown["rules"].as_str().unwrap_or_default().to_owned());
    words.join(" | ")
}
/// The seat's name for a 26July group's piece: `santiago:underground` is the piece
/// `santiago M26 Guerrilla Underground`.
fn piece(group: &str) -> String {
    let (space, group) = group.split_once(':').unwrap();
    let kind = match group {
        "base" => "Base Ordinary",
        "active" => "Guerrilla Active",
        _ => "Guerrilla Underground",
    };
    format!("{space} M26 {kind}")
}
impl Drop for Native {
    fn drop(&mut self) {
        let mut live = self.session.live.take();
        let still_needs_quit = live.as_ref().is_some_and(|session| !session.exited);
        if still_needs_quit {
            let _ = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
                .args(["seat", self.socket.to_str().unwrap(), "{\"op\":\"quit\"}"])
                .output();
        }
        // The log in the socket directory (or held descriptor) can explain a failed seat request.
        if std::thread::panicking() {
            if let Ok(report) =
                self.retain_failure_report_from(live.as_mut().map(|session| &mut session.log))
            {
                eprintln!("{report}");
            }
            return;
        }
        if let Some(mut session) = live {
            let _ = self.retain_failure_report_from(Some(&mut session.log));
            panic!(
                "native test returned with session {} still live (exited={}); finish every launched session explicitly before returning",
                session.number, session.exited
            );
        }
    }
}

/// A native app together with the directory its seat socket lies in, for a helper that
/// makes both. The app is the first field, so it is dropped first and its `quit` still
/// reaches the socket: an app that is never told to quit keeps the heavy lock its test
/// inherited (docs/agents/parallel-work.md).
struct NativeRun {
    app: Native,
    _socket: tempfile::TempDir,
}
impl std::ops::Deref for NativeRun {
    type Target = Native;
    fn deref(&self) -> &Native {
        &self.app
    }
}
impl std::ops::DerefMut for NativeRun {
    fn deref_mut(&mut self) -> &mut Native {
        &mut self.app
    }
}

/// Prepare a native test's lead-up through the same checked save path as play.
fn submit_setup(session: &mut cuba_libre_unfolded::save::Session, actions: &[&str]) {
    for action in actions {
        let view = session.observe();
        let choice = view
            .choices
            .iter()
            .find(|choice| choice.action() == *action)
            .unwrap_or_else(|| {
                panic!(
                    "Setup action {action} is missing at revision {}",
                    view.revision
                )
            });
        session
            .submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained aspect-ratio captures"]
fn native_responsive_layout_uses_width_and_preserves_picks() {
    let cards: PathBuf = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-16".into());
    std::fs::create_dir_all(&evidence).unwrap();
    for (width, height) in [(1920, 1280), (1920, 1080), (2520, 1080)] {
        let root = tempfile::Builder::new()
            .prefix(&format!("layout-{width}x{height}-"))
            .tempdir_in(&evidence)
            .unwrap()
            .keep()
            .canonicalize()
            .unwrap();
        let socket_dir = tempfile::tempdir().unwrap();
        let mut app = Native {
            cards: cards.clone(),
            socket: socket_dir.path().join("seat.sock"),
            save: root.join("task.json"),
            root,
            step: 0,
            session: Default::default(),
            settled: None,
        };
        eprintln!("Responsive native evidence: {}", app.root.display());
        app.launch_size(&format!("{width}x{height}"));
        let before = app.observe();
        let saved = std::fs::read(&app.save).unwrap();
        let revision = before["observation"]["revision"].as_u64().unwrap();
        assert_eq!(
            before["table"]["viewport"],
            json!([width as f64, height as f64])
        );
        let scale = height as f64 / 1280.;
        assert_counts_fit_roundels(&before);
        // The map fills the window (#142).
        assert_eq!(
            before["table"]["map_viewport"],
            json!([0., 0., width as f64, height as f64])
        );
        let controls = before["table"]["controls"].as_array().unwrap();
        assert!(
            !controls
                .iter()
                .any(|c| matches!(c["name"].as_str(), Some("cancel" | "close")))
        );
        assert!(before["table"].get("inspected").is_none());
        assert!(before["table"].get("details").is_none());
        // #174: Save · quit, 152×42 and 40 from the right and bottom edges, so its
        // middle is 116 from the right and 61 from the bottom.
        let quit = controls.iter().find(|c| c["name"] == "quit").unwrap();
        assert!(
            (quit["position"][0].as_f64().unwrap() - (width as f64 - 116. * scale)).abs() <= 1.
        );
        assert!(
            (quit["position"][1].as_f64().unwrap() - (height as f64 - 61. * scale)).abs() <= 1.
        );
        let centers: Vec<_> = controls
            .iter()
            .filter(|c| c["name"].as_str().unwrap().starts_with("standing:"))
            .map(|c| c["position"][0].as_f64().unwrap())
            .collect();
        assert_eq!(centers.len(), 4);
        assert!((centers.iter().sum::<f64>() / 4. - width as f64 / 2.).abs() <= 1.);
        app.capture("home");
        let surfaces = before["table"]["surfaces"].as_array().unwrap();
        for space in before["observation"]["spaces"].as_array().unwrap() {
            let rows: Vec<_> = surfaces
                .iter()
                .filter(|s| s["space"] == space["id"])
                .collect();
            assert!(!rows.is_empty(), "loaded GLB must contain {}", space["id"]);
            let province = matches!(
                space["terrain"].as_str(),
                Some("Forest" | "Grassland" | "Mountain")
            );
            assert_eq!(
                rows.iter()
                    .any(|s| s["textured"] == true && s["uv"] == true),
                province,
                "province terrain must use authored texture on the loaded mesh: {}",
                space["id"]
            );
            if province {
                let expected = format!(
                    "Engraved_Atlas_{}",
                    space["terrain"].as_str().unwrap().to_lowercase()
                );
                assert!(
                    rows.iter()
                        .any(|s| s["textured"] == true && s["material"] == expected),
                    "loaded surface must match the space's actual terrain: {}",
                    space["id"]
                );
            }
        }
        for space in before["observation"]["spaces"].as_array().unwrap() {
            let id = space["id"].as_str().unwrap();
            app.activate(&format!("space:{id}"), revision);
            let shown = app.point(&format!("space:{id}"));
            if space["terrain"] != "EconomicCenter" {
                assert_eq!(shown["table"]["status"]["space"], id);
            }
            assert_eq!(shown["observation"], before["observation"]);
        }
        for prefix in ["piece:havana", "count:havana"] {
            let target = controls
                .iter()
                .filter_map(|c| c["name"].as_str())
                .find(|name| name.starts_with(prefix))
                .unwrap();
            assert_eq!(app.point(target)["table"]["status"]["space"], "havana");
        }
        app.capture("region-hover");
        app.point("standing:0");
        app.capture("victory-hover");
        // The card tag opens inside every window and leaves both cards visible (#139).
        app.activate("card:current", revision);
        let tag = app.table();
        assert_card_tag_placed(&tag, "card:current");
        assert!(tag["table"]["status"].is_null());
        app.capture("card-tag");
        close_card_tag(&mut app);
        app.capture("after-card-tag");
        let before_pixels = image::open(app.root.join("home.png")).unwrap().to_rgb8();
        let after_pixels = image::open(app.root.join("after-card-tag.png"))
            .unwrap()
            .to_rgb8();
        // The piles are drawn by the tray's own camera, under the interface: closing
        // the tag, which redraws the interface, leaves the current card as it was.
        let face = rect_of(&tag["table"]["piles"]["piles"][0]["face"]);
        for (fx, fy) in [(0.25, 0.25), (0.5, 0.5), (0.75, 0.4)] {
            let at = (
                (face[0] + (face[2] - face[0]) * fx) as u32,
                (face[1] + (face[3] - face[1]) * fy) as u32,
            );
            let pixel = after_pixels.get_pixel(at.0, at.1);
            assert_eq!(
                pixel,
                before_pixels.get_pixel(at.0, at.1),
                "the current card changed at {at:?} after the interface was redrawn"
            );
            assert!(
                pixel
                    .0
                    .iter()
                    .zip([216u8, 231, 227])
                    .any(|(c, s)| c.abs_diff(s) > 12),
                "the sea shows at {at:?}, where the current card lies"
            );
        }
        assert_eq!(app.table()["observation"], before["observation"]);
        assert_eq!(std::fs::read(&app.save).unwrap(), saved);
        app.quit();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_victory_emblems_disclose_live_margins_without_inspection() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-16".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("victory-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Victory native evidence: {}", app.root.display());
    app.launch();
    let initial = app.observe();
    let margins = initial["table"]["standings"].as_array().unwrap();
    for (faction, expected) in [
        ("Government", "-2"),
        ("M26", "-8"),
        ("Directorio", "-8"),
        ("Syndicate", "-15"),
    ] {
        assert!(
            margins
                .iter()
                .any(|s| s["faction"] == faction && s["text"] == expected),
            "only signed margins belong under emblems: {margins:?}"
        );
    }
    app.capture("open-emblems");
    app.activate("space:havana", 0);
    let picked = app.table()["observation"].clone();
    for (index, faction) in ["Government", "M26", "Directorio", "Syndicate"]
        .into_iter()
        .enumerate()
    {
        for target in [format!("standing:{index}"), format!("margin:{index}")] {
            let pointed = app.request(json!({"op":"point","revision":0,"component":target}), true);
            if index > 0 || target.starts_with("margin:") {
                assert_eq!(
                    pointed["table"]["victory"]["faction"], faction,
                    "open tags must switch without another dwell"
                );
            } else {
                assert!(
                    pointed["table"]["victory"].is_null(),
                    "the first disclosure must wait for its dwell"
                );
            }
            let shown = app.request(json!({"op":"settle"}), true);
            assert_eq!(shown["observation"], picked);
            assert_eq!(shown["table"]["victory"]["faction"], faction);
            assert_eq!(shown["table"]["victory_count"], 1);
            assert_eq!(
                shown["table"]["victory"]["title"],
                if faction == "M26" { "26July" } else { faction }
            );
            assert_victory_geometry(&shown);
            assert_eq!(
                shown["table"]["victory"]["formula"],
                [
                    "16 Support − 18 = -2",
                    "6 Opposition + 1 Base − 15 = -8",
                    "1 Controlled pop. + 0 Bases − 9 = -8",
                    "Lower of -4 and -15 = -15"
                ][index]
            );
            assert_eq!(
                shown["table"]["victory"]["rows"].as_array().unwrap().len(),
                [4, 5, 1, 3][index]
            );
            if index == 0 {
                assert_eq!(
                    shown["table"]["victory"]["conditions"],
                    json!([
                        "Support >18 · not met",
                        "All Cities Active Support · 1/3 · not met",
                        "Still needed: Camagüey City",
                        "Still needed: Santiago de Cuba"
                    ])
                );
            }
            assert!(shown["table"]["status"].is_null());
            app.activate(&target, 0);
            assert_eq!(app.table()["observation"], picked);
        }
        app.capture(&format!("victory-{index}"));
    }
    // One tag at a time: the card tag replaces the victory tag (#139).
    assert!(app.point("card:current")["table"]["victory"].is_null());
    app.point("standing:0");
    app.activate("card:current", 0);
    let reading = app.table();
    assert!(reading["table"]["victory"].is_null());
    assert_eq!(reading["table"]["card"]["shown"]["card"], "card:current");
    // The standings stay shown while a card is read.
    assert_eq!(reading["table"]["standings"].as_array().unwrap().len(), 4);
    app.capture("card-tag-with-score-panels");
    close_card_tag(&mut app);
    // Real authorized transfers and Terror grow the contribution list and
    // update both factions' margins without reopening a stale disclosure.
    for action in [
        "terror",
        "transfer",
        "ask:3:2",
        "authorize:2",
        "terror:santiago",
        "terror:oriente",
    ] {
        app.choose(action);
    }
    let m26 = app.point("standing:1");
    assert_eq!(
        m26["table"]["victory"]["formula"],
        "9 Opposition + 1 Base − 15 = -5"
    );
    assert!(
        m26["table"]["victory"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r[0] == "Santiago de Cuba" && r[1] == "1 × 1 = 1")
    );
    assert_victory_geometry(&m26);
    app.capture("largest-live-opposition-breakdown");
    let syndicate = app.point("margin:3");
    assert_eq!(
        syndicate["table"]["victory"]["formula"],
        "Lower of -4 and -17 = -17"
    );
    app.choose("remove");
    app.remove("sierra-maestra:base", 1);
    app.choose("done-removal");
    let removed = app.point("standing:1");
    assert_eq!(
        removed["table"]["victory"]["formula"],
        "9 Opposition + 0 Bases − 15 = -6"
    );
    // The returned Base is counted on the Available Forces ledger (R 1.4.1: 3 become
    // 4), not in the tag, which has no Available footer since #161.
    assert!(
        available_forces::ledger(&removed).contains(&("M26".into(), "Base".into(), 4)),
        "{:?}",
        available_forces::ledger(&removed)
    );
    assert_eq!(available_forces::drawn_count(&removed, "26july-base"), "4");
    assert!(removed["table"]["victory"].get("footer").is_none());
    assert_victory_geometry(&removed);
    app.capture("removal-updates-victory-and-supply");
    app.quit();
}

fn assert_victory_geometry(view: &Value) {
    let rect = |v: &Value| -> [f64; 4] { std::array::from_fn(|i| v[i].as_f64().unwrap()) };
    let tag = rect(&view["table"]["victory"]["bounds"]);
    assert!(tag[0] >= 0. && tag[1] >= 112. && tag[2] <= 1920. && tag[3] <= 960.);
    let mut texts = view["table"]["victory_text"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| rect(&t["bounds"]))
        .collect::<Vec<_>>();
    assert!(texts.len() >= 7);
    texts.sort_by(|a, b| a[1].total_cmp(&b[1]));
    for text in &texts {
        assert!(
            text[0] >= tag[0] && text[1] >= tag[1] && text[2] <= tag[2] && text[3] <= tag[3],
            "text outside victory tag: {view}"
        );
    }
    for (index, a) in texts.iter().enumerate() {
        for b in &texts[index + 1..] {
            assert!(
                a[2] <= b[0] || a[0] >= b[2] || a[3] <= b[1] || a[1] >= b[3],
                "victory text overlaps: {view}"
            );
        }
    }
    // #161: the tag closes up below its conditions. The lowest drawn line is the
    // last condition, with no footer under it, and the plate's foot is that line's
    // 27-pixel pitch and the 32 margin below its top (VICTORY.md), in window pixels.
    let s = (view["table"]["viewport"][0].as_f64().unwrap() / 1920.)
        .min(view["table"]["viewport"][1].as_f64().unwrap() / 1280.);
    let conditions = view["table"]["victory"]["conditions"].as_array().unwrap();
    let drawn = |line: &Value| {
        view["table"]["victory_text"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["text"] == *line)
            .map(|t| rect(&t["bounds"]))
            .unwrap_or_else(|| panic!("no drawn condition {line}: {view}"))
    };
    let last = drawn(conditions.last().unwrap());
    assert_eq!(
        texts.last(),
        Some(&last),
        "a line below the conditions: {view}"
    );
    if let [.., before, _] = conditions.as_slice() {
        assert!(
            (last[1] - drawn(before)[1] - 27. * s).abs() <= 1.,
            "condition pitch: {view}"
        );
    }
    assert!(
        (tag[3] - last[1] - (27. + 32.) * s).abs() <= 1.,
        "the plate's foot {} against the last condition's top {}: {view}",
        tag[3],
        last[1]
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_own_removal_restart_obligation_and_all_pieces_finish() {
    let cards: PathBuf = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-15".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("removal-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Removal native evidence: {}", app.root.display());
    app.launch();
    app.choose("terror");
    app.capture("before-removal");
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(action);
    }
    // Removal mode is saved before it is shown, and a restart resumes it.
    app.choose("remove");
    app.capture("removal-mode");
    let mode = app.table();
    assert_eq!(mode["observation"]["map_piece_count"], 29);
    assert_eq!(mode["observation"]["removal"], "Selecting");
    std::fs::copy(&app.save, app.root.join("removal-mode-valid.json")).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], mode["observation"]);
    // Done with nothing removed removes nothing.
    app.choose("done-removal");
    assert_eq!(app.table()["observation"]["map_piece_count"], 29);
    app.choose("remove");
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.remove("santiago:underground", 1);
    let removed = app.table();
    assert_eq!(removed["observation"]["map_piece_count"], 28);
    assert_eq!(removed["observation"]["removal"], "Selecting");
    assert!(
        removed["table"]["notice"]
            .as_str()
            .unwrap()
            .contains("Available")
    );
    app.capture("pre-kidnap-removal");
    // The same removal at the stale revision is refused and changes nothing.
    app.request(
        json!({"op":"activate","revision":revision,"component":"popover:commit"}),
        false,
    );
    assert_eq!(app.observe()["observation"], removed["observation"]);
    std::fs::copy(&app.save, app.root.join("removed-valid.json")).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], removed["observation"]);
    app.choose("done-removal");
    // A real giver funds the remaining Guerrilla after Kidnap was defeated.
    for action in [
        "transfer",
        "ask:2:1",
        "authorize:1",
        "terror:santiago",
        "remove",
    ] {
        app.choose(action);
    }
    app.remove("santiago:active", 1);
    app.remove("sierra-maestra:base", 1);
    app.choose("done-removal");
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate("standing:1", rev);
    app.capture("base-and-active-removed");
    assert_eq!(app.table()["observation"]["standings"][1]["score"], 7);
    app.choose("remove");
    app.remove("oriente:underground", 1);
    app.choose("done-removal");
    app.choose("end-terror");
    app.capture("all-pieces-after-terror-finished");
    assert_eq!(app.table()["observation"]["map_piece_count"], 25);
    app.quit();

    // A fresh path removes everything and still finishes: Santiago's two Guerrillas go
    // in one decision, Oriente's stays for the Terror space ending needs (R 2.3.4, 3.1,
    // 4.1; developer clarification, #563) and returns after Oriente's Terror.
    app.save = app.root.join("all-removed.json");
    app.launch();
    for action in ["terror", "transfer", "ask:3:1", "authorize:1", "remove"] {
        app.choose(action);
    }
    app.remove("sierra-maestra:base", 1);
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate("standing:1", rev);
    assert_eq!(app.table()["observation"]["standings"][1]["score"], 6);
    app.capture("base-removed-standing-six");
    app.remove("santiago:underground", 2);
    app.capture("oriente-guerrilla-kept-for-terror");
    app.choose("done-removal");
    app.choose("terror:oriente");
    app.choose("remove");
    app.remove("oriente:active", 1);
    app.choose("done-removal");
    app.choose("end-terror");
    let all = app.table();
    assert_eq!(all["observation"]["map_piece_count"], 25);
    assert_eq!(all["observation"]["available_piece_count"], 61);
    // 6 after the Base, + 2 for Oriente's Passive → Active Opposition (R 3.3.4).
    assert_eq!(all["observation"]["standings"][1]["score"], 8);
    assert_eq!(all["observation"]["resources"], json!([6, 0, 5, 14]));
    app.capture("all-removed-after-oriente-finished");
    app.quit();

    app.save = app.root.join("owed.json");
    app.launch();
    app.choose("terror");
    app.choose("kidnap");
    app.roll();
    app.choose("remove");
    app.remove("santiago:underground", 1);
    // The last Santiago Underground Guerrilla is protected: a click on it opens
    // nothing and changes nothing.
    let owed = app.table();
    let saved = std::fs::read(&app.save).unwrap();
    let rev = owed["observation"]["revision"].as_u64().unwrap();
    app.activate(&format!("piece:{}", piece("santiago:underground")), rev);
    assert_eq!(app.table()["observation"], owed["observation"]);
    assert_eq!(app.table()["table"]["popover"], Value::Null);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture("owed-removal-protected");
    std::fs::copy(&app.save, app.root.join("owed-valid.json")).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], owed["observation"]);
    app.remove("sierra-maestra:base", 1);
    app.remove("oriente:underground", 1);
    app.choose("done-removal");
    app.choose("terror:santiago");
    app.choose("remove");
    app.remove("santiago:active", 1);
    app.choose("done-removal");
    let v = app.table();
    assert_eq!(v["observation"]["map_piece_count"], 25);
    assert_eq!(v["observation"]["standings"][1]["score"], 7);
    let amount = v["observation"]["resources"][1].as_u64().unwrap();
    app.choose("transfer");
    app.choose(&format!("give:2:{amount}"));
    app.choose("end-terror");
    assert_eq!(app.table()["observation"]["resources"][1], 0);
    assert!(
        app.table()["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .contains(&json!("Event"))
    );
    app.capture("owed-fulfilled-all-removed-finished");
    app.quit();

    app.save = app.root.join("split.json");
    app.launch();
    app.choose("terror");
    for action in [
        "transfer",
        "ask:2:2",
        "authorize:2",
        "terror:santiago",
        "terror:oriente",
        "remove",
    ] {
        app.choose(action);
    }
    app.capture("split-active-underground-removal");
    app.remove("santiago:active", 1);
    let split = app.table();
    assert_eq!(
        split["observation"]["spaces"][2]["pieces"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["state"],
        "Underground"
    );
    app.capture("active-removed-underground-remains");
    app.remove("santiago:underground", 1);
    app.remove("oriente:active", 1);
    app.remove("sierra-maestra:base", 1);
    app.choose("done-removal");
    app.choose("end-terror");
    assert_eq!(app.table()["observation"]["standings"][1]["score"], 9);
    assert_eq!(app.table()["observation"]["map_piece_count"], 25);
    app.capture("both-terrors-remain-after-all-removal");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_kidnap_owed_terror_restart_and_next_permissions() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-14".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("terror-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Terror native evidence: {}", app.root.display());
    app.launch();
    app.choose("terror");
    app.capture("before-roll");
    app.choose("kidnap");
    app.roll();
    let rolled = app.table();
    assert_eq!(rolled["observation"]["owed_terror"], "santiago");
    assert!(
        rolled["table"]["notice"]
            .as_str()
            .unwrap()
            .contains("rolled")
    );
    app.capture("rolled-owed");
    let saved_roll = std::fs::read(&app.save).unwrap();
    std::fs::write(app.root.join("rolled-valid.json"), &saved_roll).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], rolled["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved_roll);
    // The restart shows the landed die again (#74); Continue saves nothing.
    let rev = rolled["observation"]["revision"].as_u64().unwrap();
    assert_eq!(app.observe()["table"]["die"]["landed"], true);
    app.activate("kidnap-die:continue", rev);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved_roll);
    app.request(
        json!({"op":"activate","revision":1,"choice":"1:kidnap"}),
        false,
    );
    assert_eq!(app.observe()["observation"], rolled["observation"]);
    let refusal = app.refuse("end-terror");
    assert!(refusal.contains("owed"), "{refusal}");
    assert_eq!(std::fs::read(&app.save).unwrap(), saved_roll);
    // Reading a card changes nothing (#139).
    app.activate("card:preview", rev);
    close_card_tag(&mut app);
    assert_eq!(app.table()["observation"], rolled["observation"]);
    app.choose("terror:santiago");
    let after = app.table();
    assert_eq!(after["observation"]["standings"][1]["score"], 8);
    assert_eq!(after["observation"]["owed_terror"], Value::Null);
    assert!(
        after["table"]["standings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["visible"] == true)
    );
    app.activate("space:santiago", 4);
    app.capture("santiago-after-terror");
    std::fs::copy(&app.save, app.root.join("terror-valid.json")).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], after["observation"]);
    app.request(
        json!({"op":"activate","revision":3,"choice":"3:terror:santiago"}),
        false,
    );
    assert_eq!(app.observe()["observation"], after["observation"]);
    app.activate("standing:1", 4);
    app.capture("santiago-standing");
    // A real Syndicate Resource transfer restores Oriente even if the real roll was 1.
    app.choose("transfer");
    app.choose("ask:3:1");
    app.choose("authorize:1");
    app.capture("donated-continuation");
    app.choose("terror:oriente");
    let both = app.table();
    assert_eq!(both["observation"]["standings"][1]["score"], 10);
    app.capture("both-terrors");
    app.choose("end-terror");
    let finished = app.table();
    assert_eq!(
        finished["observation"]["next"]["options"],
        json!(["Pass", "Limited Operation", "Event"])
    );
    assert_eq!(
        finished["observation"]["eligible"],
        json!([true, true, true, true])
    );
    app.capture("kidnap-finished");
    app.quit();
}

/// #63: Kidnap opened, cancelled, opened again, restarted while open, then rolled,
/// through the panel's real buttons. Opening and cancelling leave the saved match and
/// its randomness unchanged; the roll commits once and survives restart.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_kidnap_opens_cancels_and_rolls_through_the_panel() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-63".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("kidnap-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Kidnap native evidence: {}", app.root.display());
    let saved = |app: &Native| -> Value {
        serde_json::from_slice(&std::fs::read(&app.save).unwrap()).unwrap()
    };
    // Rests the pointer on a step's row and returns its tag (EX-A, #84).
    let card = |app: &mut Native, step: &str, capture: &str| -> String { app.tag(step, capture) };
    // The pinned tag's words, as the seat reports them.
    let panel = |view: &Value, needle: &str| -> bool {
        tag_text(&view["table"]["briefing"]).contains(needle)
    };
    let ids = |view: &Value| -> Vec<String> {
        view["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                c["id"]
                    .as_str()
                    .unwrap()
                    .split_once(':')
                    .unwrap()
                    .1
                    .to_owned()
            })
            .collect()
    };
    app.launch();
    app.choose("terror");
    let before = app.table();
    let random = saved(&app)["payload"]["position"]["random"].clone();
    assert!(random.is_u64(), "{random}");
    let stakes = card(&mut app, "kidnap", "kidnap-open-preview");
    for fact in [
        "TARGET: Government in Santiago de Cuba, which has 6 Resources",
        "POSSIBLE PROCEEDS: 1–6 Resources · guaranteed minimum 1",
        "accepted commitment policy",
        "card 17's Event",
        "Opening rolls nothing",
    ] {
        assert!(stakes.contains(fact), "{fact}: {stakes}");
    }

    // Open.
    app.choose("kidnap");
    let opened = app.table();
    assert_eq!(opened["observation"]["kidnap_open"], true);
    assert_eq!(opened["observation"]["kidnap"], Value::Null);
    assert_eq!(opened["observation"]["resources"], json!([6, 0, 5, 15]));
    assert_eq!(ids(&opened), ["kidnap:roll", "kidnap:cancel"]);
    assert!(
        opened["table"]["notice"]
            .as_str()
            .unwrap()
            .contains("nothing rolled")
    );
    // The roll's proceeds are an ON COMMIT item once Kidnap is open (spec #353).
    assert!(panel(&opened, "by the die, at least 1"), "{opened}");
    assert_eq!(saved(&app)["payload"]["position"]["random"], random);
    app.capture("kidnap-opened");
    // Opened, the Kidnap step holds the roll's stakes.
    assert_eq!(opened["table"]["choice"]["pinned"], "kidnap");
    let roll = card(&mut app, "kidnap", "kidnap-roll-preview");
    assert!(
        roll.contains("26July takes 1–6 Resources from Government by the die, at least 1"),
        "{roll}"
    );
    assert!(
        roll.contains("End Terror is refused until it resolves"),
        "{roll}"
    );

    // Cancel: nothing rolled, nothing changed, and going back is still offered.
    app.choose("kidnap:cancel");
    let cancelled = app.table();
    assert_eq!(cancelled["observation"]["kidnap_open"], false);
    assert_eq!(
        cancelled["observation"]["resources"],
        before["observation"]["resources"]
    );
    assert_eq!(
        cancelled["observation"]["spaces"],
        before["observation"]["spaces"]
    );
    assert!(ids(&cancelled).contains(&"back-to-choice".to_owned()));
    assert_eq!(saved(&app)["payload"]["position"]["random"], random);
    assert!(
        cancelled["table"]["notice"]
            .as_str()
            .unwrap()
            .contains("cancelled")
    );
    app.capture("kidnap-cancelled");

    // Open again and restart while open.
    app.choose("kidnap");
    let reopened = app.table();
    let open_bytes = std::fs::read(&app.save).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], reopened["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), open_bytes);
    app.capture("kidnap-open-after-restart");

    // Roll through its button.
    let revision = reopened["observation"]["revision"].as_u64().unwrap();
    app.roll();
    let rolled = app.table();
    let die = rolled["observation"]["kidnap"]["die"].as_u64().unwrap();
    assert!((1..=6).contains(&die));
    assert_eq!(rolled["observation"]["kidnap"]["proceeds"], die);
    assert_eq!(
        rolled["observation"]["resources"],
        json!([6 - die, die, 5, 15])
    );
    assert_eq!(rolled["observation"]["owed_terror"], "santiago");
    assert_ne!(saved(&app)["payload"]["position"]["random"], random);
    assert!(!ids(&rolled).contains(&"back-to-choice".to_owned()));
    assert!(
        rolled["table"]["notice"]
            .as_str()
            .unwrap()
            .contains(&format!("Kidnap rolled {die}"))
    );
    let pill = rolled["table"]["choice_parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["part"] == "step:kidnap-pill-label")
        .map(|p| p["text"].clone());
    assert_eq!(pill, Some(json!(format!("ROLLED {die}"))), "{rolled}");
    app.capture("kidnap-rolled");
    let rolled_bytes = std::fs::read(&app.save).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], rolled["observation"]);
    app.request(
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:kidnap:roll")}),
        false,
    );
    assert_eq!(app.observe()["observation"], rolled["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), rolled_bytes);
    app.capture("kidnap-rolled-after-restart");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_resource_transfers_enable_both_orders_without_or_with_late_kidnap() {
    let cards: PathBuf = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-14".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("donated-terror-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    eprintln!(
        "Terror after Resource transfers, native evidence: {}",
        root.display()
    );
    // The integration matrix crosses both orders with all four Kidnap timings.
    // Keep both live donor-funded finishes and exercise each map order once here.
    for (name, order, kidnap) in [
        ("no-santiago-first", ["santiago", "oriente"], false),
        ("late-oriente-first", ["oriente", "santiago"], true),
    ] {
        let directory = root.join(name);
        std::fs::create_dir_all(&directory).unwrap();
        let socket_dir = tempfile::tempdir().unwrap();
        let mut app = Native {
            cards: cards.clone(),
            socket: socket_dir.path().join("seat.sock"),
            save: directory.join("task.json"),
            root: directory,
            step: 0,
            session: Default::default(),
            settled: None,
        };
        app.launch();
        app.choose("terror");
        app.choose("transfer");
        app.choose("ask:2:2");
        let pending = app.table();
        assert_eq!(pending["observation"]["owner"], "Directorio");
        assert_eq!(pending["observation"]["resources"], json!([6, 0, 5, 15]));
        assert_eq!(
            pending["table"]["transfer"]["state"]["label"],
            "Directorio authorizes 2"
        );
        assert!(
            transfer_parts(&pending)
                .iter()
                .any(|part| { part["part"] == "title" && part["text"] == "DIRECTORIO DECIDES" })
        );
        app.capture("donor-authorization");
        app.choose("authorize:2");
        assert_eq!(
            app.table()["observation"]["resources"],
            json!([6, 2, 3, 15])
        );
        app.choose(&format!("terror:{}", order[0]));
        app.capture("first-terror");
        app.choose(&format!("terror:{}", order[1]));
        let both = app.table();
        assert_eq!(both["observation"]["resources"], json!([6, 0, 3, 15]));
        assert_eq!(both["observation"]["standings"][1]["score"], 10);
        app.capture("both-before-kidnap-or-finish");
        if kidnap {
            app.choose("kidnap");
            app.roll();
            let roll = app.table();
            let die = roll["observation"]["kidnap"]["die"].as_u64().unwrap();
            assert!((1..=6).contains(&die));
            let expected = [
                [5, 1, 3, 15],
                [4, 2, 3, 15],
                [3, 3, 3, 15],
                [2, 4, 3, 15],
                [1, 5, 3, 15],
                [0, 6, 3, 15],
            ][die as usize - 1];
            assert_eq!(roll["observation"]["resources"], json!(expected));
            assert_eq!(roll["observation"]["owed_terror"], Value::Null);
            app.capture("late-kidnap");
        }
        app.choose("end-terror");
        let finished = app.table();
        assert_eq!(
            finished["observation"]["next"]["options"]
                .as_array()
                .unwrap()
                .contains(&json!("Event")),
            kidnap
        );
        let standings = finished["table"]["standings"].as_array().unwrap();
        assert_eq!(standings.len(), 4);
        assert!(standings.iter().all(|s| s["visible"] == true));
        assert_eq!(standings[1]["faction"], "M26");
        assert_eq!(standings[1]["text"], "-5");
        app.capture("finished");
        app.quit();
    }
}
#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_controls_hover_camera_finish_and_process_restarts() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS to the accepted card directory")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-12"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("native-")
        .tempdir_in(&evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Native evidence: {}", app.root.display());
    // The app creates this save itself, as a player's first launch does.
    app.launch_as_is("1920x1280");
    let initial = app.observe();
    assert_eq!(initial["observation"]["resources"], json!([6, 0, 5, 15]));
    assert_eq!(initial["observation"]["revision"], 0);
    let original = std::fs::read(&app.save).unwrap();
    app.capture("initial");
    let mut water_frames = vec![
        initial["table"]["water_frame"]
            .as_u64()
            .expect("authored water admitted"),
    ];
    for (index, faction) in ["Government", "M26", "Directorio", "Syndicate"]
        .into_iter()
        .enumerate()
    {
        app.request(
            json!({"op":"point","revision":0,"component":format!("standing:{index}")}),
            true,
        );
        let settled = app.request(json!({"op":"settle"}), true);
        assert_eq!(settled["table"]["hover"], faction);
        water_frames.push(settled["table"]["water_frame"].as_u64().unwrap());
        app.capture(&format!("hover-{index}"));
    }
    // The seat's steps advance the same clock as desktop playback. The loop is
    // 24 frames at 6 a second, 240 steps; sample it every 2 steps for 250.
    for _ in 0..125 {
        let stepped = app.advance(2);
        water_frames.push(stepped["table"]["water_frame"].as_u64().unwrap());
    }
    assert!(water_frames.iter().all(|frame| *frame < 24));
    assert!(water_frames.windows(2).any(|frames| frames[1] > frames[0]));
    assert!(
        water_frames.windows(2).any(|frames| frames[1] < frames[0]),
        "authored loop must wrap: {water_frames:?}"
    );
    // Check rendered sea pixels too, not just the selected frame index. This
    // rectangle is open sea south-west of the island at home, below the eligibility
    // indicator (#70), and excludes UI details.
    let first = image::open(app.root.join("initial.png")).unwrap().to_rgb8();
    let later = image::open(app.root.join("hover-0.png")).unwrap().to_rgb8();
    let changed = (70..600)
        .flat_map(|x| (580..850).map(move |y| (x, y)))
        .filter(|&(x, y)| first.get_pixel(x, y) != later.get_pixel(x, y))
        .count();
    assert!(
        changed > 20,
        "water texture must visibly advance; changed pixels: {changed}"
    );
    app.activate("standing:0", 0);
    assert_eq!(app.table()["observation"]["revision"], 0);
    for id in [
        "havana",
        "camaguey-city",
        "santiago",
        "pinar-del-rio",
        "la-habana",
        "matanzas",
        "las-villas",
        "camaguey-province",
        "oriente",
        "sierra-maestra",
        "ec-pinar-la-habana",
        "ec-las-villas-camaguey",
        "ec-oriente-sierra",
    ] {
        app.activate(&format!("space:{id}"), 0);
        assert_eq!(app.table()["observation"]["revision"], 0);
    }
    app.capture("raised-ec-picking");
    // Rest the pointer on interface chrome, off the map.
    app.point("area:propaganda");
    let home = app.table()["table"]["camera"].clone();
    for _ in 0..24 {
        app.request(json!({"op":"key","key":"ArrowLeft","revision":0}), true);
        app.request(json!({"op":"key","key":"KeyA","revision":0}), true);
    }
    for _ in 0..8 {
        app.request(json!({"op":"key","key":"Equal","revision":0}), true);
    }
    assert_ne!(app.observe()["table"]["camera"], home);
    app.capture("camera-moved");
    let moved = image::open(app.root.join("camera-moved.png"))
        .unwrap()
        .to_rgb8();
    assert_eq!(
        image::imageops::crop_imm(&moved, 1380, 280, 500, 660).to_image(),
        image::imageops::crop_imm(&first, 1380, 280, 500, 660).to_image(),
        "projected count labels must stay beneath opaque decision chrome during pan/orbit/zoom"
    );
    app.request(json!({"op":"key","key":"Home","revision":0}), true);
    assert_eq!(app.observe()["table"]["camera"], home);
    // A pinned card tag leaves the standings shown (#139).
    app.activate("card:current", 0);
    let reading = app.table();
    assert_eq!(reading["table"]["standings"].as_array().unwrap().len(), 4);
    app.capture("card-tag");
    close_card_tag(&mut app);
    assert_eq!(
        std::fs::read(&app.save).unwrap(),
        original,
        "Disclosure, camera and cancellation must not write a match effect"
    );
    app.quit();
    app.launch();
    let resumed = app.observe();
    assert_eq!(resumed["observation"], initial["observation"]);
    app.capture("initial-restarted");
    app.choose("terror");
    // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
    for action in ["transfer", "ask:3:1", "authorize:1", "terror:oriente"] {
        app.choose(action);
    }
    // The record before Finish, which `.previous` keeps for recovery.
    let chosen = app.table();
    app.choose("end-terror");
    let finished = app.table();
    assert_eq!(finished["observation"]["revision"], 6);
    assert_eq!(finished["observation"]["resources"], json!([6, 0, 5, 14]));
    assert_eq!(finished["observation"]["owner"], "Directorio");
    assert_eq!(
        finished["observation"]["next"]["options"],
        json!(["Pass", "Limited Operation"])
    );
    app.capture("finished");
    let valid = std::fs::read(&app.save).unwrap();
    let stale = chosen["observation"]["revision"].as_u64().unwrap();
    app.request(
        json!({"op":"activate","revision":stale,"choice":format!("{stale}:end-terror")}),
        false,
    );
    assert_eq!(std::fs::read(&app.save).unwrap(), valid);
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], finished["observation"]);
    app.capture("finished-restarted");
    app.quit();
    // Missing required input must fail before touching an existing valid match.
    let missing = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
        .args([
            "--cards",
            Path::new("/definitely-missing-cuba-cards")
                .to_str()
                .unwrap(),
            "--save",
            app.save.to_str().unwrap(),
            "--agent-seat",
        ])
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert_eq!(std::fs::read(&app.save).unwrap(), valid);
    std::fs::write(app.root.join("missing-input.stderr"), missing.stderr).unwrap();
    let changed_cards = tempfile::tempdir().unwrap();
    for name in [
        "card-17.png",
        "card-18.png",
        "card-19.png",
        "card-20.png",
        "card-21.png",
        "card-22.png",
        "card-23.png",
        "cuba-libre-card-back.png",
    ] {
        std::fs::copy(app.cards.join(name), changed_cards.path().join(name)).unwrap();
    }
    let mut card = std::fs::read(changed_cards.path().join("card-17.png")).unwrap();
    card[100] ^= 1;
    std::fs::write(changed_cards.path().join("card-17.png"), card).unwrap();
    let changed_art = tempfile::tempdir().unwrap();
    for line in cuba_libre_unfolded::assets::MANIFEST
        .lines()
        .chain(cuba_libre_unfolded::assets::STATUS_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::VICTORY_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::MAIN_VIEW_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::TERRAIN_MANIFEST.lines())
    {
        let (_, path) = line.split_once("  ").unwrap();
        let relative = path.strip_prefix("art/atlas/").unwrap();
        let destination = changed_art.path().join(relative);
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::copy(path, destination).unwrap();
    }
    std::fs::write(changed_art.path().join("atlas-map.glb"), b"changed map").unwrap();
    for (name, cards, art) in [
        ("changed-card", changed_cards.path(), Path::new("art/atlas")),
        ("changed-art", app.cards.as_path(), changed_art.path()),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
            .args([
                "--cards",
                cards.to_str().unwrap(),
                "--art",
                art.to_str().unwrap(),
                "--save",
                app.save.to_str().unwrap(),
                "--agent-seat",
            ])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert_eq!(std::fs::read(&app.save).unwrap(), valid);
        std::fs::write(app.root.join(format!("{name}.stderr")), output.stderr).unwrap();
    }
    std::fs::copy(
        "art/atlas/atlas-map.glb",
        changed_art.path().join("atlas-map.glb"),
    )
    .unwrap();
    for asset in [
        "atlas-control-uncontrolled.png",
        "atlas-victory-icon-government.png",
        "atlas-victory-ui.png",
        "atlas-main-view-count-disc.png",
        "atlas-main-view.layout.json",
        "atlas-terrain-map.glb",
        "terrain-labels.json",
        "atlas-terrain-label-havana.png",
    ] {
        let status_path = changed_art.path().join(asset);
        for missing in [false, true] {
            if missing {
                std::fs::remove_file(&status_path).unwrap();
            } else {
                std::fs::write(&status_path, b"changed presentation").unwrap();
            }
            let refused = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
                .args([
                    "--cards",
                    app.cards.to_str().unwrap(),
                    "--art",
                    changed_art.path().to_str().unwrap(),
                    "--save",
                    app.save.to_str().unwrap(),
                    "--agent-seat",
                ])
                .output()
                .unwrap();
            assert!(!refused.status.success());
            assert!(String::from_utf8_lossy(&refused.stderr).contains(asset));
            assert_eq!(std::fs::read(&app.save).unwrap(), valid);
            std::fs::write(
                app.root.join(format!("{asset}-missing-{missing}.stderr")),
                refused.stderr,
            )
            .unwrap();
        }
        std::fs::copy(Path::new("art/atlas").join(asset), &status_path).unwrap();
    }
    let original_path = app.save.clone();
    let previous =
        std::fs::read(unfolded_record_replacement::previous_path(&original_path)).unwrap();
    std::fs::write(&original_path, b"interrupted record").unwrap();
    let refused = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
        .args([
            "--cards",
            app.cards.to_str().unwrap(),
            "--save",
            original_path.to_str().unwrap(),
            "--agent-seat",
        ])
        .output()
        .unwrap();
    assert!(!refused.status.success());
    std::fs::write(app.root.join("corrupt-main.stderr"), refused.stderr).unwrap();
    assert_eq!(
        std::fs::read(&original_path).unwrap(),
        b"interrupted record"
    );
    assert_eq!(
        std::fs::read(unfolded_record_replacement::previous_path(&original_path)).unwrap(),
        previous
    );
    app.save = app.root.join("recovered.json");
    let recovered = app.launch_recovered_seat(&original_path, None, false);
    std::fs::write(app.root.join("recovery-launch.jsonl"), recovered).unwrap();
    assert_eq!(app.observe()["observation"], chosen["observation"]);
    app.capture("explicit-recovery");
    app.quit();
    assert_eq!(
        std::fs::read(&original_path).unwrap(),
        b"interrupted record"
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained transfer captures"]
fn native_transfer_modal_gives_asks_and_waits_for_the_giver() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-13"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("transfers-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Transfer evidence: {}", app.root.display());
    app.launch();
    app.choose("terror");
    // #71: the TM-B transfer modal. Expected balances are worked from the prepared
    // position (Government 6, 26July 0, Directorio 5, Syndicate 15) and R 1.5.1.
    app.choose("transfer");
    let opened = app.table();
    let modal = |view: &Value| view["table"]["transfer"]["state"].clone();
    assert_eq!(modal(&opened)["shown"], true);
    assert_eq!(modal(&opened)["label"], "Choose a counterpart");
    app.capture("opened");
    // The standings stay visible above the scrim; the map and camera take no input.
    for standing in opened["table"]["standings"].as_array().unwrap() {
        assert_eq!(standing["visible"], true, "{standing}");
    }
    let revision = opened["observation"]["revision"].as_u64().unwrap();
    let camera = opened["table"]["camera"].clone();
    app.request(
        json!({"op":"point","revision":revision,"component":"space:santiago"}),
        false,
    );
    app.request(json!({"op":"key","key":"KeyW","revision":revision}), true);
    app.request(json!({"op":"settle"}), true);
    assert_eq!(app.table()["table"]["camera"], camera, "camera moved");
    // Ask Syndicate: the slider's track spans its 15; a click at its middle sets 8.
    app.activate("transfer:tab:syndicate", revision);
    app.activate("transfer:direction:ask", revision);
    app.activate("transfer:slider", revision);
    assert_eq!(modal(&app.table())["amount"], 8);
    app.activate("transfer:quick:2", revision);
    let asking = app.table();
    assert_eq!(modal(&asking)["label"], "Send request: 2 from Syndicate");
    assert_eq!(modal(&asking)["limit"], 15);
    app.capture("ask-syndicate");
    app.choose("ask:3:2");
    let deciding = app.table();
    assert_eq!(deciding["observation"]["owner"], "Syndicate");
    assert_eq!(deciding["observation"]["resources"], json!([6, 0, 5, 15]));
    assert_eq!(modal(&deciding)["entry"], "2", "prefilled with the request");
    assert_eq!(modal(&deciding)["label"], "Syndicate authorizes 2");
    app.capture("giver-decision");
    // Wait: the modal closes and the request stays pending. That it was set aside is
    // saved (#75), so a restart shows the request exactly as it was left.
    let pending = deciding["observation"].clone();
    let saved = std::fs::read(&app.save).unwrap();
    app.choose("wait");
    let waiting = app.table();
    assert_ne!(std::fs::read(&app.save).unwrap(), saved);
    assert_eq!(
        waiting["observation"]["transfer"]["Authorizing"]["waited"],
        true
    );
    assert_eq!(waiting["observation"]["resources"], pending["resources"]);
    assert_eq!(modal(&waiting)["shown"], false);
    assert_eq!(modal(&waiting)["pending"], true);
    app.capture("after-wait");
    // Each request reconnects; quitting and relaunching additionally crosses processes.
    app.quit();
    app.launch();
    let restarted = app.observe();
    assert_eq!(restarted["observation"], waiting["observation"]);
    assert_eq!(modal(&restarted)["shown"], false);
    assert_eq!(modal(&restarted)["pending"], true);
    app.capture("pending-restarted");
    // Open in the top band shows the giver's decision again, prefilled as asked.
    app.choose("reopen");
    let reopened = app.table();
    assert_eq!(modal(&reopened)["shown"], true);
    assert_eq!(modal(&reopened)["pending"], false);
    assert_eq!(modal(&reopened)["entry"], "2");
    assert_eq!(
        reopened["observation"]["transfer"]["Authorizing"]["amount"],
        2
    );
    app.capture("giver-restarted");
    // The giver authorizes more than was asked.
    let revision = reopened["observation"]["revision"].as_u64().unwrap();
    app.choose("authorize:5");
    let after = app.table()["observation"].clone();
    assert_eq!(after["resources"], json!([6, 5, 5, 10]));
    app.capture("accepted-balances");
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], after);
    app.request(
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:authorize:5")}),
        false,
    );
    assert_eq!(
        app.observe()["observation"],
        after,
        "no duplicated transfer"
    );
    // A declined request moves nothing.
    app.choose("transfer");
    app.choose("ask:0:1");
    app.capture("decline-choice");
    app.choose("decline");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([6, 5, 5, 10])
    );
    // 26July's own Resource transfer moves at once; more than it holds is refused in
    // the modal.
    app.choose("transfer");
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate("transfer:tab:directorio", revision);
    app.activate("transfer:direction:give", revision);
    app.type_amount("9");
    let refused = app.table();
    assert_eq!(
        modal(&refused)["refusal"],
        "9 is more than 5: 26July has 5 Resources."
    );
    assert_eq!(modal(&refused)["commit"], Value::Null);
    app.capture("give-refused");
    app.choose("give:2:1");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([6, 4, 6, 10])
    );
    // Zero and repeated transfers.
    app.choose("transfer");
    app.choose("give:3:0");
    app.choose("transfer");
    app.choose("give:3:1");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([6, 3, 6, 11])
    );
    // After Oriente's Terror (End Terror follows a resolved space, #563), ending Terror
    // withdraws a pending request; nothing moves.
    app.choose("terror:oriente");
    app.choose("transfer");
    app.choose("ask:3:4");
    app.choose("wait");
    app.choose("end-terror");
    let ended = app.table();
    assert_eq!(ended["observation"]["finished"], true);
    assert_eq!(ended["observation"]["transfer"], Value::Null);
    assert_eq!(ended["observation"]["resources"], json!([6, 2, 6, 11]));
    assert_eq!(modal(&ended)["shown"], false);
    app.capture("transfers-finished");
    app.quit();
}

/// #71: the TM-B modal at the owner's 16:9 aspect against its FigCraft layout record,
/// in the 16:9 frame's state (26July asks Syndicate for 2). 3840x2160, the owner's
/// display, is the frame (6144x3456) x 0.625. Plates are compared on all four edges;
/// parts that hug text (buttons, quick values, the toggle) on their top and bottom
/// only, since Bevy's text metrics differ from FigCraft's. The amount field is
/// right-aligned beside the quick values, so its left edge follows their text: its
/// top, bottom and width are compared.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained capture"]
fn native_transfer_modal_matches_layout() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-71"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("transfer-layout-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Transfer layout evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    app.choose("transfer");
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate("transfer:tab:syndicate", revision);
    app.activate("transfer:direction:ask", revision);
    app.type_amount("2");
    let view = app.table();
    app.capture("ask-syndicate-3840");
    let record: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-transfer.layout.json")).unwrap();
    let k = 3840. / 6144.;
    let hugging = [
        "direction-toggle",
        "transfer:quick:1",
        "transfer:quick:2",
        "transfer:quick:max",
        "button:back",
        "button:primary",
    ];
    let mut report = vec![];
    for (name, bounds) in record["parts"].as_object().unwrap() {
        let b: Vec<f64> = bounds
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap() * k)
            .collect();
        let want = [b[0], b[1], b[0] + b[2], b[1] + b[3]];
        let got = rect_of(&drawn_transfer_part(&view, name)["bounds"]);
        let edges: &[usize] = if hugging.contains(&name.as_str()) {
            &[1, 3]
        } else {
            &[0, 1, 2, 3]
        };
        let edges: &[usize] = if name == "number-field" {
            &[1, 3]
        } else {
            edges
        };
        let mut worst = edges
            .iter()
            .map(|&i| (got[i] - want[i]).abs())
            .fold(0., f64::max);
        if name == "number-field" {
            worst = worst.max(((got[2] - got[0]) - (want[2] - want[0])).abs());
        }
        report.push((worst, format!("{name}: {worst:.1} px {got:?} vs {want:?}")));
    }
    let text: Vec<_> = report.iter().map(|(_, line)| line.clone()).collect();
    std::fs::write(app.root.join("layout-deltas.txt"), text.join("\n")).unwrap();
    for (worst, line) in &report {
        assert!(*worst <= 4., "{line}");
    }
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_hover_status_is_transient_without_region_inspection() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-16".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("hover-status-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Hover status evidence: {}", app.root.display());
    app.launch();
    assert!(app.observe()["table"]["status"].is_null());
    app.capture("initial-no-status");
    app.request(
        json!({"op":"point","revision":0,"component":"space:matanzas"}),
        true,
    );
    app.request(json!({"op":"settle"}), true);
    let view = app.table();
    assert_eq!(view["table"]["status"]["space"], "matanzas");
    assert_eq!(view["table"]["status"]["control"], "Uncontrolled");
    assert_eq!(view["table"]["status"]["opinion"], "Passive Opposition");
    assert_eq!(view["table"]["status"]["contribution"], "×1 · 26July +1");
    app.capture("matanzas-hover");
    app.activate("space:matanzas", 0);
    assert_eq!(app.table()["observation"]["revision"], 0);
    app.request(
        json!({"op":"point","revision":0,"component":"area:propaganda"}),
        true,
    );
    assert!(app.observe()["table"]["status"].is_null());
    // Independent prepared-position expectations from R1.6/1.7 and the
    // accepted tactical handoff, including mixed Control/opinion cases. The
    // space types and terrains come from the third-printing playbook's Spaces
    // List (p.36): three Cities; Forest Pinar del Río, Camagüey and Oriente;
    // Grassland La Habana and Matanzas; Mountain Las Villas and Sierra Maestra.
    for (id, terrain, control, opinion, contribution) in [
        (
            "havana",
            "City",
            "Government",
            "Active Support",
            "×2 · Government +12",
        ),
        (
            "camaguey-city",
            "City",
            "Government",
            "Passive Support",
            "×1 · Government +1",
        ),
        (
            "santiago",
            "City",
            "Government",
            "Neutral",
            "0 Support/Opposition",
        ),
        (
            "pinar-del-rio",
            "Province · Forest",
            "Syndicate",
            "Active Support",
            "×2 · Government +2",
        ),
        (
            "la-habana",
            "Province · Grassland",
            "Syndicate",
            "Passive Support",
            "×1 · Government +1",
        ),
        (
            "matanzas",
            "Province · Grassland",
            "Uncontrolled",
            "Passive Opposition",
            "×1 · 26July +1",
        ),
        (
            "las-villas",
            "Province · Mountain",
            "Government",
            "Neutral",
            "0 Support/Opposition",
        ),
        (
            "camaguey-province",
            "Province · Forest",
            "Directorio",
            "Passive Opposition",
            "×1 · 26July +1",
        ),
        (
            "oriente",
            "Province · Forest",
            "26July",
            "Passive Opposition",
            "×1 · 26July +2",
        ),
        (
            "sierra-maestra",
            "Province · Mountain",
            "26July",
            "Active Opposition",
            "×2 · 26July +2",
        ),
    ] {
        app.request(
            json!({"op":"point","revision":0,"component":format!("space:{id}")}),
            true,
        );
        app.request(json!({"op":"settle"}), true);
        let status = app.table()["table"]["status"].clone();
        assert_eq!(status["space"], id);
        assert_eq!(status["terrain"], terrain, "{id}");
        assert_eq!(status["control"], control);
        assert_eq!(status["opinion"], opinion);
        assert_eq!(status["contribution"], contribution);
        assert_status_geometry(&status);
        let viewport = status["viewport"].as_array().unwrap();
        for occupied in status["occupied_bounds"].as_array().unwrap() {
            for (axis, bound) in [(0, 0), (1, 1)] {
                assert!(
                    occupied[axis].as_f64().unwrap() >= viewport[bound].as_f64().unwrap(),
                    "home framing clips island: {status}"
                );
                assert!(
                    occupied[axis + 2].as_f64().unwrap() <= viewport[bound + 2].as_f64().unwrap(),
                    "home framing clips island: {status}"
                );
            }
        }
        app.capture(&format!("status-{id}"));
    }
    // An Economic Center's map label is only its gold value disc, which the
    // removed terrain key explained (#138): its tag names it and has no Control
    // or Support/Opposition rows, since neither applies (R 1.6, 1.7).
    for id in [
        "ec-pinar-la-habana",
        "ec-las-villas-camaguey",
        "ec-oriente-sierra",
    ] {
        app.request(
            json!({"op":"point","revision":0,"component":format!("space:{id}")}),
            true,
        );
        app.request(json!({"op":"settle"}), true);
        let status = app.table()["table"]["status"].clone();
        assert_eq!(status["space"], id);
        assert_eq!(status["terrain"], "Economic center", "{id}");
        for absent in ["control", "opinion", "contribution"] {
            assert!(status[absent].is_null(), "{status}");
        }
        assert_status_geometry(&status);
        app.capture(&format!("status-{id}"));
    }
    for prefix in ["piece:havana ", "count:havana "] {
        let view = app.table();
        let target = view["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .find(|name| name.starts_with(prefix))
            .unwrap();
        assert_eq!(app.point(target)["table"]["status"]["space"], "havana");
    }
    // The card tag is a tag of its own: the region's closes when the pointer
    // moves to a card (#139).
    app.activate("card:current", 0);
    assert!(app.table()["table"]["status"].is_null());
    app.capture("card-tag-over-map");
    close_card_tag(&mut app);
    for key in ["ArrowLeft", "Equal", "Minus"] {
        for _ in 0..5 {
            app.request(json!({"op":"key","revision":0,"key":key}), true);
        }
        app.request(json!({"op":"settle"}), true);
        let shown = app.point("space:havana")["table"]["status"].clone();
        assert_eq!(shown["space"], "havana");
        assert_status_geometry(&shown);
        app.capture(&format!("havana-{key}"));
    }
    app.request(json!({"op":"key","revision":0,"key":"Home"}), true);
    app.request(json!({"op":"settle"}), true);
    // Resource transfers exercise the actual Terror path without randomness.
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
    ] {
        app.choose(action);
    }
    let status = app.point("space:oriente")["table"]["status"].clone();
    assert_eq!(status["opinion"], "Active Opposition");
    assert_eq!(status["contribution"], "×2 · 26July +4");
    app.capture("oriente-after-terror");
    app.choose("remove");
    app.remove("oriente:active", 1);
    app.choose("done-removal");
    let status = app.point("space:oriente")["table"]["status"].clone();
    assert_eq!(status["control"], "Uncontrolled");
    assert_eq!(status["opinion"], "Active Opposition");
    app.capture("oriente-empty-control");
    let standing = app.point("standing:1");
    assert!(standing["table"]["status"].is_null());
    assert!(
        standing["table"]["victory"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r[0] == "Oriente" && r[1] == "2 × 2 = 4")
    );
    app.capture("standing-keeps-calculation");
    let final_state = app.table()["observation"].clone();
    app.quit();
    // The restart resumes the same match. Every tag at the owner's display, with its
    // terrain row (#138).
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], final_state);
    for (id, terrain) in [
        ("havana", "City"),
        ("camaguey-city", "City"),
        ("santiago", "City"),
        ("pinar-del-rio", "Province · Forest"),
        ("la-habana", "Province · Grassland"),
        ("matanzas", "Province · Grassland"),
        ("las-villas", "Province · Mountain"),
        ("camaguey-province", "Province · Forest"),
        ("oriente", "Province · Forest"),
        ("sierra-maestra", "Province · Mountain"),
        ("ec-pinar-la-habana", "Economic center"),
        ("ec-las-villas-camaguey", "Economic center"),
        ("ec-oriente-sierra", "Economic center"),
    ] {
        let status = app.point(&format!("space:{id}"))["table"]["status"].clone();
        assert_eq!(status["space"], id);
        assert_eq!(status["terrain"], terrain, "{id}");
        assert_status_geometry(&status);
        app.capture(&format!("status-3840-{id}"));
    }
    assert_eq!(app.table()["observation"], final_state);
    app.quit();
}

fn assert_status_geometry(status: &Value) {
    let rect =
        |key: &str| -> [f64; 4] { std::array::from_fn(|i| status[key][i].as_f64().unwrap()) };
    let tag = rect("bounds");
    let region = rect("region_bounds");
    let viewport = rect("viewport");
    assert!(
        tag[0] >= viewport[0]
            && tag[1] >= viewport[1]
            && tag[2] <= viewport[2]
            && tag[3] <= viewport[3]
    );
    assert!(
        tag[2] < region[0] || tag[0] > region[2] || tag[3] < region[1] || tag[1] > region[3],
        "tag overlaps its region: {status}"
    );
    for other in status["occupied_bounds"].as_array().unwrap() {
        let r: [f64; 4] = std::array::from_fn(|i| other[i].as_f64().unwrap());
        assert!(
            tag[2] < r[0] || tag[0] > r[2] || tag[3] < r[1] || tag[1] > r[3],
            "tag covers a region or piece label: {status}"
        );
    }
    let dx = status["leader"][0][0].as_f64().unwrap() - status["leader"][1][0].as_f64().unwrap();
    let dy = status["leader"][0][1].as_f64().unwrap() - status["leader"][1][1].as_f64().unwrap();
    assert!(
        dx.hypot(dy) >= 15.,
        "leader needs visible separation: {status}"
    );
}

/// Whenever a hovered space tag draws a decision reason, the laid-out text must
/// fit strictly on one line inside `reason_bounds` (#170, #398 retrospective).
fn assert_status_reason_fits(view: &Value) {
    let status = &view["table"]["status"];
    if !status.is_object() {
        return;
    }
    let Some(reason) = status["reason"].as_str() else {
        return;
    };
    let drawn: Vec<&Value> = view["table"]["status_text"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["reason"] == true)
        .collect();
    assert_eq!(drawn.len(), 1, "{}", view["table"]["status_text"]);
    assert_eq!(drawn[0]["text"], reason);
    let row = rect_of(&status["reason_bounds"]);
    let text = rect_of(&drawn[0]["bounds"]);
    assert!(
        text[1] >= row[1] && text[3] <= row[3] && text[0] >= row[0] && text[2] <= row[2],
        "{}: reason {:?} text {text:?} outside its row {row:?}",
        status["space"],
        reason
    );
}

/// Pixels that differ inside a token's crop of two same-size captures.
fn token_changes(first: &Path, second: &Path, at: [f64; 2]) -> usize {
    let a = image::open(first).unwrap().to_rgb8();
    let b = image::open(second).unwrap().to_rgb8();
    assert_eq!(a.dimensions(), b.dimensions());
    // Sample the bell body at 1920×1280 Home. Waves below Santiago
    // and the independently drawn quantity to the right animate separately.
    let (x0, y0) = ((at[0] - 13.).max(0.) as u32, (at[1] - 17.).max(0.) as u32);
    (x0..(x0 + 18).min(a.width()))
        .flat_map(|x| (y0..(y0 + 29).min(a.height())).map(move |y| (x, y)))
        .filter(|&(x, y)| a.get_pixel(x, y) != b.get_pixel(x, y))
        .count()
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_terror_bells_loop_seamlessly_out_of_step_and_hover_their_space() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-41".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("terror-bell-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Terror bell evidence: {}", app.root.display());
    app.launch();
    assert_eq!(app.observe()["table"]["terror"], json!([]));
    app.choose("terror");
    app.choose("transfer");
    app.choose("ask:2:2");
    app.choose("authorize:2");
    app.choose("terror:santiago");
    app.choose("terror:oriente");
    // Travel takes clock steps. Reopen the committed position so the loop's
    // bit-exact capture starts within the pinned first revolution of the clock.
    let played = app.table();
    app.quit();
    app.launch();
    let start = app.observe();
    assert_eq!(start["observation"], played["observation"]);
    assert_eq!(start["table"]["settled"], true);
    let seeks = |view: &Value| {
        let bells = view["table"]["terror"].as_array().unwrap();
        assert_eq!(
            bells.iter().map(|b| &b["space"]).collect::<Vec<_>>(),
            [&json!("oriente"), &json!("santiago")],
            "one playing bell per Terror space"
        );
        bells
            .iter()
            .map(|b| b["seek"].as_f64().unwrap())
            .collect::<Vec<_>>()
    };
    let initial = seeks(&start);
    assert!(initial.iter().all(|s| (0.0..3.6).contains(s)));
    assert!(
        (initial[0] - initial[1]).abs() > 0.3,
        "neighbouring bells must not swing in unison: {initial:?}"
    );
    let position = |view: &Value, name: &str| {
        let control = view["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .unwrap_or_else(|| panic!("{name} is on screen"));
        [
            control["position"][0].as_f64().unwrap(),
            control["position"][1].as_f64().unwrap(),
        ]
    };
    let bells = [
        position(&start, "piece:santiago Terror"),
        position(&start, "piece:oriente Terror"),
    ];
    // The authored loop is 3.6 s: 216 steps of 16,666,667 ns. Advance 2 steps at a
    // time (and an odd step alone), so each request shows the loop never holds the
    // table.
    let step = |app: &mut Native, steps: usize| {
        for _ in 0..steps / 2 {
            app.advance(2);
        }
        if steps % 2 == 1 {
            app.advance(1);
        }
    };
    // The captures start at one fixed phase, where one loop returns both f32 seeks bit
    // for bit; art/atlas/TERROR.md, "In the app", says why (#166). A model of the seek
    // predicts the same for the step before and the step after, which no capture has
    // shown. `advance` lands on the phase exactly from any start before it. A start past
    // it fails here. A start so late that Oriente's seek has wrapped lands one loop on,
    // where the seeks do not come back exactly and the equality below fails.
    let pinned = 2.166_045_7;
    let ahead = ((pinned - initial[0]) * 60.).round();
    assert!(
        ahead >= 0.,
        "the table settled after the pinned phase, Oriente at {pinned} s: {initial:?}"
    );
    let ahead = ahead as usize;
    step(&mut app, ahead);
    let start_seeks = seeks(&app.table());
    assert!(
        (start_seeks[0] - pinned).abs() < 1e-4,
        "Oriente's bell starts at the pinned {pinned} s: {start_seeks:?}"
    );
    app.capture("loop-start");
    // On the way, one loop after the table settled: the seeks return at the phase the
    // launch happened to reach too, not only at the pinned one.
    step(&mut app, 216 - ahead);
    let settled_again = seeks(&app.table());
    for (a, b) in initial.iter().zip(&settled_again) {
        assert!(
            (a - b).abs() < 1e-4,
            "one loop returns each bell to its settled phase: {initial:?} {settled_again:?}"
        );
    }
    step(&mut app, ahead);
    app.capture("loop-whole");
    let whole = seeks(&app.table());
    assert_eq!(
        start_seeks, whole,
        "at the pinned phase one loop returns each seek exactly"
    );
    for at in bells {
        let seam = token_changes(
            &app.root.join("loop-start.png"),
            &app.root.join("loop-whole.png"),
            at,
        );
        assert_eq!(seam, 0, "one whole loop renders the bell identically");
    }
    // The swing, independent of the run's phase: the bell swings four times per loop
    // (art/atlas/TERROR.md), a 0.9 s swing. Each bell in turn is driven through the
    // manual clock, with `advance`, to the fixed seek times 0, 0.225, 0.45 and 0.675 s,
    // a quarter swing apart (to within half a step, 1/120 s). Whatever the clip's own
    // phase, two of those four poses lie at least √2 times the amplitude (34–50°) apart.
    let mut reached = vec![];
    for (index, (at, name)) in bells.into_iter().zip(["santiago", "oriente"]).enumerate() {
        // `seeks` lists Oriente then Santiago; `bells` lists Santiago then Oriente.
        let bell = 1 - index;
        let mut shots = vec![];
        for target in [0., 0.225, 0.45, 0.675] {
            let now = seeks(&app.table())[bell];
            let steps = ((target - now).rem_euclid(3.6) * 60.).round() as usize % 216;
            step(&mut app, steps);
            let seek = seeks(&app.table())[bell];
            let off = (seek - target).rem_euclid(3.6);
            assert!(
                off.min(3.6 - off) <= 1. / 120. + 1e-3,
                "{name} bell driven to {target} s, at {seek} s"
            );
            let shot = format!("swing-{name}-{target}");
            app.capture(&shot);
            reached.push(format!("{name} {target} s: seek {seek:.4} s"));
            shots.push(app.root.join(format!("{shot}.png")));
        }
        let mut swing = vec![];
        for a in 0..shots.len() {
            for b in a + 1..shots.len() {
                swing.push(token_changes(&shots[a], &shots[b], at));
            }
        }
        assert!(
            swing.iter().any(|n| *n > 20),
            "the {name} bell visibly swings: {swing:?} changed pixels"
        );
        reached.push(format!("{name} changed pixels by pair: {swing:?}"));
    }
    std::fs::write(app.root.join("swing-seeks.txt"), reached.join("\n")).unwrap();
    for (space, name) in [
        ("santiago", "piece:santiago Terror"),
        ("oriente", "piece:oriente Terror"),
        ("santiago", "count:santiago Terror"),
    ] {
        let hovered = app.point(name);
        assert_eq!(hovered["table"]["status"]["space"], space, "{name}");
    }
    app.capture("hover-bell");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_top_display_matches_layout_and_follows_the_economy() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-46".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("top-display-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Top display native evidence: {}", app.root.display());
    // 3840x2160 is the owner's display; the layout's 6144x3456 frame is it x 1.6.
    app.launch_size("3840x2160");
    let rest = app.observe();
    let layout: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-top-display.layout.json")).unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let parts = rest["table"]["top_parts"].as_array().unwrap().clone();
    let part = |parts: &[Value], name: &str| {
        parts
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("native top display has no {name}"))
            .clone()
    };
    // Images on all four edges; text on left, top and right, since its line
    // height is the renderer's rather than the layout's.
    for (group, edges) in [("parts", 4), ("text", 3)] {
        for (name, rect) in layout[group].as_object().unwrap() {
            let r: Vec<f64> = rect
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() * ratio)
                .collect();
            let expected = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
            let native = rect_of(&part(&parts, name)["bounds"]);
            for (n, e) in native.iter().zip(expected).take(edges) {
                assert!(
                    (n - e).abs() <= 2.,
                    "{name}: native {native:?} differs from layout {expected:?} by more than 2 px"
                );
            }
        }
    }
    let ledger = |view: &Value| -> Vec<String> {
        let parts = view["table"]["top_parts"].as_array().unwrap();
        (0..4)
            .map(|row| {
                part(parts, &format!("ledger-row-{row}-value"))["text"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    assert_eq!(ledger(&rest), ["6", "0", "5", "15"]);
    assert_eq!(part(&parts, "aid-value")["text"], "15");
    app.capture("rest");
    let viewport = rect_of(&json!([0., 0., 3840., 2160.]));
    for (component, title) in [
        ("aid", "Aid"),
        ("us-alliance", "US Alliance"),
        ("resources", "Resources"),
        ("cash", "Cash"),
    ] {
        let shown = app.point(component);
        assert_eq!(shown["table"]["hover"], component);
        assert_eq!(shown["table"]["top"]["item"], component);
        assert_eq!(shown["table"]["top"]["title"], title);
        assert!(shown["table"]["victory"].is_null());
        let plate = rect_of(&shown["table"]["top"]["bounds"]);
        assert!(plate[0] >= viewport[0] && plate[2] <= viewport[2] && plate[3] <= viewport[3]);
        for line in shown["table"]["top_text"].as_array().unwrap() {
            let text = rect_of(&line["bounds"]);
            assert!(
                text[0] >= plate[0] && text[2] <= plate[2] && text[3] <= plate[3],
                "{component} tag line {line} leaves its plate {plate:?}"
            );
        }
        if component == "resources" {
            // The Resources tag opens beside the ledger and leaves Cash visible.
            for slot in 0..4 {
                let cash = rect_of(&part(&parts, &format!("cash-slot-{slot}"))["bounds"]);
                assert!(
                    plate[3] <= cash[1] || plate[2] <= cash[0],
                    "covers cash slot {slot}"
                );
            }
        }
        app.capture(&format!("tag-{component}"));
    }
    // Every Resources change reaches the ledger at once.
    app.choose("terror");
    app.choose("transfer");
    app.choose("ask:2:2");
    app.choose("authorize:2");
    assert_eq!(ledger(&app.table()), ["6", "2", "3", "15"]);
    app.capture("after-transfer");
    app.choose("terror:santiago");
    app.choose("terror:oriente");
    assert_eq!(ledger(&app.table()), ["6", "0", "3", "15"]);
    app.capture("after-terror");
    app.choose("kidnap");
    app.roll();
    let roll = app.table();
    let resources: Vec<String> = roll["observation"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.to_string())
        .collect();
    assert_ne!(resources[0], "6", "a Kidnap roll takes at least 1");
    assert_eq!(ledger(&roll), resources);
    app.capture("after-kidnap");
    // The top display is always shown, a card tag open or not (#139).
    let revision = roll["observation"]["revision"].as_u64().unwrap();
    app.activate("card:current", revision);
    let reading = app.table();
    assert!(reading["table"]["top"].is_null());
    assert_eq!(
        reading["table"]["top_parts"].as_array().unwrap().len(),
        parts.len()
    );
    assert_eq!(ledger(&reading), resources);
    app.capture("card-tag-with-top-display");
    close_card_tag(&mut app);
    app.quit();
}

/// In this view, each quantity uses the selected type-to-plate ratio. Its logical
/// layout bounds fit within one pixel of the roundel box.
fn assert_counts_fit_roundels(view: &Value) {
    let counts = view["table"]["counts"].as_array().unwrap();
    assert!(!counts.is_empty(), "no map counts");
    for count in counts {
        assert!(
            count["roundel_bounds"].is_array(),
            "missing Inventory roundel: {count}"
        );
        let [left, top, right, bottom] = rect_of(&count["roundel_bounds"]);
        let side = right - left;
        // Bevy rounds the two layout edges independently in each direction.
        assert!(
            side > 0. && bottom > top && (side - (bottom - top)).abs() <= 1.01,
            "{count}"
        );
        let size = count["font_size"].as_f64().unwrap();
        assert!((size - 0.56 * side).abs() <= 0.57, "{count}");
        let [x0, y0, x1, y1] = rect_of(&count["bounds"]);
        // Text layout may round its center to the nearest logical pixel.
        assert!(
            x0 >= left - 1. && x1 <= right + 1. && y0 >= top - 1. && y1 <= bottom + 1.,
            "{count}"
        );
    }
}

/// #177: every piece and Terror count stands where it stood `before`, within 2 px. The
/// map's camera has not moved between the two observations and no piece has changed.
fn assert_counts_stay(before: &Value, after: &Value, when: &str) {
    let counts = |view: &Value| -> std::collections::BTreeMap<String, [f64; 4]> {
        let counts = view["table"]["counts"].as_array().unwrap();
        counts
            .iter()
            .map(|c| {
                (
                    c["name"].as_str().unwrap().to_owned(),
                    rect_of(&c["bounds"]),
                )
            })
            .collect()
    };
    let (before, after) = (counts(before), counts(after));
    assert!(!before.is_empty(), "no counts {when}");
    assert!(
        before.keys().eq(after.keys()),
        "{when}: {before:?} then {after:?}"
    );
    for (name, was) in &before {
        let is = after[name];
        assert!(
            was.iter().zip(is).all(|(a, b)| (a - b).abs() <= 2.),
            "{name} {when}: {was:?} then {is:?}"
        );
    }
}

/// #139: the open card tag reads `slot`, lies inside the window, and leaves both cards
/// visible: it overlaps neither card on its pile, nor any part of either pile.
fn assert_card_tag_placed(view: &Value, slot: &str) {
    let card = &view["table"]["card"];
    assert_eq!(card["shown"]["card"], slot, "{card}");
    let plate = rect_of(&card["shown"]["bounds"]);
    let viewport = view["table"]["viewport"].as_array().unwrap();
    let (width, height) = (viewport[0].as_f64().unwrap(), viewport[1].as_f64().unwrap());
    assert!(
        plate[0] >= 0. && plate[1] >= 0. && plate[2] <= width && plate[3] <= height,
        "the tag {plate:?} leaves the {width}x{height} window"
    );
    let cards = card["cards"].as_array().unwrap();
    assert_eq!(cards.len(), 2, "{card}");
    let piles = &view["table"]["piles"];
    let drawn = piles["piles"].as_array().unwrap();
    assert_eq!(drawn.len(), 2, "{piles}");
    let covered = cards
        .iter()
        .map(|card| &card["bounds"])
        .chain(drawn.iter().flat_map(|pile| [&pile["face"], &pile["foot"]]))
        .chain(
            piles["discs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|disc| &disc["bounds"]),
        );
    for bounds in covered {
        let bounds = rect_of(bounds);
        assert!(
            plate[2] <= bounds[0]
                || bounds[2] <= plate[0]
                || plate[3] <= bounds[1]
                || bounds[3] <= plate[1],
            "the tag {plate:?} covers {bounds:?} of the piles"
        );
    }
    for part in card["parts"].as_array().unwrap() {
        let bounds = rect_of(&part["bounds"]);
        assert!(
            bounds[0] >= plate[0] - 0.5
                && bounds[1] >= plate[1] - 0.5
                && bounds[2] <= plate[2] + 0.5
                && bounds[3] <= plate[3] + 0.5,
            "{part} leaves the plate {plate:?}"
        );
    }
}

/// Escape closes the open card tag; nothing in the match changes.
fn close_card_tag(app: &mut Native) {
    let before = app.table();
    let revision = before["observation"]["revision"].as_u64().unwrap();
    app.request(json!({"op":"key","revision":revision,"key":"Escape"}), true);
    let after = app.request(json!({"op":"settle"}), true);
    assert!(
        after["table"]["card"]["shown"].is_null(),
        "{}",
        after["table"]["card"]
    );
    assert_eq!(app.table()["observation"], before["observation"]);
}

fn rect_of(value: &Value) -> [f64; 4] {
    let v: Vec<f64> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_f64().unwrap())
        .collect();
    [v[0], v[1], v[2], v[3]]
}

/// Checks every drawn text that carries inline emblems (#60) and returns how many
/// emblems it checked. Each emblem is 0.9× its type size, lies inside its text's
/// bounds, sits on its line's baseline (the commonest bottom of the letters beside
/// it), and keeps text glued to it ("[S].") on its line.
fn assert_inline_emblems(view: &Value) -> usize {
    let rect = |v: &Value| -> [f64; 4] { std::array::from_fn(|i| v[i].as_f64().unwrap()) };
    let viewport = view["table"]["viewport"].as_array().unwrap();
    let (width, height) = (viewport[0].as_f64().unwrap(), viewport[1].as_f64().unwrap());
    let mut checked = 0;
    for text in view["table"]["inline_text"].as_array().unwrap() {
        let bounds = rect(&text["bounds"]);
        let size = text["font_size"].as_f64().unwrap();
        assert!(
            bounds[0] >= 0. && bounds[1] >= 0. && bounds[2] <= width && bounds[3] <= height,
            "text leaves the window: {text}"
        );
        for emblem in text["emblems"].as_array().unwrap() {
            let at = rect(&emblem["bounds"]);
            assert!(
                at[0] >= bounds[0] - 0.5
                    && at[1] >= bounds[1] - 0.5
                    && at[2] <= bounds[2] + 0.5
                    && at[3] <= bounds[3] + 0.5,
                "emblem clipped by its text: {text}"
            );
            assert!(
                ((at[3] - at[1]) - 0.9 * size).abs() < 0.5,
                "emblem is not 0.9× its type: {text}"
            );
            let baseline = emblem["baseline"]
                .as_f64()
                .expect("letters beside the emblem");
            assert!(
                (at[3] - baseline).abs() <= 1.5,
                "emblem off its baseline: {text}"
            );
            assert_eq!(
                emblem["glued_text_wrapped"], false,
                "glued text wrapped away: {text}"
            );
            checked += 1;
        }
    }
    checked
}

/// The emblems drawn in the text whose words are exactly `words`.
fn emblems_in(view: &Value, words: &str) -> Vec<String> {
    let texts = view["table"]["inline_text"].as_array().unwrap();
    let found: Vec<_> = texts.iter().filter(|t| t["text"] == words).collect();
    assert_eq!(found.len(), 1, "one drawn text {words:?}: {texts:?}");
    found[0]["emblems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["faction"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_inline_emblems_sit_on_their_baseline_inside_their_text() {
    let cards: PathBuf = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-60".into());
    std::fs::create_dir_all(&evidence).unwrap();
    for size in ["1920x1280", "4096x2160"] {
        let root = tempfile::Builder::new()
            .prefix(&format!("inline-{size}-"))
            .tempdir_in(&evidence)
            .unwrap()
            .keep()
            .canonicalize()
            .unwrap();
        let socket_dir = tempfile::tempdir().unwrap();
        let mut app = Native {
            cards: cards.clone(),
            socket: socket_dir.path().join("seat.sock"),
            save: root.join("task.json"),
            root,
            step: 0,
            session: Default::default(),
            settled: None,
        };
        eprintln!("Inline emblem evidence: {}", app.root.display());
        app.launch_size(size);
        let mut checked = 0;

        // The action choice (#69): a briefing names each faction in full at its first
        // mention, then by emblem, and an unsupported option's explanation shows on
        // the notice slip (#174), here the inspection-only option's.
        activate_inspection_only(&mut app);
        let open = app.table();
        checked += assert_inline_emblems(&open);
        let briefed: Vec<String> = open["table"]["inline_text"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|t| t["emblems"].as_array().unwrap().clone())
            .map(|e| e["faction"].as_str().unwrap().to_owned())
            .collect();
        for faction in ["26July", "Directorio"] {
            assert!(
                briefed.contains(&faction.to_owned()),
                "{faction}: {briefed:?}"
            );
        }
        app.capture("action-choice");
        app.activate("choice-commit", 0);
        let refused = app.table();
        checked += assert_inline_emblems(&refused);
        let notice = refused["table"]["notice"].as_str().unwrap().to_owned();
        assert!(notice.contains("26July Guerrillas"));
        let slip = |view: &Value, words: &str| -> Vec<String> {
            let texts = view["table"]["inline_text"].as_array().unwrap();
            let found: Vec<_> = texts
                .iter()
                .filter(|t| t["text"].as_str().unwrap().ends_with(words))
                .collect();
            assert_eq!(found.len(), 1, "one slip text ending {words:?}: {texts:?}");
            found[0]["emblems"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["faction"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(refused["table"]["slip"]["text"], notice.as_str());
        assert!(slip(&refused, &notice).contains(&"26July".to_owned()));
        app.capture(&format!("{}-explanation", inspection_only::INSPECTION_ONLY));
        // Unpins it.
        app.activate(&inspection_only_option(), 0);
        app.choose("terror");

        // Panel text and a red primary button.
        let initial = app.table();
        checked += assert_inline_emblems(&initial);
        // A step's tag is a preview: Kidnap's names Government by emblem after its
        // first mention, as a briefing does (EX-A, #84).
        let revision = initial["observation"]["revision"].as_u64().unwrap();
        app.activate("step:kidnap", revision);
        let tagged = app.table();
        checked += assert_inline_emblems(&tagged);
        assert_eq!(
            emblems_in(
                &tagged,
                "Government in Santiago de Cuba, which has 6 Resources"
            ),
            ["Government"]
        );
        app.capture("kidnap-tag");
        app.activate("step:kidnap", revision);
        // The panel heading introduces the deciding faction, so it keeps its name.
        assert!(
            initial["table"]["inline_text"]
                .as_array()
                .unwrap()
                .iter()
                .all(|t| !t["text"].as_str().unwrap().starts_with("26July · "))
        );
        app.capture("initial");

        // A tag note names Government by emblem; Resources rows keep faction names.
        let aid = app.point("aid");
        checked += assert_inline_emblems(&aid);
        assert!(
            aid["table"]["inline_text"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["text"]
                    .as_str()
                    .unwrap()
                    .contains("added to Government Resources"))
        );
        app.capture("aid-tag");
        let resources = app.point("resources");
        checked += assert_inline_emblems(&resources);
        let rows = resources["table"]["top_text"].as_array().unwrap();
        for name in ["Government", "26July", "Directorio", "Syndicate"] {
            assert!(rows.iter().any(|t| t["text"] == name), "row {name}");
            assert!(
                resources["table"]["inline_text"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|t| t["text"] != name),
                "row label {name} drawn as an emblem"
            );
        }
        app.capture("resources-tag");

        // A region tag's contribution line.
        let status = app.point("space:matanzas");
        checked += assert_inline_emblems(&status);
        assert_eq!(status["table"]["status"]["opinion"], "Passive Opposition");
        let contribution = status["table"]["status"]["contribution"].as_str().unwrap();
        assert_eq!(emblems_in(&status, contribution), ["26July"]);
        app.capture("status-tag");

        // The transfer modal (TM-B, #71): its running text and buttons name factions by
        // emblem ("Ask [D] for Resources", story 60), while its headings, labels and
        // account names keep them, and so does 26July on the red primary button.
        // Observations keep every name.
        app.choose("transfer");
        let directions = app.table();
        checked += assert_inline_emblems(&directions);
        assert_eq!(
            emblems_in(&directions, "Open while 26July executes Terror  ·  R 1.5.1"),
            ["26July"]
        );
        let revision = directions["observation"]["revision"].as_u64().unwrap();
        app.activate("transfer:tab:syndicate", revision);
        app.activate("transfer:direction:ask", revision);
        app.activate("transfer:quick:1", revision);
        let asking = app.table();
        checked += assert_inline_emblems(&asking);
        for (words, drawn) in [
            ("Send request: 1 from Syndicate", vec!["Syndicate"]),
            (
                "Syndicate would give;\nSyndicate decides the amount",
                vec!["Syndicate", "Syndicate"],
            ),
            (
                "Nothing moves until Syndicate authorizes.",
                vec!["Syndicate"],
            ),
        ] {
            assert_eq!(emblems_in(&asking, words), drawn, "{words}");
        }
        assert!(
            asking["table"]["inline_text"]
                .as_array()
                .unwrap()
                .iter()
                .any(
                    |t| t["text"].as_str().unwrap().contains("Syndicate's balance")
                        && t["emblems"].as_array().unwrap().len() == 1
                ),
            "the binding limit names Syndicate by emblem"
        );
        // Account names and headings keep the names.
        for label in ["26July", "Syndicate", "COUNTERPART"] {
            assert!(
                asking["table"]["inline_text"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|t| t["text"] != label),
                "label {label} drawn as an emblem"
            );
        }
        app.capture("transfer-ask-syndicate");
        assert!(
            directions["observation"]["choices"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["label"] == "Ask Syndicate for 1"),
            "observation keeps names"
        );
        assert!(
            transfer_parts(&directions)
                .iter()
                .any(|p| p["text"] == "RESOURCE TRANSFER")
        );
        app.capture("transfer-directions");

        // The panel beneath names the giver by emblem. In Syndicate's decision the green
        // header note draws 26July's emblem, and the green primary button keeps
        // Syndicate's name, whose green emblem would vanish on it (#60's rule).
        app.choose("ask:3:1");
        let authorizing = app.table();
        checked += assert_inline_emblems(&authorizing);
        assert_eq!(
            emblems_in(&authorizing, "Transfer request from 26July  ·  R 1.5.1"),
            ["26July"]
        );
        assert!(
            authorizing["table"]["inline_text"]
                .as_array()
                .unwrap()
                .iter()
                .all(|t| t["text"] != "Syndicate authorizes 1"),
            "Syndicate drawn as an emblem on its own green"
        );
        assert!(
            transfer_parts(&authorizing)
                .iter()
                .any(|p| p["part"] == "button:primary")
        );
        // The panel's transfer step beneath the modal names the giver by emblem.
        assert_eq!(
            emblems_in(&authorizing, "pending · Syndicate decides"),
            ["Syndicate"]
        );
        app.capture("transfer-authorization");

        // The reported notice: "[S] gave 1 to [26]. Saved." keeps its full stop. A
        // success is not drawn (#174).
        app.choose("authorize:1");
        let given = app.table();
        checked += assert_inline_emblems(&given);
        assert_eq!(
            given["table"]["notice"],
            "Syndicate gave 1 to 26July. Saved."
        );
        assert_eq!(given["table"]["slip"]["shown"], false);
        app.capture("after-authorize");

        // Kidnap's record, and its notice as the seat reads it: the roll succeeded,
        // so no slip draws it (#174).
        app.choose("kidnap");
        app.roll();
        let kidnap = app.table();
        checked += assert_inline_emblems(&kidnap);
        assert!(
            kidnap["table"]["notice"]
                .as_str()
                .unwrap()
                .contains("Government pays"),
            "{}",
            kidnap["table"]["notice"]
        );
        assert_eq!(kidnap["table"]["slip"]["shown"], false);
        app.capture("kidnap");

        app.quit();

        // Pass, on a fresh save: its notice, Directorio's 1st Eligible Pass briefing and
        // the settled four-Pass ended panel name factions by emblem (#501).
        app.save = app.root.join("pass.json");
        app.launch_size(size);
        app.choose("pass");
        let passed = app.table();
        checked += assert_inline_emblems(&passed);
        let notice = passed["table"]["notice"].as_str().unwrap().to_owned();
        assert!(notice.starts_with("26July passed"), "{notice}");
        assert_eq!(passed["table"]["slip"]["shown"], false);
        let dir_pass = app.activate("option:directorio:pass", 1);
        checked += assert_inline_emblems(&dir_pass);
        app.choose("directorio:pass");
        app.activate("option:government:pass", 2);
        app.choose("government:pass");
        app.activate("option:syndicate:pass", 3);
        app.choose("syndicate:pass");
        let settled = app.table();
        checked += assert_inline_emblems(&settled);
        // The settled ended panel's Pact of Caracas boundary note draws 26July as its
        // emblem, on its baseline (`assert_inline_emblems` above).
        let boundary = settled["table"]["inline_text"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| {
                t["text"]
                    .as_str()
                    .unwrap()
                    .starts_with("Pact of Caracas opens with 26July as 1st Eligible")
            })
            .unwrap_or_else(|| {
                panic!(
                    "no inline text for Pact of Caracas boundary: {}",
                    settled["table"]["inline_text"]
                )
            });
        assert_eq!(boundary["emblems"][0]["faction"], "26July", "{boundary}");
        app.capture("after-pass");
        assert!(checked >= 20, "checked {checked} emblems");
        app.quit();
    }
}

/// #61: the action choice through the real controls. Pass ends the task; Terror,
/// a pending request and going back return to the choice before any effect.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained action-choice captures"]
fn native_action_choice_pass_and_back_before_the_first_effect() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-61"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("action-choice-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("pass.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Action choice evidence: {}", app.root.display());
    let ledger = |view: &Value| -> Vec<String> {
        (0..4)
            .map(|row| {
                view["table"]["top_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["part"] == format!("ledger-row-{row}-value"))
                    .unwrap()["text"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    let named = |view: &Value, name: &str| {
        view["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .cloned()
    };
    app.launch();
    let open = app.observe();
    assert_eq!(open["observation"]["action"], "Open");
    assert_eq!(open["observation"]["executing"], Value::Null);
    let choices = open["observation"]["choices"].as_array().unwrap();
    assert_eq!(choices.len(), 11);
    // Every listed option is a real row (#69); only the commit submits, and only for a
    // pinned playable option.
    for choice in choices {
        let id = choice["id"].as_str().unwrap();
        let row = format!("option:{}", id.split_once(':').unwrap().1);
        let control = named(&open, &row).unwrap_or_else(|| panic!("{row} not drawn"));
        assert_eq!(control["choice"], false, "{row}");
    }
    assert!(named(&open, "choice-commit").is_some());
    app.capture("action-choice");
    let saved = std::fs::read(&app.save).unwrap();
    // The inspection-only option, committed, is refused.
    activate_inspection_only(&mut app);
    assert_eq!(
        app.table()["table"]["choice"]["pinned"],
        inspection_only::INSPECTION_ONLY
    );
    app.activate("choice-commit", 0);
    let refused = app.table();
    assert!(
        refused["table"]["notice"]
            .as_str()
            .unwrap()
            .contains("Choose March")
    );
    assert_eq!(refused["observation"], open["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture(&format!(
        "{}-requires-operation",
        inspection_only::INSPECTION_ONLY
    ));
    // Unpins it.
    app.activate(&inspection_only_option(), 0);
    app.choose("pass");
    let passed = app.table();
    assert_eq!(passed["observation"]["action"], "Pass");
    assert_eq!(passed["observation"]["resources"], json!([6, 1, 5, 15]));
    assert_eq!(passed["observation"]["owner"], "Directorio");
    assert_eq!(passed["observation"]["eligibility"]["first"], "Directorio");
    assert_eq!(passed["observation"]["eligibility"]["second"], "Government");
    assert_eq!(passed["observation"]["eligibility"]["m26_box"], "Pass");
    assert_eq!(
        passed["observation"]["next"]["options"],
        json!([
            "Pass",
            "Operation (with or without a Special Activity)",
            "Event"
        ])
    );
    assert_eq!(ledger(&passed), ["6", "1", "5", "15"]);
    assert!(named(&passed, "step:transfer").is_none());
    app.capture("after-pass");
    let valid = std::fs::read(&app.save).unwrap();
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], passed["observation"]);
    app.request(
        json!({"op":"activate","revision":0,"choice":"0:pass"}),
        false,
    );
    assert_eq!(std::fs::read(&app.save).unwrap(), valid);
    app.capture("after-pass-restarted");
    app.quit();

    app.save = app.root.join("back.json");
    app.launch();
    app.choose("terror");
    let terror = app.table();
    assert_eq!(terror["observation"]["executing"], "M26");
    assert!(named(&terror, "step:transfer").is_some());
    assert!(named(&terror, "step:back-to-choice").is_some());
    app.capture("terror-chosen");
    for action in ["transfer", "ask:3:1"] {
        app.choose(action);
    }
    let pending = app.table();
    assert_eq!(pending["observation"]["owner"], "Syndicate");
    // The giver's decision covers the panel; after Wait, 26July's withdrawals show.
    app.choose("wait");
    let waited = app.table();
    app.capture("pending-request-with-withdrawal");
    app.quit();
    app.launch();
    // The request comes back as it was left, set aside (#75).
    let restarted = app.observe();
    assert_eq!(restarted["observation"], waited["observation"]);
    assert_eq!(restarted["table"]["transfer"]["state"]["shown"], false);
    assert_eq!(restarted["table"]["transfer"]["state"]["pending"], true);
    assert_eq!(
        restarted["observation"]["resources"],
        pending["observation"]["resources"]
    );
    app.choose("back-to-choice");
    let back = app.table();
    assert_eq!(back["observation"]["action"], "Open");
    assert_eq!(back["observation"]["transfer"], Value::Null);
    assert_eq!(back["observation"]["resources"], json!([6, 0, 5, 15]));
    // Terror, transfer, ask, Wait and back: five decisions from revision 0.
    assert_eq!(back["observation"]["revision"], 5);
    assert_eq!(ledger(&back), ["6", "0", "5", "15"]);
    assert!(
        back["table"]["notice"]
            .as_str()
            .unwrap()
            .contains("action choice")
    );
    app.capture("back-at-action-choice");
    app.quit();
    app.launch();
    assert_eq!(app.observe()["observation"], back["observation"]);
    app.choose("pass");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([6, 1, 5, 15])
    );
    app.capture("pass-after-going-back");
    app.quit();
}

/// #62: each irreversible step's preview, as the real panel shows it while the pointer
/// rests on a step, and each disabled Terror target's reason and remedies, as its
/// space's popover shows them (#171). The captures cover the panel before and after
/// Terror and End Terror's preview with no Terror, after Terror, and after Kidnap.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained preview captures"]
fn native_previews_disabled_targets_and_end_terror() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-62"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("previews-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("previews.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Preview evidence: {}", app.root.display());
    // Rests the pointer on a step's row and returns the tag it opens (EX-A, #84).
    let card = |app: &mut Native, step: &str, capture: &str| -> String { app.tag(step, capture) };
    app.launch();
    // At the action choice Pass's preview is its pinned briefing (#69).
    app.activate("option:pass", 0);
    let pass = app.table()["table"]["briefing"].to_string();
    // R 2.3.3: Pass gives 26July +1 Resource, an ON COMMIT item since #360.
    assert!(pass.contains("26July Resources 0 → 1"), "{pass}");
    assert!(pass.contains("Directorio becomes 1st Eligible"), "{pass}");
    app.capture("pass-preview");
    app.activate("option:pass", 0);
    app.choose("terror");
    app.capture("panel-before-terror");
    let before = app.table();
    // Every listed choice, the disabled targets included, has a real control: a step
    // of the panel, or for a Terror target its space on the map (#171).
    let names: Vec<_> = before["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let action = c["id"].as_str().unwrap().split_once(':').unwrap().1;
            match action.strip_prefix("terror:") {
                Some(space) => format!("space:{space}"),
                None => format!("step:{action}"),
            }
        })
        .collect();
    for name in &names {
        assert!(
            before["table"]["controls"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| &c["name"] == name),
            "{name}"
        );
    }
    // Santiago's Terror is blocked at 0: its popover row gives the reason and both
    // remedies, and has no button; looking decides nothing.
    let saved = std::fs::read(&app.save).unwrap();
    app.activate("space:santiago", 1);
    let santiago = app.table();
    let terror = popover_row(&santiago, "Terror");
    assert_eq!(terror["mark"], "not-yet", "{terror}");
    assert!(terror["button"].is_null(), "{terror}");
    assert_eq!(
        terror["remedies"],
        json!(["Kidnap here first", "Request a Resource transfer"])
    );
    app.capture("santiago-disabled");
    app.activate("space:santiago", 1);
    // End Terror is refused before a resolved space and names resolving one (#563).
    let refused = card(&mut app, "end-terror", "end-terror-needs-a-space");
    for fact in [
        "Resolve Terror in a space before ending Terror (developer clarification, #563).",
        "Resolve Terror in one space",
    ] {
        assert!(refused.contains(fact), "{fact}: {refused}");
    }
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    for step in ["transfer", "ask:2:1", "authorize:1"] {
        app.choose(step);
    }
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    app.point("execution-commit");
    app.activate("space:santiago", rev);
    app.activate("popover:row:terror:santiago", rev);
    let funded = popover_row(&app.table(), "Terror")["lines"].to_string();
    app.capture("santiago-preview");
    for fact in [
        "26July Resources 1 → 0",
        "Santiago de Cuba: Neutral → Passive Opposition",
        "26July 7 → 8 (margin -8 → -7)",
    ] {
        assert!(funded.contains(fact), "{fact}: {funded}");
    }
    app.choose("terror:santiago");
    app.capture("panel-after-terror");
    let after = app.table();
    assert_eq!(after["observation"]["standings"][1]["score"], 8);
    let only = card(&mut app, "end-terror", "end-terror-after-terror");
    assert!(only.contains("Records Operation Only"), "{only}");
    assert!(!only.contains("No Terror resolved"), "{only}");
    app.choose("kidnap");
    app.roll();
    let special = card(&mut app, "end-terror", "end-terror-after-kidnap");
    assert!(
        special.contains("Records Operation + Special Activity"),
        "{special}"
    );
    assert!(
        special.contains("All 26July Guerrillas Active. 26July Ineligible through next card."),
        "{special}"
    );
    app.choose("end-terror");
    app.capture("ended");
    assert_eq!(
        app.table()["observation"]["eligibility"]["m26_box"],
        "OperationWithSpecialActivity"
    );
    app.quit();
}

/// Pixels that differ between two captures inside `rect` ([left, top, right, bottom]).
fn changes_within(first: &Path, second: &Path, rect: [f64; 4]) -> usize {
    let a = image::open(first).unwrap().to_rgb8();
    let b = image::open(second).unwrap().to_rgb8();
    assert_eq!(a.dimensions(), b.dimensions());
    (rect[0] as u32..rect[2] as u32)
        .flat_map(|x| (rect[1] as u32..rect[3] as u32).map(move |y| (x, y)))
        .filter(|&(x, y)| a.get_pixel(x, y) != b.get_pixel(x, y))
        .count()
}

/// #74: the Kidnap die lands on the committed face (ADR 0001). For each of the six
/// faces, from #8's seeds whose rolls are known (`tests/integration/kidnap.rs`), the tray in the
/// operation panel matches FigCraft frame C, the die advances with the manual clock and
/// stays unsettled until it lands, the ledger keeps the balances before the roll until
/// then, and the landed die shows the committed face with the result. A restart during
/// the tumble shows the landed die and replays nothing.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_kidnap_die_lands_on_each_face_and_restarts_landed() {
    use cuba_libre_unfolded::save::Session;
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-74".into());
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("die-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Kidnap die native evidence: {}", app.root.display());
    // The owner's 3840x2160 display; the AC-B die-presented frame lays it out at
    // 6144x3456 (frame C's tray composed into the AC-B panel).
    let size = "3840x2160";
    let layout: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-kidnap-tray.layout.json")).unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let scaled = |rect: &Value| -> [f64; 4] {
        let r: Vec<f64> = rect
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap() * ratio)
            .collect();
        [r[0], r[1], r[0] + r[2], r[1] + r[3]]
    };
    let ledger = |view: &Value| -> Vec<String> {
        (0..4)
            .map(|row| {
                view["table"]["top_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["part"] == format!("ledger-row-{row}-value"))
                    .unwrap()["text"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    let pending = |view: &Value| -> Vec<String> {
        view["table"]["pending"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_owned())
            .collect()
    };
    let rate = 0.5;
    let step = 1. / 60.;
    for (seed, die) in [
        (Session::KIDNAP_ROLLS_1, 1u64),
        (0, 2),
        (5, 3),
        (3, 4),
        (2, 5),
        (1, 6),
    ] {
        // A new save with this seed, created through the save session's seeded entry and
        // prepared to the opened Kidnap the same way: the roll is what each face plays.
        app.save = app.root.join(format!("face-{die}.json"));
        let mut session = Session::create_seeded(&app.save, seed).unwrap();
        submit_setup(&mut session, &["terror", "kidnap"]);
        drop(session);
        app.launch_size(size);
        let opened = app.observe();
        assert_eq!(opened["observation"]["action"], "Terror");
        assert_eq!(ledger(&opened), ["6", "0", "5", "15"]);
        let revision = opened["observation"]["revision"].as_u64().unwrap();
        app.request(
            json!({"op":"activate","revision":revision,"choice":format!("{revision}:kidnap:roll")}),
            true,
        );
        // The result is committed and saved before the die moves.
        let committed = std::fs::read(&app.save).unwrap();
        let saved: Value = serde_json::from_slice(&committed).unwrap();
        assert_eq!(saved["payload"]["position"]["kidnap"]["die"], die);
        assert_eq!(
            saved["payload"]["position"]["kidnap"]["revision"],
            revision + 1
        );
        let first = app.request(json!({"op":"settle","steps":16}), true);
        assert_eq!(first["status"], "unsettled", "{first}");
        let first = app.observe();
        let shown = &first["table"]["die"];
        assert_eq!(shown["face"], die);
        assert_eq!(shown["revision"], revision + 1);
        assert_eq!(shown["landed"], false, "{shown}");
        assert!(pending(&first).contains(&"Kidnap die landing".to_owned()));
        assert_eq!(first["table"]["settled"], false);
        assert_eq!(first["observation"]["kidnap"]["die"], die);
        assert_counts_stay(&opened, &first, "in the air");
        // In the air, the ledger keeps the balances before the roll; the standings stay.
        assert_eq!(ledger(&first), ["6", "0", "5", "15"]);
        assert!(
            first["table"]["standings"]
                .as_array()
                .unwrap()
                .iter()
                .all(|s| s["visible"] == true)
        );
        // While the die is presented nothing on the map is targeted or marked, no
        // popover is open and the transfer modal is closed (#72, #73, #71).
        assert!(first["table"]["map_targets"].is_null(), "{first}");
        assert!(first["table"]["removal"].is_null(), "{first}");
        assert!(first["table"]["popover"].is_null(), "{first}");
        assert_eq!(first["table"]["transfer"]["state"]["shown"], false);
        let tray = rect_of(&shown["viewport"]);
        if die == 1 {
            // The tray matches the die-presented frame on all four edges, within 2 px.
            let expected = scaled(&layout["parts"]["kidnap-tray viewport"]);
            for (n, e) in tray.iter().zip(expected) {
                assert!(
                    (n - e).abs() <= 2.,
                    "tray {tray:?} differs from layout {expected:?}"
                );
            }
        }
        app.capture(&format!("face-{die}-air-a"));
        // The manual clock moves the die: six steps advance the clip by 6/60 × 0.5 s.
        app.request(json!({"op":"settle","steps":6}), true);
        let second = app.observe();
        let advanced =
            second["table"]["die"]["seek"].as_f64().unwrap() - shown["seek"].as_f64().unwrap();
        assert!((advanced - 6. * step * rate).abs() < 1e-4, "{advanced}");
        app.capture(&format!("face-{die}-air-b"));
        let moved = changes_within(
            &app.root.join(format!("face-{die}-air-a.png")),
            &app.root.join(format!("face-{die}-air-b.png")),
            tray,
        );
        assert!(moved > 200, "the tumble moved {moved} pixels in the tray");
        if die == 3 {
            // Restart during the tumble: the landed die, never a replay or a reroll.
            let bytes = std::fs::read(&app.save).unwrap();
            app.quit();
            app.launch_size(size);
            let restarted = app.observe();
            assert_counts_stay(&opened, &restarted, "after a restart in the air");
            assert_eq!(restarted["table"]["die"]["landed"], true, "{restarted}");
            assert_eq!(
                restarted["table"]["die"]["seek"],
                restarted["table"]["die"]["duration"]
            );
            assert_eq!(restarted["observation"]["kidnap"]["die"], die);
            assert_eq!(std::fs::read(&app.save).unwrap(), bytes);
            app.capture(&format!("face-{die}-restarted"));
        }
        let landed = app.settled_table();
        assert_eq!(landed["table"]["settled"], true, "{landed}");
        let shown = &landed["table"]["die"];
        assert_eq!(shown["landed"], true);
        assert_eq!(shown["face"], die);
        assert!(shown["seek"].as_f64().unwrap() >= shown["landing"].as_f64().unwrap());
        // On landing: the result names the faction, and the ledger shows the transfer.
        let after = [6 - die, die, 5, 15].map(|v| v.to_string());
        assert_eq!(ledger(&landed), after);
        assert_eq!(
            landed["observation"]["resources"],
            json!([6 - die, die, 5, 15])
        );
        let texts = shown["text"].as_array().unwrap();
        let text = |part: &str| texts.iter().find(|t| t["part"] == part).unwrap().clone();
        assert_eq!(
            text("kidnap-result title")["text"],
            format!("26July rolls {die}")
        );
        assert_eq!(
            text("kidnap-result detail")["text"],
            format!(
                "Kidnap: Government → 26July, {die} Resource{}",
                if die == 1 { "" } else { "s" }
            )
        );
        // The landed top face keeps #67's legibility floor, "about 70 px" at 1920x1080,
        // made explicit as 69.5 px (`die::FACE_FLOOR`); that is 139 px here (the layout
        // scale is twice that of 1920x1080).
        let face_px = shown["top_face"].as_f64().unwrap();
        eprintln!("face {die}: landed top face {face_px:.1} px at 3840x2160");
        assert!(face_px >= 139., "landed face {face_px} px at 3840x2160");
        let part = |name: &str| -> [f64; 4] {
            rect_of(
                &landed["table"]["choice_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["part"] == name)
                    .unwrap_or_else(|| panic!("no part {name}"))["bounds"],
            )
        };
        let apart =
            |a: [f64; 4], b: [f64; 4]| a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
        let ribbon = part("briefing-ribbon");
        let next = part("kidnap-die:continue");
        assert!(
            apart(ribbon, tray),
            "ribbon {ribbon:?} overlaps tray {tray:?}"
        );
        assert!(
            apart(next, tray),
            "Continue {next:?} overlaps tray {tray:?}"
        );
        for t in shown["text"].as_array().unwrap() {
            let bounds = rect_of(&t["bounds"]);
            assert!(apart(bounds, ribbon), "{t} overlaps the ribbon");
            if t["part"] != "panel title" {
                assert!(
                    bounds[1] >= tray[3] - 0.5 && bounds[3] <= next[1] + 0.5,
                    "{t}"
                );
            }
        }
        if die == 1 {
            // Continue and the ribbon match the frame on all four edges, within 2 px.
            for (name, native) in [("kidnap-die:continue", next), ("briefing-ribbon", ribbon)] {
                let expected = scaled(&layout["parts"][name]);
                for (n, e) in native.iter().zip(expected) {
                    assert!(
                        (n - e).abs() <= 2.,
                        "{name}: native {native:?} differs from layout {expected:?}"
                    );
                }
            }
            // Text on left and top, within 2 px.
            for (part, rect) in layout["text"].as_object().unwrap() {
                let expected = scaled(rect);
                let native = rect_of(&text(part)["bounds"]);
                for (n, e) in native.iter().zip(expected).take(2) {
                    assert!(
                        (n - e).abs() <= 2.,
                        "{part}: native {native:?} differs from layout {expected:?}"
                    );
                }
            }
        }
        assert!(
            landed["table"]["notice"]
                .as_str()
                .unwrap()
                .contains(&format!("Kidnap rolled {die}"))
        );
        assert_counts_stay(&opened, &landed, "landed");
        app.capture(&format!("face-{die}-landed"));
        // No presentation timing is saved: the record is the one the commit wrote.
        assert_eq!(std::fs::read(&app.save).unwrap(), committed);
        if die == 2 {
            // The tray never takes a region pick: the seat's pick of Santiago, beside
            // which the panel shows the die, reaches the region and changes nothing.
            let revision = landed["observation"]["revision"].as_u64().unwrap();
            app.activate("space:santiago", revision);
            let picked = app.table();
            assert_eq!(picked["observation"], landed["observation"]);
            assert_eq!(picked["table"]["die"]["landed"], true);
            assert!(picked["table"]["popover"].is_null(), "{picked}");
        }
        if die == 4 {
            // The BRIEFING ribbon still opens the briefing tag beside the panel, and
            // closes it again; the die stays presented and nothing is decided.
            let revision = landed["observation"]["revision"].as_u64().unwrap();
            app.activate("briefing-ribbon", revision);
            let tag = app.table();
            assert_eq!(tag["table"]["choice"]["ribbon"], true, "{tag}");
            assert_eq!(tag["table"]["die"]["landed"], true);
            assert_eq!(tag["observation"], landed["observation"]);
            app.capture(&format!("face-{die}-briefing"));
            app.activate("briefing-ribbon", revision);
            assert_eq!(app.table()["table"]["choice"]["ribbon"], false);
        }
        if die == 5 {
            // Restart on the landed die, which is presented again.
            app.quit();
            app.launch_size(size);
            let restarted = app.observe();
            assert_eq!(restarted["table"]["die"]["landed"], true, "{restarted}");
            assert_counts_stay(&opened, &restarted, "after a restart on the landed die");
            app.capture(&format!("face-{die}-restarted-landed"));
        }
        // Continue returns the panel to Terror: by Enter on the focused control once,
        // otherwise by its button.
        let revision = landed["observation"]["revision"].as_u64().unwrap();
        if die == 1 {
            app.request(
                json!({"op":"key","revision":revision,"key":"Enter","focused":"kidnap-die:continue"}),
                true,
            );
            app.request(json!({"op":"settle"}), true);
        } else {
            app.activate("kidnap-die:continue", revision);
        }
        let continued = app.table();
        assert!(continued["table"]["die"].is_null(), "{continued}");
        assert_counts_stay(&opened, &continued, "after Continue");
        app.capture(&format!("face-{die}-continued"));
        assert_eq!(continued["observation"], landed["observation"]);
        assert_eq!(std::fs::read(&app.save).unwrap(), committed);
        app.choose("terror:santiago");
        assert_eq!(app.table()["observation"]["owed_terror"], Value::Null);
        app.quit();
    }
}

/// One space's targeting state, as the table reports it.
fn target_state(view: &Value, space: &str) -> String {
    view["table"]["map_targets"]
        .as_array()
        .unwrap_or_else(|| panic!("not targeting: {}", view["table"]["map_targets"]))
        .iter()
        .find(|t| t["space"] == space)
        .unwrap()["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The map states agree with the observation: a space is selectable when one of its
/// actions is supported, blocked when none is but one names a remedy, else not
/// involved; and the visible highlights are exactly each space's own graphic for its
/// state (#167).
fn assert_map_agrees(view: &Value) {
    let choices = view["observation"]["choices"].as_array().unwrap();
    let revision = view["observation"]["revision"].as_u64().unwrap();
    let mut expected_files = vec![];
    for space in ["santiago", "oriente"] {
        let mut here = vec![format!("{revision}:terror:{space}")];
        if space == "santiago" {
            here.push(format!("{revision}:kidnap"));
        }
        let here: Vec<&Value> = choices
            .iter()
            .filter(|c| here.iter().any(|id| c["id"] == id.as_str()))
            .collect();
        let state = if here.iter().any(|c| c["supported"] == true) {
            "selectable"
        } else if here
            .iter()
            .any(|c| !c["remedies"].as_array().unwrap().is_empty())
        {
            "blocked"
        } else {
            "not-involved"
        };
        assert_eq!(target_state(view, space), state, "{space}: {view}");
    }
    // Since #167 every space shows its own graphic for its state: the veil when not
    // involved (Santiago and Oriente too once nothing is left there, #73), else its rule.
    let targets = view["table"]["map_targets"].as_array().unwrap();
    assert_eq!(targets.len(), 13, "{targets:?}");
    for target in targets {
        let space = target["space"].as_str().unwrap();
        let state = target["state"].as_str().unwrap();
        if space != "santiago" && space != "oriente" {
            assert_eq!(state, "not-involved", "{space}");
        }
        expected_files.push(if state == "not-involved" {
            format!("atlas-highlight-veil-{space}.png")
        } else {
            format!("atlas-highlight-{state}-{space}.png")
        });
    }
    expected_files.sort();
    let shown: Vec<String> = view["table"]["highlights"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(shown, expected_files);
}

/// Every popover row agrees with its choice: the same supported state, reason and
/// remedies the observation gives.
fn assert_popover_agrees(view: &Value) {
    let popover = &view["table"]["popover"];
    let choices = view["observation"]["choices"].as_array().unwrap();
    for row in popover["card"]["rows"].as_array().unwrap() {
        let Some(id) = row["choice"].as_str() else {
            continue;
        };
        let choice = choices.iter().find(|c| c["id"] == id).unwrap();
        assert_eq!(
            row["mark"] == "selectable",
            choice["supported"] == true,
            "{row}"
        );
        assert_eq!(row["remedies"], choice["remedies"], "{row}");
        if choice["supported"] == false {
            let reason = row["lines"][0][1].as_str().unwrap();
            let explanation = choice["explanation"].as_str().unwrap();
            // A leading rule reference moves to the end, as the layout's reason line has it.
            let expected = match explanation.split_once(". ") {
                Some((rule, rest)) if rule.starts_with("R ") => format!("{rest} {rule}"),
                _ => explanation.to_owned(),
            };
            assert_eq!(reason, expected, "{row}");
        }
    }
}

fn popover_row<'a>(view: &'a Value, head: &str) -> &'a Value {
    view["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["head"] == head)
        .unwrap_or_else(|| panic!("no {head} row: {}", view["table"]["popover"]))
}

/// The card is the layout's 340 px wide (at this 1:1 reference scale), beside its
/// anchor rather than over it, inside the window and clear of the Operation panel.
fn assert_popover_placed(view: &Value) {
    let popover = &view["table"]["popover"];
    let [left, top, right, bottom] = rect_of(&popover["bounds"]);
    let anchor = popover["anchor"].as_array().unwrap();
    let ax = anchor[0].as_f64().unwrap();
    assert!((right - left - 340.).abs() <= 2., "{popover}");
    assert!(left >= ax + 38. || right <= ax - 38., "{popover}");
    let map = rect_of(&view["table"]["map_viewport"]);
    assert!(top >= map[1] && bottom <= map[3], "{popover}");
    assert!(right <= 1380., "{popover}");
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained map-targeting captures"]
fn native_map_targets_and_space_popovers_follow_the_rules() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-72"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("targets-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("targets.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Map targeting evidence: {}", app.root.display());
    // A region click outside a targeting state changes nothing at all.
    let inert = |app: &mut Native, space: &str| {
        let before = app.table();
        let saved = std::fs::read(&app.save).unwrap();
        let revision = before["observation"]["revision"].as_u64().unwrap();
        app.activate(&format!("space:{space}"), revision);
        let after = app.table();
        assert_eq!(after["observation"], before["observation"]);
        assert_eq!(after["table"]["popover"], Value::Null);
        assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    };
    app.launch();
    let open = app.observe();
    assert_eq!(open["table"]["map_targets"], Value::Null);
    assert_eq!(open["table"]["highlights"], json!([]));
    inert(&mut app, "santiago");
    app.capture("action-choice-click-does-nothing");

    // Terror at 0 Resources: Santiago offers Kidnap, Oriente waits for a transfer.
    app.choose("terror");
    let zero = app.table();
    assert_map_agrees(&zero);
    assert_eq!(target_state(&zero, "santiago"), "selectable");
    assert_eq!(target_state(&zero, "oriente"), "blocked");
    app.capture("terror-zero-resources");
    // Hovering the blocked space shows its status tag and opens no popover (#58: a
    // click opens it).
    let hover = app.point("space:oriente");
    assert_eq!(hover["table"]["popover"], Value::Null, "{hover}");
    assert_eq!(hover["table"]["status"]["space"], "oriente");
    app.capture("oriente-blocked-hover-zero-resources");
    // Clicking it says what is missing and what would unblock it.
    let saved = std::fs::read(&app.save).unwrap();
    app.activate("space:oriente", 1);
    let blocked = app.table();
    assert_eq!(blocked["table"]["popover"]["space"], "oriente", "{blocked}");
    assert_eq!(blocked["table"]["popover"]["pinned"], true);
    let terror = popover_row(&blocked, "Terror");
    assert_eq!(terror["mark"], "not-yet");
    assert_eq!(terror["remedies"], json!(["Request a Resource transfer"]));
    assert_eq!(
        terror["lines"][0][1],
        "Cost: 1 Resource per space (26July has 0). R 3.3.4"
    );
    assert_popover_agrees(&blocked);
    assert_popover_placed(&blocked);
    assert_eq!(blocked["observation"]["revision"], 1);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture("oriente-blocked-popover-zero-resources");
    app.activate("space:oriente", 1);
    assert_eq!(app.table()["table"]["popover"], Value::Null);
    let away = app.point("standing:0");
    assert_eq!(away["table"]["popover"], Value::Null);

    // Clicking Santiago opens its popover: Kidnap chosen, its stakes previewed
    // before the only acting button; Terror not yet, with both remedies.
    app.activate("space:santiago", 1);
    let santiago = app.table();
    assert_eq!(santiago["observation"]["revision"], 1);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    assert_eq!(santiago["table"]["popover"]["pinned"], true);
    let kidnap = popover_row(&santiago, "Kidnap · from Government");
    assert_eq!(kidnap["chosen"], true);
    assert_eq!(kidnap["button"], "Open Kidnap · nothing rolled yet");
    let stakes = kidnap["lines"].to_string();
    assert!(
        stakes.contains("The roll takes 1–6 Resources from Government (has 6); at least 1."),
        "{stakes}"
    );
    assert_eq!(
        popover_row(&santiago, "Terror")["remedies"],
        json!(["Kidnap here first", "Request a Resource transfer"])
    );
    assert_popover_agrees(&santiago);
    assert_popover_placed(&santiago);
    app.capture("santiago-popover-zero-resources");
    // Opening Kidnap from the popover: it rolls nothing and pauses map targeting.
    app.activate("popover:commit", 1);
    let opened = app.table();
    assert_eq!(opened["observation"]["revision"], 2);
    assert_eq!(opened["observation"]["kidnap_open"], true);
    assert_eq!(opened["observation"]["kidnap"], Value::Null);
    assert_eq!(opened["table"]["popover"], Value::Null);
    assert_eq!(opened["table"]["map_targets"], Value::Null);
    app.capture("kidnap-opened-from-popover");
    // The open Kidnap step's tag is pinned over the map's east (EX-A, #84); Escape
    // closes it, as a player would, before Santiago is clicked.
    assert_eq!(opened["table"]["choice"]["pinned"], "kidnap");
    app.request(json!({"op":"key","revision":2,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    inert(&mut app, "santiago");
    app.choose("kidnap:cancel");

    // After a Resource transfer both targets are selectable; Terror from the map
    // popover.
    for step in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(step);
    }
    let funded = app.table();
    assert_map_agrees(&funded);
    assert_eq!(target_state(&funded, "oriente"), "selectable");
    app.capture("donated-both-selectable");
    let revision = funded["observation"]["revision"].as_u64().unwrap();
    app.activate("space:santiago", revision);
    let terror = app.table();
    let row = popover_row(&terror, "Terror");
    assert_eq!(row["chosen"], true);
    let preview = row["lines"].to_string();
    // One effect per ON COMMIT item (spec #353).
    for fact in [
        r#"["on-commit-result","26July Resources 1 → 0"]"#,
        r#"["on-commit-result","Santiago de Cuba: 1 26July Guerrilla Underground → Active"]"#,
        r#"["on-commit-result","Santiago de Cuba: Terror marker placed"]"#,
        r#"["on-commit-result","Santiago de Cuba: Neutral → Passive Opposition"]"#,
        r#"["on-commit-result","26July 7 → 8 (margin -8 → -7)"]"#,
    ] {
        assert!(preview.contains(fact), "{fact}: {preview}");
    }
    app.capture("santiago-terror-preview");
    // Choosing the other row only changes the preview.
    app.activate("popover:row:kidnap", revision);
    let switched = app.table();
    assert_eq!(switched["observation"]["revision"], revision);
    assert_eq!(
        popover_row(&switched, "Kidnap · from Government")["chosen"],
        true
    );
    app.activate("popover:row:terror:santiago", revision);
    app.activate("popover:commit", revision);
    let after = app.table();
    assert_eq!(after["observation"]["standings"][1]["score"], 8);
    assert_eq!(after["observation"]["resources"][1], 0);
    assert_eq!(after["table"]["popover"], Value::Null);
    // Oriente is blocked again; Santiago still offers Kidnap.
    assert_map_agrees(&after);
    assert_eq!(target_state(&after, "oriente"), "blocked");
    assert_eq!(target_state(&after, "santiago"), "selectable");
    app.capture("after-santiago-terror");
    let revision = after["observation"]["revision"].as_u64().unwrap();
    let hover = app.point("space:oriente");
    assert_eq!(hover["table"]["popover"], Value::Null);
    app.activate("space:oriente", revision);
    let blocked = app.table();
    assert_eq!(blocked["table"]["popover"]["space"], "oriente");
    assert_popover_agrees(&blocked);
    app.capture("oriente-blocked-hover-after-donation");
    app.activate("space:oriente", revision);
    // A resolved Terror stays in Santiago's popover as history.
    app.activate("space:santiago", revision);
    let history = app.table();
    assert_eq!(popover_row(&history, "Terror")["mark"], "done");
    app.capture("santiago-terror-done");
    app.activate("space:santiago", revision);
    assert_eq!(app.table()["table"]["popover"], Value::Null);

    // Oriente's Terror from its popover after another Resource transfer (#171).
    for step in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(step);
    }
    app.choose("terror:oriente");
    let panel = app.table();
    assert_eq!(panel["observation"]["standings"][1]["score"], 10);
    assert_map_agrees(&panel);
    assert_eq!(target_state(&panel, "oriente"), "not-involved");
    app.capture("after-oriente-terror-from-popover");

    // Removal mode pauses space targeting; a removal can leave a space with no remedy.
    app.choose("remove");
    inert(&mut app, "santiago");
    app.remove("santiago:active", 1);
    app.choose("done-removal");
    let removed = app.table();
    // 1 Guerrilla does not exceed 1 Police: Kidnap is gone, Terror there resolved.
    assert_map_agrees(&removed);
    assert_eq!(target_state(&removed, "santiago"), "not-involved");
    inert(&mut app, "santiago");
    app.capture("after-removal");

    app.choose("end-terror");
    assert_eq!(app.table()["table"]["map_targets"], Value::Null);
    inert(&mut app, "oriente");
    app.capture("ended");
    app.quit();

    // A changed highlight refuses at launch, before any save is touched.
    let changed_art = tempfile::tempdir().unwrap();
    for line in cuba_libre_unfolded::assets::MANIFEST
        .lines()
        .chain(cuba_libre_unfolded::assets::STATUS_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::VICTORY_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::MAIN_VIEW_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::TERRAIN_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::TERROR_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::TOP_MANIFEST.lines())
        .chain(cuba_libre_unfolded::assets::HIGHLIGHT_MANIFEST.lines())
    {
        let (_, path) = line.split_once("  ").unwrap();
        let destination = changed_art
            .path()
            .join(path.strip_prefix("art/atlas/").unwrap());
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::copy(path, destination).unwrap();
    }
    let highlight = changed_art
        .path()
        .join("atlas-highlight-blocked-oriente.png");
    let mut bytes = std::fs::read(&highlight).unwrap();
    bytes[100] ^= 1;
    std::fs::write(&highlight, bytes).unwrap();
    let saved = std::fs::read(&app.save).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
        .args([
            "--cards",
            app.cards.to_str().unwrap(),
            "--art",
            changed_art.path().to_str().unwrap(),
            "--save",
            app.save.to_str().unwrap(),
            "--agent-seat",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("atlas-highlight-blocked-oriente.png"),
        "{stderr}"
    );
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    std::fs::write(app.root.join("changed-highlight.stderr"), output.stderr).unwrap();
}

/// The space popover against its layout record (`art/atlas/atlas-popover.layout.json`,
/// the HF-A master A-P1): Santiago at revision 1, Kidnap chosen and Terror not yet, at
/// 3840x2160 (the reference x 1.6875), within the 4 px of the transfer modal's check.
/// Parts that hold wrapped text are compared on the edges the text does not move,
/// because Bevy's Lato metrics differ from FigCraft's: the card and the chosen row on
/// left, top and right; the button on left, right and height; the second divider on
/// left, right and height; the other row and the footer on left and right.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained screenshots separately"]
fn native_space_popover_matches_layout() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/review-fix-2"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("popover-layout-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Popover layout evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    app.activate("space:santiago", 1);
    let view = app.table();
    app.capture("santiago-popover-3840");
    let popover = &view["table"]["popover"];
    assert_eq!(popover["pinned"], true, "{popover}");
    let record: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-popover.layout.json")).unwrap();
    let s = (3840f64 / 1920.).min(2160. / 1280.);
    let parts = popover["parts"].as_array().unwrap();
    let drawn = |name: &str| {
        let found: Vec<_> = parts.iter().filter(|p| p["part"] == name).collect();
        assert_eq!(found.len(), 1, "one {name}: {parts:?}");
        rect_of(&found[0]["bounds"])
    };
    let card = drawn("popover-card");
    let mut report = vec![];
    for (name, bounds) in record["parts"].as_object().unwrap() {
        let b: Vec<f64> = bounds
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap() * s)
            .collect();
        let want = [
            card[0] + b[0],
            card[1] + b[1],
            card[0] + b[0] + b[2],
            card[1] + b[1] + b[3],
        ];
        let got = drawn(name);
        let edges: &[usize] = match name.as_str() {
            "popover-card" | "popover-row-chosen" => &[0, 1, 2],
            "popover-row" | "popover-footer" => &[0, 2],
            "popover-commit" | "popover-divider:1" => &[0, 2],
            _ => &[0, 1, 2, 3],
        };
        let mut worst = edges
            .iter()
            .map(|&i| (got[i] - want[i]).abs())
            .fold(0., f64::max);
        if matches!(name.as_str(), "popover-commit" | "popover-divider:1") {
            worst = worst.max(((got[3] - got[1]) - (want[3] - want[1])).abs());
        }
        report.push((worst, format!("{name}: {worst:.1} px {got:?} vs {want:?}")));
    }
    let text: Vec<_> = report.iter().map(|(_, line)| line.clone()).collect();
    std::fs::write(app.root.join("layout-deltas.txt"), text.join("\n")).unwrap();
    for (worst, line) in &report {
        assert!(*worst <= 4., "{line}");
    }
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; compare with art/proposals/issue-66/hf-a-survey-ink-16x9.jpg"]
fn native_map_targets_at_the_owner_s_aspect() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-72"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("targets-16x9-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("targets.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Map targeting 16:9 evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    let view = app.table();
    assert_map_agrees(&view);
    assert_counts_fit_roundels(&view);
    app.capture("terror-zero-3840x2160");
    app.activate("space:santiago", 1);
    let view = app.table();
    assert_eq!(view["table"]["popover"]["pinned"], true);
    // The card keeps the layout's proportions at this scale: 340 reference pixels.
    let [left, _, right, _] = rect_of(&view["table"]["popover"]["bounds"]);
    let scale = (3840f64 / 1920.).min(2160. / 1280.);
    assert!(
        (right - left - 340. * scale).abs() <= 2.,
        "{}",
        view["table"]["popover"]
    );
    app.capture("santiago-popover-3840x2160");
    app.quit();
}

/// #69: the selected AC-B action choice. Native placement matches the FigCraft layout
/// record within 2 px at 3840×2160 (the owner's display: the 6144×3456 frame ×0.625).
/// Every option, its briefing, the pin, the commit, the BRIEFING ribbon and its tabs
/// are reached by point, activate and key. Briefing values agree with the observation
/// before and after a transfer, a Terror and a removal, and no briefing recommends a
/// move.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained action-choice captures"]
fn native_action_choice_matches_layout_and_briefs_every_option() {
    /// The opening list draws each status label inside its single-line pill.
    fn assert_opening_pill_labels_fit(view: &Value) {
        for part in view["table"]["choice_parts"].as_array().unwrap() {
            let name = part["part"].as_str().unwrap();
            if name.starts_with("pill:") && !name.ends_with("-label") {
                let [left, top, right, bottom] = rect_of(&part["bounds"]);
                let label = choice_part(view, &format!("{name}-label"));
                let [x0, y0, x1, y1] = rect_of(&label["bounds"]);
                assert!(
                    x0 >= left && y0 >= top && x1 <= right && y1 <= bottom,
                    "{name}: label {} at {:?} extends outside pill {:?}",
                    label["text"],
                    label["bounds"],
                    part["bounds"]
                );
            }
        }
    }

    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-69"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("ac-b-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS")
            .expect("Set CUBA_TEST_CARDS")
            .into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("ac-b.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("AC-B evidence: {}", app.root.display());
    let layout: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-action-choice.layout.json")).unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let part = |view: &Value, name: &str| -> [f64; 4] {
        let found = view["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("no native part {name}"))
            .clone();
        rect_of(&found["bounds"])
    };
    // Both Event texts (#503, #504), Rally (#522), Attack (#543), and March (#546) are now
    // playable on Alberto Bayo. Their old inspection-only pills must be absent.
    const FORMER_INSPECTION_PILLS: [&str; 7] = [
        "pill:event:unshaded",
        "pill:event:shaded",
        "pill:event:unshaded-label",
        "pill:event:shaded-label",
        "pill:rally",
        "pill:attack",
        "pill:march",
    ];
    let has_part = |view: &Value, name: &str| {
        view["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == name)
    };
    // Each group's edges: left, top, right, bottom, or the horizontal centre (4).
    let compare = |view: &Value, group: &Value, edges: &[usize]| {
        let pass_row = layout["parts"]["option:pass"].as_array().unwrap();
        let pass_label = layout["text"]["option:pass-label"].as_array().unwrap();
        let playable_label_dx = pass_label[0].as_f64().unwrap() - pass_row[0].as_f64().unwrap();
        let playable_label_dy = pass_label[1].as_f64().unwrap() - pass_row[1].as_f64().unwrap();
        for (name, r) in group.as_object().unwrap() {
            if FORMER_INSPECTION_PILLS.contains(&name.as_str()) {
                assert!(
                    !has_part(view, name),
                    "{name} must be absent now that its opening row is playable"
                );
                continue;
            }
            let r: Vec<f64> = if name == "option:event:unshaded-label" {
                // #504 promoted opening unshaded Event from an inspection-only row to a
                // playable row, so its label uses the playable row inset (same as Pass).
                let row = layout["parts"]["option:event:unshaded"].as_array().unwrap();
                let orig = r.as_array().unwrap();
                vec![
                    (row[0].as_f64().unwrap() + playable_label_dx) * ratio,
                    (row[1].as_f64().unwrap() + playable_label_dy) * ratio,
                    orig[2].as_f64().unwrap() * ratio,
                    orig[3].as_f64().unwrap() * ratio,
                ]
            } else {
                r.as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap() * ratio)
                    .collect()
            };
            let expected = [r[0], r[1], r[0] + r[2], r[1] + r[3], r[0] + r[2] / 2.];
            let n = part(view, name);
            let native = [n[0], n[1], n[2], n[3], (n[0] + n[2]) / 2.];
            for &edge in edges {
                assert!(
                    (native[edge] - expected[edge]).abs() <= 2.,
                    "{name} edge {edge}: native {n:?} differs from layout {expected:?} by more than 2 px"
                );
            }
        }
    };
    let briefing = |view: &Value| -> String {
        let shown = &view["table"]["briefing"];
        assert!(shown.is_object(), "no briefing shown: {}", view["table"]);
        shown["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                format!(
                    "{}: {}",
                    e["label"].as_str().unwrap(),
                    e["text"].as_str().unwrap()
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let no_advice = |words: &str| {
        let lower = words.to_lowercase();
        for advice in [
            "should",
            "recommend",
            "best",
            "better",
            "consider",
            "suggest",
            "you ",
        ] {
            assert!(!lower.contains(advice), "{advice}: {words}");
        }
    };
    let key = |app: &mut Native, key: &str, focused: Option<&str>| -> Value {
        let revision = app.table()["observation"]["revision"].as_u64().unwrap();
        let mut request = json!({"op":"key","revision":revision,"key":key});
        if let Some(focused) = focused {
            request["focused"] = json!(focused);
        }
        app.request(request, true);
        app.request(json!({"op":"settle"}), true);
        app.table()
    };
    app.launch_size("3840x2160");
    let open = app.observe();
    assert_eq!(open["observation"]["action"], "Open");
    assert_eq!(open["table"]["briefing"], Value::Null);
    let part_text = |view: &Value, name: &str| -> Value {
        view["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["part"] == name)
            .unwrap()["text"]
            .clone()
    };
    assert_eq!(
        part_text(&open, "choice-commit-label"),
        "Click an option to choose it"
    );

    // Hover: every listed option opens its briefing, unpinned, without changing the
    // match; none recommends a move.
    let options: Vec<String> = open["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            c["id"]
                .as_str()
                .unwrap()
                .split_once(':')
                .unwrap()
                .1
                .to_owned()
        })
        .collect();
    assert_eq!(options.len(), 11);
    for option in &options {
        let view = app.point(&format!("option:{option}"));
        let view = if view["table"]["briefing"].is_object() {
            view
        } else {
            app.observe()
        };
        assert_eq!(
            view["table"]["briefing"]["option"],
            option.as_str(),
            "{option}"
        );
        assert_eq!(view["table"]["briefing"]["pinned"], false);
        assert_briefing_lines_fit(&view);
        let words = briefing(&view);
        assert!(words.contains("26July has 0"), "{option}: {words}");
        no_advice(&words);
        assert_eq!(view["observation"], open["observation"]);
        if option == "march" {
            assert_eq!(view["table"]["briefing"]["title"], "March · Operation");
            assert!(words.contains("0 per economic center"), "{words}");
            assert!(!words.contains("not in this task"), "{words}");
        }
        if matches!(option.as_str(), "pass" | "rally" | "march") {
            app.capture(&format!("hover-{}", option.replace(':', "-")));
        }
    }
    // Pass keeps its exact numbers (R 2.3.3).
    app.activate("option:pass", 0);
    let pass = app.table();
    assert_eq!(pass["table"]["choice"]["pinned"], "pass");
    // Since #360 its commit is an ON COMMIT list of the authority's items, before
    // the labelled rule notes (the 0577 review's item 8).
    assert!(briefing(&pass).contains("ON COMMIT: "));
    assert_eq!(
        pass["table"]["briefing"]["entries"][0]["items"],
        json!([
            "26July Resources 0 → 1",
            "Records Pass (R 2.3.3)",
            "26July stays Eligible for card 18"
        ])
    );
    assert_eq!(
        part_text(&pass, "choice-commit-label"),
        "Pass · +1 Resource"
    );
    app.capture("pass-pinned");

    // Terror pinned is the layout's 16:9 frame.
    app.activate("option:terror", 0);
    let pinned = app.table();
    assert_eq!(pinned["table"]["briefing"]["option"], "terror");
    assert_eq!(pinned["table"]["briefing"]["pinned"], true);
    assert_eq!(part_text(&pinned, "choice-commit-label"), "Choose Terror");
    assert_opening_pill_labels_fit(&pinned);
    compare(&pinned, &layout["parts"], &[0, 1, 2, 3]);
    compare(&pinned, &layout["stretched"], &[0, 1, 2]);
    compare(&pinned, &layout["text"], &[0, 1]);
    compare(&pinned, &layout["right_text"], &[1, 2]);
    compare(&pinned, &layout["centered_text"], &[1, 4]);
    for pill in FORMER_INSPECTION_PILLS {
        assert!(
            !has_part(&pinned, pill),
            "{pill} must be absent now that its opening row is playable"
        );
    }
    assert!(
        pinned["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|choice| choice["id"] == "0:attack" && choice["supported"] == true)
    );
    assert_eq!(
        part_text(&pinned, "pill:attack:ambush-label"),
        "DURING ATTACK"
    );
    let terror = briefing(&pinned);
    // R 3.3.4 charges 26July one Resource per Terror space.
    assert_eq!(
        part_text(&pinned, "option:terror-value"),
        "1 Resource per space"
    );
    for fact in [
        "COST: 1 Resource per City or Province · 26July has 0.",
        "NEXT: Directorio, 2nd Eligible: Pass or a Limited Operation; after Kidnap, also card 17's Event",
    ] {
        assert!(terror.contains(fact), "{fact}: {terror}");
    }
    app.capture("terror-pinned");

    // Keyboard: Tab focuses Pass and shows its briefing; Enter pins it; Escape unpins.
    let focused = key(&mut app, "Tab", None);
    assert_eq!(focused["table"]["choice"]["focus"], "option:pass");
    assert_eq!(focused["table"]["briefing"]["option"], "pass");
    let pinned_pass = key(&mut app, "Enter", Some("option:pass"));
    assert_eq!(pinned_pass["table"]["choice"]["pinned"], "pass");
    app.capture("keyboard-pass-pinned");
    let unpinned = key(&mut app, "Escape", None);
    assert_eq!(unpinned["table"]["choice"]["pinned"], Value::Null);
    // Tab on to Terror, pin it, then to the commit, which Enter presses.
    for _ in 0..9 {
        key(&mut app, "Tab", None);
    }
    let on_terror = key(&mut app, "Enter", Some("option:terror"));
    assert_eq!(on_terror["table"]["choice"]["pinned"], "terror");
    key(&mut app, "Tab", None);
    let on_commit = key(&mut app, "Tab", None);
    assert_eq!(on_commit["table"]["choice"]["focus"], "0:terror");
    let chosen = key(&mut app, "Enter", Some("0:terror"));
    assert_eq!(chosen["observation"]["action"], "Terror");
    assert_eq!(chosen["observation"]["executing"], "M26");
    assert_eq!(chosen["table"]["briefing"], Value::Null);

    // During Terror: the ribbon reopens the briefings, with Kidnap and Terror tabs.
    let ribbon = part(&chosen, "briefing-ribbon");
    let expected = &layout["execution"]["parts"]["briefing-ribbon"];
    assert!((ribbon[0] - expected[0].as_f64().unwrap() * ratio).abs() <= 2.);
    app.activate("briefing-ribbon", 1);
    let reopened = app.table();
    assert_eq!(reopened["table"]["briefing"]["option"], "terror");
    assert_eq!(
        reopened["table"]["briefing"]["tabs"],
        json!(["terror:kidnap", "terror"])
    );
    compare(&reopened, &layout["execution"]["parts"], &[0, 1, 2, 3]);
    compare(&reopened, &layout["execution"]["text"], &[0, 1]);
    app.capture("ribbon-terror");
    let kidnap = app.activate("briefing-tab:kidnap", 1);
    assert_eq!(kidnap["table"]["briefing"]["option"], "terror:kidnap");
    let words = briefing(&kidnap);
    // Before Kidnap opens, what the roll would take is a rule note under ROLL, in
    // the authority's words (R 4.3.3: a die 1–6 against Government's 6): opening
    // Kidnap commits no roll, so the tab lists nothing ON COMMIT (final review S2).
    let entries = kidnap["table"]["briefing"]["entries"].as_array().unwrap();
    assert!(
        entries.iter().all(|e| e["line_kind"] != "on-commit-result"),
        "{words}"
    );
    let roll = entries.iter().find(|e| e["label"] == "ROLL").unwrap();
    assert_eq!(roll["line_kind"], "rule-note", "{words}");
    assert_eq!(
        roll["text"],
        "26July takes 1–6 Resources from Government by the die, at least 1"
    );
    no_advice(&words);
    app.capture("ribbon-kidnap");
    // The tag closes and reopens from the ribbon by key, too.
    let closed = key(&mut app, "Escape", None);
    assert_eq!(closed["table"]["briefing"], Value::Null);
    // Tab passes the execution panel's steps and commit before the ribbon (#84).
    let mut focus = Value::Null;
    for _ in 0..12 {
        focus = key(&mut app, "Tab", None)["table"]["choice"]["focus"].clone();
        if focus == "briefing-ribbon" {
            break;
        }
    }
    assert_eq!(focus, "briefing-ribbon");
    let opened = key(&mut app, "Enter", Some("briefing-ribbon"));
    assert_eq!(opened["table"]["briefing"]["option"], "terror:kidnap");
    key(&mut app, "Tab", None);
    let on_tab = key(&mut app, "Tab", None);
    assert_eq!(on_tab["table"]["choice"]["focus"], "briefing-tab:terror");
    let terror_tab = key(&mut app, "Enter", Some("briefing-tab:terror"));
    assert_eq!(terror_tab["table"]["briefing"]["option"], "terror");

    // Agreement after a transfer: Government gives 2 (6 → 4, 26July 0 → 2).
    // Pinning a step takes the tag's place from the ribbon's (EX-A, #84), so the
    // ribbon reopens it afterwards.
    for action in ["transfer", "ask:0:2", "authorize:2"] {
        app.choose(action);
    }
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate("briefing-ribbon", rev);
    let after = app.table();
    assert_eq!(after["observation"]["resources"], json!([4, 2, 5, 15]));
    assert!(
        briefing(&after).contains("26July has 2."),
        "{}",
        briefing(&after)
    );
    let rev = after["observation"]["revision"].as_u64().unwrap();
    let shown = app.activate("briefing-tab:kidnap", rev);
    // A die 1–6 against Government's 4 takes 1–4 (R 4.3.3).
    let roll = shown["table"]["briefing"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["label"] == "ROLL")
        .cloned()
        .unwrap_or_else(|| panic!("{}", briefing(&shown)));
    assert_eq!(
        roll["text"],
        "26July takes 1–4 Resources from Government by the die, at least 1"
    );
    app.capture("after-transfer-kidnap");
    // After a Terror: 26July paid 1 (2 → 1).
    app.choose("terror:oriente");
    let after = app.table();
    assert_eq!(after["observation"]["resources"][1], 1);
    if after["table"]["choice"]["ribbon"] != true {
        app.activate(
            "briefing-ribbon",
            after["observation"]["revision"].as_u64().unwrap(),
        );
    }
    app.activate(
        "briefing-tab:terror",
        after["observation"]["revision"].as_u64().unwrap(),
    );
    let words = briefing(&app.table());
    assert!(words.contains("26July has 1."), "{words}");
    app.capture("after-terror");
    // After removing a Santiago Guerrilla, Kidnap is no longer possible there: 1
    // Guerrilla does not outnumber 1 Police (R 4.3.3).
    // #73: removal is on the map; the open tag covers Santiago, so Escape closes it
    // first, and the ribbon reopens it afterwards.
    app.choose("remove");
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    app.remove("santiago:underground", 1);
    app.choose("done-removal");
    let after = app.table();
    let rev = after["observation"]["revision"].as_u64().unwrap();
    if after["table"]["choice"]["ribbon"] != true {
        app.activate("briefing-ribbon", rev);
    }
    app.activate("briefing-tab:kidnap", rev);
    let view = app.table();
    let words = briefing(&view);
    let kidnap = view["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":kidnap"))
        .unwrap()
        .clone();
    assert_eq!(kidnap["supported"], false);
    let reason = kidnap["explanation"].as_str().unwrap();
    assert!(reason.starts_with("1 Underground Guerrilla vs 1 Police; must outnumber."));
    assert!(
        words.contains(
            "STATUS: Unavailable now. 1 Underground Guerrilla vs 1 Police; must outnumber."
        ),
        "{words}"
    );
    assert!(!words.contains("Santiago"), "{words}");
    app.capture("after-removal-kidnap");
    app.quit();
}
/// #84: the EX-A execution panel against its FigCraft layout record at 3840×2160,
/// within the 2 px the other layout comparisons use, and every step's tag before its
/// committing click: Terror's targets by space picks and their record lines (#171),
/// Kidnap opened (Roll and Cancel), End Terror's previews and its owed pill, the clash
/// rule with a space popover, Escape and an outside click, the keyboard, and the
/// ended panel.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained execution-panel captures"]
fn native_execution_panel_matches_layout_and_previews_every_step() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-84"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("ex-a-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS")
            .expect("Set CUBA_TEST_CARDS")
            .into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("ex-a.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("EX-A evidence: {}", app.root.display());
    let layout: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-execution.layout.json")).unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let parts =
        |view: &Value| -> Vec<Value> { view["table"]["choice_parts"].as_array().unwrap().clone() };
    let part = |view: &Value, name: &str| -> Value {
        parts(view)
            .into_iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("no native part {name}: {}", view["table"]["choice_parts"]))
    };
    // Each group's edges: left, top, right, bottom, or the horizontal centre (4).
    let compare = |view: &Value, group: &Value, edges: &[usize]| {
        for (name, r) in group.as_object().unwrap() {
            let r: Vec<f64> = r
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() * ratio)
                .collect();
            let expected = [r[0], r[1], r[0] + r[2], r[1] + r[3], r[0] + r[2] / 2.];
            let n = rect_of(&part(view, name)["bounds"]);
            let native = [n[0], n[1], n[2], n[3], (n[0] + n[2]) / 2.];
            for &edge in edges {
                assert!(
                    (native[edge] - expected[edge]).abs() <= 2.,
                    "{name} edge {edge}: native {n:?} differs from layout {expected:?} by more than 2 px"
                );
            }
        }
    };
    let words = |view: &Value, name: &str| -> String {
        part(view, name)["text"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let key = |app: &mut Native, key: &str, focused: Option<&str>| -> Value {
        let revision = app.table()["observation"]["revision"].as_u64().unwrap();
        let mut request = json!({"op":"key","revision":revision,"key":key});
        if let Some(focused) = focused {
            request["focused"] = json!(focused);
        }
        app.request(request, true);
        app.request(json!({"op":"settle"}), true);
        app.table()
    };
    let rev = |view: &Value| view["observation"]["revision"].as_u64().unwrap();
    app.launch_size("3840x2160");
    app.choose("terror");

    // Terror chosen at 0 Resources (EX-A state 1): every step is listed and named for
    // the seat; Terror's targets are no steps (#171), and the first section sends the
    // player to the map; nothing is pinned.
    let chosen = app.table();
    let controls = |view: &Value| -> Vec<String> {
        view["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["name"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    for step in [
        "kidnap",
        "transfer",
        "remove",
        "end-terror",
        "back-to-choice",
    ] {
        assert!(
            controls(&chosen).contains(&format!("step:{step}")),
            "step:{step}"
        );
    }
    assert!(
        controls(&chosen)
            .iter()
            .all(|c| !c.starts_with("step:terror")),
        "{:?}",
        controls(&chosen)
    );
    let map_line = "Choose a space on the map; its popover pays and resolves.";
    assert_eq!(words(&chosen, "terror-map-line"), map_line);
    // R 3.3.4 for 26July at the opening: Oriente Passive → Active Opposition,
    // Santiago Neutral → Passive Opposition.
    let oriente = "Terror in Oriente · paid 1 Resource · 1 Guerrilla Activated · Terror marker placed · now Active Opposition";
    let santiago = "Terror in Santiago de Cuba · paid 1 Resource · 1 Guerrilla Activated · Terror marker placed · now Passive Opposition";
    // The record lines as drawn, top to bottom.
    let records = |view: &Value| -> Vec<String> {
        let mut lines: Vec<(f64, String)> = parts(view)
            .into_iter()
            .filter(|p| p["part"].as_str().unwrap().starts_with("terror-record:"))
            .map(|p| {
                (
                    rect_of(&p["bounds"])[1],
                    // A long item breaks; its lines rejoin to the item.
                    p["text"].as_str().unwrap().replace('\n', " "),
                )
            })
            .collect();
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        lines.into_iter().map(|(_, text)| text).collect()
    };
    assert!(records(&chosen).is_empty());
    assert_eq!(
        words(&chosen, "execution-commit-label"),
        "Click a step to choose it"
    );
    assert_eq!(chosen["table"]["briefing"], Value::Null);
    app.capture("terror-chosen");
    // Oriente's Terror is blocked on the map: its popover gives the authority's reason
    // and remedy, and no button.
    app.activate("space:oriente", rev(&chosen));
    let blocked = app.table();
    let terror = popover_row(&blocked, "Terror");
    assert_eq!(terror["mark"], "not-yet", "{terror}");
    assert!(terror["button"].is_null(), "{terror}");
    assert!(
        terror["lines"]
            .to_string()
            .contains("Cost: 1 Resource per space (26July has 0)."),
        "{terror}"
    );
    assert!(
        terror["remedies"]
            .to_string()
            .contains("Request a Resource transfer"),
        "{terror}"
    );
    app.capture("oriente-blocked-popover");
    app.activate("space:oriente", rev(&chosen));
    assert_eq!(app.table()["table"]["popover"], Value::Null);

    // Funded by a Syndicate transfer, Oriente's Terror on the map: its popover shows
    // the authority's preview before its button commits it (Oriente Pop 2, Passive →
    // Active Opposition: standing 7 → 9, margin −8 → −6).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(action);
    }
    let funded = app.table();
    app.activate("space:oriente", rev(&funded));
    let preview = app.table();
    let terror = popover_row(&preview, "Terror");
    assert_eq!(terror["chosen"], true, "{terror}");
    assert_eq!(terror["button"], "Terror in Oriente · pay 1 Resource");
    for fact in [
        "26July Resources 1 → 0",
        "Oriente: Passive Opposition → Active Opposition",
        "26July 7 → 9 (margin -8 → -6)",
    ] {
        assert!(
            terror["lines"].to_string().contains(fact),
            "{fact}: {terror}"
        );
    }
    app.capture("oriente-preview-popover");
    app.choose("terror:oriente");
    let paid = app.table();
    assert_eq!(paid["observation"]["resources"], json!([6, 0, 5, 14]));
    assert_eq!(records(&paid), [oriente]);
    // Spec #353: the map line is an instruction, and the record is the DONE list's
    // item, in the authority's words, under its heading beside 26July's rule.
    assert_eq!(part(&paid, "terror-map-line")["line_kind"], "instruction");
    assert_eq!(
        part(&paid, "terror-record:oriente")["line_kind"],
        "done-result"
    );
    let done = |view: &Value| -> Value {
        view["table"]["result_lists"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["part"] == "results-label:done")
            .cloned()
            .unwrap_or(Value::Null)
    };
    assert_eq!(done(&paid)["items"], json!([oriente]));
    assert_eq!(done(&paid)["kind"], "done-result");
    app.capture("oriente-recorded");

    // Kidnap opened (EX-A state 3): its stakes stay pinned on the held step; Cancel
    // and Roll take the foot; the steps that wait are dimmed.
    app.choose("kidnap");
    let opened = app.table();
    assert_eq!(opened["table"]["choice"]["pinned"], "kidnap");
    assert_eq!(opened["table"]["briefing"]["option"], "kidnap");
    assert_eq!(
        words(&opened, "step:kidnap-pill-label"),
        "OPEN · NOTHING ROLLED"
    );
    compare(&opened, &layout["kidnap"]["images"], &[0, 1, 2, 3]);
    compare(&opened, &layout["kidnap"]["text"], &[0, 1]);
    compare(&opened, &layout["kidnap"]["right"], &[1, 2, 3]);
    compare(&opened, &layout["kidnap"]["centered_text"], &[1, 4]);
    // The execution panel's tag is drawn as every briefing tag is (#355): its lines
    // as broken, its title clear of its rule reference.
    assert_briefing_lines_fit(&opened);
    app.capture("kidnap-opened");
    // Before the roll its result is an ON COMMIT preview (spec #353): the proceeds
    // the die can take and what rolling before Santiago's Terror reserves.
    let commits = opened["table"]["briefing"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["line_kind"] == "on-commit-result")
        .cloned()
        .unwrap_or_else(|| panic!("no ON COMMIT list: {}", opened["table"]["briefing"]));
    assert_eq!(commits["label"], "ON COMMIT");
    assert_eq!(
        commits["items"][0],
        "26July takes 1–6 Resources from Government by the die, at least 1"
    );
    assert!(
        commits["items"][1]
            .as_str()
            .unwrap()
            .contains("reserved for its Terror"),
        "{commits}"
    );
    assert_eq!(done(&opened)["items"].as_array().unwrap().len(), 1);
    // Escape closes the tag; its row reopens it.
    let closed = key(&mut app, "Escape", None);
    assert_eq!(closed["table"]["briefing"], Value::Null);
    app.activate("step:kidnap", rev(&closed));
    assert_eq!(app.table()["table"]["briefing"]["option"], "kidnap");
    // The die-presented frame (#74), captured before Continue returns to the steps.
    // The table as the roll's settle gives it, the die landed (#314).
    let presented = app.choose("kidnap:roll");
    assert_eq!(
        presented["table"]["die"]["landed"], true,
        "{}",
        presented["table"]
    );
    app.capture("kidnap-die-presented");
    let rolled = app.activate("kidnap-die:continue", rev(&presented));

    // Santiago owed, End Terror pinned and refused: the layout's 16:9 frame (revision
    // 14 of #75's run, revised in #171). The owed Terror stays on End Terror's pill.
    let die = rolled["observation"]["kidnap"]["die"].as_u64().unwrap();
    assert_eq!(
        words(&rolled, "step:kidnap-pill-label"),
        format!("ROLLED {die}")
    );
    assert_eq!(
        words(&rolled, "step:back-to-choice-pill-label"),
        "NO LONGER OFFERED"
    );
    assert_eq!(
        words(&rolled, "step:end-terror-pill-label"),
        "NOT YET · SANTIAGO OWED"
    );
    assert_eq!(records(&rolled), [oriente]);
    // Once rolled, Kidnap is a DONE item in the step form: the die and what
    // Government paid (it had 6, so the die's whole face).
    let resource = if die == 1 { "Resource" } else { "Resources" };
    let kidnap =
        format!("Kidnap in Santiago de Cuba · rolled {die} · Government paid {die} {resource}");
    assert_eq!(done(&rolled)["items"], json!([oriente, kidnap]));
    assert_eq!(part(&rolled, "kidnap-record")["line_kind"], "done-result");
    let refusal = app.refuse("end-terror");
    assert!(refusal.contains("Resolve Santiago's Terror"), "{refusal}");
    let pinned = app.table();
    assert_eq!(pinned["table"]["briefing"]["option"], "end-terror");
    assert_eq!(pinned["table"]["briefing"]["pinned"], true);
    assert_eq!(
        words(&pinned, "execution-commit-label"),
        "End Terror is not available yet"
    );
    let end = tag_text(&pinned["table"]["briefing"]);
    for fact in [
        "NOT YET: ",
        "Santiago Terror is owed",
        "IN THIS TASK: Resolve Santiago's Terror",
    ] {
        assert!(end.contains(fact), "{fact}: {end}");
    }
    compare(&pinned, &layout["parts"], &[0, 1, 2, 3]);
    compare(&pinned, &layout["pills"], &[1, 2, 3]);
    compare(&pinned, &layout["stretched"], &[0, 1, 2]);
    compare(&pinned, &layout["text"], &[0, 1]);
    compare(&pinned, &layout["right_text"], &[1, 2]);
    compare(&pinned, &layout["centered_text"], &[1, 4]);
    app.capture("end-terror-owed-pinned-16x9");

    // The clash rule: a space popover wins over the step's tag, and the tag reopens
    // from its row, which closes the popover. Santiago's popover names what is owed
    // and holds the one button that pays it.
    app.activate("space:santiago", rev(&pinned));
    let popover = app.table();
    assert_eq!(
        popover["table"]["popover"]["space"], "santiago",
        "{}",
        popover["table"]
    );
    assert_eq!(popover["table"]["briefing"], Value::Null);
    assert_eq!(popover["table"]["choice"]["pinned"], Value::Null);
    let subtitle = popover["table"]["popover"]["card"]["subtitle"]
        .as_str()
        .unwrap();
    assert!(
        subtitle.ends_with("Santiago de Cuba Terror is owed"),
        "{subtitle}"
    );
    let terror = popover_row(&popover, "Terror");
    assert_eq!(terror["chosen"], true, "{terror}");
    assert_eq!(
        terror["button"],
        "Terror in Santiago de Cuba · pay 1 Resource"
    );
    let cost = format!("26July Resources {die} → {}", die - 1);
    for fact in [
        cost.as_str(),
        "Santiago de Cuba: Neutral → Passive Opposition",
        "26July 9 → 10 (margin -6 → -5)",
    ] {
        assert!(
            terror["lines"].to_string().contains(fact),
            "{fact}: {terror}"
        );
    }
    app.capture("popover-wins-santiago-owed");
    app.activate("step:end-terror", rev(&pinned));
    let reopened = app.table();
    assert_eq!(reopened["table"]["popover"], Value::Null);
    assert_eq!(reopened["table"]["briefing"]["option"], "end-terror");
    // A click on the map outside the tag closes it.
    app.activate("space:havana", rev(&pinned));
    let outside = app.table();
    assert_eq!(outside["table"]["briefing"], Value::Null);
    assert_eq!(outside["observation"], pinned["observation"]);

    // The keyboard (#168): Tab passes the panel's steps to Santiago, Enter opens its
    // popover, Tab reaches its button, which Enter presses.
    let mut view = outside;
    for _ in 0..12 {
        if view["table"]["choice"]["focus"] == "space:santiago" {
            break;
        }
        view = key(&mut app, "Tab", None);
    }
    assert_eq!(view["table"]["choice"]["focus"], "space:santiago");
    let open = key(&mut app, "Enter", Some("space:santiago"));
    assert_eq!(open["table"]["popover"]["space"], "santiago");
    let mut view = open;
    for _ in 0..6 {
        if view["table"]["choice"]["focus"] == "popover:commit" {
            break;
        }
        view = key(&mut app, "Tab", None);
    }
    assert_eq!(view["table"]["choice"]["focus"], "popover:commit");
    let paid = key(&mut app, "Enter", Some("popover:commit"));
    assert_eq!(paid["observation"]["owed_terror"], Value::Null);
    assert_eq!(paid["observation"]["resources"][1], die - 1);
    // Each resolved Terror with what it paid, in the order resolved.
    assert_eq!(records(&paid), [oriente, santiago]);
    assert_eq!(words(&paid, "terror-map-line"), map_line);
    app.capture("both-recorded");

    // End Terror after Kidnap, then inspect the recorded result from Directorio's
    // action panel.
    let end = app.tag("end-terror", "end-terror-after-kidnap");
    for fact in [
        "Records Operation + Special Activity (R 2.3.4)",
        "EVENT FOR DIRECTORIO",
        "26July becomes Ineligible for card 18",
    ] {
        assert!(end.contains(fact), "{fact}: {end}");
    }
    app.choose("end-terror");
    let ended = app.table();
    assert_eq!(ended["observation"]["finished"], true);
    assert_eq!(words(&ended, "choice-heading"), "Directorio's options");
    app.activate("option:event:unshaded", rev(&ended));
    let result = tag_text(&app.table()["table"]["briefing"]);
    assert!(result.contains(&format!("Kidnap rolled {die}")), "{result}");
    app.capture("ended");
    app.quit();
}

/// The owner's clash rule (#58, carried to #69 and #72): while a space popover is
/// open it wins over the AC-B briefing tag; opening the popover closes the tag, which
/// reopens from the BRIEFING ribbon (checked in the AC-B test above). Neither changes
/// the match. Pan the map at 3840×2160 so the tag covers Oriente's target and leaves
/// Santiago's target exposed. Both are blocked at 0 Resources.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained clash captures"]
fn native_space_popover_closes_the_briefing_tag() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-69"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("clash-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS")
            .expect("Set CUBA_TEST_CARDS")
            .into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("clash.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Clash rule evidence: {}", app.root.display());
    app.launch_size("3840x2160");
    app.choose("terror");
    let rev = app.table()["observation"]["revision"].as_u64().unwrap();
    for _ in 0..2 {
        app.request(json!({"op":"key","revision":rev,"key":"KeyW"}), true);
    }
    app.activate("briefing-ribbon", rev);
    let tag = app.table();
    assert_eq!(tag["table"]["briefing"]["option"], "terror");
    assert_eq!(tag["table"]["choice"]["ribbon"], true);
    app.capture("clash-tag-open");
    // A click through the open tag reaches nothing on the map.
    let covered = app.request(
        json!({"op":"activate","revision":rev,"component":"space:oriente"}),
        false,
    );
    assert!(
        covered["error"]
            .as_str()
            .unwrap()
            .contains("not component space:oriente"),
        "{}",
        covered["error"]
    );
    let saved = std::fs::read(&app.save).unwrap();
    app.activate("space:santiago", rev);
    let popover = app.table();
    assert_eq!(popover["table"]["popover"]["pinned"], true);
    assert_eq!(popover["table"]["popover"]["space"], "santiago");
    assert_eq!(popover["table"]["briefing"], Value::Null);
    assert_eq!(popover["table"]["choice"]["ribbon"], false);
    assert_eq!(popover["observation"]["revision"], rev);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture("clash-popover-closes-tag");
    // Clicking Santiago again closes its popover. The next click reopens it.
    app.activate("space:santiago", rev);
    assert_eq!(app.table()["table"]["popover"], Value::Null);
    app.activate("space:santiago", rev);
    assert_eq!(app.table()["table"]["popover"]["space"], "santiago");

    // Orchestrator implementation judgement (#58 carry-forward): whichever opened
    // last wins, and the tag closes by Escape or a click on the map outside it.
    // Opening the tag from the ribbon closes the open popover.
    app.activate("briefing-ribbon", rev);
    let reopened = app.table();
    assert_eq!(reopened["table"]["choice"]["ribbon"], true);
    assert_eq!(reopened["table"]["popover"], Value::Null);
    app.capture("clash-tag-closes-popover");
    // Escape closes the tag; the targets under it are clickable again.
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    let escaped = app.table();
    assert_eq!(escaped["table"]["choice"]["ribbon"], false);
    assert_eq!(escaped["table"]["briefing"], Value::Null);
    app.activate("space:oriente", rev);
    assert_eq!(app.table()["table"]["popover"]["space"], "oriente");
    // A click on the map outside the tag closes it too, and changes nothing else.
    app.activate("briefing-ribbon", rev);
    assert_eq!(app.table()["table"]["popover"], Value::Null);
    app.activate("space:camaguey-city", rev);
    let outside = app.table();
    assert_eq!(outside["table"]["choice"]["ribbon"], false);
    assert_eq!(outside["table"]["briefing"], Value::Null);
    assert_eq!(outside["table"]["popover"], Value::Null);
    assert_eq!(outside["observation"], popover["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.activate("space:oriente", rev);
    assert_eq!(app.table()["table"]["popover"]["space"], "oriente");
    app.capture("clash-map-click-closed-tag");
    // Escape closes an open space popover as it closes the tag (#75), deciding nothing.
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    let escaped = app.table();
    assert_eq!(escaped["table"]["popover"], Value::Null);
    assert_eq!(escaped["observation"], popover["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.capture("clash-escape-closed-popover");
    app.quit();
}

/// Rows of the shown piece popover as one text, for checking previewed facts.
fn popover_text(view: &Value) -> String {
    view["table"]["popover"]["card"]["rows"][0]["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("no piece popover: {}", view["table"]["popover"]))
        .iter()
        .map(|l| l[1].as_str().unwrap().to_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Removal mode's map agrees with the authority: a marker under each 26July group in
/// the state its choices give, and the veil on exactly the spaces holding no 26July
/// piece; no space rule shows.
fn assert_removal_map_agrees(view: &Value) {
    let removal = &view["table"]["removal"];
    let choices = view["observation"]["choices"].as_array().unwrap();
    let mut expected = vec![];
    for piece in removal["pieces"].as_array().unwrap() {
        let supported = piece["choices"].as_array().unwrap().iter().any(|id| {
            choices
                .iter()
                .any(|c| c["id"] == *id && c["supported"] == true)
        });
        let mark = if supported { "removable" } else { "protected" };
        assert_eq!(piece["mark"], mark, "{piece}");
        expected.push(json!({
            "piece": format!("{}:{}", piece["space"].as_str().unwrap(), piece["group"].as_str().unwrap()),
            "file": format!("atlas-piece-{mark}.png"),
        }));
    }
    let mut shown: Vec<Value> = view["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            // Each marker is on screen, under its piece.
            assert!(m["at"].is_array(), "{m}");
            json!({"piece": m["piece"], "file": m["file"]})
        })
        .collect();
    let key = |v: &Value| v["piece"].to_string();
    expected.sort_by_key(key);
    shown.sort_by_key(key);
    assert_eq!(shown, expected);
    let highlights: Vec<&str> = view["table"]["highlights"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h.as_str().unwrap())
        .collect();
    // Since #167 each dimmed space shows its own veil, and nothing else shows.
    let mut veils: Vec<String> = removal["dimmed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| format!("atlas-highlight-veil-{}.png", d.as_str().unwrap()))
        .collect();
    veils.sort();
    assert_eq!(highlights, veils);
}

/// The seat clock runs at 60 Hz and capture freezes it. Three steps per sample
/// visits every 16 Hz frame in the three-second loop, including full contraction.
fn assert_home_base_clearance(app: &mut Native) {
    let view = app.table();
    let at = &view["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|marker| marker["piece"] == "sierra-maestra:base")
        .unwrap()["at"];
    let x = at[0].as_f64().unwrap().round() as u32;
    let y = at[1].as_f64().unwrap().round() as u32;
    let before = image::open(app.root.join("home-before-removal.png"))
        .unwrap()
        .to_rgb8();
    // At Home this horizontal scan crosses the middle of the solid red Base.
    let red = |px| {
        let [r, g, b] = before.get_pixel(px, y).0;
        r > 90 && u16::from(r) > 2 * u16::from(g) && g.abs_diff(b) < 25
    };
    assert!(red(x), "expected the 26July Base at Home");
    let left = (x - 32..x).rev().find(|&px| !red(px)).unwrap();
    let right = (x + 1..x + 32).find(|&px| !red(px)).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("home-frame.png");
    for sample in 0..60 {
        app.request(json!({"op":"capture","path":path}), true);
        let frame = image::open(&path).unwrap().to_rgb8();
        for side in [x - 28..left, right + 1..x + 29] {
            for half in [y - 24..y - 2, y + 2..y + 25] {
                let mut visible = 0;
                for px in side.clone() {
                    for py in half.clone() {
                        let pixel = frame.get_pixel(px, py);
                        let [r, g, b] = pixel.0;
                        // Paper-coloured ink unique to the corners in this crop.
                        if r > 210
                            && g > 185
                            && r.saturating_sub(b) > 22
                            && pixel != before.get_pixel(px, py)
                        {
                            visible += 1;
                        }
                    }
                }
                assert!(
                    visible >= 2,
                    "Home Base corner lost at sample {sample}, {side:?} × {half:?}: {visible} paper pixels"
                );
            }
        }
        app.advance(3);
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained removal-mode captures against art/proposals/issue-66/hf-a-survey-ink-states.jpg"]
fn native_removal_mode_marks_pieces_and_removes_through_the_piece_popover() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-73"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("removal-mode-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("removal.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Removal mode evidence: {}", app.root.display());
    app.launch();
    app.choose("terror");
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(action);
    }
    app.choose("remove");
    // Entering: each own group is marked removable; every other space is dimmed.
    let mode = app.table();
    assert_removal_map_agrees(&mode);
    assert_eq!(mode["table"]["markers"].as_array().unwrap().len(), 3);
    assert_eq!(mode["table"]["map_targets"], Value::Null);
    // The panel offers only Done; the removals are on the map.
    let panel: Vec<&str> = mode["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["choice"] == true)
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(panel.iter().all(|c| !c.contains(":remove:")), "{panel:?}");
    assert!(
        panel.iter().any(|c| c.ends_with(":done-removal")),
        "{panel:?}"
    );
    app.capture("removal-mode");

    // Hovering a removable piece opens no popover (#58 story 49); a click opens it.
    let hovered = app.point(&format!("piece:{}", piece("santiago:underground")));
    assert_eq!(hovered["table"]["popover"], Value::Null, "{hovered}");
    let revision = mode["observation"]["revision"].as_u64().unwrap();
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let santiago = app.table();
    let card = &santiago["table"]["popover"]["card"];
    assert_eq!(santiago["table"]["popover"]["pinned"], true);
    assert_eq!(card["title"], "26July Guerrilla · Underground");
    assert_eq!(card["stepper"], json!({"value": 1, "max": 2, "count": 2}));
    // Removing 1 before Kidnap: 1 Guerrilla does not exceed 1 Police (R 4.3.3).
    let text = popover_text(&santiago);
    assert!(text.contains("Then unavailable: Kidnap"), "{text}");
    assert!(text.contains("Control: unchanged (Government)."), "{text}");
    assert_popover_placed(&santiago);
    assert!(assert_inline_emblems(&santiago) > 0);
    assert!(
        emblems_in(&santiago, "Control: unchanged (Government).")
            .contains(&"Government".to_owned())
    );
    app.capture("santiago-popover");

    // A quantity greater than one: the stepper chooses the authority's choice for 2.
    app.activate("popover:quantity:plus", revision);
    let two = app.table();
    assert_eq!(two["table"]["popover"]["card"]["stepper"]["value"], 2);
    assert_eq!(
        two["table"]["popover"]["card"]["rows"][0]["button"],
        "Remove 2 Guerrillas"
    );
    assert!(
        popover_text(&two)
            .contains("Santiago de Cuba: 2 Underground 26July Guerrillas return to Available")
    );
    app.capture("santiago-popover-two");
    // Back to 1, and Cancel closes it with nothing decided.
    app.activate("popover:quantity:minus", revision);
    assert_eq!(
        app.table()["table"]["popover"]["card"]["stepper"]["value"],
        1
    );
    let saved = std::fs::read(&app.save).unwrap();
    app.activate("popover:cancel", revision);
    let cancelled = app.table();
    assert_eq!(cancelled["table"]["popover"], Value::Null);
    assert_eq!(cancelled["observation"], mode["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    // Escape closes a piece popover as Cancel does (#75), deciding nothing.
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    assert_eq!(app.table()["table"]["popover"]["pinned"], true);
    app.request(json!({"op":"key","revision":revision,"key":"Escape"}), true);
    app.request(json!({"op":"settle"}), true);
    let escaped = app.table();
    assert_eq!(escaped["table"]["popover"], Value::Null);
    assert_eq!(escaped["observation"], mode["observation"]);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);

    // Removing a Santiago Guerrilla: Kidnap becomes unavailable, the mode stays open.
    app.remove("santiago:underground", 1);
    let one = app.table();
    assert_eq!(one["observation"]["removal"], "Selecting");
    assert_eq!(one["observation"]["map_piece_count"], 28);
    assert_eq!(one["table"]["popover"], Value::Null);
    assert_removal_map_agrees(&one);
    app.capture("after-santiago-removal");
    // Restart in removal mode after a removal: the same state, once.
    app.quit();
    app.launch();
    let resumed = app.observe();
    assert_eq!(resumed["observation"], one["observation"]);
    assert_removal_map_agrees(&resumed);

    // Removing the Base: 26July 7 → 6, Sierra Maestra uncontrolled.
    let revision = resumed["observation"]["revision"].as_u64().unwrap();
    app.point(&format!("piece:{}", piece("sierra-maestra:base")));
    app.activate(&format!("piece:{}", piece("sierra-maestra:base")), revision);
    let base = app.table();
    assert_eq!(base["table"]["popover"]["card"]["title"], "26July Base");
    assert_eq!(base["table"]["popover"]["card"]["stepper"], Value::Null);
    let text = popover_text(&base);
    assert!(
        text.contains("Sierra Maestra: 26July Control → none"),
        "{text}"
    );
    assert!(text.contains("26July 7 → 6 (margin -8 → -9)"), "{text}");
    app.capture("base-popover");
    let after = app.activate("popover:commit", revision);
    assert_eq!(after["observation"]["standings"][1]["score"], 6);
    // Sierra Maestra now holds no 26July piece, so it dims.
    assert_removal_map_agrees(&after);
    assert!(
        after["table"]["highlights"]
            .as_array()
            .unwrap()
            .contains(&json!("atlas-highlight-veil-sierra-maestra.png"))
    );
    app.capture("after-base-removal");

    // Done leaves the mode: the markers go and Terror targeting returns.
    app.settled_table();
    app.choose("done-removal");
    let done = app.table();
    assert_eq!(done["observation"]["removal"], Value::Null);
    assert_eq!(done["table"]["removal"], Value::Null);
    assert_eq!(done["table"]["markers"], json!([]));
    assert_map_agrees(&done);
    let kidnap = done["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":kidnap"))
        .unwrap()
        .clone();
    assert_eq!(kidnap["supported"], false);
    app.capture("done");
    app.quit();

    // The protected piece: after the Kidnap roll owes Santiago's Terror, one of the
    // two may go; the last shows its reason on hover, and a click opens nothing.
    app.save = app.root.join("protected.json");
    app.launch();
    for action in ["terror", "kidnap"] {
        app.choose(action);
    }
    app.roll();
    app.choose("remove");
    let owed = app.table();
    let revision = owed["observation"]["revision"].as_u64().unwrap();
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let limited = app.table();
    assert_eq!(
        limited["table"]["popover"]["card"]["stepper"],
        json!({"value": 1, "max": 1, "count": 2})
    );
    assert!(popover_text(&limited).contains("At most 1: the other is protected"));
    let controls: Vec<&str> = limited["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert!(!controls.contains(&"popover:quantity:plus"), "{controls:?}");
    app.capture("owed-stack-at-most-one");
    let last = app.activate("popover:commit", revision);
    assert_removal_map_agrees(&last);
    let marker = last["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["piece"] == "santiago:underground")
        .unwrap()
        .clone();
    assert_eq!(marker["file"], "atlas-piece-protected.png");
    let tag = app.point(&format!("piece:{}", piece("santiago:underground")));
    assert_eq!(tag["table"]["popover"]["kind"], "protected");
    assert_eq!(
        tag["table"]["popover"]["card"]["title"],
        "Protected · 26July Guerrilla"
    );
    assert!(popover_text(&tag).contains("accepted commitment policy"));
    app.capture("protected-tag");
    let saved = std::fs::read(&app.save).unwrap();
    let revision = last["observation"]["revision"].as_u64().unwrap();
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let clicked = app.table();
    assert_eq!(clicked["observation"], last["observation"]);
    assert_eq!(clicked["table"]["popover"], Value::Null);
    assert_eq!(std::fs::read(&app.save).unwrap(), saved);
    app.quit();

    // At the owner's aspect, for comparison with the selected design's states.
    app.save = app.root.join("owner-aspect.json");
    app.launch_size("3840x2160");
    app.choose("terror");
    app.capture("home-before-removal");
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        app.choose(action);
    }
    app.choose("remove");
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.capture("registration-home");
    assert_home_base_clearance(&mut app);
    // Pan east and south from Home before zooming. This keeps the Base between
    // the fixed side panels as the camera gets closer.
    for (key, taps) in [("KeyD", 19), ("KeyS", 5)] {
        for _ in 0..taps {
            app.request(json!({"op":"key","revision":revision,"key":key}), true);
        }
    }
    app.point("space:sierra-maestra");
    app.request(
        json!({"op":"scroll","revision":revision,"component":"space:sierra-maestra","y":16}),
        true,
    );
    app.advance(120);
    let close = app.point("area:propaganda");
    let at = close["table"]["markers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["piece"] == "sierra-maestra:base")
        .unwrap()["at"]
        .clone();
    let x = at[0].as_f64().unwrap().round() as u32;
    let y = at[1].as_f64().unwrap().round() as u32;
    assert!(
        x > 40 && x < 2880 && y > 140 && y < 1800,
        "Base covered or offscreen: {at}"
    );
    let badge = close["table"]["counts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "count:sierra-maestra M26 Base Ordinary")
        .unwrap();
    assert_eq!(badge["text"], "1");
    let [left, top, right, bottom] = rect_of(&badge["bounds"]);
    let mut prior = None;
    let mut moved = false;
    for sample in 0..6 {
        let name = format!("registration-close-{sample}");
        app.capture(&name);
        let image = image::open(app.root.join(format!("{name}.png"))).unwrap();
        // Sample the left edge of the Base and the interior of its quantity disc.
        // Both regions are on static land. Only the corners should move.
        let corners = image.crop_imm(x - 40, y - 30, 36, 60).to_rgb8();
        let numeral = image
            .crop_imm(
                left.ceil() as u32,
                top.ceil() as u32,
                (right - left).floor() as u32,
                (bottom - top).floor() as u32,
            )
            .to_rgb8();
        if let Some((first, count)) = &prior {
            moved |= first != &corners;
            assert_eq!(&numeral, count, "quantity changed during the removal loop");
        } else {
            prior = Some((corners, numeral));
        }
        app.advance(26);
    }
    assert!(moved, "the removal corners never moved outside the Base");
    app.request(json!({"op":"key","revision":revision,"key":"Home"}), true);
    app.request(json!({"op":"settle"}), true);
    app.activate(
        &format!("piece:{}", piece("santiago:underground")),
        revision,
    );
    let wide = app.table();
    let [left, _, right, _] = rect_of(&wide["table"]["popover"]["bounds"]);
    let scale = (3840f64 / 1920.).min(2160. / 1280.);
    assert!(
        (right - left - 340. * scale).abs() <= 2.,
        "{}",
        wide["table"]["popover"]
    );
    app.capture("removal-popover-3840x2160");
    app.quit();
}

/// The refined C Sequence of Play and Card Action Record (#502, PR #499) at 3840×2160:
/// - Opening and in-progress Terror (with Kidnap roll & transfer): empty action record,
///   pending choices stay in the execution panel.
/// - Operation Only (Terror without Kidnap): 392×430 panel, 1 row, pointer hover AND
///   keyboard Tab inspection, plus Limited Operation vs ordinary Operation briefing.
/// - Opening multi-Pass history (all four Pass): 1–4 chronological rows, non-null Pass
///   briefings on post-opening card 17 decisions, settled `CARD 18 · STARTING ELIGIBILITY`
///   spelling out `Eligible` for all four factions.
/// - Terror with Kidnap → Directorio Pass → Government Pass: 392×514 panel matching
///   `mixed-actions.png` and `inspecting-action-4k.png`, inspected by pointer AND Tab.
/// - Terror with Kidnap → Directorio Event (unshaded with free Rally grant via real
///   `cuba-player` socket, and shaded): matching observed ownership/order to the native
///   record, reopening mid-Event and after settlement, retaining the completed record
///   until advance, then starting Pact of Caracas with an empty record.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained refined C captures"]
fn native_eligibility_indicator_matches_layout_in_every_state() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-502"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("refined-c-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let cards: PathBuf = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS")
        .into();
    eprintln!("Refined C evidence: {}", root.display());

    let part_json = |view: &Value, name: &str| -> Value {
        view["table"]["eligibility"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("no native part {name}: {}", view["table"]["eligibility"]))
            .clone()
    };
    let part = |view: &Value, name: &str| -> [f64; 4] { rect_of(&part_json(view, name)["bounds"]) };
    let assert_rect = |actual: [f64; 4], expected: [f64; 4], label: &str| {
        for (edge, (a, e)) in actual.iter().zip(expected).enumerate() {
            assert!(
                (a - e).abs() <= 2.0,
                "{label} edge {edge}: actual {actual:?} differs from expected {expected:?} by > 2 px"
            );
        }
    };
    let tab_to = |app: &mut Native, target: &str| -> Value {
        let rev = app.revision();
        for _ in 0..80 {
            let view = map_keys::tab_at(app, rev);
            if view["table"]["choice"]["focus"] == target {
                return view;
            }
        }
        panic!("Tab never reached {target}");
    };
    let session = |name: &str| {
        let socket_dir = tempfile::tempdir().unwrap();
        let app = Native {
            cards: cards.clone(),
            socket: socket_dir.path().join("seat.sock"),
            save: root.join(format!("{name}.json")),
            root: root.join(name),
            step: 0,
            session: Default::default(),
            settled: None,
        };
        std::fs::create_dir_all(&app.root).unwrap();
        NativeRun {
            app,
            _socket: socket_dir,
        }
    };
    let mut measured = serde_json::Map::new();

    // 1. Opening empty state, in-progress Terror (with transfer), and Operation Only.
    let mut app = session("operation-only");
    app.launch_size("3840x2160");
    let open = app.observe();
    let open_track = &open["table"]["eligibility"]["track"];
    assert_eq!(open_track["adjusted"], false);
    assert_eq!(open_track["actions"], json!([]));
    assert_eq!(
        part_json(&open, "eligibility-title")["text"],
        "CARD 17 · SEQUENCE OF PLAY"
    );
    assert_eq!(
        part_json(&open, "eligibility-label:eligible")["text"],
        "CARD ORDER · STARTING ELIGIBILITY"
    );
    assert_eq!(
        part_json(&open, "eligibility-label:recorded")["text"],
        "CARD 17 · ACTION RECORD"
    );
    assert_eq!(
        part_json(&open, "eligibility-record-empty")["text"],
        "No completed actions yet."
    );
    assert_rect(
        part(&open, "eligibility-panel"),
        [101.25, 300., 493.25, 730.],
        "opening panel",
    );
    assert_rect(
        part(&open, "eligibility-roster-plate"),
        [118.25, 376., 475.25, 620.],
        "opening roster plate",
    );
    assert_rect(
        part(&open, "eligibility-record-plate"),
        [118.25, 661., 475.25, 713.],
        "opening record plate",
    );
    assert_eq!(open_track["rows"][0]["role"], "1st");
    assert_eq!(open_track["rows"][1]["role"], "2nd");
    app.capture("opening-empty-4k");

    // During Terror + a committed Resource transfer, pending choices stay in the execution
    // panel and the chronological action record remains empty until End Terror.
    app.choose("terror");
    app.choose("transfer");
    app.choose("ask:3:1");
    app.choose("authorize:1");
    let mid_terror = app.table();
    assert_eq!(
        mid_terror["table"]["eligibility"]["track"]["actions"],
        json!([])
    );
    assert_eq!(
        part_json(&mid_terror, "eligibility-record-empty")["text"],
        "No completed actions yet."
    );

    // Operation Only (26July ends Terror without Kidnap, after Oriente's Terror, which
    // End Terror needs, #563): 392×430 panel, 1 row, Directorio 2nd.
    app.choose("terror:oriente");
    app.choose("end-terror");
    let only = app.table();
    let only_track = &only["table"]["eligibility"]["track"];
    assert_eq!(only_track["adjusted"], false);
    assert_eq!(only_track["actions"].as_array().unwrap().len(), 1);
    assert_eq!(only_track["actions"][0]["faction"], "M26");
    assert_eq!(only_track["actions"][0]["label"], "Terror");
    assert_eq!(only_track["actions"][0]["category"], "Operation Only");
    assert!(only_track["rows"][0]["role"].is_null());
    assert_eq!(only_track["rows"][1]["role"], "2nd");
    assert_rect(
        part(&only, "eligibility-panel"),
        [101.25, 300., 493.25, 730.],
        "operation-only panel",
    );
    app.capture("operation-only-4k");
    measured.insert(
        "operation_only".into(),
        json!({
            "panel": part(&only, "eligibility-panel"),
            "roster_plate": part(&only, "eligibility-roster-plate"),
            "record_plate": part(&only, "eligibility-record-plate"),
            "header": part(&only, "eligibility-header"),
            "title": part(&only, "eligibility-title"),
            "row_0": part(&only, "eligibility:action:0"),
        }),
    );

    // Pointer hover discloses Operation Only & what it allowed Directorio.
    let hovered = app.point("eligibility:action:0");
    let hover_tag = &hovered["table"]["eligibility"]["tag"];
    assert_eq!(hover_tag["heading"], "26July · Terror");
    assert_eq!(hover_tag["category"], "Operation Only");
    assert_eq!(hover_tag["rule"], "R 2.3.4");
    assert!(
        hover_tag["body"]
            .as_str()
            .unwrap()
            .contains("Limited Operation"),
        "{hover_tag}"
    );
    assert!(
        hovered["table"]["eligibility"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == "eligibility-inspected-row"),
        "hovered row shows inspected-row plate"
    );
    app.capture("operation-only-hover-4k");
    let away = app.point("area:propaganda");
    assert!(away["table"]["eligibility"]["tag"].is_null());

    // Keyboard Tab focus reaches `eligibility:action:0` and opens the exact same detail tag.
    let focused = tab_to(&mut app, "eligibility:action:0");
    let focus_tag = &focused["table"]["eligibility"]["tag"];
    assert_eq!(focus_tag, hover_tag);
    assert!(
        focused["table"]["eligibility"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == "eligibility-inspected-row"),
        "focused row shows inspected-row plate"
    );
    app.capture("operation-only-keyboard-4k");

    // Current decision briefing on post-opening card 17 renders non-null (#501 review fix)
    // and distinguishes ordinary vs Limited Operations.
    let rev = app.revision();
    let lim_pin = app.activate("option:directorio:limited-operation", rev);
    assert!(
        lim_pin["table"]["briefing"].is_object(),
        "Directorio Limited Operation briefing must render: {}",
        lim_pin["table"]["briefing"]
    );
    let lim_text = lim_pin["table"]["briefing"].to_string();
    assert!(
        lim_text.contains("Limited Operation")
            && lim_text.contains("Choose one Neutral or Passive City or Province")
            && lim_text.contains("No Special Activity"),
        "{lim_text}"
    );
    app.quit();

    // 2. Opening multi-Pass history from #501 (all four Pass) + non-null Pass briefings.
    let mut app = session("four-passes");
    app.launch_size("3840x2160");
    app.choose("pass");
    for (opt, action, expected_len) in [
        ("option:directorio:pass", "directorio:pass", 2),
        ("option:government:pass", "government:pass", 3),
        ("option:syndicate:pass", "syndicate:pass", 4),
    ] {
        let rev = app.revision();
        let pinned = app.activate(opt, rev);
        assert!(
            pinned["table"]["briefing"].is_object(),
            "{opt} briefing must render on post-opening card 17: {}",
            pinned["table"]["briefing"]
        );
        app.choose(action);
        assert_eq!(
            app.table()["table"]["eligibility"]["track"]["actions"]
                .as_array()
                .unwrap()
                .len(),
            expected_len
        );
    }
    let all_pass = app.table();
    let ap_track = &all_pass["table"]["eligibility"]["track"];
    assert_eq!(ap_track["adjusted"], true);
    assert_eq!(ap_track["ineligible"], json!([]));
    assert_eq!(
        part_json(&all_pass, "eligibility-label:eligible")["text"],
        "CARD 18 · STARTING ELIGIBILITY"
    );
    for slug in ["26july", "directorio", "government", "syndicate"] {
        assert_eq!(
            part_json(&all_pass, &format!("eligibility-row:{slug}:status"))["text"],
            "Eligible"
        );
    }
    app.capture("four-passes-settled-4k");
    app.quit();

    // 3. Terror with Kidnap → Directorio Pass → Government Pass (matches mixed-actions.png
    //    Panel 2 and inspecting-action-4k.png at 392×514).
    let mut app = session("kidnap-passes");
    app.launch_size("3840x2160");
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ] {
        if action == "kidnap:roll" {
            app.roll();
        } else if matches!(action, "directorio:pass" | "government:pass") {
            let rev = app.revision();
            let pinned = app.activate(&format!("option:{action}"), rev);
            assert!(
                pinned["table"]["briefing"].is_object(),
                "option:{action} briefing must render: {}",
                pinned["table"]["briefing"]
            );
            app.choose(action);
        } else {
            app.choose(action);
        }
    }
    let three = app.table();
    let three_track = &three["table"]["eligibility"]["track"];
    assert_eq!(three_track["adjusted"], false);
    let labels: Vec<(&str, &str)> = three_track["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["faction"].as_str().unwrap(), a["label"].as_str().unwrap()))
        .collect();
    assert_eq!(
        labels,
        [
            ("M26", "Terror with Kidnap"),
            ("Directorio", "Pass"),
            ("Government", "Pass"),
        ]
    );
    assert_eq!(three_track["rows"][3]["role"], "2nd");
    assert_rect(
        part(&three, "eligibility-panel"),
        [101.25, 300., 493.25, 814.],
        "3-row panel",
    );
    assert_rect(
        part(&three, "eligibility-record-plate"),
        [118.25, 661., 475.25, 797.],
        "3-row record plate",
    );
    app.capture("mixed-three-rows-4k");

    // Inspect row 0 by pointer hover (matches inspecting-action-4k.png).
    let inspected_ptr = app.point("eligibility:action:0");
    let ptr_tag = &inspected_ptr["table"]["eligibility"]["tag"];
    assert_eq!(ptr_tag["heading"], "26July · Terror with Kidnap");
    assert_eq!(ptr_tag["category"], "Operation + Special Activity");
    assert_eq!(ptr_tag["rule"], "R 2.3.4");
    assert_eq!(
        ptr_tag["body"],
        "Using Kidnap made the Event available to the 2nd Eligible faction, alongside Pass and a Limited Operation. Each Pass carried those choices forward."
    );
    assert_rect(
        part(&inspected_ptr, "eligibility-inspected-row"),
        [122.25, 669., 469.25, 706.],
        "inspected-row plate",
    );
    assert_rect(
        part(&inspected_ptr, "eligibility-leader"),
        [493.25, 682., 507.25, 686.],
        "tag leader",
    );
    let tag_bounds = part(&inspected_ptr, "eligibility-tag");
    assert!(
        (tag_bounds[0] - 505.25).abs() <= 2.
            && (tag_bounds[1] - 608.).abs() <= 2.
            && ((tag_bounds[2] - tag_bounds[0]) - 480.).abs() <= 2.,
        "tag bounds {tag_bounds:?}"
    );
    app.capture("inspecting-action-pointer-4k");
    measured.insert(
        "inspecting_three_rows".into(),
        json!({
            "panel": part(&inspected_ptr, "eligibility-panel"),
            "roster_plate": part(&inspected_ptr, "eligibility-roster-plate"),
            "record_plate": part(&inspected_ptr, "eligibility-record-plate"),
            "header": part(&inspected_ptr, "eligibility-header"),
            "title": part(&inspected_ptr, "eligibility-title"),
            "row_0": part(&inspected_ptr, "eligibility:action:0"),
            "row_1": part(&inspected_ptr, "eligibility:action:1"),
            "row_2": part(&inspected_ptr, "eligibility:action:2"),
            "inspected_row": part(&inspected_ptr, "eligibility-inspected-row"),
            "leader": part(&inspected_ptr, "eligibility-leader"),
            "tag": part(&inspected_ptr, "eligibility-tag"),
            "tag_title": part(&inspected_ptr, "eligibility-tag-title"),
            "tag_category": part(&inspected_ptr, "eligibility-tag-category"),
            "tag_rule": part(&inspected_ptr, "eligibility-tag-rule-ref"),
            "tag_body": part(&inspected_ptr, "eligibility-tag-body"),
        }),
    );

    // Move pointer away and inspect all three rows by keyboard Tab focus.
    app.point("area:propaganda");
    let kb0 = tab_to(&mut app, "eligibility:action:0");
    assert_eq!(kb0["table"]["eligibility"]["tag"], *ptr_tag);
    app.capture("inspecting-action-keyboard-4k");
    let kb1 = tab_to(&mut app, "eligibility:action:1");
    assert_eq!(
        kb1["table"]["eligibility"]["tag"]["heading"],
        "Directorio · Pass"
    );
    assert_eq!(kb1["table"]["eligibility"]["tag"]["category"], "Pass");
    let kb2 = tab_to(&mut app, "eligibility:action:2");
    assert_eq!(
        kb2["table"]["eligibility"]["tag"]["heading"],
        "Government · Pass"
    );
    assert_eq!(kb2["table"]["eligibility"]["tag"]["category"], "Pass");
    app.quit();

    // 4. Terror with Kidnap → Directorio Unshaded Event (with free Rally grant) via real
    //    `cuba-player` faction socket, reopen mid-Event and after settlement, retain
    //    completed record until advance, then start Pact of Caracas empty.
    let mut app = session("event-socket-reopen");
    app.launch_size("3840x2160");
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
    ] {
        if action == "kidnap:roll" {
            app.roll();
        } else {
            app.choose(action);
        }
    }
    let directorio = app.seat_agent(faction_seats::DIRECTORIO, "directorio");
    let (code, dir_obs) = app.ask(&["observe", &directorio]);
    assert_eq!(code, 0, "{dir_obs}");
    assert_eq!(dir_obs["view"]["decision"]["faction"], "Directorio");
    assert_eq!(
        dir_obs["view"]["state"]["eligibility"]["card_actions"],
        json!([{
            "faction": "M26",
            "kind": {"OperationWithSpecialActivity": {
                "operation": "Terror",
                "special_activity": "Kidnap",
            }},
        }])
    );
    assert_eq!(
        app.table()["table"]["eligibility"]["track"]["actions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Directorio starts unshaded Event and grants free Rally to 26July via real socket.
    app.decide(&directorio, "event:unshaded", "applied");
    app.settle_for_agents();
    app.decide(&directorio, "rally:beneficiary:26july", "applied");
    let mid_event = app.settle_for_agents();
    assert_eq!(mid_event["observation"]["owner"], "M26");
    assert_eq!(mid_event["observation"]["event_executor"], "Directorio");
    // Pending Rally grant stays in the execution panel; only 26July's Terror with Kidnap is recorded.
    assert_eq!(
        mid_event["table"]["eligibility"]["track"]["actions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Reopen on the same build during delegated Rally execution.
    app.quit();
    app.launch_size("3840x2160");
    let reopened_mid = app.observe();
    assert_eq!(reopened_mid["observation"], mid_event["observation"]);
    assert_eq!(
        reopened_mid["table"]["eligibility"]["track"],
        mid_event["table"]["eligibility"]["track"]
    );

    // 26July completes the granted Rally: grant stays under Directorio's parent Event row.
    let rev = app.revision();
    app.activate("option:rally:sierra-maestra:place:4", rev);
    app.choose("rally:sierra-maestra:place:4");
    let mut settled_unshaded = app.table();
    if !settled_unshaded["table"]["newspaper"]["open"].is_null() {
        let rev = app.revision();
        settled_unshaded = app.activate("edition", rev);
    }
    let su_track = &settled_unshaded["table"]["eligibility"]["track"];
    assert_eq!(su_track["adjusted"], true);
    assert_eq!(su_track["actions"].as_array().unwrap().len(), 2);
    assert_eq!(su_track["actions"][0]["faction"], "M26");
    assert_eq!(su_track["actions"][0]["label"], "Terror with Kidnap");
    assert_eq!(su_track["actions"][1]["faction"], "Directorio");
    assert_eq!(su_track["actions"][1]["label"], "Alberto Bayo");
    assert_eq!(su_track["actions"][1]["sublabel"], "Unshaded Event");
    assert_eq!(
        part_json(&settled_unshaded, "eligibility-label:eligible")["text"],
        "CARD 18 · STARTING ELIGIBILITY"
    );
    assert_eq!(
        part_json(&settled_unshaded, "eligibility-row:26july:status")["text"],
        "Ineligible"
    );
    assert_eq!(
        part_json(&settled_unshaded, "eligibility-row:directorio:status")["text"],
        "Ineligible"
    );
    assert_eq!(
        part_json(&settled_unshaded, "eligibility-row:government:status")["text"],
        "Eligible"
    );
    assert_eq!(
        part_json(&settled_unshaded, "eligibility-row:syndicate:status")["text"],
        "Eligible"
    );
    app.capture("settled-unshaded-4k");
    measured.insert(
        "settled_two_rows_with_event".into(),
        json!({
            "panel": part(&settled_unshaded, "eligibility-panel"),
            "roster_plate": part(&settled_unshaded, "eligibility-roster-plate"),
            "record_plate": part(&settled_unshaded, "eligibility-record-plate"),
            "row_0": part(&settled_unshaded, "eligibility:action:0"),
            "row_1": part(&settled_unshaded, "eligibility:action:1"),
            "row_1_label": part(&settled_unshaded, "eligibility-action:1:label"),
            "row_1_sublabel": part(&settled_unshaded, "eligibility-action:1:sublabel"),
        }),
    );

    // Reopen after settlement: completed 2-row record and card 18 eligibility are retained.
    app.quit();
    app.launch_size("3840x2160");
    let reopened_settled = app.observe();
    assert_eq!(
        reopened_settled["observation"],
        settled_unshaded["observation"]
    );
    assert_eq!(
        reopened_settled["table"]["eligibility"]["track"],
        settled_unshaded["table"]["eligibility"]["track"]
    );

    // Host advances to Pact of Caracas: card 18 starts with an empty action record.
    app.choose("advance-card");
    let pact = app.table();
    assert_eq!(pact["observation"]["current_card"], 18);
    assert_eq!(pact["table"]["eligibility"]["track"]["adjusted"], false);
    assert_eq!(pact["table"]["eligibility"]["track"]["actions"], json!([]));
    assert_eq!(
        part_json(&pact, "eligibility-title")["text"],
        "CARD 18 · SEQUENCE OF PLAY"
    );
    assert_eq!(
        part_json(&pact, "eligibility-label:recorded")["text"],
        "CARD 18 · ACTION RECORD"
    );
    assert_eq!(
        part_json(&pact, "eligibility-record-empty")["text"],
        "No completed actions yet."
    );
    app.capture("pact-opening-empty-4k");
    app.quit();

    // 5. Shaded Event settlement capture (2-line Shaded Event row + Ineligible marks).
    let mut app = session("shaded-event");
    app.launch_size("3840x2160");
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
    ] {
        if action == "kidnap:roll" {
            app.roll();
        } else if matches!(action, "event:shaded" | "resolve-shaded") {
            let rev = app.revision();
            app.activate(&format!("option:{action}"), rev);
            app.choose(action);
        } else {
            app.choose(action);
        }
    }
    let mut shaded = app.table();
    if !shaded["table"]["newspaper"]["open"].is_null() {
        let rev = app.revision();
        shaded = app.activate("edition", rev);
    }
    assert_eq!(shaded["table"]["eligibility"]["track"]["adjusted"], true);
    assert_eq!(
        shaded["table"]["eligibility"]["track"]["actions"][1]["sublabel"],
        "Shaded Event"
    );
    app.capture("settled-shaded-4k");
    app.quit();

    std::fs::write(
        root.join("measured-4k-bounds.json"),
        serde_json::to_vec_pretty(&Value::Object(measured)).unwrap(),
    )
    .unwrap();
}

/// #58 review fix 3 and final sweep: an early Kidnap owes Santiago's Terror, then a
/// Transfer request waits on Directorio. End Terror would withdraw the request, but
/// the authority refuses it, so the row, its tag, the commit and the request's tag all
/// say not yet with the authority's reason and its remedy, timed "once Directorio has
/// decided", and pressing the commit submits nothing. Then the remedy is taken, and
/// the Terror and End Terror notices, Directorio's handoff and the Pass notice state the
/// authority's record.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained captures"]
fn native_refused_end_terror_while_a_request_waits_and_the_ended_panels() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/review-fix-3"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("refused-end-")
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS")
            .expect("Set CUBA_TEST_CARDS")
            .into(),
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("refused-end.json"),
        root: root.clone(),
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Review fix 3 evidence: {}", app.root.display());
    let words = |view: &Value, name: &str| -> String {
        view["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["part"] == name)
            .and_then(|p| p["text"].as_str())
            .unwrap_or_default()
            .to_owned()
    };
    app.launch_size("3840x2160");
    app.choose("terror");
    app.choose("kidnap");
    app.roll();
    app.choose("transfer");
    app.choose("ask:2:1");
    app.choose("wait");
    let pending = app.table();
    assert_eq!(pending["observation"]["owed_terror"], "santiago");
    let end = pending["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":end-terror"))
        .unwrap()
        .clone();
    assert_eq!(end["supported"], false, "{end}");
    assert_eq!(
        words(&pending, "step:end-terror-pill-label"),
        "NOT YET · SANTIAGO OWED"
    );
    let remedy = "Resolve Santiago's Terror once Directorio has decided";
    let tag = app.tag("end-terror", "refused-end-terror-tag");
    assert!(tag.contains("Santiago Terror is owed"), "{tag}");
    assert!(tag.contains(remedy), "{tag}");
    let revision = pending["observation"]["revision"].as_u64().unwrap();
    let refusal = app.refuse("end-terror");
    assert!(refusal.contains("Santiago Terror is owed"), "{refusal}");
    assert!(
        refusal.contains(&format!("In this task: {remedy}.")),
        "{refusal}"
    );
    let refused = app.table();
    assert_eq!(
        refused["observation"]["revision"], revision,
        "nothing submitted"
    );
    assert!(refused["observation"]["transfer"].is_object());
    assert_eq!(
        words(&refused, "execution-commit-label"),
        "End Terror is not available yet"
    );
    app.capture("refused-end-terror-pinned");
    app.activate("step:end-terror", revision);
    let request = app.tag("transfer", "pending-request-tag");
    assert!(!request.contains("may withdraw"), "{request}");
    assert!(
        request.contains(&format!("In this task: {remedy}.")),
        "{request}"
    );
    // The remedy: Directorio decides, then Santiago's Terror; End Terror then records
    // the Operation with its Special Activity.
    app.choose("reopen");
    app.choose("decline");
    app.choose("terror:santiago");
    let resolved = app.table();
    assert_eq!(
        resolved["table"]["notice"],
        "Terror saved in Santiago de Cuba: paid 1 Resource, flipped 1 Underground Guerrilla to Active, placed a Terror marker and shifted Neutral → Passive Opposition."
    );
    app.capture("terror-notice");
    app.choose("end-terror");
    let ended = app.table();
    assert_eq!(
        ended["table"]["notice"],
        "Terror ended: Operation + Special Activity recorded. Saved."
    );
    let next = &ended["observation"]["next"];
    assert_eq!(
        (&next["faction"], &next["role"]),
        (&json!("Directorio"), &json!("2nd Eligible"))
    );
    assert_eq!(
        ended["observation"]["eligibility"]["m26_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(ended["observation"]["eligibility"]["m26_next_card"], false);
    assert_eq!(
        words(&ended, "choice-subtitle").lines().next(),
        Some("2nd Eligible on card 17 · Kidnap opened the Event (R 2.3.4)")
    );
    assert_eq!(words(&ended, "choice-heading"), "Directorio's options");
    assert!(words(&ended, "option:event:unshaded-label").contains("unshaded"));
    app.capture("ended-special-activity");
    app.quit();

    // The ended panels against their frames in the execution layout record (#365, updated
    // for #501 where Directorio/Government/Syndicate Passes settle card 17).
    let layout: Value =
        serde_json::from_str(include_str!("../art/atlas/atlas-execution.layout.json")).unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    // Each group's edges: left, top, right, bottom.
    let compare_part = |view: &Value, native_name: &str, expected_rect: &Value, edges: &[usize]| {
        let r: Vec<f64> = expected_rect
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap() * ratio)
            .collect();
        let expected = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
        let native = rect_of(&choice_part(view, native_name)["bounds"]);
        for &edge in edges {
            assert!(
                (native[edge] - expected[edge]).abs() <= 2.,
                "{native_name} edge {edge}: native {native:?} differs from layout {expected:?} by more than 2 px"
            );
        }
    };
    let complete_remaining_passes = |app: &mut Native| {
        for (opt, action) in [
            ("option:directorio:pass", "directorio:pass"),
            ("option:government:pass", "government:pass"),
            ("option:syndicate:pass", "syndicate:pass"),
        ] {
            let rev = app.revision();
            app.activate(opt, rev);
            app.choose(action);
        }
    };
    // Pass (#365, #501): 26July's Pass hands 1st Eligible to Directorio; completing the
    // remaining three Passes settles card 17 with Syndicate's Pass done results, all four
    // factions' card-18 Eligibility under DONE, and the note naming the Pact of Caracas decision where the build stops (#545).
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat-pass.sock"),
        save: root.join("pass.json"),
        root: root.clone(),
        step: 100,
        session: Default::default(),
        settled: None,
    };
    app.launch_size("3840x2160");
    app.choose("pass");
    let passed = app.table();
    assert_eq!(
        passed["table"]["notice"],
        "26July passed: +1 Resource (0 → 1) and stays Eligible. Directorio is 1st Eligible. Saved."
    );
    assert_eq!(passed["observation"]["owner"], "Directorio");
    assert_eq!(passed["observation"]["eligibility"]["m26_box"], "Pass");
    assert_eq!(passed["observation"]["eligibility"]["m26_next_card"], true);
    assert_eq!(
        words(&passed, "choice-heading"),
        "Directorio · 1st Eligible"
    );
    assert!(
        passed["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"].as_str().unwrap().ends_with(":directorio:pass")
                && c["supported"] == true),
        "Directorio 1st Eligible Pass must be playable: {}",
        passed["observation"]["choices"]
    );
    complete_remaining_passes(&mut app);
    let settled = app.table();
    assert_only_advance(&settled["observation"]);
    assert_eq!(
        settled["observation"]["eligible"],
        json!([true, true, true, true])
    );
    assert_eq!(words(&settled, "execution-heading"), "Syndicate · passed");
    assert_eq!(
        words(&settled, "execution-subtitle"),
        "Card 17 complete · Eligibility adjusted (R 2.3.7)\nCard 18 remains the preview"
    );
    assert_eq!(
        done_items(&settled),
        [
            "Syndicate Resources 15 → 16",
            "Syndicate 3 → 3 (margin -15 → -14)",
            "Recorded Pass (R 2.3.3)",
            "Government · Eligible for card 18 · Passed",
            "26July · Eligible for card 18 · Passed",
            "Directorio · Eligible for card 18 · Passed",
            "Syndicate · Eligible for card 18 · Passed",
        ]
    );
    assert_eq!(
        choice_part(&settled, "box-record")["line_kind"],
        "done-result"
    );
    assert_eq!(
        note_words(&settled, "ended-note:no-event"),
        "All four factions Passed without executing an Event; all four stay Eligible for Pact of Caracas."
    );
    assert_eq!(
        note_words(&settled, "ended-note:boundary"),
        "Pact of Caracas opens with 26July as 1st Eligible. This build stops at that decision."
    );
    // Check fixed header/DONE anchors against `layout["passed"]` within 2 px; items below
    // the first DONE row shift vertically because the settled panel lists Syndicate's
    // standing change and all four factions' Eligibility.
    compare_part(
        &settled,
        "execution-heading-emblem",
        &layout["passed"]["images"]["execution-heading-emblem"],
        &[0, 1, 2, 3],
    );
    compare_part(
        &settled,
        "results-rule:done",
        &layout["passed"]["images"]["results-rule:done"],
        &[0, 1, 2],
    );
    compare_part(
        &settled,
        "results-mark:resources-record:syndicate",
        &layout["passed"]["images"]["results-mark:resources-record:26july"],
        &[0, 1, 2, 3],
    );
    compare_part(
        &settled,
        "results-mark:box-record",
        &layout["passed"]["images"]["results-mark:box-record"],
        &[0],
    );
    for name in [
        "execution-heading",
        "execution-subtitle",
        "results-label:done",
    ] {
        compare_part(&settled, name, &layout["passed"]["text"][name], &[0, 1]);
    }
    compare_part(
        &settled,
        "resources-record:syndicate",
        &layout["passed"]["text"]["resources-record:26july"],
        &[0, 1],
    );
    compare_part(
        &settled,
        "box-record",
        &layout["passed"]["text"]["box-record"],
        &[0],
    );
    for note in ["ended-note:no-event", "ended-note:boundary"] {
        compare_part(
            &settled,
            note,
            &layout["passed"]["text"]["ended-note:no-operation"],
            &[0],
        );
    }
    app.capture("ended-pass");
    app.quit();

    // Operation Only after Oriente's Terror, paid with Syndicate's transfer of 1 (#365,
    // #501): End Terror hands 2nd Eligible to Directorio (Pass playable, Limited Operation
    // inspection-only, no Event), and the remaining three Passes settle card 17.
    let mut app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        socket: socket_dir.path().join("seat-ended.sock"),
        save: root.join("ended.json"),
        root,
        step: 200,
        session: Default::default(),
        settled: None,
    };
    app.launch_size("3840x2160");
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
        "end-terror",
    ] {
        app.choose(action);
    }
    let after_terror = app.table();
    assert_eq!(
        after_terror["table"]["notice"],
        "Terror ended: Operation Only recorded. Saved."
    );
    assert_eq!(after_terror["observation"]["owner"], "Directorio");
    assert_eq!(
        after_terror["observation"]["eligibility"]["m26_box"],
        "OperationOnly"
    );
    assert_eq!(
        after_terror["observation"]["eligibility"]["m26_next_card"],
        false
    );
    assert_eq!(
        words(&after_terror, "choice-heading"),
        "Directorio · 2nd Eligible"
    );
    let dir_choices = after_terror["observation"]["choices"].as_array().unwrap();
    assert!(
        dir_choices
            .iter()
            .any(|c| c["id"].as_str().unwrap().ends_with(":directorio:pass")
                && c["supported"] == true),
        "Directorio 2nd Eligible Pass must be playable: {dir_choices:?}"
    );
    assert!(
        dir_choices.iter().any(|c| c["id"]
            .as_str()
            .unwrap()
            .ends_with(":directorio:limited-operation")
            && c["supported"] == true),
        "Directorio's Limited Rally must be playable (#523): {dir_choices:?}"
    );
    assert!(
        dir_choices.iter().all(|c| {
            let id = c["id"].as_str().unwrap();
            !id.ends_with(":event:unshaded") && !id.ends_with(":event:shaded")
        }),
        "Operation Only must not offer card 17's Event to Directorio: {dir_choices:?}"
    );
    complete_remaining_passes(&mut app);
    let ended = app.table();
    assert_only_advance(&ended["observation"]);
    assert_eq!(
        ended["observation"]["eligible"],
        json!([true, false, true, true])
    );
    assert_eq!(words(&ended, "execution-heading"), "Syndicate · passed");
    assert_eq!(
        words(&ended, "execution-subtitle"),
        "Card 17 complete · Eligibility adjusted (R 2.3.7)\nCard 18 remains the preview"
    );
    assert_eq!(
        done_items(&ended),
        [
            "Syndicate Resources 14 → 15",
            "Syndicate 3 → 3 (margin -16 → -15)",
            "Recorded Pass (R 2.3.3)",
            "Government · Eligible for card 18 · Passed",
            "26July · Ineligible for card 18 · executed Terror",
            "Directorio · Eligible for card 18 · Passed",
            "Syndicate · Eligible for card 18 · Passed",
        ]
    );
    assert_eq!(
        choice_part(&ended, "box-record")["line_kind"],
        "done-result"
    );
    assert_eq!(
        note_words(&ended, "ended-note:no-event"),
        "Card 17 settled without an Event after 26July's Terror and three Passes."
    );
    assert_eq!(
        note_words(&ended, "ended-note:boundary"),
        "Pact of Caracas opens with Directorio as 1st Eligible. This build stops at that decision."
    );
    compare_part(
        &ended,
        "execution-heading-emblem",
        &layout["ended"]["images"]["execution-heading-emblem"],
        &[0, 1, 2, 3],
    );
    compare_part(
        &ended,
        "results-rule:done",
        &layout["ended"]["images"]["results-rule:done"],
        &[0, 1, 2],
    );
    compare_part(
        &ended,
        "results-mark:resources-record:syndicate",
        &layout["ended"]["images"]["results-mark:terror-record:oriente"],
        &[0, 1, 2, 3],
    );
    compare_part(
        &ended,
        "results-mark:box-record",
        &layout["ended"]["images"]["results-mark:box-record"],
        &[0],
    );
    for name in [
        "execution-heading",
        "execution-subtitle",
        "results-label:done",
    ] {
        compare_part(&ended, name, &layout["ended"]["text"][name], &[0, 1]);
    }
    compare_part(
        &ended,
        "resources-record:syndicate",
        &layout["ended"]["text"]["terror-record:oriente"],
        &[0, 1],
    );
    compare_part(
        &ended,
        "box-record",
        &layout["ended"]["text"]["box-record"],
        &[0],
    );
    for note in ["ended-note:no-event", "ended-note:boundary"] {
        compare_part(
            &ended,
            note,
            &layout["ended"]["text"]["ended-note:eligibility"],
            &[0],
        );
    }
    app.capture("ended-operation-only");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; opens no desktop window"]
fn native_right_drag_orbits_and_the_wheel_zooms_the_table_camera() {
    let cards = std::env::var_os("CUBA_TEST_CARDS")
        .expect("Set CUBA_TEST_CARDS to the accepted card directory")
        .into();
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-79"));
    std::fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("native-")
        .tempdir_in(&evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap();
    let socket_dir = tempfile::tempdir().unwrap();
    let mut app = Native {
        cards,
        socket: socket_dir.path().join("seat.sock"),
        save: root.join("task.json"),
        root,
        step: 0,
        session: Default::default(),
        settled: None,
    };
    eprintln!("Native evidence: {}", app.root.display());
    app.launch();
    let camera = |view: &Value, field: &str| view["table"]["camera"][field].as_f64().unwrap();
    // Resting on a space starts its status dwell, during which the table takes no input:
    // point and settle first, as a player's pointer would come to rest.
    let home = app.point("space:las-villas");

    // The seat presses the right button on the map, moves the pointer by (120, 30)
    // logical pixels while it is held and releases it: the camera's own scene drag.
    let dragged = app.request(
        json!({"op":"drag","revision":0,"component":"space:las-villas","button":"right","x":120,"y":30}),
        true,
    );
    assert_eq!(dragged["status"], "dragged", "{dragged}");
    let orbited = app.request(json!({"op":"settle"}), true);
    // 120 * 0.006 radians of yaw and 30 * 0.004 of pitch.
    assert!(
        (camera(&orbited, "yaw") - (camera(&home, "yaw") - 0.72)).abs() < 0.0001,
        "{orbited}"
    );
    assert!(
        (camera(&orbited, "pitch") - (camera(&home, "pitch") + 0.12)).abs() < 0.0001,
        "{orbited}"
    );
    assert_eq!(camera(&orbited, "distance"), camera(&home, "distance"));
    app.capture("orbited");

    // Two wheel lines in: 0.95 squared of the distance.
    app.point("space:las-villas");
    let scrolled = app.request(
        json!({"op":"scroll","revision":0,"component":"space:las-villas","y":2}),
        true,
    );
    assert_eq!(scrolled["status"], "scrolled", "{scrolled}");
    let zoomed = app.request(json!({"op":"settle"}), true);
    assert!(
        (camera(&zoomed, "distance") - camera(&home, "distance") * 0.9025).abs() < 0.001,
        "{zoomed}"
    );
    assert_eq!(camera(&zoomed, "yaw"), camera(&orbited, "yaw"));
    app.capture("zoomed");

    app.request(json!({"op":"key","key":"Home","revision":0}), true);
    assert_eq!(app.observe()["table"]["camera"], home["table"]["camera"]);
    app.quit();
}
