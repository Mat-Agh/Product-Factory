//! `pf doctor`: read-only health check of this machine, the factory checkout and,
//! optionally, a product repo. The exit code is the number of failures.

use std::fs;
use std::path::Path;

use crate::{
    audit, bundle, descriptor, diagrams, discovery, docs_map, graph, guard, install, knowledge,
    memory, rules, runtime, util,
};

#[derive(Default)]
struct Doc {
    fails: i32,
}

impl Doc {
    fn ok(&self, m: impl AsRef<str>) {
        println!("  ok    {}", m.as_ref());
    }
    fn bad(&mut self, m: impl AsRef<str>) {
        println!("  FAIL  {}", m.as_ref());
        self.fails += 1;
    }
    fn note(&self, m: impl AsRef<str>) {
        println!("  note  {}", m.as_ref());
    }
    fn check(&mut self, cond: bool, ok: impl AsRef<str>, bad: impl AsRef<str>) {
        if cond { self.ok(ok) } else { self.bad(bad) }
    }
    fn soft(&self, cond: bool, ok: impl AsRef<str>, note: impl AsRef<str>) {
        if cond { self.ok(ok) } else { self.note(note) }
    }
}

pub fn main(factory: &Path, project: Option<&Path>) -> i32 {
    let mut d = Doc::default();
    let kit = factory.join("kit");

    println!("Machine");
    d.check(util::has_cmd("git"), "git", "git missing");
    d.check(
        util::has_cmd("pf"),
        "pf on PATH (the guard hook calls it)",
        format!(
            "pf not on PATH: put the pf binary on PATH or install from {}",
            bundle::SOURCE_URL
        ),
    );
    for t in ["gh", "glab", "claude", "codex", "hermes", "node"] {
        d.soft(util::has_cmd(t), t, format!("{t} not installed (optional)"));
    }
    d.soft(
        graph::available(),
        "Graphify code indexing available",
        "Graphify missing (pf install project <repo> --install-graphify)",
    );
    if util::has_cmd("gh") {
        d.soft(
            util::output("gh", &["auth", "status"], None).is_some(),
            "gh authenticated",
            "gh not logged in (gh auth login)",
        );
    }
    let (passed, total, _) = guard::self_test();
    d.check(
        passed == total,
        format!("guard policy self-test {passed}/{total}"),
        format!("guard policy self-test {passed}/{total} (cargo test)"),
    );
    if let Some(revision) = bundle::revision(factory) {
        d.ok(format!("embedded Factory kit {revision}"));
    } else {
        let dm = docs_map::run(&docs_map::Options {
            root: factory.to_path_buf(),
            docs: "docs".into(),
            fix: false,
            strict: true,
            allow: vec!["kit/".into()],
        });
        d.check(
            dm.errors.is_empty(),
            format!("factory {}", dm.summary()),
            "factory docs map stale or broken (pf docs-map --strict --allow kit/)",
        );
        let (n, df) = diagrams::check(factory);
        d.check(
            df.is_empty(),
            format!("{n} mermaid blocks lint clean"),
            "mermaid blocks fail lint (pf diagrams check)",
        );

        println!("Factory repo");
        let remotes = util::output("git", &["remote"], Some(factory))
            .map(|o| o.lines().count())
            .unwrap_or(0);
        d.soft(
            remotes >= 2,
            format!("{remotes} remotes (mirrored)"),
            format!("only {remotes} remote; add a mirror: pf mirror add <name> <url>"),
        );
        d.soft(
            util::output("git", &["status", "--porcelain"], Some(factory))
                .is_some_and(|o| o.is_empty()),
            "clean",
            "uncommitted changes in the factory repo",
        );
        if util::output(
            "git",
            &["rev-parse", "-q", "--verify", "@{u}"],
            Some(factory),
        )
        .is_some()
        {
            let _ = util::output("git", &["fetch", "-q"], Some(factory));
            let behind = util::output("git", &["rev-list", "--count", "HEAD..@{u}"], Some(factory))
                .unwrap_or_default();
            d.soft(
                behind == "0",
                "up to date with upstream",
                format!("{behind} commit(s) behind upstream; git pull"),
            );
        } else {
            d.note("no upstream branch set");
        }
    }
    let home = util::claude_home();
    d.soft(
        home.join("skills/factory")
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink()),
        "user-level /factory linked",
        "user-level not linked (pf install user)",
    );
    let cursor = util::cursor_home();
    if cursor.is_dir() {
        d.soft(
            cursor
                .join("skills/factory")
                .symlink_metadata()
                .is_ok_and(|m| m.file_type().is_symlink()),
            "Cursor user-level /factory linked",
            "Cursor user-level /factory not linked (pf install user)",
        );
    }

    if let Some(p) = project {
        let p = util::absolute(p);
        println!("Project {}", p.display());
        for f in [
            ".factory/factory.yaml",
            ".factory/backlog.md",
            ".claude/skills/factory/SKILL.md",
            ".claude/skills/factory/CONSTITUTION.md",
            "AGENTS.md",
        ] {
            d.check(
                p.join(f).exists(),
                f,
                format!("{f} missing (pf install project {})", p.display()),
            );
        }
        let read = |f: &str| fs::read_to_string(p.join(f)).unwrap_or_default();
        d.check(
            read(".gitignore").lines().any(|l| l == ".factory/jobs/"),
            ".factory/jobs/ ignored",
            ".factory/jobs/ not in .gitignore",
        );
        let settings = read(".claude/settings.json");
        d.check(
            settings.contains("pf guard"),
            "guard hook wired (pf guard)",
            "guard hook not in .claude/settings.json (pf install project)",
        );
        if settings.contains("factory-guard.py") {
            d.bad("legacy Python guard still wired (re-run pf install project)");
        }
        let agents_md = read("AGENTS.md");
        let claude_md = read("CLAUDE.md");
        d.soft(
            claude_md.is_empty() || claude_md.contains("@AGENTS.md"),
            "CLAUDE.md loads AGENTS.md",
            "CLAUDE.md exists but does not import @AGENTS.md, so Claude never reads AGENTS.md (the factory rule in .claude/rules/ still loads); add an @AGENTS.md line",
        );
        d.check(
            agents_md
                .lines()
                .any(|l| l.starts_with("## Product Factory")),
            "AGENTS.md factory section",
            "AGENTS.md lacks the Product Factory section",
        );
        for s in ["Setup", "Dev server", "Gates"] {
            let found = agents_md
                .lines()
                .any(|l| l.starts_with('#') && l.to_lowercase().contains(&s.to_lowercase()));
            d.soft(
                found,
                format!("AGENTS.md has a {s} heading"),
                format!("AGENTS.md: no '{s}' heading yet (the factory needs it)"),
            );
        }
        let mut drift = false;
        let mut compare = |src: &Path, rel: &str, expected: Option<String>| {
            let want = expected.or_else(|| fs::read_to_string(src).ok());
            if want != fs::read_to_string(p.join(rel)).ok() {
                drift = true;
                d.note(format!("drift: {rel} differs from factory kit"));
            }
        };
        let routing = descriptor::find(&p).unwrap_or_default();
        let role_error = match runtime::roles(factory, &routing) {
            Ok(roles) => {
                for role in roles {
                    let rel = format!(".claude/agents/{}", role.filename.display());
                    compare(Path::new(&rel), &rel, Some(role.claude));
                }
                None
            }
            Err(e) => Some(e),
        };
        for f in ["SKILL.md", "protocol.md"] {
            compare(
                &kit.join(".claude/skills/factory").join(f),
                &format!(".claude/skills/factory/{f}"),
                None,
            );
        }
        let cons = kit.join(".claude/skills/factory/CONSTITUTION.md");
        compare(
            &cons,
            ".claude/skills/factory/CONSTITUTION.md",
            fs::read_to_string(&cons)
                .ok()
                .map(|t| install::shipped_constitution(&t)),
        );
        compare(
            &kit.join(".factory/dashboard.html"),
            ".factory/dashboard.html",
            None,
        );
        compare(
            &kit.join(".claude/rules/product-factory.md"),
            ".claude/rules/product-factory.md",
            None,
        );
        if let Some(e) = role_error {
            d.bad(e);
        }
        match runtime::stale_shared(factory, &p, &routing) {
            Ok(files) => d.check(
                files.is_empty(),
                "Shared skill and Codex/Antigravity/Cursor files match the kit",
                format!(
                    "{} runtime files missing or stale (pf install project)",
                    files.len()
                ),
            ),
            Err(e) => d.bad(e),
        }
        d.soft(
            !drift,
            format!("kit matches factory @ {}", install::revision(factory)),
            format!(
                "re-run pf install project {} to update (review the diff first)",
                p.display()
            ),
        );
        d.check(
            p.join(".claude/rules/product-factory.md").exists(),
            "always-on factory rule (.claude/rules/product-factory.md)",
            "factory rule missing: sessions will not route work through /factory (pf install project)",
        );
        let attribution_off = |settings: &str| {
            serde_json::from_str::<serde_json::Value>(settings)
                .ok()
                .is_some_and(|v| v.get("attribution") == Some(&install::no_attribution_value()))
        };
        let descriptor_text =
            fs::read_to_string(p.join(".factory/factory.yaml")).unwrap_or_default();
        d.check(
            !descriptor_text.starts_with("# pf: draft descriptor")
                && !(descriptor_text.contains("name: Example Product")
                    && descriptor_text.contains("one_liner: What it is, for whom")),
            "descriptor reviewed",
            "review the descriptor with factory init/adopt before running a delivery lane",
        );
        let (audit_roots, missing_modules) = crate::discovery::roots(&p, true);
        for module in missing_modules {
            d.bad(format!("module unavailable: {}", module.display()));
        }
        if let Some(desc) = descriptor::find(&p).filter(|x| x.root == p) {
            if desc.attribution_none() {
                d.check(
                    attribution_off(&settings),
                    "AI attribution off (vcs.attribution: none)",
                    "vcs.attribution: none but .claude/settings.json still allows AI attribution (pf install project)",
                );
            }
            if desc.multi_repo() {
                for f in rules::check(&desc) {
                    d.bad(format!("{f} missing or stale (pf rules sync)"));
                }
                for mp in audit_roots
                    .iter()
                    .filter(|m| *m != &p && m.join(".git").exists())
                {
                    let path = util::rel(&p, mp);
                    let mset =
                        fs::read_to_string(mp.join(".claude/settings.json")).unwrap_or_default();
                    let ok = mp.join(".claude/skills/factory/SKILL.md").exists()
                        && mp.join(".claude/rules/product-factory.md").exists()
                        && mset.contains("pf guard")
                        && runtime::stale_shared(factory, mp, &desc)
                            .is_ok_and(|files| files.is_empty())
                        && (!desc.attribution_none() || attribution_off(&mset));
                    d.check(
                        ok,
                        format!("module {path} installed"),
                        format!("module {path} not installed or stale (pf install module {path} --workspace .)"),
                    );
                }
            }
        }
        for r in &audit_roots {
            let (findings, _) = audit::audit(factory, r);
            let blockers: Vec<&audit::Finding> = findings
                .iter()
                .filter(|f| f.severity == audit::Severity::Blocker)
                .collect();
            let shown = util::rel(&p, r);
            d.check(
                blockers.is_empty(),
                format!("adoption audit: no blockers ({shown})"),
                format!(
                    "adoption audit ({shown}): {} (pf audit {shown})",
                    blockers
                        .iter()
                        .map(|b| b.message.as_str())
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            );
        }
        for r in &audit_roots {
            let t = knowledge::target(r, None, None);
            if let Ok(kp) = knowledge::plan(factory, &t) {
                let shown = util::rel(&p, r);
                d.soft(
                    kp.missing.is_empty()
                        && kp.relocate.is_empty()
                        && kp.prune_legacy.is_empty()
                        && kp.missing_external_links.is_empty(),
                    format!("project docs and external knowledge links ready ({shown}, {} stack)", t.stack),
                    format!(
                        "knowledge ({shown}, {} stack): {} missing scaffolds, {} relocations, {} legacy handbooks, {} missing links (pf knowledge sync --root {shown})",
                        t.stack,
                        kp.missing.len(),
                        kp.relocate.len(),
                        kp.prune_legacy.len(),
                        kp.missing_external_links.len()
                    ),
                );
            }
        }
        d.soft(
            p.join(".factory/adoption.md").exists(),
            ".factory/adoption.md records the adoption",
            "no .factory/adoption.md yet (run /factory adopt on a project that had its own process)",
        );
        let mem = memory::collect(&p);
        let n = mem["memories"].as_array().map_or(0, |a| a.len());
        d.soft(
            n == 0,
            "no auto memory waiting for review",
            format!(
                "{n} auto memories in {} (review them with /factory memory)",
                mem["dir"].as_str().unwrap_or("")
            ),
        );
        let docs_root = discovery::docs_root(&p, discovery::infer_stack(&p));
        if p.join(docs_root).is_dir() {
            let r = docs_map::run(&docs_map::Options {
                root: util::git_root(&p),
                docs: docs_root.into(),
                fix: false,
                strict: false,
                allow: vec![],
            });
            d.soft(
                r.errors.is_empty(),
                r.summary(),
                format!(
                    "{docs_root}: {} (pf docs-map --docs {docs_root} --fix)",
                    r.summary()
                ),
            );
        } else {
            d.note(format!(
                "no {docs_root}/ folder yet (pf docs-map --docs {docs_root} --fix creates it)"
            ));
        }
        let is_github = util::output("git", &["remote", "get-url", "origin"], Some(&p))
            .is_some_and(|u| u.contains("github"));
        if util::has_cmd("gh") && is_github {
            let base = read(".factory/factory.yaml")
                .lines()
                .find_map(|l| {
                    l.trim_start()
                        .strip_prefix("base_branch:")
                        .map(|v| v.split('#').next().unwrap_or("").trim().to_string())
                })
                .unwrap_or_default();
            let repo = util::output(
                "gh",
                &[
                    "repo",
                    "view",
                    "--json",
                    "nameWithOwner",
                    "-q",
                    ".nameWithOwner",
                ],
                Some(&p),
            )
            .unwrap_or_default();
            if !repo.is_empty() && !base.is_empty() {
                let protected = util::output(
                    "gh",
                    &["api", &format!("repos/{repo}/branches/{base}/protection")],
                    None,
                )
                .is_some();
                d.soft(
                    protected,
                    format!("{base} is protected on GitHub"),
                    format!(
                        "{base} has no branch protection on GitHub (or no permission to read it)"
                    ),
                );
            }
        }
    }
    println!();
    if d.fails == 0 {
        println!("Healthy.")
    } else {
        println!("{} failure(s).", d.fails)
    }
    d.fails
}
