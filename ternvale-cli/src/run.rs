//! `ternvale run <config>`: boot a VM and serve its control socket until it stops.
//!
//! Guest serial goes to stdout and `serial_log`; host logs go to stderr and
//! `~/Library/Logs/Ternvale`. Config disks, then the `[iso]` installer and
//! driver discs, are virtio-blk on virtio-mmio slots `0..d` (on PCI 00:01.0
//! onward with `profile = "windows"`), NICs are
//! virtio-net on the virtio-mmio slots after them, and `[vsock]` adds
//! virtio-vsock on the next slot plus the guest agent server. When
//! `vsock.serial` is true the agent port is also a virtio-console MULTIPORT
//! function (`org.ternvale.agent`, PCI on Windows profiles). `--display
//! window` adds a virtio-gpu after them and shows it in the dev viewer
//! ([`crate::display`]).

use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use ternvale_agent_proto::AGENT_PORT;
use ternvale_backend::StopMode;
use ternvale_config::{
    BlockDevice, CmdMap, GpuSection, Nic, Profile, Share, VirtioTransport, VmConfig,
};
use ternvale_devices::{
    attach_blocks_crypto, host_socket_path, open_nic, BalloonConfig, Pl011, PvPanicPci,
    VirtioBalloon, VirtioConsole, VirtioNet, VirtioVsock, VsockConfig, DEFAULT_MAC,
};
use ternvale_log::LogConfig;
use ternvale_vmm::{
    lockwatch, ControlHooks, DeviceAttach, ExitReason, Machine, MachineError, MmioDevice,
    VmControl, VmState,
};

use crate::diag::{DiagSink, RunManifest, SharedDevices};
use crate::display::{DisplayMode, DisplayPlan, DisplaySession};
use crate::paths;
use crate::server::ControlServer;

/// After `force-stop`, how long teardown may take before the process exits.
pub const FORCE_GRACE: Duration = Duration::from_secs(3);
/// Exit code when the force-stop grace runs out.
pub const FORCED_EXIT: i32 = 2;

const REAPER_POLL: Duration = Duration::from_millis(100);

