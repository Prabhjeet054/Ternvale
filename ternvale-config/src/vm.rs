//! Ternvale's own VM config document.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::disk::Disk;
use crate::error::ConfigError;
use crate::firmware_tables::{self, FirmwareTables};
use crate::{
    AudioSection, CameraSection, ClipboardSection, GpuSection, InputSection, IsoSection, Nic,
    PowerSection, PrintSection, Profile, ReliabilitySection, Share, TpmSection, UsbSection,
    VsockSection,
};

const RAM_QUANTUM_MIB: u64 = 16;
const MIN_CPUS: u32 = 1;
const MAX_CPUS: u32 = 16;

/// Current `config.toml` layout (v1.0). `0` means a v0.1.0 file with no field.
pub const FORMAT_VERSION: u32 = 1;

fn is_zero_format(v: &u32) -> bool {
    *v == 0
}

/// VM description loaded from TOML.
///
/// `from_toml` and `from_path` validate before returning. A value built in code
/// should be passed through [`VmConfig::validate`] before use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VmConfig {
    /// On-disk format. Missing / `0` is the v0.1.0 layout. This build writes
    /// [`FORMAT_VERSION`]. Newer values are refused.
    #[serde(default, skip_serializing_if = "is_zero_format")]
    pub format_version: u32,
    /// Guest name. Also used in the host log file name.
    pub name: String,
    /// `"linux"` (default), `"windows"`, or `"macos"`. See [`Profile`].
    #[serde(default, skip_serializing_if = "Profile::is_linux")]
    pub profile: Profile,
    /// `"auto"` (default), `"native"`, or `"vz"`. Distinct from `[tpm].backend`.
    #[serde(default, skip_serializing_if = "crate::BackendKind::is_auto")]
    pub backend: crate::BackendKind,
    /// vCPU count, from 1 through 16. Required unless the profile has a default.
    pub cpus: u32,
    /// Guest RAM in MiB, a positive multiple of 16. Required unless the profile has a default.
    /// This is the balloon **maximum** (fully deflated size).
    pub ram_mib: u64,
    /// Balloon floor in MiB. The device never asks the guest for more than
    /// `ram_mib - ram_min_mib` pages. Omitted: same as `ram_mib` (no auto inflate).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_min_mib: Option<u64>,
    /// Linux kernel (or other boot image) on the host. Required unless `firmware`
    /// is set; with firmware the guest boots UEFI and the kernel is ignored.
    #[serde(default, skip_serializing_if = "path_is_empty")]
    pub kernel: PathBuf,
    /// Optional initrd. Omitted when the guest boots from the kernel alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initrd: Option<PathBuf>,
    /// Kernel command line. May be empty.
    #[serde(default)]
    pub cmdline: String,
    /// When true, append `root=/dev/vda rootfstype=ext4 rw` (unless `cmdline` already
    /// has a `root=` token) and require at least one disk.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub boot_disk: bool,
    /// Disk images, in guest attachment order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disks: Vec<Disk>,
    /// Read-only installer and driver ISOs, attached after `disks`. See [`IsoSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso: Option<IsoSection>,
    /// NICs, in guest attachment order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nics: Vec<Nic>,
    /// Host file that will receive guest serial output. Created later; it need not exist yet.
    pub serial_log: PathBuf,
    /// Optional firmware image, such as UEFI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firmware: Option<PathBuf>,
    /// UEFI variable store backing file. Created on first boot if missing. Only
    /// used with `firmware`; defaults to [`default_nvram_path`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nvram: Option<PathBuf>,
    /// `"acpi"` or `"fdt"`. Unset: `acpi` with `firmware`, else `fdt`. See
    /// [`VmConfig::effective_firmware_tables`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firmware_tables: Option<FirmwareTables>,
    /// Optional virtio-vsock device (and guest agent server).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vsock: Option<VsockSection>,
    /// TPM backend; unset means `auto`. See [`TpmSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tpm: Option<TpmSection>,
    /// Virtual xHCI + HID keyboard/mouse; unset means enabled. See [`UsbSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usb: Option<UsbSection>,
    /// virtio-sound playback to CoreAudio; unset means enabled. See [`AudioSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioSection>,
    /// Host webcam; unset means off. See [`CameraSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<CameraSection>,
    /// Host folders shared with the guest over virtio-fs (at most one today).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<Share>,
    /// Host sleep/wake, quit, and window-hidden policy.
    #[serde(default, skip_serializing_if = "PowerSection::is_default")]
    pub power: PowerSection,
    /// Guest panic, watchdog, and VMM-process crash policy.
    #[serde(default, skip_serializing_if = "ReliabilitySection::is_default")]
    pub reliability: ReliabilitySection,
    /// AES-256-XTS disks/layers and AES-256-GCM NVRAM, TPM state, and memory
    /// snapshots. The data key is never on the command line or in the environment.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub encryption: bool,
    /// Guest hypervisor at EL2 (`hv_vm_config_set_el2_enabled`). Off by default.
    /// Native only; the host must report EL2 support (`ternvale probe-el2`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nested_virt: bool,
    /// `"host"` (default) or `"baseline"`. See [`crate::CpuProfile`].
    #[serde(default, skip_serializing_if = "crate::CpuProfile::is_host")]
    pub cpu_profile: crate::CpuProfile,
    /// Attach Apple's Linux Rosetta share (`VZLinuxRosettaDirectoryShare`).
    /// Honoured only by the VZ backend; native returns unsupported.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rosetta: bool,
    /// Usermode x86 engine: `none`, `rosetta`, `fex`, `qemu-user`, `auto`.
    /// Default `none`. `auto` is resolved per backend (see ternvale-compat).
    #[serde(default, skip_serializing_if = "crate::X86Emulation::is_none")]
    pub x86_emulation: crate::X86Emulation,
    /// Guest agent policy (`allow_exec`). Omitted: every flag off.
    #[serde(default, skip_serializing_if = "crate::AgentSection::is_default")]
    pub agent: crate::AgentSection,
    /// virtio-gpu 3D. Omitted: `gpu3d = false`. See [`GpuSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<GpuSection>,
    /// Host keyboard mapping. Omitted: Command stays Meta. See [`InputSection`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<InputSection>,
    /// Rich clipboard and drag-and-drop. Omitted: text-only, no Finder drops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clipboard: Option<ClipboardSection>,
    /// Host printer sharing. Omitted: off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<PrintSection>,
}

