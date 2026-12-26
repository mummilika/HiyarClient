use std::path::PathBuf;

use freya::prelude::*;
use oneclient_core::settings::{CardSize, LauncherSettings, StartPage};

use crate::components::{Button, Dropdown, Icon, IconType, TextInput, toggle_controlled};
use crate::hooks::{Actions, use_dispatch, use_settings_snapshot};
use crate::i18n::t;
use crate::layout::SearchItem;
use crate::routes::Route;
use crate::view::app::settings::{section_header, settings_row};

const CONTROL_WIDTH: f32 = 220.;
const CONTROL_HEIGHT: f32 = 34.;
const SCALES: [u32; 8] = [70, 80, 90, 100, 110, 125, 140, 160];
const DIMS: [u32; 7] = [0, 15, 30, 45, 60, 75, 90];

/// The launcher's own look beyond colors: its name, the picture behind the home page, how big
/// everything is and which parts are on screen
#[derive(PartialEq)]
pub struct CustomizeSection;

impl Component for CustomizeSection {
    fn render(&self) -> impl IntoElement {
        let settings = use_settings_snapshot().settings;
        let dispatch = use_dispatch();

        rect()
            .vertical()
            .width(Size::fill())
            .spacing(4.)
            .child(section_header(t(
                "oneclient.settings.customize.section.window",
            )))
            .child(settings_row(
                IconType::Pencil01,
                t("oneclient.settings.customize.title.title"),
                t("oneclient.settings.customize.title.description"),
                TitleField,
            ))
            .child(settings_row(
                IconType::Colors,
                t("oneclient.settings.customize.background.title"),
                settings.background_image.as_ref().map_or_else(
                    || t("oneclient.settings.customize.background.description").to_string(),
                    |path| path.display().to_string(),
                ),
                background_buttons(settings.background_image.is_some(), &dispatch),
            ))
            .maybe(settings.background_image.is_none(), |el| {
                el.child(settings_row(
                    IconType::Eye,
                    t("oneclient.settings.customize.version_art.title"),
                    t("oneclient.settings.customize.version_art.description"),
                    switch(settings.version_art_background, &dispatch, |settings| {
                        &mut settings.version_art_background
                    }),
                ))
            })
            .child(settings_row(
                IconType::Moon01,
                t("oneclient.settings.customize.dim.title"),
                t("oneclient.settings.customize.dim.description"),
                percent_field(
                    &DIMS,
                    settings.background_dim,
                    &dispatch,
                    |settings, value| {
                        settings.background_dim = value;
                    },
                ),
            ))
            .child(settings_row(
                IconType::Maximize01,
                t("oneclient.settings.customize.scale.title"),
                t("oneclient.settings.customize.scale.description"),
                percent_field(&SCALES, settings.ui_scale, &dispatch, |settings, value| {
                    settings.ui_scale = value;
                }),
            ))
            .child(settings_row(
                IconType::Play,
                t("oneclient.settings.customize.start_page.title"),
                t("oneclient.settings.customize.start_page.description"),
                choice_field(
                    vec![
                        (StartPage::Home, t("oneclient.components.navbar.home")),
                        (
                            StartPage::Versions,
                            t("oneclient.components.navbar.versions"),
                        ),
                        (
                            StartPage::Settings,
                            t("oneclient.settings.customize.start_page.settings"),
                        ),
                    ],
                    settings.start_page,
                    &dispatch,
                    |settings, value| settings.start_page = value,
                ),
            ))
            .child(section_header(t(
                "oneclient.settings.customize.section.home",
            )))
            .child(settings_row(
                IconType::LayoutTop,
                t("oneclient.settings.customize.card_size.title"),
                t("oneclient.settings.customize.card_size.description"),
                choice_field(
                    vec![
                        (
                            CardSize::Small,
                            t("oneclient.settings.customize.card_size.small"),
                        ),
                        (
                            CardSize::Medium,
                            t("oneclient.settings.customize.card_size.medium"),
                        ),
                        (
                            CardSize::Large,
                            t("oneclient.settings.customize.card_size.large"),
                        ),
                    ],
                    settings.card_size,
                    &dispatch,
                    |settings, value| settings.card_size = value,
                ),
            ))
            .child(settings_row(
                IconType::Eye,
                t("oneclient.settings.customize.recents.title"),
                t("oneclient.settings.customize.recents.description"),
                switch(settings.show_recents, &dispatch, |settings| {
                    &mut settings.show_recents
                }),
            ))
            .child(settings_row(
                IconType::Eye,
                t("oneclient.settings.customize.versions_link.title"),
                t("oneclient.settings.customize.versions_link.description"),
                switch(settings.show_versions_link, &dispatch, |settings| {
                    &mut settings.show_versions_link
                }),
            ))
            .child(settings_row(
                IconType::Eye,
                t("oneclient.settings.customize.browse_link.title"),
                t("oneclient.settings.customize.browse_link.description"),
                switch(settings.show_browse_link, &dispatch, |settings| {
                    &mut settings.show_browse_link
                }),
            ))
            .child(settings_row(
                IconType::Bell01,
                t("oneclient.settings.customize.bell.title"),
                t("oneclient.settings.customize.bell.description"),
                switch(settings.show_notification_bell, &dispatch, |settings| {
                    &mut settings.show_notification_bell
                }),
            ))
    }
}

