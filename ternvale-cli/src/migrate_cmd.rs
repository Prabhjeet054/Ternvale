//! `ternvale migrate`: bump on-disk format versions in place.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use ternvale_config::{VmConfig, FORMAT_VERSION};
use ternvale_license::migrate_file_store;
use ternvale_snapshot::{BUNDLE_VERSION, BUNDLE_VERSION_MIN};

use crate::paths;
use crate::tvm::{self, TvmManifest};

/// Rewrite library configs, TVM manifests, snapshot meta, and the license store.
#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(dry_run))]
pub fn migrate(dry_run: bool, json: bool) -> Result<ExitCode> {
    let mut changed = Vec::new();
    let mut skipped = Vec::new();
    migrate_vms(&mut changed, &mut skipped, dry_run)?;
    migrate_snapshots(&mut skipped)?;
    migrate_license(&mut changed, dry_run)?;
    crate::json_out::emit(
        json,
        serde_json::json!({
            "ok": true,
            "dry_run": dry_run,
            "changed": changed,
            "skipped": skipped,
        }),
        || {
            if changed.is_empty() {
                println!("migrate: nothing to do");
            } else {
                for path in &changed {
                    println!(
                        "{} {path}",
                        if dry_run { "would migrate" } else { "migrated" }
                    );
                }
            }
            for path in &skipped {
                println!("ok {path}");
            }
        },
    )?;
    Ok(ExitCode::SUCCESS)
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all)]
fn migrate_vms(changed: &mut Vec<String>, skipped: &mut Vec<String>, dry_run: bool) -> Result<()> {
    let root = paths::vms_root().context("find VM library")?;
    if !root.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&root).with_context(|| format!("read {}", root.display()))? {
        let entry = entry.with_context(|| format!("read {}", root.display()))?;
        let config_path = entry.path().join("config.toml");
        if config_path.is_file() {
            migrate_config(&config_path, changed, skipped, dry_run)?;
        }
        let manifest = entry.path().join(tvm::MANIFEST);
        if manifest.is_file() {
            migrate_tvm(&manifest, changed, skipped, dry_run)?;
        }
    }
    Ok(())
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(path = %path.display()))]
fn migrate_config(
    path: &Path,
    changed: &mut Vec<String>,
    skipped: &mut Vec<String>,
    dry_run: bool,
) -> Result<()> {
    let text =
        fs::read_to_string(path).with_context(|| format!("read VM config {}", path.display()))?;
    let mut config =
        VmConfig::parse(&text).with_context(|| format!("parse VM config {}", path.display()))?;
    if config.format_version > FORMAT_VERSION {
        bail!(
            "VM config {} format_version {} is newer than this Ternvale (supports up to {FORMAT_VERSION}); upgrade the app",
            path.display(),
            config.format_version
        );
    }
    if config.format_version == FORMAT_VERSION {
        skipped.push(path.display().to_string());
        return Ok(());
    }
    config
        .migrate_from_v0()
        .with_context(|| format!("migrate {}", path.display()))?;
    if !dry_run {
        let body = toml::to_string_pretty(&config)
            .with_context(|| format!("serialize {}", path.display()))?;
        fs::write(path, body).with_context(|| format!("write {}", path.display()))?;
    }
    tracing::info!(
        target: "ternvale::cli",
        path = %path.display(),
        version = config.format_version,
        dry_run,
        "migrated VM config"
    );
    changed.push(path.display().to_string());
    Ok(())
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all, fields(path = %path.display()))]
fn migrate_tvm(
    path: &Path,
    changed: &mut Vec<String>,
    skipped: &mut Vec<String>,
    dry_run: bool,
) -> Result<()> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut manifest =
        TvmManifest::parse(&text).map_err(|e| anyhow::anyhow!("parse {}: {e}", path.display()))?;
    if manifest.version == tvm::VERSION {
        skipped.push(path.display().to_string());
        return Ok(());
    }
    manifest.version = tvm::VERSION;
    if !dry_run {
        let body = serde_json::to_vec_pretty(&manifest)
            .with_context(|| format!("serialize {}", path.display()))?;
        fs::write(path, body).with_context(|| format!("write {}", path.display()))?;
    }
    tracing::info!(
        target: "ternvale::cli",
        path = %path.display(),
        version = manifest.version,
        dry_run,
        "migrated TVM manifest"
    );
    changed.push(path.display().to_string());
    Ok(())
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all)]
fn migrate_snapshots(skipped: &mut Vec<String>) -> Result<()> {
    let root = paths::snapshots_root().context("find snapshots")?;
    if !root.is_dir() {
        return Ok(());
    }
    walk_meta(&root, skipped)?;
    Ok(())
}

