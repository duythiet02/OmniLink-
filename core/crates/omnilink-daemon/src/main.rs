//! OmniLink core daemon binary (M0 skeleton).
//!
//! Per `docs/01-architecture.md`, this daemon orchestrates peer discovery, device pairing,
//! encrypted QUIC transport, the session/permission engine, data channels, and authenticated
//! local IPC with the UI and privileged helper processes.

#![forbid(unsafe_code)]

/// Returns the formatted daemon package name and version banner.
fn version_banner() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

fn main() {
    println!("{}", version_banner());
}

#[cfg(test)]
mod tests {
    use super::version_banner;

    #[test]
    fn version_banner_matches_package_metadata() {
        let banner = version_banner();
        assert_eq!(banner, "omnilink-daemon 0.1.0");
    }
}
