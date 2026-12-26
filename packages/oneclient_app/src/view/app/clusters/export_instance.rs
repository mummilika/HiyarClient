use std::collections::BTreeSet;

use freya::animation::{
    AnimNum, Ease, Function, OnChange, OnCreation, use_animation_with_dependencies,
};
use freya::prelude::*;
use oneclient_common::domain::ContentType;
use oneclient_core::clusters::{ExportMode, ExportOptions, SettingsChoice};

use super::instance::{WideCard, wide_card};
use crate::components::{
    Button, FileChoice, Icon, IconType, OverlayPopup, checkbox_labeled, note, settings_file_picker,
};
use crate::hooks::{load_setting_files, use_dispatch};
use crate::i18n::{t, tf};
use crate::theme::{colors, rounded, text_size};
use crate::ui::{border_all_color, divider};

const DIALOG_WIDTH: f32 = 520.;
const TILE_SIZE: f32 = 40.;
const ROW_TILE_SIZE: f32 = 32.;
const EXPAND_BUTTON_SIZE: f32 = 36.;
const EXPANDED_MAX_HEIGHT: f32 = 900.;
const MAX_HEIGHT_PERCENT: f32 = 90.;

const EXPORTED_TYPES: [(ContentType, IconType, &str, &str); 3] = [
    (
        ContentType::Mod,
        IconType::CodeSnippet02,
        "oneclient.clusters.export.content.mods",
        "oneclient.clusters.export.content.mods.blurb",
    ),
    (
        ContentType::ResourcePack,
        IconType::Colors,
        "oneclient.clusters.export.content.resource_packs",
        "oneclient.clusters.export.content.resource_packs.blurb",
    ),
    (
        ContentType::Shader,
        IconType::PaintPour,
        "oneclient.clusters.export.content.shaders",
        "oneclient.clusters.export.content.shaders.blurb",
    ),
];

#[derive(Clone, Copy, PartialEq)]
enum SaveStep {
    Content,
    Format,
}

#[derive(Clone, Copy)]
struct Picks {
    open: State<bool>,
    files: FileChoice,
}

impl Picks {
    fn choice(&self) -> SettingsChoice {
        match &*self.files.chosen.read() {
            None => SettingsChoice::All,
            Some(paths) if paths.is_empty() => SettingsChoice::None,
            Some(paths) => SettingsChoice::Only(paths.clone()),
        }
    }
}

#[derive(PartialEq)]
pub struct ExportInstanceModal {
    cluster_id: i64,
    name: String,
    on_close: EventHandler<()>,
}

impl ExportInstanceModal {
    pub fn new(cluster_id: i64, name: String, on_close: impl Into<EventHandler<()>>) -> Self {
        Self {
            cluster_id,
            name,
            on_close: on_close.into(),
        }
    }
}

impl Component for ExportInstanceModal {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let cluster_id = self.cluster_id;
        let picks = Picks {
            open: use_state(|| false),
            files: FileChoice::use_new(),
        };
        let step = use_state(|| SaveStep::Content);
        let file_mode = use_state(|| ExportMode::OneClient);
        let types = [use_state(|| true), use_state(|| true), use_state(|| true)];
        let playtime = use_state(|| false);

        use_hook(move || {
            let mut chosen = picks.files.chosen;
            chosen.set(Some(BTreeSet::new()));
            let mut files = picks.files.files;
            spawn(async move { files.set(Some(load_setting_files(cluster_id).await)) });
        });

        let close = self.on_close.clone();
        let current = *step.read();
        let fill = current == SaveStep::Format && *picks.open.read();
        let (body, footer) = match current {
            SaveStep::Content => content_view(&self.name, types, step, close.clone()),
            SaveStep::Format => save_view(
                &self.name,
                cluster_id,
                picks,
                types,
                file_mode,
                playtime,
                step,
                &dispatch,
                close.clone(),
            ),
        };

        let mut content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(16.)
            .padding(Gaps::new_all(20.))
            .children(body);
        let mut dialog = rect()
            .vertical()
            .width(Size::px(DIALOG_WIDTH))
            .max_width(Size::window_percent(92.))
            .corner_radius(rounded(16.))
            .background(colors::page_elevated())
            .border(border_all_color(1., colors::component_border()))
            .overflow(Overflow::Clip);
        if fill {
            content = content.height(Size::flex(1.)).content(Content::Flex);
            // `Size::px` is DPI-scaled, a raw constant in `Size::func` would not be
            dialog = dialog
                .content(Content::Flex)
                .height(Size::window_percent(MAX_HEIGHT_PERCENT))
                .max_height(Size::px(EXPANDED_MAX_HEIGHT));
        } else {
            dialog = dialog.max_height(Size::window_percent(MAX_HEIGHT_PERCENT));
        }

