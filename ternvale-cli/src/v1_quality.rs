//! Step 120 quality analogs: catalog, docs, future-bundle refuse, leftovers.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace")
            .to_path_buf()
    }

    fn catalog_json() -> String {
        let path = repo_root().join("app/Ternvale/Ternvale/Localizable.xcstrings");
        fs::read_to_string(&path).expect("Localizable.xcstrings")
    }

    #[test]
    fn catalog_has_english_french_and_pseudo() {
        let json = catalog_json();
        assert!(json.contains("\"en\""), "english");
        assert!(json.contains("\"fr\""), "french");
        assert!(json.contains("\"en-XA\""), "pseudo");
        assert!(json.contains("[!!!"), "pseudo marker");
        for key in [
            "vm.start",
            "vm.stop",
            "create.create",
            "onboard.welcome",
            "uninstall.run",
            "help.title",
            "app.help",
        ] {
            assert!(json.contains(&format!("\"{key}\"")), "{key}");
        }
    }

    #[test]
    fn pseudo_locale_wraps_and_is_not_shorter_than_english() {
        let json: serde_json::Value =
            serde_json::from_str(&catalog_json()).expect("xcstrings json");
        let strings = json
            .get("strings")
            .and_then(|v| v.as_object())
            .expect("strings");
        for (key, entry) in strings {
            let locs = entry
                .get("localizations")
                .and_then(|v| v.as_object())
                .unwrap_or_else(|| panic!("{key} missing localizations"));
            let en = unit(locs, "en", key);
            let fr = unit(locs, "fr", key);
            let xa = unit(locs, "en-XA", key);
            assert!(!en.is_empty(), "{key} empty en");
            assert!(!fr.is_empty(), "{key} empty fr");
            assert!(
                xa.starts_with("[!!! ") && xa.ends_with(" !!!]"),
                "{key} en-XA={xa}"
            );
            assert!(
                xa.chars().count() >= en.chars().count(),
                "{key} en-XA shorter than en"
            );
        }
    }

    fn unit<'a>(
        locs: &'a serde_json::Map<String, serde_json::Value>,
        lang: &str,
        key: &str,
    ) -> String {
        locs.get(lang)
            .and_then(|v| v.get("stringUnit"))
            .and_then(|v| v.get("value"))
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("{key} missing {lang}"))
            .to_string()
    }

    #[test]
    fn view_controls_use_catalog_keys_not_english_literals() {
        let views = repo_root().join("app/Ternvale/Ternvale");
        let mut hits = Vec::new();
        walk_swift(&views, &mut hits);
        assert!(
            hits.is_empty(),
            "hardcoded English controls (use String Catalog keys):\n{}",
            hits.join("\n")
        );
    }

    fn walk_swift(dir: &Path, hits: &mut Vec<String>) {
        let rd = fs::read_dir(dir).expect("read views");
        for entry in rd {
            let entry = entry.expect("ent");
            let path = entry.path();
            if path.is_dir() {
                walk_swift(&path, hits);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("swift") {
                continue;
            }
            let text = fs::read_to_string(&path).expect("swift");
            for (i, line) in text.lines().enumerate() {
                let trim = line.trim();
                if trim.starts_with("//") {
                    continue;
                }
                for needle in ["Button(\"", "Toggle(\"", "TextField(\"", "SecureField(\""] {
                    if let Some(rest) = trim.split(needle).nth(1) {
                        if let Some(label) = rest.split('"').next() {
                            if label.contains(' ')
                                || label.chars().any(|c| c.is_ascii_uppercase())
                                    && !label.contains('.')
                            {
                                if label.contains('.') {
                                    continue;
                                }
                                hits.push(format!(
                                    "{}:{} {needle}{label}\"",
                                    path.display(),
                                    i + 1
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn docs_cover_install_to_linux_windows_macos() {
        let root = repo_root();
        let quick = fs::read_to_string(root.join("book/quick-start.md")).expect("quick");
        let linux = fs::read_to_string(root.join("book/linux.md")).expect("linux");
        let windows = fs::read_to_string(root.join("book/windows.md")).expect("win");
        let macos = fs::read_to_string(root.join("book/macos.md")).expect("macos");
        assert!(quick.contains("Ternvale.app") && quick.contains("ternvale doctor"));
        assert!(linux.contains("kernel") || linux.contains("Linux"));
        assert!(windows.contains("create --windows"));
        assert!(macos.contains("create --macos") && macos.contains("ipsw"));
    }

    #[test]
    fn future_tvm_fixture_is_refused_cleanly() {
        let json = include_str!("../testdata/migrate/future-MANIFEST.json");
        let err = crate::tvm::TvmManifest::parse(json).expect_err("future");
        assert!(
            err.contains("newer than this Ternvale") && err.contains("upgrade the app"),
            "{err}"
        );
    }
}
