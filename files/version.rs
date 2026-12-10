//! Static build info for Madrona Labs Kaivo.

pub const BUILD_VERSION: &str  = "v2.1.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "850b7ee28919";
pub const BUILD_TIMESTAMP: u64 = 1772805294;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Madrona Labs Kaivo", BUILD_VERSION, BUILD_CHANNEL)
}
