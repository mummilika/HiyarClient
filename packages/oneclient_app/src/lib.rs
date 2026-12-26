// TODO Remove this once freya has some workaround for this
#![allow(float_literal_f32_fallback)]
// Instrumented oneclient_core async call chains exceed the default limit
#![recursion_limit = "256"]

mod account_prompt;
mod assets;
mod components;
pub mod crash_report;
pub mod customize;
pub mod disable;
pub mod essential;
pub mod events;
pub mod hooks;
pub(crate) mod i18n;
mod install;
mod keyboard_shortcuts;
mod launcher;
mod layout;
pub mod loader_update;
mod motion;
mod notifications;
pub mod platform;
pub mod recovery;
mod routes;
pub mod state;
pub mod theme;
mod transfer;
pub mod translations;
mod ui;
pub mod updater;
pub(crate) mod utils;
mod view;

pub mod constants;

pub use assets::AppAssets;
pub use components::{ConfirmLinkOverlay, DisableDependentsOverlay, EssentialConfirmOverlay};
pub use events::EventPump;
pub use hooks::*;
pub use routes::{Route, router};
pub use state::{AppChannel, AppState};
