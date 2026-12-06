//! Resolve a development checkout or unpack the embedded project-install kit.

use std::fs::{self, DirBuilder};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::util;

include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

pub const SOURCE_URL: &str = "https://github.com/Mat-Agh/product-factory";
const MARKER: &str = ".pf-bundled";

pub struct Source {
    path: PathBuf,
    bundled: bool,
}

impl Source {
    pub fn resolve(explicit: Option<&Path>) -> Result<Self, String> {
        match util::factory_root(explicit) {
            Ok(path) => Ok(Self {
                path,
                bundled: false,
            }),
            Err(e) if explicit.is_some() => Err(e),
            Err(_) => Self::unpack(),
        }
    }

    fn unpack() -> Result<Self, String> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("pf-kit-{}-{nonce}", std::process::id()));
        let mut dir = DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            dir.mode(0o700);
        }
        dir.create(&path)
            .map_err(|e| format!("could not unpack Factory kit: {e}"))?;
        let source = Self {
            path,
            bundled: true,
        };
        for (relative, bytes) in ASSETS {
            let file = source.path.join(relative);
            fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::write(file, bytes).map_err(|e| e.to_string())?;
        }
        fs::write(
            source.path.join(MARKER),
            format!(
                "bundle-{}-{:016x}\n",
                env!("CARGO_PKG_VERSION"),
                fingerprint()
            ),
        )
        .map_err(|e| e.to_string())?;
        Ok(source)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if self.bundled {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

pub fn revision(root: &Path) -> Option<String> {
    fs::read_to_string(root.join(MARKER))
        .ok()
        .map(|text| text.trim().into())
}

fn fingerprint() -> u64 {
    // Stable payload identifier for installed.lock. This is a revision label,
    // not a cryptographic integrity check.
    let mut hash = 0xcbf29ce484222325u64;
    for (path, bytes) in ASSETS {
        for byte in path
            .bytes()
            .chain([0])
            .chain(bytes.iter().copied())
            .chain([0])
        {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_assets_install_without_a_checkout() {
        let source = Source::unpack().unwrap();
        let path = source.path().to_path_buf();
        let product = Source::unpack().unwrap();
        let app = product.path().join("app");
        fs::create_dir(&app).unwrap();
        assert!(util::run("git", &["init", "-q"], Some(&app)));
        assert_eq!(
            crate::install::project(&path, &app, false, false, None, false),
            0
        );
        assert!(!app.join(".codex/agents").exists());
        assert!(!app.join(".factory/hermes").exists());
        let context = fs::read_to_string(app.join("HERMES.md")).unwrap();
        assert!(context.contains("pf install hermes"));
        assert!(!crate::runtime::hermes_project(&app));
        assert_eq!(
            crate::install::project(&path, &app, false, false, None, false),
            0
        );
        assert!(!app.join(".factory/hermes").exists());
        crate::runtime::install_hermes(&path, &app).unwrap();
        assert!(crate::runtime::hermes_project(&app));
        assert_eq!(fs::read_to_string(app.join("HERMES.md")).unwrap(), context);
        assert!(
            util::output(
                "git",
                &["check-ignore", ".factory/hermes/roles/engineer.md"],
                Some(&app)
            )
            .is_some()
        );
        assert!(
            crate::runtime::stale_hermes(&path, &app)
                .unwrap()
                .is_empty()
        );
        assert!(app.join(".factory/hermes/roles/engineer.md").is_file());
        let installed = fs::read_to_string(app.join(".factory/installed.lock")).unwrap();
        assert!(installed.contains(&format!("source: {SOURCE_URL}")));
        assert!(installed.contains("revision: bundle-"));
        let target = crate::knowledge::target(&app, None, None);
        crate::knowledge::init_with_options(&path, &target, false, Some("v1.0.0"), true).unwrap();
        assert!(app.join("CURRENT_STATE.md").is_file());
        assert!(app.join("docs/README.md").is_file());
        assert!(!app.join("docs/knowledge").exists());
        let readme = fs::read_to_string(app.join("docs/README.md")).unwrap();
        assert!(readme.contains("Mat-Agh/knowledge"));
        assert!(!path.join("docs/operator/USER.md").exists());
        drop(source);
        assert!(!path.exists());
        assert!(app.join("CLAUDE.md").is_file());
    }

    #[test]
    fn upgrading_leaves_native_agents_and_hooks_under_their_owners() {
        let source = Source::unpack().unwrap();
        let product = Source::unpack().unwrap();
        let root = product.path().join("app");
        fs::create_dir(&root).unwrap();
        assert!(util::run("git", &["init", "-q"], Some(&root)));
        for dir in [
            ".claude/agents",
            ".claude/rules",
            ".codex/agents",
            ".agents/agents",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let kit = source.path().join("kit/.claude");
        fs::copy(
            kit.join("rules/product-factory.md"),
            root.join(".claude/rules/product-factory.md"),
        )
        .unwrap();
        fs::copy(
            kit.join("agents/engineer.md"),
            root.join(".claude/agents/engineer.md"),
        )
        .unwrap();
        fs::write(root.join(".claude/agents/designer.md"), "A custom designer").unwrap();
        fs::write(
            root.join(".codex/agents/factory-engineer.toml"),
            "# Generated by Product Factory. Configure routing in .factory/factory.yaml.\n",
        )
        .unwrap();
        fs::write(
            root.join(".agents/agents/project-reviewer.md"),
            "A native reviewer",
        )
        .unwrap();
        let settings = serde_json::json!({
            "permissions": {"allow": ["Bash(ls)"]},
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
                {"type": "command", "command": crate::install::HOOK_CMD},
                {"type": "command", "command": "./team-check"},
            ]}]}
        });
        let config = root.join(".claude/settings.json");
        fs::write(&config, settings.to_string()).unwrap();
        fs::write(root.join("CLAUDE.md"), "# Team instructions\n").unwrap();
        fs::write(
            root.join("AGENTS.md"),
            "Do not add a root `HERMES.md`. Keep the existing Hermes intake.\n",
        )
        .unwrap();

        assert_eq!(
            crate::install::project(source.path(), &root, false, false, None, false),
            0
        );
        assert!(!root.join(".claude/rules/product-factory.md").exists());
        assert!(!root.join(".claude/agents/engineer.md").exists());
        assert!(!root.join(".codex/agents/factory-engineer.toml").exists());
        assert_eq!(
            fs::read_to_string(root.join(".claude/agents/designer.md")).unwrap(),
            "A custom designer"
        );
        assert_eq!(
            fs::read_to_string(root.join(".agents/agents/project-reviewer.md")).unwrap(),
            "A native reviewer"
        );
        let claude = fs::read_to_string(root.join("CLAUDE.md")).unwrap();
        assert!(claude.starts_with("# Team instructions\n"));
        assert!(claude.contains("@AGENTS.md"));
        let migrated: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(config).unwrap()).unwrap();
        assert_eq!(migrated["permissions"], settings["permissions"]);
        assert_eq!(
            migrated["hooks"]["PreToolUse"][0]["hooks"],
            serde_json::json!([
                {"type": "command", "command": "./team-check"},
            ])
        );
        assert!(!root.join(".factory/hermes").exists());
        assert!(!root.join("HERMES.md").exists());
        assert!(
            fs::read_to_string(root.join("AGENTS.md"))
                .unwrap()
                .contains("For an interactive Hermes delivery request")
        );
        crate::runtime::install_hermes(source.path(), &root).unwrap();
        assert!(!root.join("HERMES.md").exists());
        assert!(
            crate::runtime::stale_hermes(source.path(), &root)
                .unwrap()
                .is_empty()
        );
    }
}
