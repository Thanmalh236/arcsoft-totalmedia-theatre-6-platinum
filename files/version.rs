//! Static build info for Arcsoft Totalmedia Theatre 6 Platinum.

pub const BUILD_VERSION: &str  = "v2.4.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "9d40d9bdcde1";
pub const BUILD_TIMESTAMP: u64 = 1727842956;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arcsoft Totalmedia Theatre 6 Platinum", BUILD_VERSION, BUILD_CHANNEL)
}
