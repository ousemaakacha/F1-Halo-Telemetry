//! One identity per running executable; hashing happens once, before telemetry work starts.
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{self, Read},
    path::PathBuf,
    sync::OnceLock,
};
mod compiled {
    include!(concat!(env!("OUT_DIR"), "/runtime_build.rs"));
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct BuildIdentity {
    pub application_version: String,
    pub algorithm_version: String,
    pub build_id: String,
    pub git_revision: Option<String>,
    pub dirty: Option<bool>,
    pub executable_path: Option<PathBuf>,
    pub executable_fnv1a64: Option<String>,
    pub fingerprint_error: Option<String>,
    pub process_id: u32,
    pub configuration: String,
    pub target: String,
    pub test_sources: bool,
    pub schema_version: u32,
}

pub fn unix_ms() -> Option<u64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis().min(u128::from(u64::MAX)) as u64)
}

pub fn identity() -> &'static BuildIdentity {
    static ID: OnceLock<BuildIdentity> = OnceLock::new();
    ID.get_or_init(|| {
        let path = std::env::current_exe();
        let fingerprint = (|| -> io::Result<String> {
            let mut file = File::open(path.as_ref().map_err(|e| io::Error::other(e.to_string()))?)?;
            let mut hash = 0xcbf29ce484222325u64;
            let mut buffer = [0; 65536];
            loop {
                let n = file.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                for &byte in &buffer[..n] {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
            }
            Ok(format!("{hash:016x}"))
        })();
        BuildIdentity {
            application_version: env!("CARGO_PKG_VERSION").into(),
            algorithm_version: crate::intelligence::analysis::ALGORITHM_VERSION.into(),
            build_id: compiled::BUILD_ID.into(),
            git_revision: compiled::GIT_REVISION.map(str::to_owned),
            dirty: compiled::DIRTY,
            executable_path: path.ok(),
            executable_fnv1a64: fingerprint.as_ref().ok().cloned(),
            fingerprint_error: fingerprint.err().map(|e| e.to_string()),
            process_id: std::process::id(),
            configuration: compiled::CONFIGURATION.into(),
            target: compiled::TARGET.into(),
            test_sources: compiled::TEST_SOURCES,
            schema_version: crate::intelligence::model::SCHEMA_VERSION,
        }
    })
}

pub fn label() -> String {
    let version = crate::intelligence::analysis::ALGORITHM_VERSION
        .strip_prefix("rie-deterministic-")
        .unwrap_or(crate::intelligence::analysis::ALGORITHM_VERSION);
    format!(
        "RIE v{version} · app {} · {}",
        env!("CARGO_PKG_VERSION"),
        compiled::BUILD_ID
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn runtime_identity_is_cached_and_label_uses_the_engine_version() {
        let a = super::identity();
        let b = super::identity();
        assert!(std::ptr::eq(a, b));
        assert_eq!(
            a.algorithm_version,
            crate::intelligence::analysis::ALGORITHM_VERSION
        );
        assert!(
            super::label().contains(
                a.algorithm_version
                    .strip_prefix("rie-deterministic-")
                    .unwrap()
            )
        );
        assert_eq!(
            a.executable_path.as_ref(),
            std::env::current_exe().ok().as_ref()
        );
        assert_eq!(a.process_id, std::process::id());
        assert!(!a.build_id.is_empty());
        assert_eq!(
            a.configuration,
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
        );
    }
}
