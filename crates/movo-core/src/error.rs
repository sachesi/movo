//! A stable code for each kind of failure the client reports.
//!
//! Errors travel through the client as messages written for a log, so a front
//! end that wants to say something in the user's language has nothing to key
//! on. This reads the message back into one of a few kinds every front end can
//! name in its own words, leaving the message itself for the log and for the
//! rare failure that has no kind.

/// The kind of a failure, as a front end would explain it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The provider did not answer in time.
    Timeout,
    /// The request never reached the provider, or its reply never arrived.
    Network,
    /// The provider answered with a failure status or a challenge it would not clear.
    Provider,
    /// The stored session is no longer accepted.
    Session,
    /// The provider's reply could not be read.
    Malformed,
    /// Anything else; the message is all there is.
    Other,
}

impl ErrorKind {
    /// The code a front end matches on.
    pub fn code(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::Provider => "provider",
            Self::Session => "session",
            Self::Malformed => "malformed",
            Self::Other => "other",
        }
    }
}

/// A client failure carrying its kind alongside the message, so a caller does
/// not have to run the message back through [`classify`] to know what kind of
/// failure it is looking at.
#[derive(Debug, Clone)]
pub struct ClientError {
    pub kind: ErrorKind,
    pub message: String,
}

impl ClientError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ClientError {}

/// Transitional: a plain message from a layer that has not been updated to set
/// its own kind is classified from its text, same as before this type existed.
impl From<String> for ClientError {
    fn from(message: String) -> Self {
        let kind = classify(&message);
        Self { kind, message }
    }
}

/// Lets a layer that sets its kind explicitly sit underneath one that has not
/// been updated yet and still keeps returning a plain message; the kind is
/// dropped, but nothing above has to change until it does the same.
impl From<ClientError> for String {
    fn from(error: ClientError) -> Self {
        error.message
    }
}

/// Reads the kind of failure out of one of the client's error messages.
pub fn classify(message: &str) -> ErrorKind {
    let lower = message.to_ascii_lowercase();
    let has = |needle: &str| lower.contains(needle);
    if has("timed out") || has("timeout") {
        ErrorKind::Timeout
    } else if has("get failed: http ") || has("post failed: http ") || has("anubis") {
        ErrorKind::Provider
    } else if has("request failed")
        || has("failed to send")
        || has("failed to read http response")
        || has("http response exceeded")
    {
        ErrorKind::Network
    } else if has("session")
        && (has("rejected") || has("expired") || has("no longer valid") || has("invalid"))
    {
        ErrorKind::Session
    } else if has("malformed") || has("failed to parse") || has("invalid history page") {
        ErrorKind::Malformed
    } else {
        ErrorKind::Other
    }
}

#[cfg(test)]
mod tests;
