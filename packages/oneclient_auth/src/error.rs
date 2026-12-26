pub type AuthResult<T> = Result<T, AuthError>;

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error(transparent)]
    Io(#[from] polyio::IOError),

    #[error(transparent)]
    Paths(#[from] oneclient_common::PathsError),

    #[error("account server address {0:?} is not valid; use https://, or http:// on your own network")]
    InvalidServer(String),

    #[error("could not reach the account server: {}", oneclient_net::error_chain(.0))]
    Unreachable(#[source] reqwest::Error),

    #[error("the account server sent an unexpected reply (HTTP {0})")]
    BadReply(u16),

    /// The server's own wording, it already says what to fix
    #[error("{message}")]
    Rejected { code: String, message: String },

    #[error("invalid username: {reason}")]
    InvalidOfflineUsername { reason: String },

    #[error("account {0} is not registered")]
    AccountNotFound(uuid::Uuid),
}

impl AuthError {
    #[must_use]
    pub fn is_session_expired(&self) -> bool {
        matches!(self, Self::Rejected { code, .. } if code == "oturum_gecersiz")
    }
}