/// `~/Library/Application Support/Ternvale/<name>/nvram.fd`.
#[tracing::instrument(level = "debug", target = "ternvale::config", skip_all, fields(name))]
pub fn default_nvram_path(name: &str) -> Result<PathBuf, ConfigError> {
    let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) else {
        tracing::error!(target: "ternvale::config", "HOME is unset; cannot place the NVRAM file");
        return Err(ConfigError::NoHome);
    };
    let path = PathBuf::from(home)
        .join("Library/Application Support/Ternvale")
        .join(name)
        .join("nvram.fd");
    tracing::debug!(target: "ternvale::config", path = %path.display(), "default nvram path");
    Ok(path)
}

fn path_is_empty(path: &Path) -> bool {
    path.as_os_str().is_empty()
}

impl VmConfig {
    /// Parse `text` without validating it, for tools that report every problem
    /// in a config rather than the first. Call [`VmConfig::validate`] before use.
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all)]
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        crate::profile::parse(text).map_err(|source| {
            tracing::error!(
                target: "ternvale::config",
                error = %source,
                "failed to parse VM config"
            );
            ConfigError::Parse { source }
        })
    }

    /// Parse `text` and validate it.
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all)]
    pub fn from_toml(text: &str) -> Result<Self, ConfigError> {
        let config = Self::parse(text)?;
        config.validate()?;
        tracing::debug!(
            target: "ternvale::config",
            name = %config.name,
            cpus = config.cpus,
            ram_mib = config.ram_mib,
            "parsed VM config"
        );
        Ok(config)
    }

    /// Read a TOML file and validate it.
    #[tracing::instrument(
        level = "debug",
        target = "ternvale::config",
        skip_all,
        fields(path = %path.display())
    )]
    pub fn from_path(path: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path).map_err(|source| {
            tracing::error!(
                target: "ternvale::config",
                path = %path.display(),
                error = %source,
                "failed to read VM config"
            );
            ConfigError::Read {
                path: path.to_path_buf(),
                source,
            }
        })?;
        Self::from_toml(&text)
    }

    /// Serialize a validated config to TOML.
    #[tracing::instrument(
        level = "debug",
        target = "ternvale::config",
        skip_all,
        fields(name = %self.name)
    )]
    pub fn to_toml(&self) -> Result<String, ConfigError> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|source| {
            tracing::error!(
                target: "ternvale::config",
                name = %self.name,
                error = %source,
                "failed to serialize VM config"
            );
            ConfigError::Serialize { source }
        })
    }

    /// Stamp [`FORMAT_VERSION`] on a v0.1.0-era config (`format_version` 0).
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all)]
    pub fn migrate_from_v0(&mut self) -> Result<(), ConfigError> {
        if self.format_version > FORMAT_VERSION {
            return Err(ConfigError::NewerFormat {
                found: self.format_version,
                supported: FORMAT_VERSION,
            });
        }
        if self.format_version < FORMAT_VERSION {
            tracing::info!(
                target: "ternvale::config",
                from = self.format_version,
                to = FORMAT_VERSION,
                "migrating VM config format_version"
            );
            self.format_version = FORMAT_VERSION;
        }
        Ok(())
    }

    /// Check ranges and that input files exist.
    #[tracing::instrument(
        level = "debug",
        target = "ternvale::config",
        skip_all,
        fields(name = %self.name, cpus = self.cpus, ram_mib = self.ram_mib)
    )]
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.format_version > FORMAT_VERSION {
            return Err(ConfigError::NewerFormat {
                found: self.format_version,
                supported: FORMAT_VERSION,
            });
        }
        validate_name(&self.name)?;
        validate_cpus(self.cpus)?;
        validate_ram(self.ram_mib)?;
        validate_ram_min(self.ram_min_mib, self.ram_mib)?;
        self.validate_boot_source()?;
        firmware_tables::validate(self.firmware_tables, self.firmware.is_some())?;
        self.profile.validate(self)?;
        if let Some(initrd) = &self.initrd {
            require_file("initrd", initrd)?;
        } else {
            tracing::debug!(target: "ternvale::config", "initrd omitted");
        }
        for (index, disk) in self.disks.iter().enumerate() {
            require_file(&format!("disks[{index}].path"), &disk.path)?;
            disk.validate(index)?;
        }
        if let Some(iso) = &self.iso {
            iso.validate(self)?;
        }
        if self.boot_disk {
            if self.disks.is_empty() {
                tracing::error!(
                    target: "ternvale::config",
                    "boot_disk requires at least one disk"
                );
                return Err(ConfigError::BootDiskWithoutDisks);
            }
            tracing::debug!(
                target: "ternvale::config",
                disks = self.disks.len(),
                "boot_disk enabled; guest cmdline will include root=/dev/vda"
            );
        }
        for (index, nic) in self.nics.iter().enumerate() {
            nic.validate(index)?;
        }
        validate_serial_log(&self.serial_log)?;
        if let Some(vsock) = &self.vsock {
            vsock.validate()?;
        }
        self.tpm_section()
            .validate(self.effective_firmware_tables())?;
        self.usb_section().validate()?;
        self.audio_section().validate()?;
        self.camera_section().validate()?;
        self.gpu_section().validate()?;
        if let Some(clipboard) = &self.clipboard {
            clipboard.validate()?;
        }
        if let Some(print) = &self.print {
            print.validate()?;
        }
        if self.shares.len() > 1 {
            return Err(ConfigError::InvalidShare {
                field: "shares",
                reason: "at most one share is supported today".into(),
            });
        }
        self.power.validate()?;
        self.reliability.validate()?;
        for (index, share) in self.shares.iter().enumerate() {
            if let Err(ConfigError::InvalidShare { field, reason }) = share.validate() {
                return Err(ConfigError::InvalidShare {
                    field: "shares",
                    reason: format!("[{index}] {field}: {reason}"),
                });
            }
        }
        if self.rosetta
            && !matches!(
                self.x86_emulation,
                crate::X86Emulation::None
                    | crate::X86Emulation::Auto
                    | crate::X86Emulation::Rosetta
            )
        {
            return Err(ConfigError::X86RosettaConflict {
                got: self.x86_emulation.as_str().to_string(),
            });
        }
        if !self.shares.is_empty() {
            let vsock_ok = self.vsock.as_ref().is_some_and(|section| section.agent);
            if !vsock_ok {
                return Err(ConfigError::InvalidShare {
                    field: "shares",
                    reason: "requires [vsock] with agent = true so the guest can mount the export"
                        .into(),
                });
            }
        }
        tracing::debug!(
            target: "ternvale::config",
            name = %self.name,
            rosetta = self.rosetta,
            "VM config is valid"
        );
        Ok(())
    }

    /// The NVRAM file for a firmware boot: `nvram`, else [`default_nvram_path`].
    /// `None` without `firmware`.
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all, fields(name = %self.name))]
    pub fn nvram_path(&self) -> Result<Option<PathBuf>, ConfigError> {
        if self.firmware.is_none() {
            return Ok(None);
        }
        match &self.nvram {
            Some(path) => Ok(Some(path.clone())),
            None => default_nvram_path(&self.name).map(Some),
        }
    }

    /// Balloon floor: `ram_min_mib`, or `ram_mib` when omitted.
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all, fields(name = %self.name))]
    pub fn balloon_floor_mib(&self) -> u64 {
        self.ram_min_mib.unwrap_or(self.ram_mib)
    }

    /// `agent.allow_exec` (default false).
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all, fields(name = %self.name))]
    pub fn allow_exec(&self) -> bool {
        self.agent.allow_exec
    }

    /// The hardware description the OS gets: `firmware_tables`, else `acpi`
    /// for a firmware boot and `fdt` for a direct kernel boot.
    #[tracing::instrument(level = "debug", target = "ternvale::config", skip_all, fields(name = %self.name))]
    pub fn effective_firmware_tables(&self) -> FirmwareTables {
        firmware_tables::resolve(self.firmware_tables, self.firmware.is_some())
    }

    /// Firmware boot needs `firmware`; a direct boot needs `kernel`.
    /// macOS guests use `VZMacOSBootLoader` (no kernel or EDK2 firmware file).
    fn validate_boot_source(&self) -> Result<(), ConfigError> {
        if self.profile == Profile::Macos {
            tracing::debug!(
                target: "ternvale::config",
                "macos guest: VZMacOSBootLoader; kernel and firmware files are not used"
            );
            return Ok(());
        }
        let Some(firmware) = &self.firmware else {
            tracing::debug!(target: "ternvale::config", "firmware omitted; direct kernel boot");
            require_file("kernel", &self.kernel)?;
            if let Some(nvram) = &self.nvram {
                tracing::warn!(
                    target: "ternvale::config",
                    path = %nvram.display(),
                    "nvram is ignored without firmware"
                );
            }
            return Ok(());
        };
        require_file("firmware", firmware)?;
        if !self.kernel.as_os_str().is_empty() {
            require_file("kernel", &self.kernel)?;
            tracing::warn!(
                target: "ternvale::config",
                kernel = %self.kernel.display(),
                "kernel is ignored when firmware is set; UEFI picks the boot loader"
            );
        }
        if let Some(nvram) = &self.nvram {
            validate_nvram(nvram)?;
        }
        Ok(())
    }
}

