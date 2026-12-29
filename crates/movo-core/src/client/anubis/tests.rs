use super::*;

fn challenge_html(prefix: &str, difficulty: usize) -> String {
    format!(
        r#"<script id="anubis_base_prefix" type="application/json">"{prefix}"</script>
               <script id="anubis_challenge" type="application/json">
               {{"rules":{{"algorithm":"metarefresh","difficulty":{difficulty}}},
                 "challenge":{{"id":"abc","randomData":"seed"}}}}</script>"#
    )
}

#[tokio::test]
async fn a_challenge_harder_than_the_client_attempts_is_refused() {
    let html = challenge_html("", 99);
    let error = extract_and_solve("https://example.com", &html, "https://example.com/x")
        .await
        .unwrap_err();

    assert!(
        matches!(error, AnubisError::DifficultyTooHigh { difficulty: 99, .. }),
        "{error}"
    );
}

#[tokio::test]
async fn a_base_prefix_that_would_move_the_host_is_refused() {
    let html = challenge_html("@elsewhere.example", 0);
    let error = extract_and_solve("https://example.com", &html, "https://example.com/x")
        .await
        .unwrap_err();

    assert!(
        matches!(error, AnubisError::InvalidBasePrefix(_)),
        "{error}"
    );
}

#[tokio::test]
async fn a_path_base_prefix_is_kept() {
    let html = challenge_html("/behind", 0);
    let solution = extract_and_solve("https://example.com", &html, "https://example.com/x")
        .await
        .unwrap();

    assert_eq!(
        solution.pass_url,
        "https://example.com/behind/.within.website/x/cmd/anubis/api/pass-challenge"
    );
}

#[test]
fn solves_the_proof_of_work_challenge() {
    let (_nonce, hash) = solve_pow("test_random_data_sample", 2, Duration::from_secs(60))
        .expect("two hex zeroes come quickly");
    assert!(hash.starts_with("00"));
}

#[test]
fn a_search_that_runs_too_long_gives_up() {
    assert!(solve_pow("seed", MAX_DIFFICULTY, Duration::ZERO).is_none());
}
