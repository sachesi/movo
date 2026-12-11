use crate::i18n::tr;
use movo_core::error::{ClientError, ErrorKind};

/// User-facing description for a failed provider request.
///
/// Transport diagnostics stay in the log; provider refusals such as a wrong
/// password pass through verbatim.
pub fn describe(error: &ClientError) -> String {
    let explained = match error.kind {
        ErrorKind::Timeout => tr!("err-timeout"),
        ErrorKind::Network => tr!("err-network"),
        ErrorKind::Provider => tr!("err-provider"),
        ErrorKind::Session => tr!("err-session"),
        ErrorKind::Malformed => tr!("err-malformed"),
        ErrorKind::Other => return error.message.clone(),
    };
    tracing::warn!("request failed: {}", error.message);
    explained
}

#[cfg(test)]
mod tests {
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
}
