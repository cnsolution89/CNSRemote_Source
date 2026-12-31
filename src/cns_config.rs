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
//!
//! Device ID: upstream derives the ID from the MAC address, so RustDesk and
//! CNS Remote on the same PC get the same ID and fight over it on the shared
//! public server. CNS Remote uses its own ID instead (see [`ensure_cns_id`]).

use base::config::keys;
use hbb_common::config::{self, Config};

const DEFAULT_APP_NAME: &str = "CNSRemote";

fn build_env(value: Option<&'static str>) -> Option<&'static str> {
    value.map(str::trim).filter(|v| !v.is_empty())
}

/// Features CNS Remote does not offer, turned off on every PC.
const REMOVED_FEATURES: [&str; 4] = [
    keys::OPTION_ENABLE_REMOTE_PRINTER,
    keys::OPTION_ENABLE_CAMERA,
    keys::OPTION_ENABLE_TERMINAL,
    keys::OPTION_ENABLE_TUNNEL,
];

/// Applies the CNS settings. Safe to call more than once.
pub fn apply() {
    let app_name = build_env(option_env!("CNS_APP_NAME")).unwrap_or(DEFAULT_APP_NAME);
    *config::APP_NAME.write().unwrap() = app_name.to_owned();

    ensure_cns_id();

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
    // CNS Remote keeps remote control, file transfer and PC control only:
    // a PC running it never serves the remote printer, camera, terminal or
    // TCP tunnels, whatever its saved settings say.
    for key in REMOVED_FEATURES {
        settings.insert(key.to_owned(), "N".to_owned());
    }
    drop(settings);

    // UI options for the CNS build:
    // - hide "Powered by RustDesk" (links to rustdesk.com) on the home page;
    // - hide the ID/relay server settings, which are fixed at build time;
    // - hide the menus of the removed features.
    let mut builtin = config::BUILTIN_SETTINGS.write().unwrap();
    for key in [
        keys::OPTION_HIDE_POWERED_BY_ME,
        keys::OPTION_HIDE_SERVER_SETTINGS,
        keys::OPTION_HIDE_REMOTE_PRINTER_SETTINGS,
        keys::OPTION_HIDE_VIEW_CAMERA_MENU,
        keys::OPTION_HIDE_TERMINAL_MENU,
        keys::OPTION_HIDE_TCP_TUNNELING_MENU,
        keys::OPTION_HIDE_TOOLBAR_VIEW_CAMERA,
        keys::OPTION_HIDE_TOOLBAR_TERMINAL,
        keys::OPTION_HIDE_TOOLBAR_TCP_TUNNELING,
    ] {
        builtin.insert(key.to_owned(), "Y".to_owned());
    }
    drop(builtin);

    // Account, address book and "accessible devices" need a paid RustDesk
    // server; the public server CNS Remote uses has none.
    let mut hard = config::HARD_SETTINGS.write().unwrap();
    for key in ["disable-account", "disable-ab"] {
        hard.insert(key.to_owned(), "Y".to_owned());
    }
    drop(hard);
    config::OVERWRITE_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_DISABLE_GROUP_PANEL.to_owned(), "Y".to_owned());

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

/// CNS IDs are 9 digits from 600000000 to 999999999. The upstream MAC-based
/// ID is at most 536870911 (29 bits), so the two can never be equal.
const CNS_ID_MIN: u64 = 600_000_000;
const CNS_ID_SPAN: u64 = 400_000_000;

/// Whether `id` is in the range of the upstream MAC-based ID (29 bits). The
/// MAC the ID was made from may differ from the one read now (a VPN adapter
/// such as Tailscale can change which adapter comes first), so compare the
/// range rather than the exact value.
fn is_upstream_mac_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| b.is_ascii_digit())
        && id.parse::<u64>().map_or(false, |v| v <= 0x1FFF_FFFF)
}

/// The ID upstream would generate from this MAC (`Config::get_auto_id`).
#[cfg(test)]
fn rustdesk_auto_id(mac: &[u8; 6]) -> String {
    let mut id = 0u32;
    for x in &mac[2..] {
        id = (id << 8) | (*x as u32);
    }
    (id & 0x1FFF_FFFF).to_string()
}

/// The CNS ID for this MAC: FNV-1a over a CNS salt and the MAC bytes. It is
/// the same in every process on the PC (service, server, UI), so they agree
/// without talking to each other.
fn cns_auto_id(mac: &[u8; 6]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in b"CNSolution-Remote-ID".iter().chain(mac.iter()) {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (CNS_ID_MIN + h % CNS_ID_SPAN).to_string()
}

/// Gives this PC a CNS-only ID, so CNS Remote never shares an ID with
/// RustDesk on the same PC, whether RustDesk is installed before, after or
/// never (like AnyDesk and RustDesk side by side):
/// - no ID yet (new install): the CNS ID;
/// - an ID in the upstream MAC range (an install before v1.1.0): the CNS ID,
///   once;
/// - anything else (a CNS ID, an ID the server reassigned, a custom ID):
///   unchanged.
fn ensure_cns_id() {
    let mac = match hbb_common::mac_address::get_mac_address() {
        Ok(Some(ma)) => ma.bytes(),
        _ => return, // upstream fallback
    };
    let current = Config::get_id_or(String::new());
    let switch = current.is_empty() || is_upstream_mac_id(&current);
    if !switch {
        return;
    }
    let id = cns_auto_id(&mac);
    if id != current {
        hbb_common::log::info!("CNS ID: {:?} -> {}", current, id);
        Config::set_key_confirmed(false);
        Config::set_id(&id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cns_id_never_equals_upstream_id() {
        for i in 0..10_000u32 {
            let b = i.wrapping_mul(2_654_435_761).to_le_bytes();
            let mac = [0x00, 0x15, b[0], b[1], b[2], b[3]];
            let cns: u64 = cns_auto_id(&mac).parse().unwrap();
            assert!((CNS_ID_MIN..CNS_ID_MIN + CNS_ID_SPAN).contains(&cns));
            assert_ne!(cns_auto_id(&mac), rustdesk_auto_id(&mac));
            assert_eq!(cns_auto_id(&mac), cns_auto_id(&mac));
            assert!(is_upstream_mac_id(&rustdesk_auto_id(&mac)));
            assert!(!is_upstream_mac_id(&cns_auto_id(&mac)));
        }
    }

    #[test]
    fn upstream_mac_id_range() {
        assert!(is_upstream_mac_id("310234520"));
        assert!(is_upstream_mac_id("536870911"));
        assert!(!is_upstream_mac_id("536870912"));
        assert!(!is_upstream_mac_id("1234567890")); // server-reassigned random ID
        assert!(!is_upstream_mac_id("my-pc")); // custom ID
        assert!(!is_upstream_mac_id(""));
    }
}
