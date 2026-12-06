//! `pf install`: put the factory into a product repo (a committed copy) or into a user's
//! Claude Code config (symlinks that follow `git pull`). Never commits, never overwrites a
//! project's settings.json (it merges), and never overwrites an existing descriptor or backlog.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

use crate::util::{self, say, warn};
use crate::{bundle, descriptor, discovery, docs_map, graph, knowledge, rules, runtime};

/// The hook command. It fails closed: without `pf` on PATH every Bash call is blocked
/// with an install hint, rather than silently running unguarded.
pub const HOOK_CMD: &str = "command -v pf >/dev/null 2>&1 || { echo 'factory-guard: the pf CLI is not installed, so Bash is blocked (fail closed). Install it: cargo install --git ssh://git@github.com/Mat-Agh/product-factory.git pf' >&2; exit 2; }; pf guard";
const LEGACY_HOOK_MARK: &str = "factory-guard.py";

static ROUTING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?s)\n*<!-- documentation-routing:start -->.*?<!-- documentation-routing:end -->\n?",
    )
    .unwrap()
});

pub fn revision(factory: &Path) -> String {
    bundle::revision(factory)
        .or_else(|| util::output("git", &["rev-parse", "--short", "HEAD"], Some(factory)))
        .unwrap_or_else(|| "unknown".into())
}

fn kit(factory: &Path) -> PathBuf {
    factory.join("kit")
}

