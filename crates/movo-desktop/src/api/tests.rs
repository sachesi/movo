use super::describe;
use movo_core::error::{ClientError, ErrorKind};

#[test]
fn transport_details_stay_off_the_screen() {
    let error = ClientError::new(
        ErrorKind::Provider,
        "GET failed: HTTP 503; content-type text/html; empty body (0 bytes)",
    );
    assert!(!describe(&error).contains("503"));
}

#[test]
fn a_refusal_in_the_providers_words_is_passed_on() {
    let error = ClientError::new(ErrorKind::Other, "Неверный логин или пароль");
    assert_eq!(describe(&error), "Неверный логин или пароль");
}
