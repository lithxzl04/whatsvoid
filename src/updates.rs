//! Self-update from GitHub releases, through fastframe-update.
//!
//! The crate checks for a newer release, refuses package-managed copies,
//! downloads and verifies the update against the publisher signature, and
//! hands it to a helper that installs it and rolls back if it does not start.
//! WhatsVoid keeps its names, its key, its proxy and its interface.
//!
//! This fork publishes no signed releases of its own yet: the embedded
//! publisher keys below are still upstream's, which only upstream can sign
//! for, so a release tagged here could not be verified. Until the maintainer
//! generates this fork's own key pair and a signing release workflow (see the
//! keys below), automatic update checks stay off by default
//! (`Settings::check_for_updates`), and installs come from source or a
//! package manager.

pub use fastframe_update::{
    CHECK_INTERVAL, DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported,
    Updater,
};
use fastframe_update::{MacConfig, ReqwestTransport, UpdateConfig};

/// WhatsVoid's releases.
pub const CONFIG: UpdateConfig = UpdateConfig {
    // WhatsVoid has no earlier names: it installs beside ZapFast, never in
    // place of it, so no release of this app ever answered to another one.
    legacy_names: &[],
    macos: MacConfig {
        bundle_ids: &["me.paolino.whatsvoid"],
        executable_names: &[],
        legacy_bundle_names: &[],
    },
    // Both keys are ZapFast's, kept so an installed copy still trusts releases
    // signed by the project this is forked from. A release published from this
    // fork needs its own key pair: generate one, replace these two files, and
    // sign the release with it. Nothing else has to change.
    publisher_key: Some(include_str!("../assets/update-public-key.hex")),
    // The next release key, backed up outside GitHub. Releases stay signed
    // with the current key until installs trust this one too.
    additional_publisher_keys: &[include_str!("../assets/update-public-key-next.hex")],
    ..UpdateConfig::new(
        "lithxzl04/whatsvoid",
        "WhatsVoid",
        "whatsvoid",
        env!("CARGO_PKG_VERSION"),
    )
};

/// An updater on the proxy-aware reqwest client.
pub fn updater() -> anyhow::Result<Updater> {
    let mut builder = reqwest::blocking::Client::builder();
    if let Some(proxy) = crate::proxy::reqwest_proxy() {
        builder = builder.proxy(proxy);
    }
    Ok(Updater::new(CONFIG, ReqwestTransport::new(builder)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_config_is_valid() {
        CONFIG.validate().unwrap();
        assert_eq!(CONFIG.current_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(CONFIG.slug, "whatsvoid");
    }

    #[test]
    fn the_updater_starts_on_github() {
        assert!(updater().unwrap().source().is_github());
    }
}
