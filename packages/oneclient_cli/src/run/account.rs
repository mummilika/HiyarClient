use std::sync::Arc;

use clap::Subcommand;
use oneclient_core::LauncherState;
use serde::{Deserialize, Serialize};

use super::find_account;
use crate::Output;
use crate::output::{bold, dim, good, table, when};

#[derive(Debug, Clone, Subcommand, Serialize, Deserialize)]
pub enum AccountCommand {
    /// List accounts
    #[command(visible_alias = "ls")]
    List,
    /// Make an account the default for launching
    Use { account: String },
    /// Remove an account
    #[command(visible_alias = "rm")]
    Remove { account: String },
}

pub(super) async fn run(
    state: &Arc<LauncherState>,
    command: AccountCommand,
    out: &Output,
) -> anyhow::Result<()> {
    match command {
        AccountCommand::List => {
            let accounts = state.auth.list_accounts().await;
            if accounts.is_empty() {
                out.line("No accounts yet, sign in from the Hıyar Client window");
                return Ok(());
            }
            let default = state.auth.default_account().await.ok().flatten();
            let rows: Vec<Vec<String>> = accounts
                .iter()
                .map(|account| {
                    let is_default = default.as_ref().is_some_and(|d| d.id == account.id);
                    vec![
                        if is_default {
                            format!("{} {}", bold(&account.username), good("(default)"))
                        } else {
                            account.username.clone()
                        },
                        if account.is_offline() {
                            "offline".to_string()
                        } else {
                            "account".to_string()
                        },
                        dim(account.id),
                        if account.is_offline() {
                            String::new()
                        } else if account.needs_sign_in() {
                            "signed out".to_string()
                        } else {
                            when(account.expires)
                        },
                    ]
                })
                .collect();
            out.line(table(&["NAME", "KIND", "UUID", "TOKEN EXPIRES"], &rows));
            Ok(())
        }
        AccountCommand::Use { account } => {
            let account = find_account(state, &account).await?;
            state.auth.set_default_account(Some(account.id)).await?;
            out.line(format!("Now playing as {}", bold(&account.username)));
            Ok(())
        }
        AccountCommand::Remove { account } => {
            let account = find_account(state, &account).await?;
            state.auth.remove_account(account.id).await?;
            out.line(format!("Removed {}", bold(&account.username)));
            Ok(())
        }
    }
}
