//! Accounts live on the self-hosted account server (`hesap-sunucusu`), nothing here
//! talks to Microsoft. Construct [`AuthService`] in the composition layer and pass it down.
//! Accounts persist to `auth.json`

mod data;
mod error;
mod offline;
mod server;
mod service;
mod store;

pub use data::{AccountKind, MinecraftAccount};
pub use error::{AuthError, AuthResult};
pub use offline::{offline_account, offline_uuid, validate_offline_username};
pub use service::AuthService;
pub use store::CredentialsStore;