fn walk_meta(dir: &Path, skipped: &mut Vec<String>) -> Result<()> {
    let meta = dir.join("meta.json");
    if meta.is_file() {
        let text = fs::read_to_string(&meta).with_context(|| format!("read {}", meta.display()))?;
        let value: serde_json::Value =
            serde_json::from_str(&text).with_context(|| format!("parse {}", meta.display()))?;
        let version = match value.get("version").and_then(|v| v.as_u64()) {
            Some(v) => v as u32,
            None => BUNDLE_VERSION_MIN,
        };
        if version > BUNDLE_VERSION {
            bail!(
                "snapshot {} version {version} is newer than this Ternvale (supports up to {BUNDLE_VERSION}); upgrade the app",
                meta.display()
            );
        }
        if version < BUNDLE_VERSION_MIN {
            bail!(
                "snapshot {} version {version} is too old (min {BUNDLE_VERSION_MIN})",
                meta.display()
            );
        }
        skipped.push(meta.display().to_string());
        return Ok(());
    }
    if dir.is_dir() {
        for entry in fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
            let entry = entry.with_context(|| format!("read {}", dir.display()))?;
            if entry.path().is_dir() {
                walk_meta(&entry.path(), skipped)?;
            }
        }
    }
    Ok(())
}

#[tracing::instrument(level = "debug", target = "ternvale::cli", skip_all)]
fn migrate_license(changed: &mut Vec<String>, dry_run: bool) -> Result<()> {
    let dir = ternvale_license::trial::default_file_store()
        .path()
        .to_path_buf();
    if dry_run {
        let path = dir.join("store.json");
        if !path.is_file() && (dir.join("start").is_file() || dir.is_dir()) {
            changed.push(path.display().to_string());
        }
        return Ok(());
    }
    if migrate_file_store(&dir).context("migrate license store")? {
        changed.push(dir.join("store.json").display().to_string());
    }
    Ok(())
}

/// Fixture-driven unit tests live next to the library configs.
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn isolated() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tv-mig-cmd-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn v0_config_fixture_migrates() {
        let root = isolated();
        let vm = root.join("legacy");
        fs::create_dir_all(&vm).expect("vm");
        let kernel = vm.join("Image");
        fs::write(&kernel, b"k").expect("k");
        let cfg = vm.join("config.toml");
        fs::write(
            &cfg,
            format!(
                "name = \"legacy\"\ncpus = 1\nram_mib = 256\nkernel = \"{}\"\nserial_log = \"{}\"\n",
                kernel.display(),
                vm.join("serial.log").display()
            ),
        )
        .expect("toml");
        migrate_config(&cfg, &mut Vec::new(), &mut Vec::new(), false).expect("mig");
        let text = fs::read_to_string(&cfg).expect("read");
        assert!(text.contains("format_version = 1"), "{text}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn future_config_is_refused() {
        let root = isolated();
        let cfg = root.join("config.toml");
        fs::write(
            &cfg,
            "name = \"x\"\ncpus = 1\nram_mib = 256\nkernel = \"/k\"\nserial_log = \"/tmp/s.log\"\nformat_version = 90\n",
        )
        .expect("toml");
        let err = migrate_config(&cfg, &mut Vec::new(), &mut Vec::new(), true).expect_err("future");
        assert!(
            err.to_string().contains("newer than this Ternvale"),
            "{err}"
        );
        let _ = fs::remove_dir_all(root);
    }
}
