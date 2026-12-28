//! Host-platform identification and capability contracts.

/// Operating systems supported by the Visual OS Studio host application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostPlatform {
    /// Microsoft Windows.
    Windows,
    /// Linux distributions.
    Linux,
    /// Apple macOS.
    MacOs,
    /// A host platform not explicitly recognized.
    Unknown,
}

/// Returns the compile-time host platform.
#[must_use]
pub const fn current() -> HostPlatform {
    if cfg!(target_os = "windows") { HostPlatform::Windows }
    else if cfg!(target_os = "linux") { HostPlatform::Linux }
    else if cfg!(target_os = "macos") { HostPlatform::MacOs }
    else { HostPlatform::Unknown }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_platform_is_known_on_supported_ci_hosts() {
        assert_ne!(current(), HostPlatform::Unknown);
    }
}
