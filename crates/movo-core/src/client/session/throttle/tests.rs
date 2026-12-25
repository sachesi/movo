use super::{is_refusal, Throttle, BURST};
use reqwest::StatusCode;
use std::time::Duration;
use tokio::time::Instant;

const INTERVAL: Duration = Duration::from_millis(40);

/// Room for the clock: the allowance keeps earning while the test runs.
const SLACK: Duration = Duration::from_millis(5);

#[tokio::test]
async fn lets_a_burst_through_and_then_paces_the_rest() {
    let throttle = Throttle::with_interval(Some(INTERVAL));
    let started = Instant::now();

    for _ in 0..BURST as u32 {
        throttle.acquire().await;
    }
    assert!(started.elapsed() < INTERVAL, "{:?}", started.elapsed());

    throttle.acquire().await;
    throttle.acquire().await;
    assert!(
        started.elapsed() >= INTERVAL * 2 - SLACK,
        "{:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn waits_a_full_interval_after_a_refusal() {
    let throttle = Throttle::with_interval(Some(INTERVAL));
    throttle.exhaust();
    let started = Instant::now();

    throttle.acquire().await;

    assert!(
        started.elapsed() >= INTERVAL - SLACK,
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn recognises_only_the_limits_own_page() {
    let page = "<html>\r\n<head><title>404 Not Found</title></head>\r\n<body>\r\n\
                    <center><h1>404 Not Found</h1></center>\r\n<hr><center>nginx</center>\r\n</body>\r\n</html>";
    assert!(is_refusal(StatusCode::NOT_FOUND, page));
    assert!(!is_refusal(
        StatusCode::NOT_FOUND,
        "<html>Страница не найдена</html>"
    ));
    assert!(!is_refusal(StatusCode::FORBIDDEN, page));
}
