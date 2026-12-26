use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

use uuid::Uuid;

use oneclient_common::paths;

use crate::data::MinecraftAccount;
use crate::error::{AuthError, AuthResult};

#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct CredentialsStore {
    pub users: HashMap<Uuid, MinecraftAccount>,
    pub default_user: Option<Uuid>,
    #[serde(skip)]
    disk_backed: bool,
    #[serde(skip)]
    disk_stamp: Option<(SystemTime, u64)>,
}

impl CredentialsStore {
    #[tracing::instrument(level = "debug")]
    pub async fn load() -> AuthResult<Self> {
        let path = paths::auth_file()?;
        let disk_stamp = stamp(&path);
        let mut store = Self::read(&path).await.unwrap_or_default();
        store.disk_backed = true;
        store.disk_stamp = disk_stamp;
        Ok(store)
    }

    async fn read(path: &Path) -> Option<Self> {
        if !path.exists() {
            return Some(Self::default());
        }

        // Older builds left the file readable by everyone
        if let Err(err) = polyio::set_owner_only(path) {
            tracing::warn!("failed to restrict the auth file to its owner: {err}");
        }

        match polyio::read_json(path).await {
            Ok(store) => Some(store),
            Err(err) => {
                tracing::warn!("failed to read auth file: {err}");
                None
            }
        }
    }

    pub async fn reload_if_changed(&mut self) {
        if !self.disk_backed {
            return;
        }
        let Ok(path) = paths::auth_file() else {
            return;
        };
        let disk_stamp = stamp(&path);
        if disk_stamp.is_none() || disk_stamp == self.disk_stamp {
            return;
        }

        tracing::debug!("auth file changed on disk, reloading");
        self.disk_stamp = disk_stamp;
        if let Some(fresh) = Self::read(&path).await {
            self.users = fresh.users;
            self.default_user = fresh.default_user;
        }
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn save(&mut self) -> AuthResult<()> {
        let path = paths::auth_file()?;

        polyio::write_json_atomic_private(&path, &*self).await?;
        self.disk_stamp = stamp(&path);
        Ok(())
    }

    pub fn list_accounts(&self) -> Vec<MinecraftAccount> {
        self.users.values().cloned().collect()
    }

    pub fn get_account(&self, id: Uuid) -> Option<&MinecraftAccount> {
        self.users.get(&id)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(username = %account.username))]
    pub async fn commit_account(
        &mut self,
        account: MinecraftAccount,
    ) -> AuthResult<MinecraftAccount> {
        self.users.insert(account.id, account.clone());
        self.default_user = Some(account.id);

        self.save().await?;
        tracing::debug!("committed account to credentials store");
        Ok(account)
    }

    /// A renamed account has a new id, the entry under the old one goes with the same write
    #[tracing::instrument(level = "debug", skip_all, fields(%old))]
    pub async fn replace_account(
        &mut self,
        old: Uuid,
        account: MinecraftAccount,
    ) -> AuthResult<MinecraftAccount> {
        self.users.remove(&old);
        self.commit_account(account).await
    }

    /// Keeps the entry and its default slot so the UI can offer a sign-in for
    /// this exact account
    #[tracing::instrument(level = "debug", skip(self), fields(%id))]
    pub async fn mark_signed_out(&mut self, id: Uuid) -> AuthResult<()> {
        let Some(account) = self.users.get_mut(&id) else {
            return Err(AuthError::AccountNotFound(id));
        };

        account.signed_out = true;
        account.access_token.clear();
        self.save().await?;
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip(self), fields(%id))]
    pub async fn remove_account(&mut self, id: Uuid) -> AuthResult<Option<MinecraftAccount>> {
        let removed = self.users.remove(&id);

        if self.default_user == Some(id) {
            self.default_user = self.users.keys().copied().next();
        }

        self.save().await?;
        Ok(removed)
    }

    #[tracing::instrument(level = "debug", skip(self), fields(?id))]
    pub async fn set_default_user(&mut self, id: Option<Uuid>) -> AuthResult<()> {
        if let Some(id) = id
            && !self.users.contains_key(&id)
        {
            return Err(AuthError::AccountNotFound(id));
        }

        self.default_user = id;
        self.save().await?;
        Ok(())
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn resolve_default_id(&mut self) -> AuthResult<Option<Uuid>> {
        let id = self
            .default_user
            .or_else(|| self.users.keys().copied().next());

        let Some(id) = id else {
            return Ok(None);
        };

        if !self.users.contains_key(&id) {
            return Ok(None);
        }

        if self.default_user != Some(id) {
            self.default_user = Some(id);
            self.save().await?;
        }

        Ok(Some(id))
    }

    /// Never touches the network
    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn default_account(&mut self) -> AuthResult<Option<MinecraftAccount>> {
        let Some(id) = self.resolve_default_id().await? else {
            return Ok(None);
        };
        let Some(account) = self.users.get(&id).cloned() else {
            return Ok(None);
        };

        Ok(Some(account))
    }
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}