/// Boot `config_path` and block until the VM stops. `mode` and `fps` are
/// the `--display` / `--fps` flags.
#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(config = %config_path.display(), display = %mode, fps))]
pub fn run(config_path: &Path, mode: DisplayMode, fps: u32) -> Result<ExitCode> {
    crate::license_gate::require_new_session()?;
    let hold = crate::sandbox_run::prepare(config_path, mode, fps)?;
    if let Some(code) = hold.child_exit {
        return Ok(code);
    }
    let _swtpm = hold.swtpm;
    let _bookmarks = hold.bookmarks;
    run_vm(config_path, mode, fps)
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(vm = %config.name))]
fn run_self_hosted(
    config: VmConfig,
    opened: ternvale_backend::Opened,
    mode: DisplayMode,
) -> Result<ExitCode> {
    tracing::info!(
        target: "ternvale::cli",
        vm = %config.name,
        guest_linux = opened.capabilities().guest_linux,
        custom_display = opened.capabilities().custom_display_pipeline,
        "self-hosted backend owns vCPUs and devices"
    );
    if mode == DisplayMode::Window && !opened.capabilities().custom_display_pipeline {
        let show_vz_view = opened.capabilities().guest_macos;
        tracing::info!(
            target: "ternvale::cli",
            vm = %config.name,
            show_vz_view,
            "Metal/custom display pipeline off; VZVirtualMachineView is hosted by the backend when guest_macos"
        );
        opened.set_show_view(show_vz_view);
    }
    let socket = paths::socket_path(&config.name)?;
    let vsock = crate::vsock::prepare(&config, &socket)
        .with_context(|| format!("set up vsock for vm {}", config.name))?;
    if let Some(setup) = vsock.as_ref() {
        opened.set_vsock_uds_dir(&setup.device.uds_dir);
    }
    if let Some(parent) = config.serial_log.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create serial log dir {}", parent.display()))?;
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&config.serial_log)
        .with_context(|| format!("create serial log {}", config.serial_log.display()))?;

    let control = Arc::new(VmControl::new(&config.name, config.cpus));
    let agent = vsock.as_ref().and_then(|setup| setup.agent.clone());
    let backend_name = opened.kind().to_string();
    let capabilities = opened.capabilities();
    let x86_engine = resolve_x86_engine(&config, capabilities)?;
    let _server = ControlServer::with_caps(
        &socket,
        Arc::clone(&control),
        agent,
        config.allow_exec(),
        config.agent.launchers,
        backend_name,
        capabilities,
        x86_engine,
    )
    .with_context(|| format!("start the control socket for vm {}", config.name))?;

    let opened = Arc::new(opened);
    let stop_opened = Arc::clone(&opened);
    let stop_control = Arc::clone(&control);
    let snap_opened = Arc::clone(&opened);
    let snap_restore = Arc::clone(&opened);
    control.bind(ControlHooks {
        kick: Box::new(|| {}),
        stop: Box::new(move || {
            let mode = if stop_control.forced_for().is_some() {
                StopMode::Force
            } else {
                StopMode::Graceful
            };
            if let Err(error) = stop_opened.stop_blocking(mode) {
                tracing::warn!(
                    target: "ternvale::cli",
                    error = %error,
                    "self-hosted stop hook failed"
                );
            }
        }),
        stopping: Box::new({
            let control = Arc::clone(&control);
            move || {
                matches!(
                    control.state(),
                    VmState::Stopping | VmState::Stopped | VmState::Failed
                )
            }
        }),
        snapshot_save: Some(Box::new(move |label, path| {
            snap_opened
                .snapshot_save_blocking(label, path)
                .map_err(|error| error.to_string())?;
            Ok(path.to_path_buf())
        })),
        snapshot_restore: Some(Box::new(move |path| {
            snap_restore
                .snapshot_restore_blocking("", path)
                .map_err(|error| error.to_string())
        })),
    });

    opened
        .start_blocking()
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    control.mark_running();
    tracing::info!(
        target: "ternvale::cli",
        vm = %config.name,
        "self-hosted backend running; control socket ready"
    );

    let rx = opened.subscribe_state();
    let mirror = Arc::clone(&control);
    let _state_thread = std::thread::Builder::new()
        .name("vz-state".into())
        .spawn(move || {
            while let Ok(state) = rx.recv() {
                tracing::debug!(target: "ternvale::cli", %state, "self-hosted state");
                if state.is_terminal() {
                    mirror.finish(Ok(ExitReason::SystemOff));
                    break;
                }
            }
        })
        .context("spawn self-hosted state mirror")?;

    opened
        .wait_stopped()
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    if !control.state().is_terminal() {
        control.finish(Ok(ExitReason::SystemOff));
    }
    Ok(ExitCode::SUCCESS)
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(config = %config_path.display(), display = %mode, fps))]
fn run_vm(config_path: &Path, mode: DisplayMode, fps: u32) -> Result<ExitCode> {
    let load = || format!("load vm config {}", config_path.display());
    let text = std::fs::read_to_string(config_path).with_context(load)?;
    let mut config = VmConfig::parse(&text).with_context(load)?;
    crate::tools::auto_attach_windows_tools(&mut config);
    let log_dir = LogConfig::default_log_dir().context("find the log directory")?;
    // Logging starts before validation so a rejected config (a missing kernel,
    // say) lands in the VM's host log for `ternvale logs` and `ternvale report`.
    let guard = match ternvale_log::init(LogConfig::new(config.name.clone(), log_dir)) {
        Ok(guard) => guard,
        Err(error) => {
            config.validate().with_context(load)?;
            return Err(error)
                .with_context(|| format!("initialize logging for vm {}", config.name));
        }
    };
    let span = tracing::info_span!(target: "ternvale::cli", "vm", vm = %config.name);
    let _entered = span.enter();
    crate::sandbox_run::run_sandbox_probe().context("sandbox debug probe")?;
    tracing::info!(
        target: "ternvale::cli",
        config = %config_path.display(),
        host_log = %guard.log_path().display(),
        serial_log = %config.serial_log.display(),
        cpus = config.cpus,
        ram_mib = config.ram_mib,
        "ternvale run"
    );

    write_manifest(&config, config_path, guard.log_path());
    if let Err(error) = config.validate() {
        tracing::error!(target: "ternvale::cli", config = %config_path.display(), error = %error, "vm config rejected; not booting");
        return Err(error).with_context(load);
    }
    if let Some(bundle) = config_path.parent() {
        if let Err(error) = ternvale_config::require_macos_installed(&config, bundle) {
            tracing::error!(
                target: "ternvale::cli",
                vm = %config.name,
                error = %error,
                "macos guest has no installed system; not starting VZ"
            );
            return Err(error).with_context(load);
        }
    }
    warn_config_problems(&config);

    let opened =
        ternvale_backend::open_sync(config.clone()).map_err(|error| anyhow::anyhow!("{error}"))?;
    if config.gpu3d() && !opened.capabilities().gpu_3d {
        anyhow::bail!("[gpu].gpu3d is not supported by this backend (capability gpu_3d)");
    }
    if opened.drives_guest() {
        return run_self_hosted(config, opened, mode);
    }

    let socket = paths::socket_path(&config.name)?;
    let plan = match mode {
        DisplayMode::Window => Some(
            DisplayPlan::new(&config.name, &socket, fps)
                .map(|plan| plan.with_gpu(&config.gpu_section()))
                .with_context(|| format!("prepare --display window for vm {}", config.name))?,
        ),
        DisplayMode::None => None,
    };
    let session: Arc<Mutex<Option<DisplaySession>>> = Arc::default();
    let control = Arc::new(VmControl::new(&config.name, config.cpus));
    let vsock = crate::vsock::prepare(&config, &socket)
        .with_context(|| format!("set up vsock for vm {}", config.name))?;
    let agent = vsock.as_ref().and_then(|setup| setup.agent.clone());
    let seamless =
        agent.clone().and_then(
            |agent| match crate::paths::seamless_socket_path(&config.name) {
                Ok(path) => {
                    match crate::seamless::SeamlessPublisher::start(
                        &config.name,
                        path,
                        agent,
                        crate::seamless::is_enabled(&config),
                    ) {
                        Ok(publisher) => Some(publisher),
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                        Err(error) => {
                            tracing::warn!(
                                target: "ternvale::cli",
                                vm = %config.name,
                                error = %error,
                                "could not start seamless windows publisher"
                            );
                            None
                        }
                    }
                }
                Err(error) => {
                    tracing::warn!(
                        target: "ternvale::cli",
                        vm = %config.name,
                        error = %error,
                        "seamless socket path unavailable"
                    );
                    None
                }
            },
        );
    let stats = SharedDevices::default();
    let privacy = crate::privacy::PrivacyLive::from_snapshot(config.privacy_snapshot());
    let mut audio_input = config.audio_input_enabled();
    if audio_input {
        match ternvale_audio_host::probe_microphone() {
            Ok(()) => {
                tracing::info!(
                    target: "ternvale::virtio::sound",
                    "microphone opt-in: capture stream will be advertised"
                );
            }
            Err(denied) => {
                privacy.deny_mic(denied.reason.clone());
                tracing::warn!(
                    target: "ternvale::virtio::sound",
                    reason = %denied.reason,
                    "host microphone denied; guest will see no capture stream"
                );
                audio_input = false;
            }
        }
    }
    let mut camera_ok = config.camera_enabled();
    if camera_ok {
        match ternvale_audio_host::probe_camera() {
            Ok(()) => {
                tracing::info!(
                    target: "ternvale::gpu",
                    "camera opt-in: agent virtual webcam (not xHCI UVC)"
                );
            }
            Err(denied) => {
                privacy.deny_camera(denied.reason.clone());
                tracing::warn!(
                    target: "ternvale::gpu",
                    reason = %denied.reason,
                    "host camera denied; guest will see no webcam"
                );
                camera_ok = false;
            }
        }
        if camera_ok && agent.is_none() {
            let reason = "camera enabled but vsock guest agent is not attached".to_string();
            privacy.deny_camera(reason.clone());
            tracing::warn!(
                target: "ternvale::gpu",
                reason = %reason,
                "host camera denied; guest will see no webcam"
            );
            camera_ok = false;
        }
    }
    {
        let mut devices = lockwatch::lock(&stats, "device-stats");
        devices.privacy = Some(Arc::clone(&privacy));
    }
    let diag = Arc::new(DiagSink::new(
        guard.log_path(),
        Arc::clone(&control),
        agent.clone(),
        Arc::clone(&stats),
    ));
    let tools_iso = config.iso.as_ref().and_then(|iso| iso.tools.clone());
    let power = crate::power::PowerState::new(config.power.clone());
    let x86_engine = resolve_x86_engine(&config, opened.capabilities())?;
    let server = ControlServer::with_diag(
        &socket,
        Arc::clone(&control),
        agent.clone(),
        Arc::clone(&diag),
        tools_iso,
        Some(Arc::clone(&power)),
        config.allow_exec(),
        config.agent.launchers,
        x86_engine,
    )
    .with_context(|| format!("start the control socket for vm {}", config.name))?;
    crate::crypto_cmd::deliver_over_control(&config, &socket)
        .with_context(|| format!("deliver data key for vm {}", config.name))?;
    if config.encryption {
        if let Ok(Some(state)) = config.tpm_state_path() {
            crate::crypto_cmd::unwrap_tpm_state(&config.name, &state)
                .with_context(|| format!("unwrap TPM state {}", state.display()))?;
        }
    }
    let host_control = Arc::clone(&control);
    let host_agent = agent.clone();
    let host_power = Arc::clone(&power);
    let _host_power_watch = ternvale_hv::watch_host_power(Arc::new(move |event| {
        host_power.on_host_event(event, &host_control, host_agent.clone());
    }));
    let reaper = spawn_reaper(Arc::clone(&control), socket.clone())?;
    let uart = Pl011::open(&config.serial_log)
        .with_context(|| format!("open serial log {}", config.serial_log.display()))?;

    let blocks = config.block_devices();
    let nics = if config.nics.is_empty() {
        tracing::info!(
            target: "ternvale::cli",
            "no [[nics]]; attaching user-mode NAT (10.0.2.2/24)"
        );
        vec![Nic::user()]
    } else {
        config.nics.clone()
    };
    let device = vsock.as_ref().map(|setup| setup.device.clone());
    let attach_vsock = vsock.as_ref().is_some_and(|setup| setup.attach_vsock);
    let console = vsock.as_ref().and_then(|setup| {
        setup
            .attach_serial
            .then(|| host_socket_path(&setup.device.uds_dir, AGENT_PORT))
    });
    let transport = config.virtio_transport();
    let audio = config.audio_enabled();
    let mic_capturing = privacy.mic_flag();
    let camera_streaming = privacy.camera_flag();
    let camera_stop = Arc::new(AtomicBool::new(false));
    let camera_join = if camera_ok {
        agent.clone().and_then(|agent| {
            crate::camera_host::spawn_camera_pump(
                agent,
                Arc::clone(&camera_streaming),
                Arc::clone(&camera_stop),
            )
        })
    } else {
        None
    };
    let gpu3d = config.gpu3d();
    let gpu = config.gpu_section();
    let cmd_map = config.input_section().cmd_map;
    let metrics = Arc::clone(control.metrics());
    let ram_mib = config.ram_mib;
    let ram_min_mib = config.balloon_floor_mib();
    let cpus = config.cpus;
    let share = config.shares.first();
    let windows_names = config.profile == Profile::Windows;
    let session_slot = Arc::clone(&session);
    let xts = control.crypto().map(|ctx| ctx.xts().clone());
    let exit = Machine::run_controlled(&config, Box::new(uart), &control, move |attach| {
        let wanted = Wanted {
            blocks: &blocks,
            xts,
            transport,
            nics: &nics,
            vsock: if attach_vsock { device.as_ref() } else { None },
            console: console.as_deref(),
            share,
            windows_names,
            display: plan.as_ref(),
            gpu3d,
            gpu: gpu.clone(),
            cmd_map,
            agent: agent.clone(),
            metrics,
            audio,
            audio_input,
            mic_capturing,
            ram_mib,
            ram_min_mib,
            cpus,
        };
        attach_devices(attach, &wanted, &stats, &session_slot)
    });
    camera_stop.store(true, Ordering::Relaxed);
    if let Some(join) = camera_join {
        if join.join().is_err() {
            tracing::error!(target: "ternvale::gpu", "camera pump thread panicked");
        }
    }
    drop(lockwatch::lock(&session, "display-session").take());
    if config.encryption {
        if let Ok(Some(state)) = config.tpm_state_path() {
            if let Err(error) = crate::crypto_cmd::wrap_tpm_state(&config.name, &state) {
                tracing::warn!(
                    target: "ternvale::crypto",
                    path = %state.display(),
                    error = %format!("{error:#}"),
                    "could not wrap TPM state after stop"
                );
            }
        }
    }

    if reaper.join().is_err() {
        tracing::error!(target: "ternvale::cli", "force-stop reaper thread panicked");
    }
    drop(server);
    drop(seamless);
    let status = control.status();
    let code = match &exit {
        Ok(reason) => {
            tracing::info!(target: "ternvale::cli", ?reason, state = %status.state, "vm stopped");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(target: "ternvale::cli", error = %error, state = %status.state, "vm failed");
            ExitCode::FAILURE
        }
    };
    let exit = exit.map_err(|error| error.to_string());
    let summary = diag.summary(Some(exit.clone()));
    crate::summary::log(&summary);
    eprintln!("ternvale: {}", crate::summary::render(&summary));
    if let Err(error) = diag.dump(Some(exit)) {
        tracing::warn!(target: "ternvale::cli", error = %format!("{error:#}"), "could not write stop-time diagnostics");
    }
    drop(vsock);
    drop(_entered);
    drop(guard);
    Ok(code)
}

