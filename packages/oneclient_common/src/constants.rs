pub const DUMMY_REPLACE_NEWLINE: &str = "\n";

pub const CURSEFORGE_API_KEY: &str = "$2a$10$6utA1UNSmFPrE/Lh7b7ndeeGmiOkjKNY8kpFB0fsmE/d42ZAfFgCe";
/// Shows the name of the Discord application it belongs to. Without your own
/// `LAUNCHER_DISCORD_CLIENT_ID` at build time Discord status stays off
pub const DISCORD_CLIENT_ID: Option<&str> = option_env!("LAUNCHER_DISCORD_CLIENT_ID");

pub const MODRINTH_API_URL: &str = "https://api.modrinth.com";
pub const MODRINTH_CDN_PREFIX: &str = "https://cdn.modrinth.com/data/";
pub const CURSEFORGE_API_URL: &str = "https://api.curseforge.com/v1";
pub const CURSEFORGE_GAME_ID: u32 = 432;
pub const METADATA_API_URL: &str = "https://meta.polyfrost.org";
pub const MCLOGS_API_URL: &str = "https://api.mclo.gs/1";
pub const SKYCLIENT_BASE_URL: &str =
    "https://raw.githubusercontent.com/SkyblockClient/SkyblockClient-REPO/refs/heads/main/v1";
pub const META_URL_BASE: &str = "https://data-v2.polyfrost.org";
/// Where accounts live, see `hesap-sunucusu`. Set `ACCOUNT_SERVER_URL` while building to ship
/// a launcher that already points at your server
pub const ACCOUNT_SERVER_URL: &str = match option_env!("ACCOUNT_SERVER_URL") {
    Some(url) => url,
    None => "http://127.0.0.1:8090",
};
pub const CRASH_DATA_URL: &str =
    "https://raw.githubusercontent.com/Polyfrost/CrashData/refs/heads/main/crashes.json";


/// Off unless you build with your own `LAUNCHER_SENTRY_DSN`
pub const SENTRY_DSN: Option<&str> = option_env!("LAUNCHER_SENTRY_DSN");

/// What people see. Settings can replace it on screen
pub const LAUNCHER_NAME: &str = "Hıyar Client";
/// The same name where only plain ASCII is safe, like folders and HTTP headers
pub const LAUNCHER_SLUG: &str = "HiyarClient";

pub const LAUNCHER_LABEL: &str = concat!(
    "Hıyar Client v",
    env!("CARGO_PKG_VERSION"),
    cfg_select! {
        debug_assertions => " (debug)",
        _ => " (release)"
    }
);

pub const TARGET_OS: &str = cfg_select! {
    target_os = "windows" => "windows",
    target_os = "macos" => "osx",
    target_os = "linux" => "linux"
};

pub const NATIVE_ARCH: &str = cfg_select! {
    target_arch = "x86" => "32",
    target_arch = "x86_64" => "64",
    _ => "64"
};

pub const JAVA_BIN: &str = if cfg!(windows) { "javaw.exe" } else { "java" };

pub const ARCH_WIDTH: &str = if cfg!(target_pointer_width = "64") {
    "64"
} else {
    "32"
};

pub const LINE_ENDING: &str = if cfg!(windows) { "\r\n" } else { "\n" };
pub const CLASSPATH_SEPARATOR: &str = if cfg!(windows) { ";" } else { ":" };
