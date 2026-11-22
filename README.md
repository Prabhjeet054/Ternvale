# Ternvale

Ternvale is a virtual machine monitor for Apple Silicon Macs. It runs ARM64 guests on
`aarch64-apple-darwin` using Hypervisor.framework. There is no x86 emulation.

The name comes from a tern (a bird that carries itself between places) and a vale (a sheltered
valley for the guest to run in).

This repository is a Cargo workspace: the VMM, CLI, and Mac app. User guide:
`mdbook serve` (`book/`). Do not publish benchmark tables against other
commercial hypervisors until you have read their licence terms; in-tree
numbers are QEMU+HVF only (`docs/PERF_REPORT.md`).

## Crates

| Crate | Role |
| --- | --- |
| `ternvale-cli` | Command-line interface |
| `ternvale-vmm` | VM lifecycle, vCPU, and memory orchestration |
| `ternvale-hv` | Safe wrappers around Hypervisor.framework |
| `ternvale-devices` | Emulated and virtio devices |
| `ternvale-config` | VM configuration and shared errors |
| `ternvale-log` | Tracing setup, panic hook, and log files |
| `ternvale-sandbox` | Seatbelt profile, security-scoped bookmarks, helper codesign |

`ternvale-config` and `ternvale-log` are used across the stack. See
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Build

Requirements: Apple Silicon Mac, Rust stable via rustup (the pinned toolchain is in
`rust-toolchain.toml`).

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

Guest-facing parsers have libFuzzer targets in `ternvale-fuzz` (nightly +
`cargo-fuzz`). `make fuzz-smoke` runs each target for 30 seconds;
`make fuzz-long` is the long campaign (see [docs/FUZZING.md](docs/FUZZING.md)).

## Docs

- [docs/COMMANDS.md](docs/COMMANDS.md) — every CLI/Make/guest command, split by macOS / Linux / Windows
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — layering
- [docs/DEBUGGING.md](docs/DEBUGGING.md) — triage headings (filled in as the VMM grows)
- [docs/PROGRESS.md](docs/PROGRESS.md) — what each step changed and how to test it
- [docs/IMPORT.md](docs/IMPORT.md) — `.tvm` export/import, templates, qcow2/vmdk/vhdx
- [docs/CI.md](docs/CI.md) — GitHub Actions, hosted vs self-hosted HV, runner security
- [docs/COMPAT.md](docs/COMPAT.md) — guest OS matrix (`make compat`)
- [docs/PRIVACY.md](docs/PRIVACY.md) — updates, opt-in crash reports, mic/camera
- [docs/AUDIO.md](docs/AUDIO.md) — virtio-sound playback and capture
- [docs/USB.md](docs/USB.md) — xHCI, no UVC, agent webcam fallback
- [docs/TERMS.md](docs/TERMS.md) — terms of use
- [docs/WINDOWS_LICENSE.md](docs/WINDOWS_LICENSE.md) — Windows licences are yours
- [docs/PERF_REPORT.md](docs/PERF_REPORT.md) — Step 62 vs QEMU+HVF
- [docs/RELEASE.md](docs/RELEASE.md) — sign, notarize, RC checklist
- [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) — crate + bundled licences
- User guide (mdBook): `mdbook serve` (`book/`)