/// Record the `.run.json` a crash report reads; a failure only costs the report its config.
fn write_manifest(config: &VmConfig, config_path: &Path, host_log: &Path) {
    let manifest = RunManifest {
        name: config.name.clone(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        config: std::fs::canonicalize(config_path).unwrap_or_else(|_| config_path.to_path_buf()),
        serial_log: config.serial_log.clone(),
        host_log: host_log.to_path_buf(),
        started: chrono::Local::now().to_rfc3339(),
    };
    if let Err(error) = crate::diag::write_manifest(&manifest) {
        tracing::warn!(target: "ternvale::cli", error = %format!("{error:#}"), "could not write run manifest");
    }
}

/// Log what `doctor --config` would flag. The VM still boots: the checks are
/// heuristics, and the guest's own output may say more.
fn warn_config_problems(config: &VmConfig) {
    use crate::doctor::Outcome;
    for check in crate::doctor::vm::checks(config) {
        if matches!(check.outcome, Outcome::Warn | Outcome::Fail) {
            tracing::warn!(
                target: "ternvale::cli",
                check = %check.name,
                outcome = ?check.outcome,
                detail = %check.detail,
                fix = check.fix.as_deref().unwrap_or(""),
                "vm config problem"
            );
        }
    }
}

type Attached = Vec<(u64, u64, Box<dyn MmioDevice>)>;

/// The config's devices, as `attach_devices` needs them.
struct Wanted<'a> {
    /// `[[disks]]`, then the `[iso]` slots.
    blocks: &'a [BlockDevice],
    /// AES-256-XTS for disk slots when `encryption = true`.
    xts: Option<ternvale_crypto::DiskXts>,
    /// Where the block devices go. NICs and vsock have no PCI transport yet.
    transport: VirtioTransport,
    nics: &'a [Nic],
    vsock: Option<&'a VsockConfig>,
    /// Host Unix socket for the virtio-console agent port.
    console: Option<&'a std::path::Path>,
    /// First `[[shares]]` entry (virtio-fs on the next virtio-mmio slot).
    share: Option<&'a Share>,
    /// Windows guests: reserved names, illegal chars, MAX_PATH, case fold.
    windows_names: bool,
    /// `--display window`: a virtio-gpu after vsock, then virtio-input
    /// keyboard, tablet, mouse, and gamepad (PCI with `virtio-pci`).
    display: Option<&'a DisplayPlan>,
    /// Per-VM Venus 3D (`[gpu] gpu3d`). Default false.
    gpu3d: bool,
    /// `[gpu]` display quality (scale, color, scanout count).
    gpu: GpuSection,
    /// `[input] cmd_map`.
    cmd_map: CmdMap,
    /// Guest agent, for `SetResolution` when the SwiftUI window is resized.
    agent: Option<Arc<ternvale_devices::AgentServer>>,
    /// Step 61 tables for presentation latency / upload bytes.
    metrics: Arc<ternvale_metrics::Metrics>,
    /// Attach virtio-sound on the next free virtio-mmio slot.
    audio: bool,
    /// Advertise a virtio-sound capture stream (host microphone).
    audio_input: bool,
    /// Set while CoreAudio capture is live (no PCM).
    mic_capturing: Arc<AtomicBool>,
    ram_mib: u64,
    ram_min_mib: u64,
    cpus: u32,
}

