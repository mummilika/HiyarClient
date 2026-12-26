use freya::prelude::*;

use freya::query::MutationStateData;

use crate::components::{Button, TextInput};
use crate::hooks::{
    RenameAccountKeys, mutation_is_running, try_accounts, try_default_account, use_accounts,
    use_current_account, use_dispatch, use_rename_account, use_settings_snapshot,
};
use crate::i18n::{t, tf};
use crate::theme::{colors, text_size};

const FIELD_WIDTH: f32 = 260.;

/// The home screen's name box. A saved account's name plays as that account, any other name
/// plays without one, and a blank box plays as the active account
#[derive(PartialEq)]
pub struct PlayUsername;

impl Component for PlayUsername {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let saved = use_settings_snapshot().settings.play_username;
        let accounts = try_accounts(&use_accounts()).unwrap_or_default();
        let active = try_default_account(&use_current_account());
        let rename = use_rename_account();
        // The name the last rename was for, its error only belongs to that name
        let mut claimed = use_state(String::new);

        let mut typed = use_state({
            let saved = saved.clone();
            move || saved
        });
        // Signing in or switching accounts elsewhere rewrites the box
        use_side_effect_with_deps(&saved, move |saved| {
            typed.set_if_modified(saved.clone());
        });
        let mut last = use_state({
            let saved = saved.clone();
            move || saved
        });
        use_side_effect(move || {
            let name = typed.read().clone();
            if *last.peek() != name {
                last.set(name.clone());
                dispatch.play_as(name.trim());
            }
        });

        let name = typed.read().trim().to_string();
        let playing_as = if name.is_empty() {
            active.clone()
        } else {
            accounts
                .iter()
                .find(|account| account.username == name)
                .cloned()
        };
        let invalid = !name.is_empty() && oneclient_auth::validate_offline_username(&name).is_err();

        // A signed-in player can take the typed name for the account instead of playing as a guest
        let claimable = active
            .as_ref()
            .filter(|account| account.is_server() && !account.needs_sign_in())
            .filter(|_| !name.is_empty() && !invalid && playing_as.is_none())
            .map(|account| account.id);
        let renaming = mutation_is_running(&rename);
        let rename_error = match &*rename.read().state() {
            MutationStateData::Settled { res: Err(err), .. } if *claimed.read() == name => {
                Some(err.to_string())
            }
            _ => None,
        };

        let (hint, color) = match &playing_as {
            _ if rename_error.is_some() && claimable.is_some() => {
                (rename_error.unwrap_or_default(), colors::danger())
            }
            _ if invalid => (
                t("oneclient.components.play_username.invalid").to_string(),
                colors::danger(),
            ),
            Some(account) if account.needs_sign_in() => (
                t("oneclient.components.play_username.signed_out").to_string(),
                colors::danger(),
            ),
            Some(account) if account.is_server() => (
                tf(
                    "oneclient.components.play_username.with_account",
                    &[&account.username],
                ),
                colors::on_art_secondary(),
            ),
            None if name.is_empty() => (
                t("oneclient.components.play_username.empty").to_string(),
                colors::on_art_secondary(),
            ),
            _ => (
                t("oneclient.components.play_username.without_account").to_string(),
                colors::on_art_secondary(),
            ),
        };
        let placeholder = active.map_or_else(
            || t("oneclient.components.play_username.placeholder").to_string(),
            |account| account.username,
        );

        rect()
            .vertical()
            .spacing(6.)
            .margin(Gaps::new(16., 0., 0., 0.))
            .child(
                label()
                    .text(t("oneclient.components.play_username.title"))
                    .font_size(text_size(13.))
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(colors::on_art()),
            )
            .child(
                TextInput::new(typed)
                    .width(Size::px(FIELD_WIDTH))
                    .placeholder(placeholder),
            )
            .child(label().text(hint).font_size(text_size(12.)).color(color))
            .maybe_child(claimable.map(|id| {
                Button::new()
                    .secondary()
                    .enabled(!renaming)
                    .on_press(move |_| {
                        claimed.set(name.clone());
                        rename.mutate(RenameAccountKeys {
                            id,
                            username: name.clone(),
                        });
                    })
                    .text(t("oneclient.components.play_username.claim"))
            }))
    }
}