        let close_scrim = close.clone();
        OverlayPopup::new()
            .on_close(move |()| close_scrim.call(()))
            .child(
                rect()
                    .width(Size::window_percent(100.))
                    .height(Size::window_percent(100.))
                    .center()
                    .child(
                        dialog.child(content).child(divider()).child(
                            rect()
                                .width(Size::fill())
                                .padding(Gaps::new(16., 20., 16., 20.))
                                .child(footer),
                        ),
                    ),
            )
            .into_element()
    }
}

fn title(text: String) -> Element {
    label()
        .text(text)
        .font_size(text_size(22.))
        .font_weight(FontWeight::BOLD)
        .color(colors::fg_strong())
        .into_element()
}

fn tile(icon: IconType, size: f32, color: Color, background: Color) -> Element {
    rect()
        .width(Size::px(size))
        .height(Size::px(size))
        .center()
        .corner_radius(rounded(size / 4.))
        .background(background)
        .child(Icon::new(icon).size(size / 2.).color(color))
        .into_element()
}

fn card() -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .corner_radius(rounded(12.))
        .background(colors::page())
        .border(border_all_color(1., colors::component_border()))
}

fn dialog_header(
    icon: Element,
    heading: String,
    subtitle: Option<&str>,
    close: EventHandler<()>,
) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .spacing(14.)
        .child(icon)
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.))
                .spacing(4.)
                .child(title(heading))
                .maybe_child(subtitle.map(|text| note(text, 13.5))),
        )
        .child(
            Button::new()
                .ghost()
                .icon()
                .on_press(move |_| close.call(()))
                .child(
                    Icon::new(IconType::XClose)
                        .size(18.)
                        .color(colors::fg_secondary()),
                ),
        )
        .into_element()
}

fn footer(left: Option<Element>, right: Vec<Element>) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .child(rect().horizontal().width(Size::flex(1.)).children(left))
        .child(rect().horizontal().spacing(8.).children(right))
        .into_element()
}

fn settings_card(picks: Picks, fill: bool) -> Element {
    let expanded = *picks.open.read();
    let header = rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(12.)
        .padding(Gaps::new(14., 14., 14., 14.))
        .child(tile(
            IconType::Sliders04,
            ROW_TILE_SIZE,
            colors::fg_primary(),
            colors::component_bg(),
        ))
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.))
                .spacing(2.)
                .child(
                    label()
                        .text(t("oneclient.clusters.export.settings.include"))
                        .font_size(text_size(14.5))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(colors::fg_strong()),
                )
                .child(note(t("oneclient.clusters.export.settings.subtitle"), 13.)),
        )
        .child(ExpandButton { open: picks.open });

    let mut card = card().child(header);
    if fill {
        card = card.height(Size::flex(1.)).content(Content::Flex);
    }
    if expanded {
        let mut picker = rect()
            .vertical()
            .width(Size::fill())
            .spacing(12.)
            .padding(Gaps::new(12., 10., 14., 10.));
        if fill {
            picker = picker.height(Size::flex(1.)).content(Content::Flex);
        }
        card = card.child(divider()).child(
            picker
                .children(settings_file_picker(picks.files, fill))
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .content(Content::Flex)
                        .spacing(8.)
                        .padding(Gaps::new(0., 6., 0., 6.))
                        .child(
                            Icon::new(IconType::Lock01)
                                .size(14.)
                                .color(colors::fg_secondary()),
                        )
                        .child(
                            label()
                                .text(t("oneclient.clusters.export.settings.private"))
                                .width(Size::flex(1.))
                                .font_size(text_size(12.5))
                                .color(colors::fg_secondary()),
                        ),
                ),
        );
    }
    card.into_element()
}

fn content_view(
    name: &str,
    types: [State<bool>; 3],
    mut step: State<SaveStep>,
    close: EventHandler<()>,
) -> (Vec<Element>, Element) {
    let any = types.iter().any(|picked| *picked.read());
    let body = vec![
        dialog_header(
            tile(
                IconType::Download01,
                TILE_SIZE,
                colors::fg_primary(),
                colors::component_bg(),
            ),
            tf("oneclient.clusters.export.title", &[&name]),
            Some(t("oneclient.clusters.export.content.description")),
            close,
        ),
        rect()
            .vertical()
            .width(Size::fill())
            .spacing(10.)
            .children(EXPORTED_TYPES.iter().zip(types).map(
                |(&(_, icon, title, blurb), mut picked)| {
                    wide_card(WideCard {
                        icon,
                        title: t(title).to_string(),
                        badge: None,
                        blurb: t(blurb).to_string(),
                        meta: String::new(),
                        selected: *picked.read(),
                        on_press: (move |()| picked.toggle()).into(),
                        trailing: None,
                    })
                },
            ))
            .into_element(),
    ];
    let footer = footer(
        None,
        vec![
            Button::new()
                .primary()
                .enabled(any)
                .on_press(move |_| step.set(SaveStep::Format))
                .text(t("oneclient.common.next"))
                .into_element(),
        ],
    );
    (body, footer)
}

