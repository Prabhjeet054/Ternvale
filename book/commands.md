# Command reference (macOS / Linux / Windows)

The **full** listing — every `ternvale` subcommand, Make target, guest shell,
and Windows PowerShell example, split by OS — is:

**`docs/COMMANDS.md`** in the source tree.

## Where to type things

| You are on | Run Ternvale here? | Open this chapter in `docs/COMMANDS.md` |
| --- | --- | --- |
| **macOS Apple Silicon** | **Yes** (only supported host) | Part A |
| **Linux** | No (guest only) | Part B |
| **Windows** | No as a VMM host; WDK for drivers | Part C |

Put the CLI on the Mac `PATH`:

```sh
export PATH="/Applications/Ternvale.app/Contents/Helpers:$PATH"
ternvale doctor
ternvale --help
```

Quick map of the same job in three places: Part D of `docs/COMMANDS.md`.
