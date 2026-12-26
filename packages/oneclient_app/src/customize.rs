//! Turns the appearance choices in the settings file into what the window uses

use oneclient_core::settings::{StartPage, UI_SCALE_RANGE};

use crate::routes::Route;

pub fn start_route(page: StartPage) -> Route {
    match page {
        StartPage::Home => Route::Home {},
        StartPage::Versions => Route::Clusters {},
        StartPage::Settings => Route::SettingsAppearance {},
    }
}

/// A hand-edited settings file must not make the window unusable
pub fn ui_scale(percent: u32) -> f64 {
    f64::from(percent.clamp(*UI_SCALE_RANGE.start(), *UI_SCALE_RANGE.end())) / 100.
}

#[cfg(test)]
mod tests {
    use super::ui_scale;

    #[test]
    fn a_wild_scale_stays_usable() {
        assert_eq!(ui_scale(100), 1.);
        assert_eq!(ui_scale(0), 0.7);
        assert_eq!(ui_scale(9000), 1.6);
    }
}