pub fn agent_files(factory: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(kit(factory).join(".claude/agents"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    v.sort();
    v
}

/// The constitution as shipped to products: the factory-repo routing block removed,
/// because its links only resolve inside the factory repo.
pub fn shipped_constitution(text: &str) -> String {
    ROUTING.replace_all(text, "\n").into_owned()
}

/// Add the guard hook to a settings.json, removing legacy Python-guard entries. Returns a message.
pub fn merge_hook(settings: &Path, cmd: &str) -> Result<String, String> {
    let mut v: Value = match fs::read_to_string(settings) {
        Ok(s) if !s.trim().is_empty() => {
            serde_json::from_str(&s).map_err(|e| format!("{}: {e}", settings.display()))?
        }
        _ => json!({}),
    };
    if !v.is_object() {
        return Err(format!("{} is not a JSON object", settings.display()));
    }
    let hooks = v
        .as_object_mut()
        .unwrap()
        .entry("hooks")
        .or_insert_with(|| json!({}));
    let pre = hooks
        .as_object_mut()
        .ok_or("hooks is not an object")?
        .entry("PreToolUse")
        .or_insert_with(|| json!([]));
    let list = pre
        .as_array_mut()
        .ok_or("hooks.PreToolUse is not an array")?;
    let before = list.len();
    list.retain(|entry| {
        !entry["hooks"].as_array().is_some_and(|hs| {
            hs.iter().any(|h| {
                h["command"]
                    .as_str()
                    .is_some_and(|c| c.contains(LEGACY_HOOK_MARK))
            })
        })
    });
    let removed = before - list.len();
    let present = list.iter().any(|e| {
        e["hooks"]
            .as_array()
            .is_some_and(|hs| hs.iter().any(|h| h["command"] == cmd))
    });
    let msg = if present {
        format!("guard hook already wired in {}", settings.display())
    } else {
        list.push(json!({"matcher": "Bash", "hooks": [{"type": "command", "command": cmd}]}));
        format!("wired guard hook (pf guard) into {}", settings.display())
    };
    if !present || removed > 0 {
        if let Some(d) = settings.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let body = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
        fs::write(settings, body).map_err(|e| e.to_string())?;
    }
    Ok(if removed > 0 {
        format!(
            "{msg} (removed {removed} legacy Python guard entr{})",
            if removed == 1 { "y" } else { "ies" }
        )
    } else {
        msg
    })
}

fn remove_legacy(path: &Path, what: &str) {
    if path.symlink_metadata().is_ok() && fs::remove_file(path).is_ok() {
        say(format!("removed legacy {what}"));
    }
}

/// The settings value that hides all AI attribution, readable by old and new Claude Code.
pub fn no_attribution_value() -> Value {
    json!({"commit": "", "pr": "", "sessionUrl": false})
}

/// Set `attribution` to hide AI trailers and PR lines. Returns a message.
pub fn merge_attribution(settings: &Path) -> Result<String, String> {
    let mut v: Value = match fs::read_to_string(settings) {
        Ok(s) if s.trim().is_empty() => json!({}),
        Ok(s) => serde_json::from_str(&s).map_err(|e| format!("{}: {e}", settings.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(e) => return Err(format!("{}: {e}", settings.display())),
    };
    let obj = v
        .as_object_mut()
        .ok_or_else(|| format!("{} is not a JSON object", settings.display()))?;
    if obj.get("attribution") == Some(&no_attribution_value()) {
        return Ok(format!(
            "AI attribution already off in {}",
            settings.display()
        ));
    }
    obj.insert("attribution".into(), no_attribution_value());
    let body = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    fs::write(settings, body).map_err(|e| e.to_string())?;
    Ok(format!(
        "turned AI attribution off in {} (vcs.attribution: none)",
        settings.display()
    ))
}

/// Install repository guidance in an independently opened workspace module.
pub fn module(
    factory: &Path,
    target: &Path,
    workspace: &Path,
    no_attribution: bool,
    hermes: bool,
) -> i32 {
    let root = util::absolute(target);
    let ws = util::absolute(workspace);
    if util::output("git", &["rev-parse", "--show-toplevel"], Some(&root)).as_deref()
        != Some(root.to_string_lossy().as_ref())
    {
        warn(format!("{} is not the top of a git repo", root.display()));
        return 1;
    }
    let Some(d) = descriptor::find(&ws).filter(|d| d.root == ws) else {
        warn(format!(
            "no .factory/factory.yaml in {} (pf install project it first)",
            ws.display()
        ));
        return 1;
    };
    if !d.multi_repo() {
        warn(format!(
            "{}/.factory/factory.yaml is not layout: multi-repo",
            ws.display()
        ));
        return 1;
    }
    let rel = util::rel(&ws, &root);
    if root == ws
        || !discovery::local_path(&ws, Path::new(&rel))
        || !d.modules.iter().any(|m| {
            m.get("path")
                .is_some_and(|p| p.trim_end_matches('/') == rel)
        })
    {
        warn(format!(
            "{rel} is not listed under modules: in the workspace descriptor; add it first"
        ));
        return 1;
    }
    println!(
        "Installing Product Factory @ {} into module {rel} of {}",
        revision(factory),
        ws.display()
    );
    if let Err(e) = install_runtimes(
        factory,
        &root,
        &d,
        no_attribution,
        hermes || runtime::hermes_project(&ws),
    ) {
        warn(e);
        return 1;
    }
    if let Err(e) = ensure_factory_gitignore(&root) {
        warn(e);
        return 1;
    }
    graph::install(&root);
    println!("Done. Repository guidance is available in {rel}.");
    0
}

fn install_runtimes(
    factory: &Path,
    root: &Path,
    d: &descriptor::Descriptor,
    no_attribution: bool,
    hermes: bool,
) -> Result<(), String> {
    let claude = runtime::claude_project(root);
    install_entrypoints(factory, root)?;
    runtime::retire_legacy_project_files(factory, root)?;
    let settings = root.join(".claude/settings.json");
    if (d.attribution_none() || no_attribution) && (no_attribution || claude) {
        if !discovery::local_path(root, Path::new(".claude/settings.json")) {
            return Err(format!("Unsafe settings path: {}", settings.display()));
        }
        fs::create_dir_all(settings.parent().unwrap()).map_err(|e| e.to_string())?;
        say(merge_attribution(&settings)?);
    }
    runtime::prepare_hermes_context(root)?;
    if hermes || runtime::hermes_project(root) {
        runtime::install_hermes(factory, root)?;
    }
    Ok(())
}

fn install_entrypoints(factory: &Path, root: &Path) -> Result<(), String> {
    const LEGACY_MARKER: &str = "<!-- product-factory-entrypoints -->";
    const START: &str = "<!-- product-factory:start -->";
    const END: &str = "<!-- product-factory:end -->";
    const LEGACY_ROUTE: &str = r###"### Product Factory in your AI session

For a change request, load the coordinator before editing. Use `/factory` in
Claude Code or `$product-factory` in Codex. In Hermes, Antigravity or Gemini CLI, load the
`product-factory` project skill from `.agents/skills/`. In an IDE that only
loads this file, read `.claude/skills/factory/SKILL.md` directly. For status,
use `pf job status` or open the local board with `pf dashboard`. When a Factory
coordinator assigns you a role for an existing job, follow that role’s
handoff and write its assigned artifact.

In a workspace module, locate the parent workspace descriptor before claiming
a job. Follow the installed constitution and protocol referenced by the
coordinator. Codex role definitions are in `.codex/agents/factory-*.toml`.
For configured API workers, follow the coordinator's model routing procedure."###;
    const LEGACY_INTRO: &str = r###"This repo is run by the [Product Factory](https://github.com/Mat-Agh/product-factory).
Its descriptor is `.factory/factory.yaml`, and its rules are in
`.claude/skills/factory/CONSTITUTION.md`."###;
    const LEGACY_TOOLING: &str = r###"- **Tooling:** the `pf` CLI must be on PATH. The guard hook calls `pf guard` and
  blocks Bash (fail closed) when `pf` is missing. Install it with
  `cargo install --git ssh://git@github.com/Mat-Agh/product-factory.git pf`."###;
    const LEGACY_RULES: &str = r###"- **Hard rules:** work on job branches (`vcs.branch_template`, default `factory/<job-id>`) in worktrees. Follow the repo's branch and commit conventions, and never bypass its hooks. Humans merge,
  tag, release and deploy. Never force-push or use `--no-verify`. Never stash or
  reset work you did not create. Never put secrets in git. Done means the gates
  pass plus recorded acceptance evidence. Compile is not done."###;
    for name in ["AGENTS.md", "CLAUDE.md"] {
        if !discovery::local_path(root, Path::new(name)) {
            return Err(format!(
                "Unsafe install path: {}",
                root.join(name).display()
            ));
        }
    }
    let path = root.join("AGENTS.md");
    let original = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let template =
        fs::read_to_string(kit(factory).join("AGENTS.factory.md")).map_err(|e| e.to_string())?;
    let (_, managed) = template
        .split_once(START)
        .ok_or("Missing Factory guidance marker")?;
    let managed = if runtime::external_hermes_context(root) {
        format!("{START}{}", managed.replace(END, "For an interactive Hermes delivery request, follow the project's existing Hermes routing. If it calls for Factory coordination, run `pf install hermes <absolute Git checkout root>` when the local coordinator is missing and read `.factory/hermes/coordinator/SKILL.md`.\n<!-- product-factory:end -->"))
    } else {
        format!("{START}{managed}")
    };
    let updated = if let Some((before, after)) = original.split_once(START) {
        let (_, after) = after
            .split_once(END)
            .ok_or("Unclosed Factory guidance in AGENTS.md")?;
        format!("{before}{}{after}", managed.trim_end())
    } else {
        let mut current = original.clone();
        if current.contains(LEGACY_MARKER) {
            let old = format!("{LEGACY_MARKER}\n\n{LEGACY_ROUTE}");
            current = current.replace(&old, "");
            current = current
                .replace(LEGACY_INTRO, "")
                .replace(LEGACY_TOOLING, "")
                .replace(LEGACY_RULES, "");
            if current.contains(LEGACY_MARKER) {
                warn(
                    "Review the customized legacy Factory entrypoint in AGENTS.md for workflow instructions.",
                );
            }
        }
        let separator = if current.trim().is_empty() {
            ""
        } else {
            "\n\n"
        };
        format!("{}{separator}{managed}", current.trim_end())
    };
    if original != updated {
        fs::write(&path, updated).map_err(|e| e.to_string())?;
    }
    append_entrypoint(root, "CLAUDE.md", "@AGENTS.md")?;
    if root.join("GEMINI.md").exists() || root.join(".gemini").is_dir() {
        append_entrypoint(root, "GEMINI.md", "@./AGENTS.md")?;
    }
    Ok(())
}

fn append_entrypoint(root: &Path, name: &str, instructions: &str) -> Result<(), String> {
    let path = root.join(name);
    if !discovery::local_path(root, Path::new(name)) {
        return Err(format!("Unsafe install path: {}", path.display()));
    }
    let current = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    const MARKER: &str = "<!-- product-factory-context -->";
    if !current.contains(MARKER) && !current.lines().any(|line| line.trim() == instructions) {
        let sep = if current.is_empty() { "" } else { "\n\n" };
        fs::write(path, format!("{current}{sep}{MARKER}\n{instructions}\n"))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn draft_base_branch(repo: &Path) -> &str {
    ["develop", "main", "master"]
        .into_iter()
        .find(|name| {
            util::output(
                "git",
                &["show-ref", "--verify", &format!("refs/heads/{name}")],
                Some(repo),
            )
            .is_some()
        })
        .unwrap_or("main")
}

/// Draft topology and knowledge settings. Adoption supplies VCS and process rules.
fn draft_descriptor(factory: &Path, root: &Path, profile: Option<&str>) -> Result<String, String> {
    let mut template = fs::read_to_string(kit(factory).join(".factory/factory.yaml"))
        .map_err(|e| e.to_string())?;
    if let Some(prof) = profile {
        let replacement = if prof.starts_with('[') {
            format!("profiles:\n  enabled: {prof}")
        } else {
            format!("profiles:\n  enabled: [{prof}]")
        };
        template = template.replacen(
            "profiles:\n  enabled: [product-manager, designer, tech-lead, reviewer-code, reviewer-security, reviewer-ux, reviewer-ui, tester, release-manager]",
            &replacement,
            1,
        );
    }
    let (roots, missing) = discovery::inferred_roots(root);
    if !missing.is_empty() {
        return Err(format!(
            "Check out workspace modules before installing: {missing:?}"
        ));
    }
    let workspace = roots.iter().filter(|p| p.join(".git").exists()).count() > 1;
    let (before, rest) = template
        .split_once("modules:\n")
        .ok_or("Missing modules template")?;
    let (_, after) = rest.split_once("\nvcs:").ok_or("Missing vcs template")?;
    let mut out = format!("# pf: draft descriptor (review with factory init/adopt)\n{before}");
    if workspace {
        out = out.replacen("layout: single-repo", "layout: multi-repo", 1);
    }
    out.push_str("modules:\n");
    let base = draft_base_branch(root);
    let mut areas = std::collections::BTreeSet::new();
    for repo in roots.iter().filter(|repo| !workspace || *repo != root) {
        let path = util::rel(root, repo);
        let slug: String = path
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let mut area = if path == "." {
            "app".into()
        } else {
            slug.clone()
        };
        let mut suffix = 2;
        while !areas.insert(area.clone()) {
            area = format!("{slug}-{suffix}");
            suffix += 1;
        }
        if path.contains(['\r', '\n', '"', '\\']) {
            return Err(format!(
                "Module path cannot be represented in the descriptor: {path:?}"
            ));
        }
        let stack = discovery::infer_stack(repo);
        let docs = discovery::docs_root(repo, stack);
        out.push_str(&format!(
            "  - area: \"{area}\"\n    path: \"{path}\"\n    owner_role: engineer\n    agents_md: AGENTS.md\n    stack: {stack}\n    docs_root: {docs}\n    gates: see AGENTS.md\n    tests: yes # verify\n"
        ));
        let module_base = draft_base_branch(repo);
        if workspace && module_base != base {
            out.push_str(&format!("    vcs: {{ base_branch: {module_base} }}\n"));
        }
    }
    out.push_str("\nvcs:");
    out.push_str(&after.replacen(
        "  base_branch: main ",
        &format!("  base_branch: {base} "),
        1,
    ));
    Ok(out)
}

pub fn project(
    factory: &Path,
    target: &Path,
    no_attribution: bool,
    modules: bool,
    profile: Option<&str>,
    hermes: bool,
) -> i32 {
    let root = util::absolute(target);
    if !root.join(".git").exists() || util::git_root(&root) != root {
        warn(format!("{} is not a git repo", root.display()));
        return 1;
    }
    let kit = kit(factory);
    println!(
        "Installing Product Factory @ {} into {}",
        revision(factory),
        root.display()
    );
    let step = || -> Result<Vec<PathBuf>, String> {
        let fdir = root.join(".factory");
        for path in [
            ".factory/factory.yaml",
            ".factory/backlog.md",
            ".factory/dashboard.html",
            ".factory/atlas.html",
            ".factory/atlas.json",
            ".factory/installed.lock",
            ".gitignore",
            "AGENTS.md",
            "CLAUDE.md",
        ] {
            if !discovery::local_path(&root, Path::new(path)) {
                return Err(format!(
                    "Unsafe install path: {}",
                    root.join(path).display()
                ));
            }
        }
        let config = fdir.join("factory.yaml");
        let (text, draft) = match fs::read_to_string(&config) {
            Ok(text) => (text, false),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                (draft_descriptor(factory, &root, profile)?, true)
            }
            Err(e) => return Err(e.to_string()),
        };
        let d = descriptor::parse(&text);
        let mut children = Vec::new();
        if modules && d.multi_repo() {
            if d.modules.iter().any(|m| !m.contains_key("path")) {
                return Err("Descriptor module has no path".into());
            }
            let (targets, missing) = if draft {
                discovery::inferred_roots(&root)
            } else {
                discovery::roots(&root, true)
            };
            if !missing.is_empty() {
                return Err(format!(
                    "Check out workspace modules before installing: {missing:?}"
                ));
            }
            children.extend(
                targets
                    .into_iter()
                    .filter(|p| p != &root && p.join(".git").exists() && util::git_root(p) == *p),
            );
        }
        install_runtimes(factory, &root, &d, no_attribution, hermes)?;

        fs::create_dir_all(&fdir).map_err(|e| e.to_string())?;
        if draft {
            fs::write(&config, text).map_err(|e| e.to_string())?;
            say("created a draft .factory/factory.yaml (review with factory init/adopt)");
        } else {
            say("kept existing .factory/factory.yaml");
        }
        for f in ["backlog.md"] {
            if fdir.join(f).exists() {
                say(format!("kept existing .factory/{f}"));
            } else {
                fs::copy(kit.join(".factory").join(f), fdir.join(f)).map_err(|e| e.to_string())?;
                say(format!(
                    "created .factory/{f} (run /factory init to fill it)"
                ));
            }
        }
        fs::copy(
            kit.join(".factory/dashboard.html"),
            fdir.join("dashboard.html"),
        )
        .map_err(|e| e.to_string())?;
        fs::copy(kit.join(".factory/atlas.html"), fdir.join("atlas.html"))
            .map_err(|e| e.to_string())?;
        if !fdir.join("atlas.json").exists() {
            fs::copy(kit.join(".factory/atlas.json"), fdir.join("atlas.json"))
                .map_err(|e| e.to_string())?;
            say("created .factory/atlas.json (add local dashboard links as needed)");
        }
        remove_legacy(
            &fdir.join("docs-map.py"),
            "Python .factory/docs-map.py (now: pf docs-map)",
        );

        ensure_factory_gitignore(&root)?;

        let source = if bundle::revision(factory).is_some() {
            bundle::SOURCE_URL.into()
        } else {
            util::output("git", &["remote", "get-url", "origin"], Some(factory))
                .unwrap_or_else(|| factory.display().to_string())
        };
        fs::write(
            fdir.join("installed.lock"),
            format!(
                "source: {source}\nrevision: {}\ninstalled: {}\n",
                revision(factory),
                util::now_utc_iso()
            ),
        )
        .map_err(|e| e.to_string())?;
        if let Some(descriptor) = descriptor::find(&root).filter(|d| d.root == root) {
            rules::sync(&descriptor).map_err(|e| e.to_string())?;
        }
        Ok(children)
    };
    let children = match step() {
        Ok(children) => children,
        Err(e) => {
            warn(e);
            return 1;
        }
    };
    graph::install(&root);
    if descriptor::find(&root).is_some_and(|d| d.multi_repo()) {
        say("multi-repo workspace: keeping stack references in child repositories");
        let t = knowledge::target(&root, Some("workspace-router"), None);
        let offline = std::env::var("PRODUCT_FACTORY_OFFLINE").is_ok();
        let rel = knowledge::resolve_release(&root, None, offline);
        let _ = knowledge::sync_external_links(&root, &t, &rel, false);
        prepare_docs_map(&root, "docs");
    } else {
        prepare_knowledge(factory, &root);
    }
    for child in children {
        if module(factory, &child, &root, no_attribution, hermes) != 0 {
            return 1;
        }
        prepare_knowledge(factory, &child);
    }

    println!("Done. Open {} in your AI host.", root.display());
    if runtime::hermes_project(&root) {
        println!("Hermes loads the project coordinator through its project context.");
    }
    println!("Documentation: pf knowledge plan, pf docs-map. Local board: pf dashboard.");
    0
}

fn ensure_factory_gitignore(root: &Path) -> Result<(), String> {
    if !discovery::local_path(root, Path::new(".gitignore")) {
        return Err(format!(
            "Unsafe install path: {}",
            root.join(".gitignore").display()
        ));
    }
    let gi = root.join(".gitignore");
    let mut ignore = fs::read_to_string(&gi).unwrap_or_default();
    let mut added = Vec::new();
    for pattern in [".factory/jobs/", ".factory/memory/", ".factory/hermes/"] {
        if !ignore.lines().any(|l| l.trim() == pattern) {
            if !ignore.is_empty() && !ignore.ends_with('\n') {
                ignore.push('\n');
            }
            ignore.push_str(pattern);
            ignore.push('\n');
            added.push(pattern);
        }
    }
    if !added.is_empty() {
        fs::write(&gi, &ignore).map_err(|e| e.to_string())?;
        say(format!("added {} to .gitignore", added.join(", ")));
    }
    Ok(())
}

fn prepare_knowledge(factory: &Path, root: &Path) {
    let t = knowledge::target(root, None, None);
    let offline = std::env::var("PRODUCT_FACTORY_OFFLINE").is_ok();
    let release = knowledge::resolve_release(root, None, offline);

    if t.stack == "product-docs" {
        if let Ok(updated) = knowledge::sync_external_links(root, &t, &release, false)
            && !updated.is_empty()
        {
            say(format!(
                "linked {} ({}) into {} ({})",
                release.repo,
                release.tag,
                updated.join(", "),
                root.display()
            ));
        }
        say("preserved the Product repository's own documentation map and atlas stamps");
        return;
    }

    match knowledge::plan(factory, &t) {
        Ok(plan) => {
            if !plan.relocate.is_empty() || !plan.prune_legacy.is_empty() {
                warn(format!(
                    "{} still has {} project reference(s) and {} copied generic handbook(s) under docs/knowledge/; run pf knowledge sync --modules",
                    root.display(),
                    plan.relocate.len(),
                    plan.prune_legacy.len()
                ));
            }
            if !plan.missing.is_empty() || !plan.missing_external_links.is_empty() {
                match knowledge::init(factory, &t, false) {
                    Ok(applied) => {
                        if !applied.created.is_empty() {
                            say(format!(
                                "prepared {} missing {} documentation files in {}",
                                applied.created.len(),
                                t.stack,
                                root.display()
                            ));
                        }
                        if !applied.linked.is_empty() {
                            say(format!(
                                "linked {} ({}) into {} ({})",
                                release.repo,
                                release.tag,
                                applied.linked.join(", "),
                                root.display()
                            ));
                        }
                    }
                    Err(e) => warn(format!("knowledge preparation for {}: {e}", root.display())),
                }
            }
        }
        Err(e) => warn(format!("knowledge plan for {}: {e}", root.display())),
    }
    prepare_docs_map(root, &t.docs_root);
}

fn prepare_docs_map(root: &Path, docs: &str) {
    let report = docs_map::run(&docs_map::Options {
        root: root.to_path_buf(),
        docs: docs.into(),
        fix: true,
        strict: false,
        allow: vec![],
    });
    if !report.errors.is_empty() {
        warn(format!(
            "{}: {} documentation issue(s) remain",
            root.display(),
            report.errors.len()
        ));
    }
}

pub fn user(factory: &Path, with_guard: bool) -> i32 {
    let home = util::claude_home();
    println!(
        "Installing Product Factory documentation @ {} into {}",
        revision(factory),
        home.display()
    );
    if let Err(e) = fs::create_dir_all(&home) {
        warn(e.to_string());
        return 1;
    }
    runtime::retire_legacy_user_links(factory, &home, &util::cursor_home());

    let claude_md = home.join("CLAUDE.md");
    let line = format!("@{}", factory.join("docs/operator/USER.md").display());
    let text = fs::read_to_string(&claude_md).unwrap_or_default();
    let has_target = text.lines().any(|l| l == line);
    let has_stale_import = text.lines().any(|l| {
        let t = l.trim();
        t.starts_with('@') && t.ends_with("/docs/operator/USER.md") && t != line
    });
    if !has_target || has_stale_import {
        let mut cleaned = Vec::new();
        let mut prev_header = false;
        for raw in text.lines() {
            let trimmed = raw.trim();
            if trimmed == "# Product Factory operator profile" {
                prev_header = true;
                continue;
            }
            if trimmed.starts_with('@') && trimmed.ends_with("/docs/operator/USER.md") {
                prev_header = false;
                continue;
            }
            if prev_header && !trimmed.is_empty() {
                cleaned.push("# Product Factory operator profile");
            }
            prev_header = false;
            cleaned.push(raw);
        }
        while cleaned.last().is_some_and(|l| l.trim().is_empty()) {
            cleaned.pop();
        }
        let mut body = cleaned.join("\n");
        if !body.is_empty() {
            body.push_str("\n\n");
        }
        body.push_str(&format!("# Product Factory operator profile\n{line}\n"));
        let _ = fs::write(&claude_md, body);
        say(format!(
            "imported docs/operator/USER.md into {}",
            claude_md.display()
        ));
    }
    let settings = home.join("settings.json");
    if with_guard {
        match merge_hook(&settings, HOOK_CMD) {
            Ok(m) => say(m),
            Err(e) => warn(e),
        }
    } else {
        say("user-wide hooks kept as configured");
    }
    if !util::has_cmd("pf") {
        warn(format!(
            "pf is not on PATH; run: cargo install --path {}",
            factory.join("cli").display()
        ));
    }
    println!("Done.");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let d = std::env::temp_dir().join(format!("pf-{name}-{n}"));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn merge_hook_is_idempotent_and_replaces_legacy() {
        let d = tmp("settings");
        let s = d.join("settings.json");
        fs::write(&s, r#"{"permissions":{"allow":["Bash(ls)"]},"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"python3 \"$CLAUDE_PROJECT_DIR/.claude/hooks/factory-guard.py\""}]}]}}"#).unwrap();
        let first = merge_hook(&s, HOOK_CMD).unwrap();
        assert!(first.contains("removed 1 legacy"), "{first}");
        let second = merge_hook(&s, HOOK_CMD).unwrap();
        assert!(second.contains("already wired"), "{second}");
        let v: Value = serde_json::from_str(&fs::read_to_string(&s).unwrap()).unwrap();
        assert_eq!(v["hooks"]["PreToolUse"].as_array().unwrap().len(), 1);
        assert_eq!(v["permissions"]["allow"][0], "Bash(ls)");
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn constitution_ships_without_repo_links() {
        let t = "# C\n\nbody\n\n<!-- documentation-routing:start -->\n- [x](../README.md)\n<!-- documentation-routing:end -->\n";
        assert_eq!(shipped_constitution(t), "# C\n\nbody\n");
    }
}
