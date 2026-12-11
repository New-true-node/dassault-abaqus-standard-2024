//! Static build info for Dassault Abaqus Standard 2024.

pub const BUILD_VERSION: &str  = "v1.6.16";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "4cbac417095b";
pub const BUILD_TIMESTAMP: u64 = 1797863471;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dassault Abaqus Standard 2024", BUILD_VERSION, BUILD_CHANNEL)
}
