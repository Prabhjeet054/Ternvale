//! Config failures and the shared cross-crate error.

use std::path::PathBuf;

use thiserror::Error;

/// A VM config document failed to parse or failed validation.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// TOML text was not a `VmConfig`.
    #[error("parse VM config: {source}")]
    Parse {
        /// Parser error. Unknown fields are reported here and name the field.
        source: toml::de::Error,
    },

    /// A `VmConfig` could not be written as TOML.
    #[error("serialize VM config: {source}")]
    Serialize {
        /// Serializer error.
        source: toml::ser::Error,
    },

    /// The config file could not be read.
    #[error("read VM config {}: {source}", path.display())]
    Read {
        /// Path passed to `VmConfig::from_path`.
        path: PathBuf,
        /// IO error from `read_to_string`.
        source: std::io::Error,
    },

    /// `name` is empty or not safe to embed in a log file name.
    #[error("name must be a non-empty ASCII identifier (letters, digits, '-' or '_')")]
    InvalidName,

    /// `cpus` was outside `1..=16`.
    #[error("cpus must be from 1 to 16, got {cpus}")]
    InvalidCpus {
        /// The rejected value.
        cpus: u32,
    },

    /// `ram_mib` was zero or not a multiple of 16.
    #[error("ram_mib must be a positive multiple of 16, got {ram_mib}")]
    InvalidRam {
        /// The rejected value, in MiB.
        ram_mib: u64,
    },

    /// `ram_min_mib` was not a multiple of 16 or was larger than `ram_mib`.
    #[error(
        "ram_min_mib must be a multiple of 16 and at most ram_mib ({ram_mib}), got {ram_min_mib}"
    )]
    InvalidRamMin {
        /// The rejected floor, in MiB.
        ram_min_mib: u64,
        /// Configured guest RAM maximum, in MiB.
        ram_mib: u64,
    },

    /// An input file named by the config is missing.
    #[error("{field} is not an existing file: {}", path.display())]
    MissingFile {
        /// Config field, such as `kernel` or `disks[0].path`.
        field: String,
        /// Path that was not a regular file.
        path: PathBuf,
    },

    /// `serial_log` cannot be created because its parent directory is missing,
    /// or the path points at a directory.
    #[error("serial_log parent is not an existing directory: {}", path.display())]
    SerialLogDir {
        /// The `serial_log` path from the config.
        path: PathBuf,
    },

    /// A NIC entry has an empty backend name.
    #[error("nics[{index}].backend is empty")]
    EmptyNicBackend {
        /// Index into `nics`.
        index: usize,
    },

    /// A NIC mode / network / bridge field is invalid.
    #[error("nics[{index}].{field}: {reason}")]
    InvalidNic {
        /// Index into `nics`.
        index: usize,
        /// Field, such as `mode` or `bridge_interface`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// `boot_disk` was set but `disks` is empty.
    #[error("boot_disk requires at least one disk")]
    BootDiskWithoutDisks,

    /// `nvram` is a directory, or its parent directory is missing.
    #[error("nvram must be a file path in an existing directory: {}", path.display())]
    NvramPath {
        /// The `nvram` path from the config.
        path: PathBuf,
    },

    /// `HOME` is unset, so the default NVRAM path cannot be built.
    #[error("HOME is unset; set nvram explicitly")]
    NoHome,

    /// `firmware_tables = "acpi"` on a direct kernel boot.
    #[error("firmware_tables = \"acpi\" needs firmware (UEFI installs the ACPI tables)")]
    AcpiWithoutFirmware,

    /// `tpm.backend = "swtpm"` for a guest that cannot see the TPM.
    #[error("tpm.backend = \"swtpm\" needs firmware_tables = \"acpi\" (the guest finds the TPM through ACPI), got {tables}")]
    TpmNeedsAcpi {
        /// The effective `firmware_tables`.
        tables: crate::FirmwareTables,
    },

    /// `[tpm] enabled = false` together with settings that only apply to a TPM.
    #[error("tpm.enabled = false removes the TPM, so {field} has nothing to configure; drop one of them")]
    TpmDisabledConflict {
        /// The conflicting field: `tpm.backend = "swtpm"` or `tpm.swtpm`.
        field: &'static str,
    },

    /// The profile boots through UEFI, but `firmware` is unset.
    #[error("profile = \"{profile}\" needs firmware (the guest boots through UEFI and reads ACPI tables)")]
    ProfileNeedsFirmware {
        /// The configured profile.
        profile: crate::Profile,
    },

    /// macOS guest disk has no installed OS (empty image or skipped IPSW install).
    #[error(
        "macOS guest {name:?} has no installed system. Download a restore image from Apple and run: ternvale create --macos --name {name} --ipsw /path/to.ipsw (Ternvale does not ship IPSW files)"
    )]
    MacosNotInstalled {
        /// VM name.
        name: String,
    },

    /// `rosetta = true` together with a non-Rosetta `x86_emulation`.
    #[error(
        "rosetta = true conflicts with x86_emulation = \"{got}\" (use \"auto\" or \"rosetta\", or drop rosetta)"
    )]
    X86RosettaConflict {
        /// The `x86_emulation` value.
        got: String,
    },

    /// A setting contradicts what the profile selects.
    #[error("profile = \"{profile}\" conflicts with {field}: {reason}")]
    ProfileConflict {
        /// The configured profile.
        profile: crate::Profile,
        /// The conflicting setting, such as `firmware_tables = "fdt"`.
        field: &'static str,
        /// Why the profile needs otherwise.
        reason: &'static str,
    },

    /// `cpus` or `ram_mib` is below the profile's guest OS minimum.
    #[error(
        "profile = \"{profile}\" needs {field} of at least {minimum}, got {got} ({requirement})"
    )]
    BelowProfileMinimum {
        /// The configured profile.
        profile: crate::Profile,
        /// `cpus` or `ram_mib`.
        field: &'static str,
        /// The smallest accepted value.
        minimum: u64,
        /// The configured value.
        got: u64,
        /// The guest OS requirement behind the minimum.
        requirement: &'static str,
    },

    /// An `[iso]` slot is not a usable disc image.
    #[error("{field} {}: {reason}", path.display())]
    InvalidIso {
        /// `iso.installer`, `iso.tools`, `iso.drivers`, or `iso.unattend`.
        field: &'static str,
        /// Configured image.
        path: PathBuf,
        /// What is wrong.
        reason: String,
    },

    /// A `[vsock]` setting is out of range.
    #[error("{field}: {reason}")]
    InvalidVsock {
        /// Field, such as `vsock.cid`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[usb]` passthrough entry is invalid.
    #[error("{field}: {reason}")]
    InvalidUsb {
        /// Field, such as `usb.passthrough[0].port`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[gpu]` display-quality field is invalid.
    #[error("{field}: {reason}")]
    InvalidGpu {
        /// Field, such as `gpu.scale`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[[shares]]` entry is invalid.
    #[error("{field}: {reason}")]
    InvalidShare {
        /// Field, such as `shares[0].tag`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[print]` field is invalid.
    #[error("{field}: {reason}")]
    InvalidPrint {
        /// Field, such as `print.share`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[clipboard]` field is invalid.
    #[error("{field}: {reason}")]
    InvalidClipboard {
        /// Field, such as `clipboard.max_mib`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[power]` field is invalid.
    #[error("{field}: {reason}")]
    InvalidPower {
        /// Field, such as `power.graceful_timeout_secs`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// A `[reliability]` field is invalid.
    #[error("{field}: {reason}")]
    InvalidReliability {
        /// Field, such as `reliability.dump_ram_max_mib`.
        field: &'static str,
        /// What is wrong.
        reason: String,
    },

    /// On-disk `format_version` is newer than this build.
    #[error(
        "VM config format_version {found} is newer than this Ternvale (supports up to {supported}); upgrade the app"
    )]
    NewerFormat {
        /// Version in the file.
        found: u32,
        /// Highest version this build understands.
        supported: u32,
    },

    /// A `[[disks]]` cache/queue field is out of range.
    #[error("{field}: {reason}")]
    InvalidDisk {
        /// Field, such as `disks[0].io_workers`.
        field: String,
        /// What is wrong.
        reason: String,
    },
}

/// Error type other Ternvale crates can return without depending on each other.
///
/// Subsystem crates map their own errors into [`TernvaleError::Subsystem`].
/// Config failures use [`TernvaleError::Config`].
#[derive(Debug, Error)]
pub enum TernvaleError {
    /// VM config parse or validation failed.
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// A failure from another crate, labeled with that crate's subsystem.
    #[error("{subsystem}: {message}")]
    Subsystem {
        /// Short subsystem name, such as `hv` or `vmm`.
        subsystem: &'static str,
        /// Already-rendered cause. The source crate owns the typed error.
        message: String,
    },
}

impl TernvaleError {
    /// Wrap a message from another crate.
    #[tracing::instrument(
        level = "debug",
        target = "ternvale::config",
        skip(message),
        fields(subsystem)
    )]
    pub fn subsystem(subsystem: &'static str, message: impl Into<String>) -> Self {
        let message = message.into();
        tracing::debug!(
            target: "ternvale::config",
            subsystem,
            %message,
            "wrapped subsystem error"
        );
        Self::Subsystem { subsystem, message }
    }
}
