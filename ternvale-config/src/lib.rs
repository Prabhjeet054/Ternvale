//! VM configuration and the shared [`TernvaleError`] for Ternvale.
//!
//! The on-disk format is TOML, parsed with serde. [`VmConfig::from_toml`] rejects
//! unknown fields and runs validation before returning.

mod agent;
mod assoc;
mod audio;
mod backend;
mod camera;
mod clipboard;
mod cpu;
mod disk;
mod error;
mod filename;
mod firmware_tables;
mod gpu;
mod input;
mod iso;
mod macos_guest;
mod migrate;
mod nic;
mod policy;
mod power;
mod print;
mod privacy;
mod profile;
mod reliability;
mod share;
mod tpm;
mod usb;
mod vm;
mod vsock;
mod x86;

pub use agent::{AgentSection, DEFAULT_URL_SCHEMES};
pub use assoc::{
    check_host_url, file_ext, guest_file_to_host, host_file_to_guest, is_blocked_exec_ext,
    url_scheme, BLOCKED_EXEC_EXTS,
};
pub use audio::AudioSection;
pub use backend::BackendKind;
pub use camera::{CameraSection, CameraTransport};
pub use clipboard::{ClipboardSection, DEFAULT_CONFIRM_MIB, DEFAULT_MAX_FILES, DEFAULT_MAX_MIB};
pub use cpu::CpuProfile;
pub use disk::{Disk, DiskCache, DiskFlush, DEFAULT_IO_WORKERS, DEFAULT_QUEUE_DEPTH};
pub use error::{ConfigError, TernvaleError};
pub use filename::{sanitize_file_name, unique_path, MAX_SAFE_NAME};
pub use firmware_tables::FirmwareTables;
pub use gpu::{GpuColorSpace, GpuSection, GpuWindows};
pub use input::{CmdMap, InputSection};
pub use iso::{disc_format, BlockDevice, BlockRole, IsoSection, OPTICAL_SECTOR_BYTES};
pub use macos_guest::{
    disk_has_partition_table, require_installed as require_macos_installed, INSTALL_PENDING,
};
pub use migrate::{current as config_format_version, load_and_migrate};
pub use nic::{ForwardProto, Nic, NicMode, PortForward};
pub use policy::{parse_cidr, CidrPort, NicPolicy};
pub use power::{OnQuit, PowerSection, DEFAULT_GRACEFUL_TIMEOUT_SECS, MAX_GRACEFUL_TIMEOUT_SECS};
pub use print::{PrintSection, MAX_PRINTER_NAME as MAX_PRINT_NAME, MAX_SHARED_PRINTERS};
pub use privacy::{PrivacySnapshot, SharePrivacy, UsbPrivacy};
pub use profile::{
    is_iso9660, Profile, VirtioTransport, WINDOWS_MIN_CPUS, WINDOWS_MIN_DISK_BYTES,
    WINDOWS_MIN_RAM_MIB,
};
pub use reliability::{
    OnPanic, OnVmmCrash, OnWatchdog, ReliabilitySection, DEFAULT_DUMP_RAM_MAX_MIB,
    MAX_DUMP_RAM_MAX_MIB,
};
pub use share::{is_guest_mount_point, Share, MAX_MOUNT_PATH, MAX_TAG_LEN};
pub use tpm::{TpmBackendKind, TpmSection, TPM_STATE_SUFFIX};
pub use usb::{UsbPassthroughEntry, UsbSection};
pub use vm::{default_nvram_path, VmConfig, FORMAT_VERSION};
pub use vsock::{VsockSection, MAX_UDS_DIR};
pub use x86::X86Emulation;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{ConfigError, TernvaleError, VmConfig};

    struct Fixture {
        dir: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "ternvale-config-{}-{}-{}",
                std::process::id(),
                nanos,
                id
            ));
            fs::create_dir_all(&dir).expect("temp dir");
            for name in ["kernel", "initrd", "disk.img", "firmware.fd"] {
                fs::write(dir.join(name), b"x").expect("temp file");
            }
            Self { dir }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.dir.join(name)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let removed = fs::remove_dir_all(&self.dir);
            if let Err(err) = removed {
                panic!("remove {}: {err}", self.dir.display());
            }
        }
    }

    fn sample(fix: &Fixture) -> String {
        format!(
            r#"
name = "alpine"
cpus = 2
ram_mib = 512
kernel = "{kernel}"
initrd = "{initrd}"
cmdline = "console=ttyAMA0"
serial_log = "{serial}"
firmware = "{firmware}"

[[disks]]
path = "{disk}"
read_only = false

[[nics]]
backend = "user"
"#,
            kernel = toml_path(&fix.path("kernel")),
            initrd = toml_path(&fix.path("initrd")),
            serial = toml_path(&fix.path("serial.log")),
            firmware = toml_path(&fix.path("firmware.fd")),
            disk = toml_path(&fix.path("disk.img")),
        )
    }

    fn toml_path(path: &Path) -> String {
        path.display().to_string().replace('\\', "\\\\")
    }

    #[test]
    fn vmnet_nic_modes_parse_and_reject_bridged_without_iface() {
        let fix = Fixture::new();
        let host = format!(
            "{}\n[[nics]]\nbackend = \"vmnet\"\nmode = \"host-only\"\nnetwork = \"lab\"\n",
            sample(&fix).replace("[[nics]]\nbackend = \"user\"\n", "")
        );
        let config = VmConfig::from_toml(&host).expect("host-only");
        assert_eq!(config.nics[0].mode, crate::NicMode::HostOnly);
        assert_eq!(config.nics[0].host_network(), "lab");
        let bridged = format!(
            "{}\n[[nics]]\nbackend = \"vmnet\"\nmode = \"bridged\"\n",
            sample(&fix).replace("[[nics]]\nbackend = \"user\"\n", "")
        );
        let error = VmConfig::from_toml(&bridged).expect_err("bridged");
        assert!(
            matches!(
                error,
                ConfigError::InvalidNic {
                    field: "bridge_interface",
                    ..
                }
            ),
            "{error}"
        );
        let ok = format!(
            "{}\n[[nics]]\nbackend = \"vmnet\"\nmode = \"bridged\"\nbridge_interface = \"en0\"\n",
            sample(&fix).replace("[[nics]]\nbackend = \"user\"\n", "")
        );
        let config = VmConfig::from_toml(&ok).expect("bridged en0");
        assert_eq!(config.nics[0].bridge_interface.as_deref(), Some("en0"));
    }

    #[test]
    fn reliability_table_parses_in_a_vm_document() {
        let fix = Fixture::new();
        let text = format!(
            "{}\n[reliability]\non_panic = \"dump-and-pause\"\non_watchdog = \"pause\"\n",
            sample(&fix)
        );
        let config = VmConfig::from_toml(&text).expect("parse");
        assert_eq!(config.reliability.on_panic, super::OnPanic::DumpAndPause);
        assert_eq!(config.reliability.on_watchdog, super::OnWatchdog::Pause);
        let dumped = config.to_toml().expect("toml");
        assert!(dumped.contains("dump-and-pause"), "{dumped}");
        let bad = format!("{}\n[reliability]\ndump_ram_max_mib = 0\n", sample(&fix));
        let error = VmConfig::from_toml(&bad).expect_err("cap");
        assert!(
            matches!(error, ConfigError::InvalidReliability { .. }),
            "{error}"
        );
    }

    #[test]
    fn crate_name_is_stable() {
        assert_eq!(env!("CARGO_PKG_NAME"), "ternvale-config");
    }

    #[test]
    fn cpu_profile_defaults_to_host() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("parse");
        assert!(config.cpu_profile.is_host());
        let text = format!("cpu_profile = \"baseline\"\n{}", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("cpu");
        assert_eq!(config.cpu_profile, super::CpuProfile::Baseline);
        let dumped = config.to_toml().expect("toml");
        assert!(dumped.contains("cpu_profile = \"baseline\""), "{dumped}");
    }

    #[test]
    fn gpu3d_defaults_off() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("parse");
        assert!(!config.gpu3d());
        let text = format!("{}\n[gpu]\ngpu3d = true\n", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("gpu3d");
        assert!(config.gpu3d());
        let dumped = config.to_toml().expect("toml");
        assert!(dumped.contains("gpu3d = true"), "{dumped}");
    }

    #[test]
    fn nested_virt_defaults_off() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("parse");
        assert!(!config.nested_virt);
        let text = format!("nested_virt = true\n{}", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("nested");
        assert!(config.nested_virt);
        let dumped = config.to_toml().expect("toml");
        assert!(dumped.contains("nested_virt = true"), "{dumped}");
    }

    #[test]
    fn rosetta_flag_parses_default_false() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("parse");
        assert!(!config.rosetta);
        let text = format!("rosetta = true\n{}", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("rosetta");
        assert!(config.rosetta);
        let dumped = config.to_toml().expect("toml");
        assert!(dumped.contains("rosetta = true"), "{dumped}");
    }

    #[test]
    fn encryption_flag_parses() {
        let fix = Fixture::new();
        let text = format!("encryption = true\n{}", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("parse");
        assert!(config.encryption);
        let dumped = config.to_toml().expect("toml");
        assert!(dumped.contains("encryption = true"), "{dumped}");
    }

    #[test]
    fn valid_config_round_trips() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("parse");
        assert_eq!(config.name, "alpine");
        assert_eq!(config.cpus, 2);
        assert_eq!(config.ram_mib, 512);
        assert_eq!(config.cmdline, "console=ttyAMA0");
        assert!(!config.boot_disk);
        assert_eq!(config.disks.len(), 1);
        assert!(!config.disks[0].read_only);
        assert_eq!(config.nics.len(), 1);
        assert_eq!(config.nics[0].backend, "user");
        assert_eq!(config.nics[0].mode, crate::NicMode::Shared);
        assert!(!config.encryption);
        let text = config.to_toml().expect("serialize");
        let again = VmConfig::from_toml(&text).expect("reparse");
        assert_eq!(config, again);
    }

    #[test]
    fn disk_cache_flush_and_queue_fields_parse() {
        let fix = Fixture::new();
        let extra = format!(
            r#"
[[disks]]
path = "{disk}"
read_only = false
cache = "none"
flush = "fast"
io_workers = 4
queue_depth = 64
multi_queue = true
"#,
            disk = toml_path(&fix.path("disk.img")),
        );
        let text = sample(&fix).replace(
            &format!(
                "[[disks]]\npath = \"{}\"\nread_only = false\n",
                toml_path(&fix.path("disk.img"))
            ),
            &extra,
        );
        let config = VmConfig::from_toml(&text).expect("parse disk knobs");
        assert_eq!(config.disks[0].cache, crate::DiskCache::None);
        assert_eq!(config.disks[0].flush, crate::DiskFlush::Fast);
        assert_eq!(config.disks[0].io_workers, 4);
        assert_eq!(config.disks[0].queue_depth, 64);
        assert!(config.disks[0].multi_queue);
        let bad = sample(&fix).replace("read_only = false", "read_only = false\nio_workers = 0\n");
        let error = VmConfig::from_toml(&bad).expect_err("io_workers 0");
        assert!(matches!(error, ConfigError::InvalidDisk { .. }), "{error}");
    }

    #[test]
    fn rejects_ram_that_is_not_a_multiple_of_16() {
        let fix = Fixture::new();
        let text = sample(&fix).replace("ram_mib = 512", "ram_mib = 24");
        let error = VmConfig::from_toml(&text).expect_err("bad ram");
        assert!(matches!(error, ConfigError::InvalidRam { ram_mib: 24 }));
        assert!(error.to_string().contains("ram_mib"), "{error}");
    }

    #[test]
    fn ram_min_mib_is_the_balloon_floor() {
        let fix = Fixture::new();
        let text = sample(&fix).replace("ram_mib = 512", "ram_mib = 512\nram_min_mib = 256");
        let config = VmConfig::from_toml(&text).expect("ram_min");
        assert_eq!(config.ram_min_mib, Some(256));
        assert_eq!(config.balloon_floor_mib(), 256);
        let omitted = VmConfig::from_toml(&sample(&fix)).expect("omit ram_min");
        assert_eq!(omitted.balloon_floor_mib(), omitted.ram_mib);
        let over = sample(&fix).replace("ram_mib = 512", "ram_mib = 512\nram_min_mib = 1024");
        let error = VmConfig::from_toml(&over).expect_err("floor above ram");
        assert!(matches!(
            error,
            ConfigError::InvalidRamMin {
                ram_min_mib: 1024,
                ram_mib: 512
            }
        ));
    }

    #[test]
    fn rejects_zero_cpus() {
        let fix = Fixture::new();
        let text = sample(&fix).replace("cpus = 2", "cpus = 0");
        let error = VmConfig::from_toml(&text).expect_err("zero cpus");
        assert!(matches!(error, ConfigError::InvalidCpus { cpus: 0 }));
        assert!(error.to_string().contains("cpus"), "{error}");
    }

    #[test]
    fn rejects_missing_kernel() {
        let fix = Fixture::new();
        let missing = fix.path("no-such-kernel");
        let text = sample(&fix).replace(&toml_path(&fix.path("kernel")), &toml_path(&missing));
        let error = VmConfig::from_toml(&text).expect_err("missing kernel");
        match &error {
            ConfigError::MissingFile { field, .. } => assert_eq!(field, "kernel"),
            other => panic!("expected missing kernel, got {other}"),
        }
        assert!(error.to_string().contains("kernel"), "{error}");
    }

    #[test]
    fn rejects_unknown_field() {
        let fix = Fixture::new();
        let text = format!("{}\nbogus = true\n", sample(&fix));
        let error = VmConfig::from_toml(&text).expect_err("unknown field");
        assert!(error.to_string().contains("bogus"), "{error}");
    }

    #[test]
    fn rejects_boot_disk_without_disks() {
        let fix = Fixture::new();
        let text = format!(
            r#"
name = "diskboot"
cpus = 1
ram_mib = 256
kernel = "{kernel}"
boot_disk = true
serial_log = "{serial}"
"#,
            kernel = toml_path(&fix.path("kernel")),
            serial = toml_path(&fix.path("serial.log")),
        );
        let error = VmConfig::from_toml(&text).expect_err("boot_disk without disks");
        assert!(matches!(error, ConfigError::BootDiskWithoutDisks));
        assert!(error.to_string().contains("boot_disk"), "{error}");
    }

    #[test]
    fn parse_skips_validation_but_not_syntax() {
        let text = "name = \"x\"\ncpus = 99\nram_mib = 256\nkernel = \"/no/such/Image\"\nserial_log = \"/no/dir/s.log\"\n";
        let config = VmConfig::parse(text).expect("parse without validation");
        assert_eq!(config.cpus, 99);
        assert!(VmConfig::from_toml(text).is_err());
        let error = VmConfig::parse("name = ").expect_err("bad toml");
        assert!(matches!(error, ConfigError::Parse { .. }), "{error}");
    }

    #[test]
    fn accepts_boot_disk_with_a_disk() {
        let fix = Fixture::new();
        let text = format!(
            r#"
name = "diskboot"
cpus = 1
ram_mib = 256
kernel = "{kernel}"
boot_disk = true
serial_log = "{serial}"

[[disks]]
path = "{disk}"
read_only = false
"#,
            kernel = toml_path(&fix.path("kernel")),
            serial = toml_path(&fix.path("serial.log")),
            disk = toml_path(&fix.path("disk.img")),
        );
        let config = VmConfig::from_toml(&text).expect("parse");
        assert!(config.boot_disk);
        assert_eq!(config.disks.len(), 1);
    }

    fn firmware_only(fix: &Fixture, extra: &str) -> String {
        format!(
            r#"
name = "uefi"
cpus = 1
ram_mib = 256
serial_log = "{serial}"
firmware = "{firmware}"
{extra}
"#,
            serial = toml_path(&fix.path("serial.log")),
            firmware = toml_path(&fix.path("firmware.fd")),
        )
    }

    #[test]
    fn firmware_boot_does_not_need_a_kernel() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&firmware_only(&fix, "")).expect("parse");
        assert!(config.kernel.as_os_str().is_empty());
        let text = config.to_toml().expect("serialize");
        assert!(!text.contains("kernel"), "{text}");
        assert_eq!(VmConfig::from_toml(&text).expect("reparse"), config);
    }

    #[test]
    fn direct_boot_still_needs_a_kernel() {
        let fix = Fixture::new();
        let text = firmware_only(&fix, "").replace(
            &format!("firmware = \"{}\"", toml_path(&fix.path("firmware.fd"))),
            "",
        );
        let error = VmConfig::from_toml(&text).expect_err("no kernel");
        assert!(
            matches!(&error, ConfigError::MissingFile { field, .. } if field == "kernel"),
            "{error}"
        );
    }

    #[test]
    fn nvram_defaults_per_vm_and_honours_an_explicit_path() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&firmware_only(&fix, "")).expect("parse");
        let default = config.nvram_path().expect("path").expect("firmware set");
        assert!(
            default.ends_with("Library/Application Support/Ternvale/uefi/nvram.fd"),
            "{}",
            default.display()
        );
        let explicit = fix.path("vars.fd");
        let text = firmware_only(&fix, &format!("nvram = \"{}\"", toml_path(&explicit)));
        let config = VmConfig::from_toml(&text).expect("parse explicit");
        assert_eq!(config.nvram_path().expect("path"), Some(explicit));
        let direct = VmConfig::from_toml(&sample(&fix).replace(
            &format!("firmware = \"{}\"", toml_path(&fix.path("firmware.fd"))),
            "",
        ))
        .expect("direct");
        assert_eq!(direct.nvram_path().expect("path"), None);
    }

    #[test]
    fn firmware_tables_parse_default_and_round_trip() {
        use super::FirmwareTables;
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&firmware_only(&fix, "")).expect("default");
        assert_eq!(config.firmware_tables, None);
        assert_eq!(config.effective_firmware_tables(), FirmwareTables::Acpi);
        assert!(!config
            .to_toml()
            .expect("serialize")
            .contains("firmware_tables"));
        let text = firmware_only(&fix, "firmware_tables = \"fdt\"");
        let config = VmConfig::from_toml(&text).expect("fdt");
        assert_eq!(config.effective_firmware_tables(), FirmwareTables::Fdt);
        let again = VmConfig::from_toml(&config.to_toml().expect("serialize")).expect("reparse");
        assert_eq!(again, config);
        let direct = sample(&fix).replace(
            &format!("firmware = \"{}\"", toml_path(&fix.path("firmware.fd"))),
            "",
        );
        let config = VmConfig::from_toml(&direct).expect("direct");
        assert_eq!(config.effective_firmware_tables(), FirmwareTables::Fdt);
        let error = VmConfig::from_toml(&format!("firmware_tables = \"acpi\"\n{direct}"))
            .expect_err("acpi without firmware");
        assert!(matches!(error, ConfigError::AcpiWithoutFirmware), "{error}");
        let error = VmConfig::from_toml(&firmware_only(&fix, "firmware_tables = \"ACPI\""))
            .expect_err("unknown value");
        assert!(matches!(error, ConfigError::Parse { .. }), "{error}");
    }

    #[test]
    fn rejects_nvram_in_a_missing_directory() {
        let fix = Fixture::new();
        let bad = fix.path("no-such-dir").join("vars.fd");
        let text = firmware_only(&fix, &format!("nvram = \"{}\"", toml_path(&bad)));
        let error = VmConfig::from_toml(&text).expect_err("bad nvram");
        assert!(matches!(error, ConfigError::NvramPath { .. }), "{error}");
        let text = firmware_only(&fix, &format!("nvram = \"{}\"", toml_path(&fix.dir)));
        let error = VmConfig::from_toml(&text).expect_err("dir nvram");
        assert!(matches!(error, ConfigError::NvramPath { .. }), "{error}");
    }

    #[test]
    fn vsock_section_parses_round_trips_and_is_validated() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("no vsock");
        assert_eq!(config.vsock, None);
        let text = format!("{}\n[vsock]\ncid = 7\n", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("vsock");
        let vsock = config.vsock.clone().expect("section");
        assert_eq!((vsock.cid, vsock.agent), (Some(7), true));
        let again = VmConfig::from_toml(&config.to_toml().expect("serialize")).expect("reparse");
        assert_eq!(again, config);
        let text = format!("{}\n[vsock]\ncid = 2\n", sample(&fix));
        let error = VmConfig::from_toml(&text).expect_err("reserved cid");
        assert!(
            matches!(
                error,
                ConfigError::InvalidVsock {
                    field: "vsock.cid",
                    ..
                }
            ),
            "{error}"
        );
    }

    #[test]
    fn print_section_is_opt_in() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("no print");
        assert_eq!(config.print, None);
        let text = format!(
            "{}\n[print]\nenabled = true\nshare = [\"Office\"]\n",
            sample(&fix)
        );
        let config = VmConfig::from_toml(&text).expect("print");
        let print = config.print.clone().expect("section");
        assert!(print.enabled);
        assert_eq!(print.share, ["Office"]);
        let snap = config.privacy_snapshot();
        assert!(snap.printing);
        assert!(snap.printers.iter().any(|n| n == "Print to PDF on Mac"));
        assert!(snap.printers.iter().any(|n| n == "Office"));
    }

    #[test]
    fn config_error_converts_to_ternvale_error() {
        let error = TernvaleError::from(ConfigError::InvalidCpus { cpus: 0 });
        assert!(error.to_string().contains("cpus"), "{error}");
        let wrapped = TernvaleError::subsystem("hv", "HV_UNSUPPORTED");
        assert_eq!(wrapped.to_string(), "hv: HV_UNSUPPORTED");
    }

    #[test]
    fn agent_allow_exec_defaults_false() {
        let fix = Fixture::new();
        let config = VmConfig::from_toml(&sample(&fix)).expect("no agent");
        assert!(!config.allow_exec());
        assert!(config.agent.is_default());
        let text = format!("{}\n[agent]\nallow_exec = true\n", sample(&fix));
        let config = VmConfig::from_toml(&text).expect("agent");
        assert!(config.allow_exec());
        let again = VmConfig::from_toml(&config.to_toml().expect("serialize")).expect("reparse");
        assert_eq!(again, config);
    }
}
