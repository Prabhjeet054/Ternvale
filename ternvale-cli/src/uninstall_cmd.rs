//! `ternvale uninstall`: drop helpers and caches, keep VM disks by default.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{bail, Context, Result};

use crate::paths;
use crate::stubs;

/// Launchd labels installed by Ternvale.
const LAUNCH_LABELS: &[&str] = &["com.ternvale.vmnetd", "com.ternvale.ternvaled"];

/// Remove helpers, launch agents, caches, and stubs. VM library stays unless
/// `delete_vms` is true.
#[tracing::instrument(
    level = "debug",
    target = "ternvale::cli",
    skip_all,
    fields(delete_vms, yes, dry_run)
)]
pub fn uninstall(delete_vms: bool, yes: bool, dry_run: bool, json: bool) -> Result<ExitCode> {
    if !yes && !dry_run {
        bail!("refusing to uninstall without --yes (or pass --dry-run)");
    }
    let mut removed = Vec::new();
    let mut kept = Vec::new();
    bootout(dry_run, &mut removed)?;
    remove_if_exists(
        &PathBuf::from("/Library/PrivilegedHelperTools/com.ternvale.vmnetd"),
        dry_run,
        &mut removed,
    )?;
    remove_if_exists(
        &PathBuf::from("/Library/LaunchDaemons/com.ternvale.vmnetd.plist"),
        dry_run,
        &mut removed,
    )?;
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        remove_if_exists(
            &home.join("Library/LaunchAgents/com.ternvale.ternvaled.plist"),
            dry_run,
            &mut removed,
        )?;
        remove_dir_contents(&home.join("Library/Caches/Ternvale"), dry_run, &mut removed)?;
        remove_dir_contents(&home.join("Library/Logs/Ternvale"), dry_run, &mut removed)?;
        remove_if_exists(
            &home.join("Library/Preferences/com.ternvale.app.plist"),
            dry_run,
            &mut removed,
        )?;
        remove_if_exists(
            &home.join("Library/LaunchAgents/com.ternvale.vmnetd.plist"),
            dry_run,
            &mut removed,
        )?;
        let run = paths::run_dir()
            .unwrap_or_else(|_| home.join("Library/Application Support/Ternvale/run"));
        remove_dir_contents(&run, dry_run, &mut removed)?;
        let support = home.join("Library/Application Support/Ternvale");
        let vms = paths::vms_root().unwrap_or_else(|_| support.join("vms"));
        let snaps = paths::snapshots_root().unwrap_or_else(|_| support.join("snapshots"));
        let templates = paths::templates_root().unwrap_or_else(|_| support.join("templates"));
        if delete_vms {
            remove_dir_contents(&vms, dry_run, &mut removed)?;
            remove_dir_contents(&snaps, dry_run, &mut removed)?;
            remove_dir_contents(&templates, dry_run, &mut removed)?;
            prune_support(&support, &[], dry_run, &mut removed)?;
        } else {
            keep_dir(&vms, &mut kept);
            keep_dir(&snaps, &mut kept);
            keep_dir(&templates, &mut kept);
            prune_support(&support, &[&vms, &snaps, &templates], dry_run, &mut removed)?;
        }
    }
    if !dry_run {
        let n = stubs::uninstall(None).context("remove launcher stubs")?;
        tracing::info!(target: "ternvale::cli", removed = n, "uninstalled app stubs");
        if n > 0 {
            removed.push(format!("Ternvale Apps stubs ({n})"));
        }
    } else if let Ok(root) = stubs::apps_root() {
        if root.is_dir() {
            removed.push(root.display().to_string());
        }
    }
    crate::json_out::emit(
        json,
        serde_json::json!({
            "ok": true,
            "dry_run": dry_run,
            "delete_vms": delete_vms,
            "removed": removed,
            "kept": kept,
        }),
        || {
            for path in &removed {
                println!(
                    "{} {path}",
                    if dry_run { "would remove" } else { "removed" }
                );
            }
            for path in &kept {
                println!("kept {path} (VM data; pass --delete-vms to remove)");
            }
        },
    )?;
    Ok(ExitCode::SUCCESS)
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all)]
fn bootout(dry_run: bool, removed: &mut Vec<String>) -> Result<()> {
    for label in LAUNCH_LABELS {
        let gui = format!("gui/{}", users_id());
        let domains = ["system", gui.as_str()];
        for domain in domains {
            let spec = format!("{domain}/{label}");
            if dry_run {
                removed.push(format!("launchctl {spec}"));
                continue;
            }
            let status = Command::new("launchctl").args(["bootout", &spec]).status();
            match status {
                Ok(s) if s.success() => {
                    tracing::info!(target: "ternvale::cli", spec = %spec, "launchctl bootout");
                    removed.push(spec);
                }
                Ok(_) => {
                    tracing::debug!(target: "ternvale::cli", spec = %spec, "launchctl bootout: not loaded");
                }
                Err(error) => {
                    tracing::warn!(
                        target: "ternvale::cli",
                        spec = %spec,
                        error = %error,
                        "launchctl bootout failed"
                    );
                }
            }
        }
    }
    Ok(())
}

