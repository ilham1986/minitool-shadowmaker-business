//! Static build info for Minitool Shadowmaker Business.

pub const BUILD_VERSION: &str  = "v2.8.17";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "f9c64d26d1c3";
pub const BUILD_TIMESTAMP: u64 = 1737851940;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Minitool Shadowmaker Business", BUILD_VERSION, BUILD_CHANNEL)
}