fn validate_nvram(path: &Path) -> Result<(), ConfigError> {
    let parent_ok = path
        .parent()
        .is_none_or(|parent| parent.as_os_str().is_empty() || parent.is_dir());
    if path.as_os_str().is_empty() || path.is_dir() || !parent_ok {
        tracing::error!(target: "ternvale::config", path = %path.display(), "rejected nvram path");
        return Err(ConfigError::NvramPath {
            path: path.to_path_buf(),
        });
    }
    tracing::debug!(target: "ternvale::config", path = %path.display(), "accepted nvram path");
    Ok(())
}

fn validate_name(name: &str) -> Result<(), ConfigError> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
    if ok {
        tracing::debug!(target: "ternvale::config", name, "accepted VM name");
        Ok(())
    } else {
        tracing::error!(target: "ternvale::config", name, "rejected VM name");
        Err(ConfigError::InvalidName)
    }
}

fn validate_cpus(cpus: u32) -> Result<(), ConfigError> {
    if (MIN_CPUS..=MAX_CPUS).contains(&cpus) {
        tracing::debug!(target: "ternvale::config", cpus, "accepted cpu count");
        Ok(())
    } else {
        tracing::error!(target: "ternvale::config", cpus, "rejected cpu count");
        Err(ConfigError::InvalidCpus { cpus })
    }
}

