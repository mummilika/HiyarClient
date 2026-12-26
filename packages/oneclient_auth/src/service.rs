use oneclient_net::RequestClient;
use tokio::sync::{Mutex, MutexGuard};
use uuid::Uuid;

use crate::data::MinecraftAccount;
use crate::error::{AuthError, AuthResult};
use crate::offline::{offline_account, validate_offline_username};
use crate::server;
use crate::store::CredentialsStore;

pub struct AuthService {
    store: Mutex<CredentialsStore>,
    net: RequestClient,
}

impl AuthService {
    /// A missing or unreadable `auth.json` yields an empty store rather than
    /// failing so a corrupt file means "sign in again" not "will not start"
    pub async fn load(net: RequestClient) -> AuthResult<Self> {
        Ok(Self::with_store(CredentialsStore::load().await?, net))
    }

    #[must_use]
    pub fn with_store(store: CredentialsStore, net: RequestClient) -> Self {
        Self {
            store: Mutex::new(store),
            net,
        }
    }

    async fn store(&self) -> MutexGuard<'_, CredentialsStore> {
        let mut store = self.store.lock().await;
        store.reload_if_changed().await;
        store
    }

    fn server_url(&self) -> String {
        self.net.config().account_server_url.clone()
    }

    #[tracing::instrument(skip_all)]
    pub async fn register(&self, email: &str, password: &str) -> AuthResult<()> {
        server::register(self.net.http(), &self.server_url(), email, password).await
    }

    #[tracing::instrument(skip_all)]
    pub async fn confirm(
        &self,
        email: &str,
        password: &str,
        code: &str,
    ) -> AuthResult<MinecraftAccount> {
        let account =
            server::confirm(self.net.http(), &self.server_url(), email, password, code).await?;
        self.store().await.commit_account(account).await
    }

    #[tracing::instrument(skip_all, fields(%id))]
    pub async fn rename(&self, id: Uuid, username: &str) -> AuthResult<MinecraftAccount> {
        let account = self
            .get_account(id)
            .await
            .ok_or(AuthError::AccountNotFound(id))?;
        let renamed =
            server::rename(self.net.http(), &self.server_url(), account, username).await?;
        self.store().await.replace_account(id, renamed).await
    }

    #[tracing::instrument(skip_all)]
    pub async fn login(&self, email: &str, password: &str) -> AuthResult<MinecraftAccount> {
        let account = server::login(self.net.http(), &self.server_url(), email, password).await?;
        self.store().await.commit_account(account).await
    }

    /// Saves a name to pick from later, nothing leaves this computer
    pub async fn add_offline_account(&self, username: String) -> AuthResult<MinecraftAccount> {
        validate_offline_username(&username)?;
        self.store()
            .await
            .commit_account(offline_account(username))
            .await
    }

    pub async fn list_accounts(&self) -> Vec<MinecraftAccount> {
        self.store().await.list_accounts()
    }

    pub async fn get_account(&self, id: Uuid) -> Option<MinecraftAccount> {
        self.store().await.get_account(id).cloned()
    }

    pub async fn default_account(&self) -> AuthResult<Option<MinecraftAccount>> {
        self.store().await.default_account().await
    }

    /// Who the game starts as for a typed username: the saved account with that name, or
    /// else just the name. Blank falls back to the default account
    pub async fn account_named(&self, username: &str) -> AuthResult<Option<MinecraftAccount>> {
        let username = username.trim();
        if username.is_empty() {
            return self.default_account().await;
        }
        let saved = self
            .list_accounts()
            .await
            .into_iter()
            .find(|account| account.username == username);
        if saved.is_some() {
            return Ok(saved);
        }
        validate_offline_username(username)?;
        Ok(Some(offline_account(username.to_string())))
    }

    #[tracing::instrument(level = "debug", skip(self), fields(?id))]
    pub async fn set_default_account(&self, id: Option<Uuid>) -> AuthResult<()> {
        self.store().await.set_default_user(id).await
    }

    /// The server is told so the token stops working, but being offline never keeps the
    /// account on this computer
    #[tracing::instrument(skip(self), fields(%id))]
    pub async fn remove_account(&self, id: Uuid) -> AuthResult<()> {
        let removed = self.store().await.remove_account(id).await?;
        if let Some(account) = removed.filter(|account| !account.needs_sign_in())
            && account.is_server()
            && let Err(err) =
                server::logout(self.net.http(), &self.server_url(), &account.access_token).await
        {
            tracing::warn!("could not sign out on the account server: {err}");
        }
        Ok(())
    }

    /// Announces the account to its server right before the game starts so the server's
    /// plugin lets it in. Singleplayer still works when this fails, so callers only warn
    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn announce_play(&self, account: &MinecraftAccount) -> AuthResult<()> {
        if !account.is_server() {
            return Ok(());
        }
        let result =
            server::announce_play(self.net.http(), &self.server_url(), &account.access_token)
                .await;
        if result.as_ref().is_err_and(AuthError::is_session_expired) {
            self.store().await.mark_signed_out(account.id).await?;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use oneclient_net::NetConfig;

    use super::*;
    use crate::offline::offline_uuid;

    #[tokio::test]
    async fn a_typed_name_wins_over_the_default_account() {
        let mut store = CredentialsStore::default();
        let mut saved = offline_account("Ali_42".into());
        saved.kind = crate::AccountKind::Server;
        saved.access_token = "token".into();
        store.default_user = Some(saved.id);
        store.users.insert(saved.id, saved);
        let net = RequestClient::new(NetConfig::default()).unwrap();
        let auth = AuthService::with_store(store, net);

        let as_account = auth.account_named(" Ali_42 ").await.unwrap().unwrap();
        assert!(as_account.is_server());
        assert!(auth.account_named("").await.unwrap().unwrap().is_server());

        let guest = auth.account_named("Veli").await.unwrap().unwrap();
        assert!(guest.is_offline());
        assert_eq!(guest.id, offline_uuid("Veli"));
        assert!(guest.access_token.is_empty());

        assert!(auth.account_named("a b").await.is_err());
    }
}