/// Block devices first ([`attach_blocks`]: virtio-mmio slots `0..d`, or PCI
/// 00:01.0 onward for `virtio-pci`, matching the fw_cfg boot order), then NICs
/// and vsock on the next free virtio-mmio slots. MACs count up from
/// [`DEFAULT_MAC`]. Each device's counters go into `stats`. With a display
/// plan, the virtio-gpu comes last and its viewer session lands in `session`.
#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(blocks = wanted.blocks.len(), transport = %wanted.transport, nics = wanted.nics.len(), vsock = wanted.vsock.is_some(), display = wanted.display.is_some()))]
fn attach_devices(
    attach: &DeviceAttach,
    wanted: &Wanted<'_>,
    stats: &SharedDevices,
    session: &Mutex<Option<DisplaySession>>,
) -> Result<Attached, MachineError> {
    let (nics, vsock) = (wanted.nics, wanted.vsock);
    let mut stats = lockwatch::lock(stats, "device-stats");
    PvPanicPci::attach(attach, Arc::clone(&attach.crash))?;
    let blocks = attach_blocks_crypto(attach, wanted.blocks, wanted.transport, wanted.xts.clone())?;
    for block in blocks.devices {
        stats.disks.push((block.path, block.stats, block.handle));
    }
    let mut devices = blocks.mmio;
    let mmio_slots = devices.len();
    if wanted.transport == VirtioTransport::Pci && (!nics.is_empty() || vsock.is_some()) {
        tracing::warn!(target: "ternvale::cli", nics = nics.len(), vsock = vsock.is_some(), "virtio-net and virtio-vsock have no PCI transport yet; they stay on virtio-mmio, which a guest that enumerates only PCI (Windows) never sees");
    }
    for (index, nic) in nics.iter().enumerate() {
        let backend_name = nic.backend.as_str();
        let slot = u32::try_from(mmio_slots + index)
            .map_err(|_| MachineError::Attach(format!("nic {index} slot does not fit in u32")))?;
        let fail = |error: ternvale_devices::NetError| {
            MachineError::Attach(format!(
                "nic {index} (backend {backend_name} mode {}): {error}",
                nic.mode.as_str()
            ))
        };
        let backend = open_nic(nic).map_err(fail)?;
        let mac = backend.guest_mac().unwrap_or_else(|| {
            let mut mac = DEFAULT_MAC;
            mac[5] = mac[5].wrapping_add(index as u8);
            mac
        });
        let (base, size, device, nic_stats) = VirtioNet::attach(
            slot,
            mac,
            backend,
            Arc::clone(&attach.memory),
            attach.virtio_irq_hook(slot),
            Arc::clone(&attach.metrics),
        )
        .map_err(fail)?;
        tracing::info!(
            target: "ternvale::cli",
            slot,
            backend = %backend_name,
            mode = nic.mode.as_str(),
            network = nic.network.as_deref().unwrap_or(""),
            bridge = nic.bridge_interface.as_deref().unwrap_or(""),
            mac = ?mac,
            "attached virtio-net"
        );
        stats.nics.push((backend_name.to_string(), nic_stats));
        devices.push((base, size, device));
    }
    let mut mmio_after_net = mmio_slots + nics.len();
    if let Some(vsock) = vsock {
        let slot = u32::try_from(mmio_after_net)
            .map_err(|_| MachineError::Attach("vsock slot does not fit in u32".into()))?;
        let (base, size, device, vsock_stats, cid) = VirtioVsock::attach(
            slot,
            vsock,
            Arc::clone(&attach.memory),
            attach.virtio_irq_hook(slot),
        )
        .map_err(|error| MachineError::Attach(format!("vsock: {error}")))?;
        tracing::info!(target: "ternvale::cli", slot, cid, uds_dir = %vsock.uds_dir.display(), "attached virtio-vsock");
        stats.vsock = Some(vsock_stats);
        devices.push((base, size, device));
        mmio_after_net += 1;
    }
    if let Some(path) = wanted.console {
        match wanted.transport {
            VirtioTransport::Pci => {
                VirtioConsole::attach_pci(attach, path.to_path_buf())
                    .map_err(|error| MachineError::Attach(format!("virtio-console: {error}")))?;
                tracing::info!(
                    target: "ternvale::cli",
                    path = %path.display(),
                    "attached virtio-console (pci) agent port"
                );
            }
            VirtioTransport::Mmio => {
                let slot = u32::try_from(mmio_after_net).map_err(|_| {
                    MachineError::Attach("virtio-console slot does not fit in u32".into())
                })?;
                let (base, size, device, _stats) = VirtioConsole::attach(
                    slot,
                    path.to_path_buf(),
                    Arc::clone(&attach.memory),
                    attach.virtio_irq_hook(slot),
                )
                .map_err(|error| MachineError::Attach(format!("virtio-console: {error}")))?;
                tracing::info!(
                    target: "ternvale::cli",
                    slot,
                    path = %path.display(),
                    "attached virtio-console agent port"
                );
                devices.push((base, size, device));
                mmio_after_net += 1;
            }
        }
    }
    if let Some(share) = wanted.share {
        let slot = u32::try_from(mmio_after_net)
            .map_err(|_| MachineError::Attach("virtio-fs slot does not fit in u32".into()))?;
        let (base, size, device, _fs_stats) = ternvale_virtiofs::VirtioFs::attach(
            slot,
            share.host_path.clone(),
            &share.tag,
            ternvale_virtiofs::Options {
                read_only: share.read_only,
                windows_names: wanted.windows_names,
                ..ternvale_virtiofs::Options::default()
            },
            Arc::clone(&attach.memory),
            attach.virtio_irq_hook(slot),
        )
        .map_err(|error| MachineError::Attach(format!("virtio-fs: {error}")))?;
        tracing::info!(
            target: "ternvale::virtiofs",
            slot,
            tag = %share.tag,
            host = %share.host_path.display(),
            mount = %share.mount_point,
            read_only = share.read_only,
            windows_names = wanted.windows_names,
            "attached virtio-fs share"
        );
        devices.push((base, size, device));
        mmio_after_net += 1;
    }
    let display_slots = usize::from(wanted.display.is_some()) * 5;
    if let Some(plan) = wanted.display {
        let slot = u32::try_from(mmio_after_net)
            .map_err(|_| MachineError::Attach("virtio-gpu slot does not fit in u32".into()))?;
        let (mapped, display) = crate::display::attach_gpu(
            attach,
            wanted.transport,
            slot,
            crate::display::gpu_config_from_section(&wanted.gpu, wanted.gpu3d),
        )?;
        devices.extend(mapped);
        let relative = wanted
            .agent
            .as_ref()
            .map(|agent| agent.relative_pointer_flag())
            .unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        let (mapped, input) = crate::display_input::attach_input(
            attach,
            wanted.transport,
            slot + 1,
            wanted.cmd_map,
            relative,
        )?;
        devices.extend(mapped);
        let started = plan
            .start_with(
                display,
                Some(input),
                wanted.agent.clone(),
                Some(Arc::clone(&wanted.metrics)),
            )
            .map_err(|error| MachineError::Attach(format!("{error:#}")))?;
        *lockwatch::lock(session, "display-session") = Some(started);
    }
    let mut extra = display_slots;
    if wanted.audio {
        let slot = u32::try_from(mmio_after_net + extra)
            .map_err(|_| MachineError::Attach("virtio-sound slot does not fit in u32".into()))?;
        let (base, size, device) = ternvale_devices::VirtioSound::attach_capture(
            slot,
            Arc::clone(&attach.memory),
            attach.virtio_irq_hook(slot),
            wanted.audio_input,
            Arc::clone(&wanted.mic_capturing),
        )
        .map_err(|error| MachineError::Attach(format!("virtio-sound: {error}")))?;
        tracing::info!(
            target: "ternvale::virtio::sound",
            slot,
            base = %format!("{base:#x}"),
            capture = wanted.audio_input,
            "attached virtio-sound"
        );
        devices.push((base, size, device));
        extra += 1;
    }
    let slot = u32::try_from(mmio_after_net + extra)
        .map_err(|_| MachineError::Attach("virtio-balloon slot does not fit in u32".into()))?;
    let (base, size, device, handle) = VirtioBalloon::attach(
        slot,
        Arc::clone(&attach.memory),
        attach.virtio_irq_hook(slot),
        BalloonConfig {
            ram_mib: wanted.ram_mib,
            ram_min_mib: wanted.ram_min_mib,
            metrics: Some(Arc::clone(&attach.metrics)),
            vcpus: wanted.cpus,
            watch_pressure: true,
            auto_policy: true,
            reclaim: None,
        },
    )
    .map_err(|error| MachineError::Attach(format!("virtio-balloon: {error}")))?;
    tracing::info!(
        target: "ternvale::balloon",
        slot,
        ram_mib = wanted.ram_mib,
        ram_min_mib = wanted.ram_min_mib,
        "attached virtio-balloon"
    );
    stats.balloon = Some(handle);
    devices.push((base, size, device));
    Ok(devices)
}

