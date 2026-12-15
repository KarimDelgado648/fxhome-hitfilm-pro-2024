//! Static build info for Fxhome Hitfilm Pro 2024.

pub const BUILD_VERSION: &str  = "v2.9.7";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "21ef431bcd76";
pub const BUILD_TIMESTAMP: u64 = 1738398059;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fxhome Hitfilm Pro 2024", BUILD_VERSION, BUILD_CHANNEL)
}
