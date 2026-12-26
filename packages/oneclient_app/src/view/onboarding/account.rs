use freya::prelude::*;
use oneclient_auth::MinecraftAccount;

use crate::components::{AccountForm, Avatar, IconType};
use crate::hooks::{has_migration_data, try_default_account, use_current_account, use_migration};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, text_size};
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();

        let account = try_default_account(&account_query);

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(24.)
            .child(step_heading(
                t("oneclient.onboarding.account.title"),
                t("oneclient.onboarding.account.subtitle"),
            ))
            .child(match &account {
                Some(account) => account_preview(account).into_element(),
                None => AccountForm::new(|()| {}).into_element(),
            })
            .maybe_child(account.is_none().then(|| {
                label()
                    .text(t("oneclient.onboarding.account.skip_hint"))
                    .width(Size::fill())
                    .font_size(text_size(13.))
                    .color(colors::fg_secondary())
                    .into_element()
            }))
            .into_element();

        let back = if has_migration_data(&use_migration()) {
            Route::OnboardingMigration {}
        } else {
            Route::OnboardingLanguage {}
        };
        let page = onboarding_page(
            onboarding_illustration(IconType::OnboardingAccount),
            content,
            onboarding_nav(Some(back), Route::OnboardingBundlePicker {}, true),
        );

        rect().width(Size::fill()).height(Size::fill()).child(page)
    }
}

fn account_preview(account: &MinecraftAccount) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .spacing(24.)
        .child(
            rect()
                .horizontal()
                .spacing(12.)
                .cross_align(Alignment::Center)
                .child(
                    Avatar::new(account.id.to_string())
                        .width(Size::px(48.))
                        .height(Size::px(48.)),
                )
                .child(
                    rect()
                        .vertical()
                        .spacing(4.)
                        .child(
                            label()
                                .text(account.username.clone())
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(account.id.to_string())
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                ),
        )
        .into_element()
}
