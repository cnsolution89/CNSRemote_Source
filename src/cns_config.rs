//! CNS Remote build-time configuration.
//!
//! Values are baked in at compile time from environment variables so the
//! client connects to the CNS server without any manual setup:
//!
//! | env var                 | meaning                                   | default     |
//! |-------------------------|-------------------------------------------|-------------|
//! | `CNS_APP_NAME`          | app name (exe, service, install dir)      | `CNSRemote` |
//! | `CNS_RENDEZVOUS_SERVER` | ID server host (domain recommended)       | not set     |
//! | `CNS_RELAY_SERVER`      | relay server host (empty = same as ID)    | not set     |
//! | `CNS_RS_PUB_KEY`        | server public key (`id_ed25519.pub`)      | not set     |
//!
//! `CNS_APP_NAME` must not contain spaces: it is used unquoted as the Windows
//! service name and in `taskkill /IM <name>.exe`.
//!
//! Server settings go into `OVERWRITE_SETTINGS`, so users cannot change them
//! from the UI. When a variable is not set at build time the upstream
//! behaviour is kept, which lets local development builds run unchanged.

use base::config::keys;
use hbb_common::config;

const DEFAULT_APP_NAME: &str = "CNSRemote";

fn build_env(value: Option<&'static str>) -> Option<&'static str> {
    value.map(str::trim).filter(|v| !v.is_empty())
}

/// Applies the CNS settings. Safe to call more than once.
pub fn apply() {
    let app_name = build_env(option_env!("CNS_APP_NAME")).unwrap_or(DEFAULT_APP_NAME);
    *config::APP_NAME.write().unwrap() = app_name.to_owned();

    let mut settings = config::OVERWRITE_SETTINGS.write().unwrap();
    if let Some(server) = build_env(option_env!("CNS_RENDEZVOUS_SERVER")) {
        settings.insert(
            keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(),
            server.to_owned(),
        );
    }
    if let Some(relay) = build_env(option_env!("CNS_RELAY_SERVER")) {
        settings.insert(keys::OPTION_RELAY_SERVER.to_owned(), relay.to_owned());
    }
    if let Some(key) = build_env(option_env!("CNS_RS_PUB_KEY")) {
        settings.insert(keys::OPTION_KEY.to_owned(), key.to_owned());
    }
    drop(settings);

    // UI options for the CNS build:
    // - hide "Powered by RustDesk" (links to rustdesk.com) on the home page;
    // - hide the ID/relay server settings, which are fixed at build time.
    let mut builtin = config::BUILTIN_SETTINGS.write().unwrap();
    for key in [
        keys::OPTION_HIDE_POWERED_BY_ME,
        keys::OPTION_HIDE_SERVER_SETTINGS,
    ] {
        builtin.insert(key.to_owned(), "Y".to_owned());
    }
    drop(builtin);

    // Dark theme by default; users can still change it in Settings.
    config::DEFAULT_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_THEME.to_owned(), "dark".to_owned());

    // Upstream update checks point at rustdesk.com: turn them off.
    config::OVERWRITE_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_ENABLE_CHECK_UPDATE.to_owned(), "N".to_owned());
}