fn users_id() -> String {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "501".into())
}

fn keep_dir(path: &Path, kept: &mut Vec<String>) {
    if path.exists() {
        kept.push(path.display().to_string());
    }
}

fn remove_if_exists(path: &Path, dry_run: bool, removed: &mut Vec<String>) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    removed.push(path.display().to_string());
    if dry_run {
        return Ok(());
    }
    if path.is_dir() {
        fs::remove_dir_all(path).with_context(|| format!("remove {}", path.display()))?;
    } else {
        fs::remove_file(path).with_context(|| format!("remove {}", path.display()))?;
    }
    tracing::info!(target: "ternvale::cli", path = %path.display(), "uninstalled path");
    Ok(())
}

fn remove_dir_contents(path: &Path, dry_run: bool, removed: &mut Vec<String>) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    removed.push(path.display().to_string());
    if dry_run {
        return Ok(());
    }
    fs::remove_dir_all(path).with_context(|| format!("remove {}", path.display()))?;
    tracing::info!(target: "ternvale::cli", path = %path.display(), "uninstalled directory");
    Ok(())
}

/// Drop Application Support children that are not VM library data.
#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all)]
fn prune_support(
    support: &Path,
    keep: &[&Path],
    dry_run: bool,
    removed: &mut Vec<String>,
) -> Result<()> {
    if !support.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(support).with_context(|| format!("read {}", support.display()))? {
        let entry = entry.with_context(|| format!("read {}", support.display()))?;
        let path = entry.path();
        if keep.iter().any(|k| *k == path) {
            continue;
        }
        remove_if_exists(&path, dry_run, removed)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_run_keeps_vm_library_listing() {
        let dir = std::env::temp_dir().join(format!("tv-un-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("vms/demo")).expect("vms");
        fs::write(dir.join("vms/demo/config.toml"), b"x").expect("cfg");
        let mut kept = Vec::new();
        keep_dir(&dir.join("vms"), &mut kept);
        assert_eq!(kept.len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn uninstall_keeps_vm_data_and_drops_helpers() {
        let home = std::env::temp_dir().join(format!(
            "tv-un-home-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&home);
        let vms = home.join("Library/Application Support/Ternvale/vms/demo");
        fs::create_dir_all(&vms).expect("vms");
        fs::write(vms.join("disk.img"), b"keep").expect("disk");
        fs::create_dir_all(home.join("Library/Caches/Ternvale")).expect("cache");
        fs::write(home.join("Library/Caches/Ternvale/x"), b"c").expect("c");
        fs::create_dir_all(home.join("Library/Logs/Ternvale")).expect("logs");
        fs::write(home.join("Library/Logs/Ternvale/t.log"), b"l").expect("l");
        fs::create_dir_all(home.join("Library/LaunchAgents")).expect("la");
        fs::write(
            home.join("Library/LaunchAgents/com.ternvale.ternvaled.plist"),
            b"plist",
        )
        .expect("plist");
        fs::create_dir_all(home.join("Library/Preferences")).expect("prefs");
        fs::write(
            home.join("Library/Preferences/com.ternvale.app.plist"),
            b"p",
        )
        .expect("pref");
        fs::create_dir_all(home.join("Library/Application Support/Ternvale/run")).expect("run");
        fs::write(
            home.join("Library/Application Support/Ternvale/run/api.sock"),
            b"x",
        )
        .expect("sock");
        let apps = home.join("Applications/Ternvale Apps");
        fs::create_dir_all(&apps).expect("apps");
        let prev_home = std::env::var_os("HOME");
        let prev_apps = std::env::var_os(crate::stubs::APPS_DIR_ENV);
        // SAFETY: `--test-threads=1`; this test owns HOME for the call.
        unsafe {
            std::env::set_var("HOME", &home);
            std::env::set_var(crate::stubs::APPS_DIR_ENV, &apps);
            std::env::remove_var(crate::paths::VMS_DIR_ENV);
            std::env::remove_var(crate::paths::RUN_DIR_ENV);
        }
        uninstall(false, true, false, true).expect("uninstall");
        assert!(vms.join("disk.img").is_file(), "VM disk must remain");
        assert!(!home.join("Library/Caches/Ternvale").exists());
        assert!(!home.join("Library/Logs/Ternvale").exists());
        assert!(!home
            .join("Library/LaunchAgents/com.ternvale.ternvaled.plist")
            .exists());
        assert!(!home
            .join("Library/Preferences/com.ternvale.app.plist")
            .exists());
        assert!(!home
            .join("Library/Application Support/Ternvale/run")
            .exists());
        unsafe {
            match prev_home {
                Some(h) => std::env::set_var("HOME", h),
                None => std::env::remove_var("HOME"),
            }
            match prev_apps {
                Some(a) => std::env::set_var(crate::stubs::APPS_DIR_ENV, a),
                None => std::env::remove_var(crate::stubs::APPS_DIR_ENV),
            }
        }
        let _ = fs::remove_dir_all(&home);
    }
}
