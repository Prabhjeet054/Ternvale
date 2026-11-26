//! Detect whether a macOS guest disk actually has an installed system.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::ConfigError;
use crate::{Profile, VmConfig};

/// Marker next to `config.toml` when `TERNVALE_SKIP_MACOS_INSTALL` skipped VZMacOSInstaller.
pub const INSTALL_PENDING: &str = "macos-install-pending";

/// GPT header magic at LBA 1 (offset 512).
const EFI_PART: &[u8] = b"EFI PART";

/// True when `bundle/macos-install-pending` exists or the first disk looks empty.
#[tracing::instrument(
    level = "debug",
    target = "ternvale::config",
    skip_all,
    fields(vm = %config.name)
)]
pub fn require_installed(config: &VmConfig, bundle: &Path) -> Result<(), ConfigError> {
    if config.profile != Profile::Macos {
        return Ok(());
    }
    if bundle.join(INSTALL_PENDING).is_file() {
        tracing::warn!(
            target: "ternvale::config",
            vm = %config.name,
            "macos start refused: install-pending marker"
        );
        return Err(ConfigError::MacosNotInstalled {
            name: config.name.clone(),
        });
    }
    let Some(disk) = config.disks.first() else {
        return Err(ConfigError::MacosNotInstalled {
            name: config.name.clone(),
        });
    };
    if !disk_has_partition_table(&disk.path) {
        tracing::warn!(
            target: "ternvale::config",
            vm = %config.name,
            disk = %disk.path.display(),
            "macos start refused: empty system disk"
        );
        return Err(ConfigError::MacosNotInstalled {
            name: config.name.clone(),
        });
    }
    Ok(())
}

/// GPT `EFI PART` at LBA 1 means a restore/install has written a partition table.
#[tracing::instrument(level = "debug", target = "ternvale::config", skip_all, fields(path = %path.display()))]
pub fn disk_has_partition_table(path: &Path) -> bool {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(
                target: "ternvale::config",
                path = %path.display(),
                error = %error,
                "macos disk unreadable"
            );
            return false;
        }
    };
    let mut buf = [0u8; 1024];
    match file.read_exact(&mut buf) {
        Ok(()) => buf[512..520] == *EFI_PART,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn empty_disk_is_not_installed() {
        let dir = std::env::temp_dir().join(format!("tv-macos-empty-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let disk = dir.join("system.img");
        fs::write(&disk, vec![0u8; 2048]).expect("disk");
        assert!(!disk_has_partition_table(&disk));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn gpt_magic_counts_as_installed() {
        let dir = std::env::temp_dir().join(format!("tv-macos-gpt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        let disk = dir.join("system.img");
        let mut buf = vec![0u8; 1024];
        buf[512..520].copy_from_slice(EFI_PART);
        fs::write(&disk, buf).expect("disk");
        assert!(disk_has_partition_table(&disk));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn pending_marker_refuses_start() {
        let dir = std::env::temp_dir().join(format!("tv-macos-pend-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        File::create(dir.join(INSTALL_PENDING)).expect("mark");
        let cfg = VmConfig::parse(
            "name = \"m\"\nprofile = \"macos\"\nbackend = \"vz\"\ncpus = 2\nram_mib = 4096\nserial_log = \"/tmp/s.log\"\n",
        )
        .expect("parse");
        let err = require_installed(&cfg, &dir).expect_err("pending");
        assert!(err.to_string().contains("no installed system"), "{err}");
        let _ = fs::remove_dir_all(dir);
    }
}
