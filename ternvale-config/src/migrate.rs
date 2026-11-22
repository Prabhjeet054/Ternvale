//! Versioned `config.toml` migrations (v0.1.0 → current).

use crate::error::ConfigError;
use crate::vm::{VmConfig, FORMAT_VERSION};

/// Highest `format_version` this build writes.
#[must_use]
#[tracing::instrument(level = "debug", target = "ternvale::config", skip_all)]
pub fn current() -> u32 {
    FORMAT_VERSION
}

/// Parse, refuse newer files, migrate older ones in memory.
#[tracing::instrument(level = "debug", target = "ternvale::config", skip_all)]
pub fn load_and_migrate(text: &str) -> Result<(VmConfig, bool), ConfigError> {
    let mut config = VmConfig::from_toml(text)?;
    let dirty = config.format_version < FORMAT_VERSION;
    config.migrate_from_v0()?;
    Ok((config, dirty))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tree() -> (std::path::PathBuf, String) {
        let dir = std::env::temp_dir().join(format!("tv-mig-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let kernel = dir.join("Image");
        fs::write(&kernel, b"k").expect("k");
        let serial = dir.join("serial.log");
        let text = format!(
            "name = \"legacy\"\ncpus = 1\nram_mib = 256\nkernel = \"{}\"\nserial_log = \"{}\"\n",
            kernel.display(),
            serial.display()
        );
        (dir, text)
    }

    #[test]
    fn v0_1_0_config_migrates_to_current() {
        let (dir, text) = tree();
        let (cfg, dirty) = load_and_migrate(&text).expect("v0.1.0");
        assert!(dirty);
        assert_eq!(cfg.format_version, FORMAT_VERSION);
        assert_eq!(cfg.name, "legacy");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn fixture_v0_1_0_parses_without_format_version() {
        let text = include_str!("../testdata/migrate/v0.1.0.toml");
        let parsed = VmConfig::parse(text).expect("parse v0.1.0");
        assert_eq!(parsed.format_version, 0);
        let mut parsed = parsed;
        parsed.migrate_from_v0().expect("mig");
        assert_eq!(parsed.format_version, FORMAT_VERSION);
    }

    #[test]
    fn fixture_future_config_is_refused() {
        let text = include_str!("../testdata/migrate/future.toml");
        let err = VmConfig::parse(text)
            .expect("parse")
            .migrate_from_v0()
            .expect_err("future");
        assert!(
            err.to_string().contains("newer than this Ternvale"),
            "{err}"
        );
    }

    #[test]
    fn newer_config_is_refused() {
        let (dir, text) = tree();
        let text = format!("{text}format_version = {}\n", FORMAT_VERSION + 90);
        let err = VmConfig::from_toml(&text).expect_err("future");
        assert!(
            err.to_string().contains("newer than this Ternvale"),
            "{err}"
        );
        let _ = fs::remove_dir_all(dir);
    }
}