/// Exit the process if a `force-stop` is not done within [`FORCE_GRACE`].
fn spawn_reaper(
    control: Arc<VmControl>,
    socket: std::path::PathBuf,
) -> Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("force-stop".to_string())
        .spawn(move || loop {
            let state = control.wait_terminal(REAPER_POLL);
            if state.is_terminal() {
                tracing::debug!(target: "ternvale::cli", %state, "force-stop reaper done");
                return;
            }
            if control
                .forced_for()
                .is_some_and(|waited| waited >= FORCE_GRACE)
            {
                reap(&control, state, &socket);
            }
        })
        .context("spawn the force-stop reaper thread")
}

/// Resolve `x86_emulation` / `rosetta` for `ternvale status` (`x86_engine`).
#[tracing::instrument(level = "debug", target = "ternvale::compat", skip_all, fields(vm = %config.name))]
fn resolve_x86_engine(
    config: &VmConfig,
    caps: ternvale_backend::BackendCapabilities,
) -> Result<String> {
    let engine = ternvale_compat::resolve(
        ternvale_compat::requested(config.x86_emulation, config.rosetta),
        caps.x86(),
        config.profile,
    )
    .map_err(|error| anyhow::anyhow!("{error}"))?;
    tracing::info!(
        target: "ternvale::compat",
        vm = %config.name,
        engine = engine.as_str(),
        "status x86 engine"
    );
    Ok(engine.as_str().to_string())
}

fn reap(control: &VmControl, state: VmState, socket: &Path) -> ! {
    if let Err(error) = std::fs::remove_file(socket) {
        tracing::warn!(target: "ternvale::cli", path = %socket.display(), error = %error, "could not remove control socket");
    }
    tracing::error!(
        target: "ternvale::cli",
        vm = control.name(),
        %state,
        grace_ms = FORCE_GRACE.as_millis() as u64,
        code = FORCED_EXIT,
        "force-stop grace expired; exiting without teardown"
    );
    eprintln!(
        "ternvale: vm {} did not stop within {:?} of force-stop; exiting",
        control.name(),
        FORCE_GRACE
    );
    // The log guard lives on the main thread; give the non-blocking file writer
    // a moment to drain before the process ends under it.
    std::thread::sleep(Duration::from_millis(200));
    std::process::exit(FORCED_EXIT);
}