#[derive(PartialEq)]
struct TitleField;

impl Component for TitleField {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let saved = use_settings_snapshot().settings.launcher_title;
        let typed = use_state({
            let saved = saved.clone();
            move || saved
        });
        let mut last = use_state(move || saved);
        use_side_effect(move || {
            let title = typed.read().clone();
            if *last.peek() != title {
                last.set(title.clone());
                dispatch.edit_settings(|settings| settings.launcher_title = title);
            }
        });

        TextInput::new(typed)
            .width(Size::px(CONTROL_WIDTH))
            .placeholder(oneclient_common::constants::LAUNCHER_NAME)
    }
}

fn background_buttons(picked: bool, dispatch: &Actions) -> impl IntoElement {
    let choose = dispatch.clone();
    let clear = dispatch.clone();

    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(8.)
        .maybe_child(picked.then(|| {
            Button::new()
                .secondary()
                .small()
                .on_press(move |_| clear.edit_settings(|settings| settings.background_image = None))
                .text(t("oneclient.common.reset"))
        }))
        .child(
            Button::new()
                .secondary()
                .small()
                .on_press(move |_| {
                    let dispatch = choose.clone();
                    spawn(async move {
                        let picked = rfd::AsyncFileDialog::new()
                            .set_title(t("oneclient.settings.customize.background.title"))
                            .add_filter("PNG, JPG, WEBP", &["png", "jpg", "jpeg", "webp"])
                            .pick_file()
                            .await;
                        if let Some(file) = picked {
                            let path: PathBuf = file.path().to_path_buf();
                            dispatch.edit_settings(|settings| {
                                settings.background_image = Some(path);
                            });
                        }
                    });
                })
                .child(Icon::new(IconType::Colors).size(14.))
                .text(t("oneclient.settings.customize.background.choose")),
        )
}

fn choice_field<T: Copy + PartialEq + 'static>(
    options: Vec<(T, &'static str)>,
    current: T,
    dispatch: &Actions,
    apply: fn(&mut LauncherSettings, T),
) -> impl IntoElement {
    let dispatch = dispatch.clone();
    let shown = options
        .iter()
        .find(|(value, _)| *value == current)
        .map_or("", |(_, label)| *label);
    let labels = options
        .iter()
        .map(|(_, label)| (*label).to_string())
        .collect();

    Dropdown::new(shown, labels)
        .width(Size::px(CONTROL_WIDTH))
        .height(Size::px(CONTROL_HEIGHT))
        .on_select(move |index: usize| {
            if let Some((value, _)) = options.get(index).copied() {
                dispatch.edit_settings(|settings| apply(settings, value));
            }
        })
}

fn percent_field(
    steps: &'static [u32],
    current: u32,
    dispatch: &Actions,
    apply: fn(&mut LauncherSettings, u32),
) -> impl IntoElement {
    let dispatch = dispatch.clone();
    let labels = steps.iter().map(|step| format!("%{step}")).collect();

    Dropdown::new(format!("%{current}"), labels)
        .width(Size::px(CONTROL_WIDTH))
        .height(Size::px(CONTROL_HEIGHT))
        .on_select(move |index: usize| {
            if let Some(value) = steps.get(index).copied() {
                dispatch.edit_settings(|settings| apply(settings, value));
            }
        })
}

fn switch(
    on: bool,
    dispatch: &Actions,
    field: fn(&mut LauncherSettings) -> &mut bool,
) -> impl IntoElement {
    let dispatch = dispatch.clone();
    toggle_controlled(
        on,
        EventHandler::new(move |()| {
            dispatch.edit_settings(|settings| *field(settings) = !on);
        }),
    )
}

inventory::submit! {
    SearchItem {
        id: "appearance.customize",
        icon: IconType::Pencil01,
        title: "oneclient.settings.customize.section.window",
        description: "oneclient.settings.customize.title.description",
        keywords: &[
            "name", "title", "background", "picture", "wallpaper", "scale", "zoom", "size",
            "start page", "hide", "navbar", "cards", "isim", "arka plan", "resim", "boyut",
        ],
        route: Route::SettingsAppearance {},
    }
}
