# Creating macOS VMs

macOS guests use Apple’s **Virtualization.framework**, not the Hypervisor.framework
Linux/Windows path. You must supply a restore image (`.ipsw`) downloaded from Apple
on this Mac. Ternvale does not ship IPSW files.

## App

1. Finish first-run onboarding (`ternvale doctor` and permissions).
2. Create a library VM, then use the CLI helper for the restore (the sheet does
   not download IPSW files):

```sh
export PATH="/Applications/Ternvale.app/Contents/Helpers:$PATH"
ternvale create --macos --name macos-guest --ipsw /path/to/UniversalMac.ipsw
```

3. Select the VM → **Start**. Display is owned by Virtualization.framework
   (the app skips the Metal viewer for this backend).

Omit `--ipsw` only if you accept a **download of Apple’s latest supported restore
image** into `~/Library/Caches/Ternvale/ipsw` (your network, Apple’s terms).

## CLI

```sh
ternvale create --macos --name macos-guest --ipsw ~/Downloads/UniversalMac.ipsw
ternvale start macos-guest
```

Defaults: 2 vCPUs, 4096 MiB RAM, 64G system disk (raised to the restore image
minimum when Apple requires more). Check `ternvale doctor` if create refuses
for free disk space.

Legal: do not redistribute IPSW files. See `docs/PRIVACY.md` and Apple’s software
license for the guest OS.