#[allow(clippy::too_many_arguments)]
fn save_view(
    name: &str,
    cluster_id: i64,
    picks: Picks,
    types: [State<bool>; 3],
    mut file_mode: State<ExportMode>,
    playtime: State<bool>,
    mut step: State<SaveStep>,
    dispatch: &crate::hooks::Actions,
    close: EventHandler<()>,
) -> (Vec<Element>, Element) {
    let chosen = *file_mode.read();
    let mods_off = EXPORTED_TYPES
        .iter()
        .zip(types)
        .any(|((kind, ..), picked)| *kind == ContentType::Mod && !*picked.read());
    let cards = [
        (
            ExportMode::OneClient,
            IconType::IconLogo,
            oneclient_common::constants::LAUNCHER_NAME,
            Some(t("oneclient.clusters.export.oneclient.badge")),
            t("oneclient.clusters.export.oneclient.blurb"),
        ),
        (
            ExportMode::Compatibility,
            IconType::Globe01,
            t("oneclient.clusters.export.compatibility.title"),
            None,
            t("oneclient.clusters.export.compatibility.blurb"),
        ),
    ];

    let export = dispatch.clone();
    let close_export = close.clone();
    let expanded = *picks.open.read();
    let mut body = vec![dialog_header(
        tile(
            IconType::Download01,
            TILE_SIZE,
            colors::fg_primary(),
            colors::component_bg(),
        ),
        tf("oneclient.clusters.export.title", &[&name]),
        None,
        close,
    )];
    if !expanded {
        body.push(
            rect()
                .vertical()
                .width(Size::fill())
                .spacing(10.)
                .children(cards.into_iter().filter(|_| !mods_off).map(
                    |(option, icon, title, badge, blurb)| {
                        wide_card(WideCard {
                            icon,
                            title: title.to_string(),
                            badge: badge.map(str::to_string),
                            blurb: blurb.to_string(),
                            meta: String::new(),
                            selected: chosen == option,
                            on_press: (move |()| file_mode.set(option)).into(),
                            trailing: None,
                        })
                    },
                ))
                .into_element(),
        );
    }
    body.push(settings_card(picks, expanded));
    if !expanded && chosen == ExportMode::OneClient {
        body.push(
            checkbox_labeled(playtime, t("oneclient.clusters.export.playtime")).into_element(),
        );
    }
    let footer = footer(
        Some(back_button(move || step.set(SaveStep::Content))),
        vec![
            Button::new()
                .primary()
                .on_press(move |_| {
                    let mode = *file_mode.peek();
                    let skipped = EXPORTED_TYPES
                        .iter()
                        .zip(types)
                        .filter(|(_, picked)| !*picked.peek())
                        .map(|((content_type, ..), _)| *content_type)
                        .collect();
                    let options = ExportOptions::new(mode)
                        .with_setting_choice(picks.choice())
                        .with_playtime(mode == ExportMode::OneClient && *playtime.peek())
                        .without_types(skipped);
                    export.export_cluster(cluster_id, options);
                    close_export.call(());
                })
                .text(t("oneclient.clusters.export.confirm"))
                .into_element(),
        ],
    );
    (body, footer)
}

fn back_button(mut on_back: impl FnMut() + 'static) -> Element {
    Button::new()
        .ghost()
        .on_press(move |_| on_back())
        .child(Icon::new(IconType::ArrowLeft).size(16.))
        .text(t("oneclient.common.back"))
        .into_element()
}

#[derive(PartialEq)]
struct ExpandButton {
    open: State<bool>,
}

impl Component for ExpandButton {
    fn render(&self) -> impl IntoElement {
        let mut open = self.open;
        let is_open = *open.read();
        let swing = use_animation_with_dependencies(&is_open, |conf, open| {
            conf.on_creation(OnCreation::Finish);
            conf.on_change(OnChange::Rerun);
            let (from, to) = if *open { (0., 180.) } else { (180., 0.) };
            AnimNum::new(from, to)
                .time(180)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        Button::new()
            .secondary()
            .icon()
            .width(Size::px(EXPAND_BUTTON_SIZE))
            .height(Size::px(EXPAND_BUTTON_SIZE))
            .on_press(move |_| open.toggle())
            .child(
                Icon::new(IconType::ChevronDown)
                    .size(18.)
                    .rotate(swing.get().value())
                    .color(colors::fg_primary()),
            )
    }
}
