use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// Registered on the self-hosted account server
    Server,
    /// Just a username
    Offline,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct MinecraftAccount {
    pub id: Uuid,
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The account server's token. Never handed to the game, whose command line other
    /// programs can read
    pub access_token: String,
    pub expires: DateTime<Utc>,
    pub kind: AccountKind,
    /// The server rejected the token, the entry stays listed until the user signs in again
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signed_out: bool,
}

impl std::fmt::Debug for MinecraftAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MinecraftAccount")
            .field("id", &self.id)
            .field("username", &self.username)
            .field("kind", &self.kind)
            .field("signed_out", &self.signed_out)
            .finish_non_exhaustive()
    }
}

impl MinecraftAccount {
    pub fn is_server(&self) -> bool {
        self.kind == AccountKind::Server
    }

    pub fn is_offline(&self) -> bool {
        self.kind == AccountKind::Offline
    }

    pub fn needs_sign_in(&self) -> bool {
        self.is_server() && (self.signed_out || self.is_expired())
    }

    pub fn is_expired(&self) -> bool {
        self.expires <= Utc::now()
    }
}
