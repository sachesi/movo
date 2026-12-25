use super::*;

/// An in-flight mutation or auth call must not block reads, while
/// interactive mutations stay serialized against each other.
#[test]
fn a_running_mutation_does_not_block_reads() {
    RUNTIME.block_on(async {
        let mutation = MUTATIONS.lock().await;
        let auth = AUTH.lock().await;

        let countries =
            tokio::time::timeout(Duration::from_millis(50), run(Command::Countries)).await;
        assert!(
            countries.is_ok(),
            "reads must not wait on auth or mutations"
        );

        let second = tokio::time::timeout(Duration::from_millis(50), MUTATIONS.lock()).await;
        assert!(second.is_err(), "mutations must stay serialized");

        drop(auth);
        drop(mutation);
    });
}

/// A panic must not unwind past the JNI boundary: there it aborts.
#[test]
fn a_panicking_command_answers_with_an_error() {
    let response = caught(|| panic!("parser gave up"));

    assert!(response.contains("error"), "{response}");
}

#[test]
fn client_state_allows_parallel_readers() {
    RUNTIME.block_on(async {
        let (first, second) = tokio::join!(run(Command::Countries), run(Command::Countries));
        assert!(first.is_ok());
        assert!(second.is_ok());
    });
}

#[test]
fn session_errors_mark_the_failure_as_rejected() {
    let failure = Failure::from(ClientError::new(
        ErrorKind::Session,
        "Authenticated session was rejected by the official provider",
    ));
    assert!(failure.session_rejected);
    assert_eq!(failure.kind, ErrorKind::Session);

    let network = Failure::from(ClientError::new(ErrorKind::Network, "dns error"));
    assert!(!network.session_rejected);
}

#[test]
fn logout_succeeds_without_touching_desktop_storage() {
    let outcome = invoke(Command::Logout, None);
    assert!(
        outcome.is_ok(),
        "Android logout should never fail on desktop storage"
    );
}

/// Runs `work` under `id` on a thread of its own and hands back the
/// outcome, or `None` if it was still waiting after a generous while.
fn waited(
    work: impl Future<Output = Result<String, Failure>> + Send + 'static,
    id: u64,
    before_drop: Duration,
) -> Option<Result<String, Failure>> {
    let (sender, outcome) = std::sync::mpsc::channel();
    std::thread::spawn(move || sender.send(wait(work, Some(id))));
    std::thread::sleep(before_drop);
    drop_read(id);
    outcome.recv_timeout(Duration::from_secs(5)).ok()
}

#[test]
fn a_request_id_rides_beside_the_command() {
    let Ok((command, id)) = parse(r#"{"request_id":7,"type":"logout"}"#) else {
        panic!("a request with an id did not parse");
    };
    assert!(matches!(command, Command::Logout));
    assert_eq!(id, Some(7));

    // A command with an `id` of its own keeps it.
    let Ok((command, id)) = parse(r#"{"request_id":8,"type":"like_comment","id":"c1"}"#) else {
        panic!("a command with an id of its own did not parse");
    };
    assert!(matches!(command, Command::LikeComment { id } if id == "c1"));
    assert_eq!(id, Some(8));

    let Ok((_, id)) = parse(r#"{"type":"home"}"#) else {
        panic!("a request without an id did not parse");
    };
    assert_eq!(id, None);
}

#[test]
fn a_dropped_read_answers_at_once() {
    let outcome = waited(std::future::pending(), 9_001, Duration::from_millis(50));

    assert!(
        matches!(outcome, Some(Err(_))),
        "the dropped read is still waiting"
    );
    assert!(!READS.lock().unwrap().contains_key(&9_001));
}

#[test]
fn a_drop_that_arrives_before_its_read_still_ends_it() {
    drop_read(9_002);

    let outcome = waited(std::future::pending(), 9_002, Duration::ZERO);

    assert!(
        matches!(outcome, Some(Err(_))),
        "the dropped read is still waiting"
    );
}

/// Dropping a read drops its in-flight future cleanly instead of leaking it.
#[test]
fn a_dropped_read_releases_its_in_flight_future() {
    let dropped = Arc::new(std::sync::atomic::AtomicBool::new(false));
    struct DropGuard(Arc<std::sync::atomic::AtomicBool>);
    impl Drop for DropGuard {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }
    let flag = dropped.clone();
    let holding = async move {
        let _guard = DropGuard(flag);
        std::future::pending::<()>().await;
        encode_null()
    };

    assert!(waited(holding, 9_003, Duration::from_millis(50)).is_some());
    assert!(
        dropped.load(std::sync::atomic::Ordering::SeqCst),
        "the dropped read future was not dropped"
    );
}

#[test]
fn a_read_that_answers_leaves_nothing_behind() {
    assert!(matches!(
        wait(async { encode_null() }, Some(9_004)),
        Ok(ref reply) if reply == r#"{"data":null}"#
    ));
    assert!(!READS.lock().unwrap().contains_key(&9_004));
}

#[test]
fn only_reads_can_be_dropped() {
    assert!(Command::Home.is_read());
    assert!(Command::Details { url: String::new() }.is_read());
    assert!(!Command::Logout.is_read());
    assert!(!Command::Rate {
        post_id: 1,
        rating: 5
    }
    .is_read());
    assert!(!Command::SetHiddenCountries {
        countries: String::new()
    }
    .is_read());
}

/// A drop for a read that had already answered would otherwise stay for
/// the life of the process.
#[test]
fn a_drop_nothing_came_for_is_forgotten() {
    let Some(long_ago) = Instant::now().checked_sub(EARLY_DROP_KEPT * 2) else {
        return;
    };
    READS.lock().unwrap().insert(
        9_005,
        Read {
            dropped: Arc::default(),
            early_since: Some(long_ago),
        },
    );

    assert!(!reads().contains_key(&9_005));
}