fn validate_ram(ram_mib: u64) -> Result<(), ConfigError> {
    if ram_mib > 0 && ram_mib.is_multiple_of(RAM_QUANTUM_MIB) {
        tracing::debug!(target: "ternvale::config", ram_mib, "accepted ram_mib");
        Ok(())
    } else {
        tracing::error!(target: "ternvale::config", ram_mib, "rejected ram_mib");
        Err(ConfigError::InvalidRam { ram_mib })
    }
}

fn validate_ram_min(ram_min_mib: Option<u64>, ram_mib: u64) -> Result<(), ConfigError> {
    let Some(ram_min_mib) = ram_min_mib else {
        return Ok(());
    };
    if ram_min_mib.is_multiple_of(RAM_QUANTUM_MIB) && ram_min_mib <= ram_mib {
        tracing::debug!(
            target: "ternvale::config",
            ram_min_mib,
            ram_mib,
            "accepted ram_min_mib"
        );
        Ok(())
    } else {
        tracing::error!(
            target: "ternvale::config",
            ram_min_mib,
            ram_mib,
            "rejected ram_min_mib"
        );
        Err(ConfigError::InvalidRamMin {
            ram_min_mib,
            ram_mib,
        })
    }
}

pub(crate) fn require_file(field: &str, path: &Path) -> Result<(), ConfigError> {
    if path.is_file() {
        tracing::debug!(
            target: "ternvale::config",
            field,
            path = %path.display(),
            "accepted file"
        );
        Ok(())
    } else {
        tracing::error!(
            target: "ternvale::config",
            field,
            path = %path.display(),
            "required file is missing"
        );
        Err(ConfigError::MissingFile {
            field: field.to_string(),
            path: path.to_path_buf(),
        })
    }
}

fn validate_serial_log(path: &Path) -> Result<(), ConfigError> {
    if path.as_os_str().is_empty() || path.is_dir() {
        tracing::error!(
            target: "ternvale::config",
            path = %path.display(),
            "rejected serial_log"
        );
        return Err(ConfigError::SerialLogDir {
            path: path.to_path_buf(),
        });
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            tracing::error!(
                target: "ternvale::config",
                path = %path.display(),
                parent = %parent.display(),
                "serial_log parent directory is missing"
            );
            return Err(ConfigError::SerialLogDir {
                path: path.to_path_buf(),
            });
        }
    }
    tracing::debug!(
        target: "ternvale::config",
        path = %path.display(),
        "accepted serial_log"
    );
    Ok(())
}
