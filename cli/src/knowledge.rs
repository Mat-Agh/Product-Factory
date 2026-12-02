//! External knowledge mapping, project-doc scaffolding, and synchronization.
//!
//! Generic engineering handbooks, templates, and AI skills live centrally in
//! `Mat-Agh/knowledge` (<https://github.com/Mat-Agh/knowledge>). Individual
//! repositories keep only project-specific documentation under `docs/` and
//! reference the latest `Mat-Agh/knowledge` release mapped to their stack.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use regex::Regex;

use crate::{descriptor, discovery, docs_map, util};

pub const DEFAULT_KNOWLEDGE_REPO: &str = "Mat-Agh/knowledge";
pub const DEFAULT_KNOWLEDGE_TAG: &str = "v1.0.0";
pub const KNOWLEDGE_START: &str = "<!-- product-factory-knowledge:start -->";
pub const KNOWLEDGE_END: &str = "<!-- product-factory-knowledge:end -->";

const BASE: &str = "kit/knowledge/base";
const STACKS: &str = "kit/knowledge/stacks";

static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(\!?\[[^\]]*\]\()([^)\s]+)((?:\s+"[^"]*")?\))"#).unwrap());
static FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)```.*?```").unwrap());
static SCHEME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z][a-zA-Z0-9+.-]*:").unwrap());

/// Mapping from a Product Factory stack identifier to `Mat-Agh/knowledge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackMapping {
    pub stack: &'static str,
    pub overlay: Option<&'static str>,
    pub primary: &'static [&'static str],
    pub shared: &'static [&'static str],
    pub summary: &'static str,
}

const STACK_MAPPINGS: &[StackMapping] = &[
    StackMapping {
        stack: "product",
        overlay: Some("product-docs"),
        primary: &["stacks/product", "stacks/business", "stacks/design"],
        shared: &["shared/principles", "shared/cicd", "stacks/ai"],
        summary: "Product management, three-horizon specs, PRDs, and delivery lifecycle",
    },
    StackMapping {
        stack: "product-docs",
        overlay: Some("product-docs"),
        primary: &["stacks/product", "stacks/business", "stacks/design"],
        shared: &["shared/principles", "shared/cicd", "stacks/ai"],
        summary: "Product specification repository mapped to product, business, and design knowledge",
    },
    StackMapping {
        stack: "business",
        overlay: None,
        primary: &["stacks/business"],
        shared: &["shared/principles", "stacks/product"],
        summary: "Commercial models, licensing, packages, and business decisions",
    },
    StackMapping {
        stack: "design",
        overlay: None,
        primary: &["stacks/design"],
        shared: &["shared/principles", "stacks/product"],
        summary: "Design tokens, component specs, screen blueprints, and UX flows",
    },
    StackMapping {
        stack: "test",
        overlay: None,
        primary: &["stacks/test"],
        shared: &["shared/principles", "shared/security"],
        summary: "Test strategy, scenario matrices, acceptance gates, and QA evidence",
    },
    StackMapping {
        stack: "kotlin",
        overlay: None,
        primary: &["stacks/kotlin"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
            "stacks/rust",
        ],
        summary: "Core Kotlin language, Gradle builds, and shared JVM standards",
    },
    StackMapping {
        stack: "kmp-android-client",
        overlay: Some("kmp-android-client"),
        primary: &["stacks/kotlin/client", "stacks/kotlin"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
            "stacks/rust",
        ],
        summary: "Kotlin Multiplatform (Android/iOS/Compose MVI) client architecture",
    },
    StackMapping {
        stack: "spring-kotlin-service",
        overlay: Some("spring-kotlin-service"),
        primary: &["stacks/kotlin/backend/spring", "stacks/kotlin"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
            "stacks/rust",
        ],
        summary: "Spring Boot Kotlin microservices, persistence, outbox/inbox, and security",
    },
    StackMapping {
        stack: "php",
        overlay: None,
        primary: &["stacks/php"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
        ],
        summary: "PHP services and package conventions",
    },
    StackMapping {
        stack: "javascript",
        overlay: None,
        primary: &["stacks/javascript"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
        ],
        summary: "JavaScript/TypeScript language rules and Node runtimes",
    },
    StackMapping {
        stack: "typescript-web",
        overlay: None,
        primary: &["stacks/javascript/web", "stacks/javascript"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
        ],
        summary: "React, Next.js static export, pnpm web clients, and UI systems",
    },
    StackMapping {
        stack: "python",
        overlay: None,
        primary: &["stacks/python"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/ai",
            "stacks/test",
        ],
        summary: "Python packaging (uv/Hatchling), FastAPI services, and pytest suites",
    },
    StackMapping {
        stack: "harness-package",
        overlay: None,
        primary: &["stacks/python", "stacks/ai"],
        shared: &[
            "shared/principles",
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/test",
        ],
        summary: "Black-box Python + AI integration harness packages",
    },
    StackMapping {
        stack: "rust",
        overlay: None,
        primary: &["stacks/rust"],
        shared: &[
            "shared/principles",
            "shared/security",
            "shared/cicd",
            "stacks/test",
            "stacks/ai",
        ],
        summary: "Rust CLIs, safety discipline, and deterministic developer tooling",
    },
    StackMapping {
        stack: "ai",
        overlay: None,
        primary: &["stacks/ai"],
        shared: &["shared/principles", "shared/security", "shared/cicd"],
        summary: "AI agentic workflows, instructions, memory, safety, skills/MCP, and harnesses",
    },
    StackMapping {
        stack: "workspace-router",
        overlay: None,
        primary: &["shared/principles", "stacks/ai"],
        shared: &[
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/rust",
        ],
        summary: "Multi-repo workspace super-repository coordinator",
    },
    StackMapping {
        stack: "generic",
        overlay: None,
        primary: &["shared/principles", "stacks/ai"],
        shared: &[
            "shared/api",
            "shared/security",
            "shared/cicd",
            "stacks/rust",
        ],
        summary: "General repository using cross-cutting engineering foundations",
    },
];

/// Return the canonical mapping for `stack`, falling back to `generic`.
pub fn stack_mapping(stack: &str) -> &'static StackMapping {
    let lower = stack.trim().to_ascii_lowercase();
    let norm = match lower.as_str() {
        "ts" | "web" | "react" | "nextjs" | "next" => "typescript-web",
        "js" | "node" | "nodejs" | "typescript" => "javascript",
        "kmp" | "android" | "kmp-client" => "kmp-android-client",
        "spring" | "spring-boot" | "jvm" => "spring-kotlin-service",
        "agentic" | "ai-agentic" => "ai",
        "product-spec" => "product-docs",
        "qa" | "testing" => "test",
        other => other,
    };
    STACK_MAPPINGS
        .iter()
        .find(|m| m.stack == norm)
        .unwrap_or(&STACK_MAPPINGS[STACK_MAPPINGS.len() - 1])
}

/// Stack names shown by `pf knowledge stacks` and used by docs-map checks.
pub fn stacks(_factory: &Path) -> Vec<String> {
    STACK_MAPPINGS.iter().map(|m| m.stack.to_string()).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRelease {
    pub repo: String,
    pub tag: String,
    pub resolved_live: bool,
}

impl KnowledgeRelease {
    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    pub fn latest_url(&self) -> String {
        format!("https://github.com/{}/releases/latest", self.repo)
    }

    pub fn tag_url(&self) -> String {
        format!("https://github.com/{}/releases/tag/{}", self.repo, self.tag)
    }

    pub fn tree_url(&self, path: &str) -> String {
        format!(
            "https://github.com/{}/tree/{}/{}",
            self.repo,
            self.tag,
            path.trim_start_matches('/')
        )
    }

    pub fn blob_url(&self, path: &str) -> String {
        format!(
            "https://github.com/{}/blob/{}/{}",
            self.repo,
            self.tag,
            path.trim_start_matches('/')
        )
    }
}

fn valid_tag(tag: &str) -> bool {
    let t = tag.trim();
    !t.is_empty()
        && t != "null"
        && t != "latest"
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-/+".contains(&b))
}

fn valid_repo_slug(repo: &str) -> bool {
    let r = repo.trim();
    if let Some((owner, name)) = r.split_once('/') {
        !owner.is_empty()
            && !name.is_empty()
            && !name.contains('/')
            && r.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
    } else {
        false
    }
}

fn query_latest_release_tag(repo: &str) -> Option<String> {
    if util::has_cmd("gh")
        && let Some(tag) = util::output(
            "gh",
            &[
                "api",
                &format!("repos/{repo}/releases/latest"),
                "--jq",
                ".tag_name",
            ],
            None,
        )
        && valid_tag(&tag)
    {
        return Some(tag.trim().to_string());
    }
    if util::has_cmd("curl") {
        if let Some(url) = util::output(
            "curl",
            &[
                "-fsSLI",
                "--max-time",
                "4",
                "-o",
                "/dev/null",
                "-w",
                "%{url_effective}",
                &format!("https://github.com/{repo}/releases/latest"),
            ],
            None,
        ) && let Some((_, tag)) = url.trim().rsplit_once("/releases/tag/")
            && valid_tag(tag)
        {
            return Some(tag.to_string());
        }
        if let Some(json_text) = util::output(
            "curl",
            &[
                "-fsSL",
                "--max-time",
                "4",
                &format!("https://api.github.com/repos/{repo}/releases/latest"),
            ],
            None,
        ) && let Ok(v) = serde_json::from_str::<serde_json::Value>(&json_text)
            && let Some(tag) = v["tag_name"].as_str()
            && valid_tag(tag)
        {
            return Some(tag.to_string());
        }
    }
    None
}

/// Resolve the target external knowledge repository and release tag.
pub fn resolve_release(root: &Path, tag_override: Option<&str>, offline: bool) -> KnowledgeRelease {
    let desc = descriptor::find(root);
    let configured_repo = desc
        .as_ref()
        .and_then(|d| d.get("knowledge.repo"))
        .filter(|s| valid_repo_slug(s))
        .map(str::to_string);
    let repo = configured_repo
        .or_else(|| {
            env::var("PRODUCT_FACTORY_KNOWLEDGE_REPO")
                .ok()
                .filter(|s| valid_repo_slug(s))
        })
        .unwrap_or_else(|| DEFAULT_KNOWLEDGE_REPO.to_string());

    if let Some(tag) = tag_override.filter(|t| valid_tag(t)) {
        return KnowledgeRelease {
            repo,
            tag: tag.trim().to_string(),
            resolved_live: false,
        };
    }
    if let Ok(env_tag) = env::var("PRODUCT_FACTORY_KNOWLEDGE_TAG")
        && valid_tag(&env_tag)
    {
        return KnowledgeRelease {
            repo,
            tag: env_tag.trim().to_string(),
            resolved_live: false,
        };
    }
    if !offline && let Some(tag) = query_latest_release_tag(&repo) {
        return KnowledgeRelease {
            repo,
            tag,
            resolved_live: true,
        };
    }
    let fallback = desc
        .as_ref()
        .and_then(|d| d.get("knowledge.release"))
        .filter(|t| valid_tag(t))
        .unwrap_or(DEFAULT_KNOWLEDGE_TAG)
        .to_string();
    KnowledgeRelease {
        repo,
        tag: fallback,
        resolved_live: false,
    }
}

#[derive(Debug, Clone)]
pub struct Target {
    pub root: PathBuf,
    pub stack: String,
    pub docs_root: String,
    pub module: String,
    pub product: String,
}

/// Resolve stack, docs root, module name, and product name from overrides,
/// `.factory/factory.yaml`, or filesystem discovery.
pub fn target(root: &Path, stack: Option<&str>, docs: Option<&str>) -> Target {
    let root = util::absolute(root);
    let dir_name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository")
        .to_string();
    let d = descriptor::find(&root);
    let matched_module = d.as_ref().and_then(|desc| {
        desc.modules.iter().find(|m| {
            m.get("path")
                .map(|p| util::normalize(&desc.root.join(p)))
                .is_some_and(|mp| mp == root)
        })
    });
    let product = d
        .as_ref()
        .and_then(|desc| desc.get("product.name"))
        .unwrap_or(&dir_name)
        .to_string();
    let module = matched_module
        .and_then(|m| m.get("name").or_else(|| m.get("area")))
        .cloned()
        .unwrap_or_else(|| dir_name.clone());
    let stack = stack
        .map(str::to_string)
        .or_else(|| matched_module.and_then(|m| m.get("stack").cloned()))
        .or_else(|| {
            d.as_ref()
                .and_then(|desc| desc.get("knowledge.stack"))
                .map(str::to_string)
        })
        .unwrap_or_else(|| discovery::infer_stack(&root).to_string());
    let docs_root = docs
        .map(str::to_string)
        .or_else(|| matched_module.and_then(|m| m.get("docs_root").cloned()))
        .or_else(|| {
            d.as_ref()
                .filter(|desc| desc.root == root)
                .and_then(|desc| desc.get("docs.root"))
                .map(str::to_string)
        })
        .unwrap_or_else(|| discovery::docs_root(&root, &stack).to_string());

    Target {
        root,
        stack,
        docs_root,
        module,
        product,
    }
}

#[derive(Debug, Default)]
pub struct Plan {
    pub missing: Vec<String>,
    pub present: Vec<String>,
    pub relocate: Vec<Relocation>,
    pub prune_legacy: Vec<String>,
    pub missing_external_links: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation {
    pub from: String,
    pub to: String,
    pub reason: &'static str,
}

#[derive(Debug, Clone, Default)]
pub struct SyncOptions {
    pub tag: Option<String>,
    pub keep_legacy: bool,
    pub dry_run: bool,
    pub offline: bool,
}

#[derive(Debug, Default)]
pub struct SyncReport {
    pub release: Option<KnowledgeRelease>,
    pub created: Vec<String>,
    pub relocated: Vec<Relocation>,
    pub pruned: Vec<String>,
    pub rewritten_files: Vec<String>,
    pub updated_entrypoints: Vec<String>,
    pub warnings: Vec<String>,
}

fn docs_rel(docs_root: &str, rel: &str) -> String {
    let trimmed_root = docs_root.trim_end_matches('/');
    if trimmed_root == "." {
        return rel.strip_prefix("docs/").unwrap_or(rel).to_string();
    }
    if rel == "docs/README.md" {
        return format!("{trimmed_root}/README.md");
    }
    if let Some(rest) = rel.strip_prefix("docs/") {
        return format!("{trimmed_root}/{rest}");
    }
    rel.to_string()
}

fn walk_dir_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == ".exclude" || name == "pack.map" {
            continue;
        }
        if path.is_dir() {
            walk_dir_files(&path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

/// Project-only scaffold entries (`dst relative to repo`, `template path in factory`).
fn scaffold_entries(factory: &Path, t: &Target) -> Result<Vec<(String, PathBuf)>, String> {
    let base_dir = factory.join(BASE);
    if !base_dir.is_dir() {
        return Err(format!(
            "Knowledge base directory not found at {}",
            base_dir.display()
        ));
    }
    let mut map: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut base_files = Vec::new();
    walk_dir_files(&base_dir, &mut base_files)?;
    for path in base_files {
        let rel = path
            .strip_prefix(&base_dir)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with("docs/knowledge/") || rel == "docs/knowledge" {
            continue;
        }
        let dst = docs_rel(&t.docs_root, &rel);
        map.insert(dst, path);
    }

    let spec = stack_mapping(&t.stack);
    if let Some(overlay) = spec.overlay {
        let stack_dir = factory.join(STACKS).join(overlay);
        if stack_dir.is_dir() {
            let mut stack_files = Vec::new();
            walk_dir_files(&stack_dir, &mut stack_files)?;
            for path in stack_files {
                let rel = path
                    .strip_prefix(&stack_dir)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel.starts_with("docs/knowledge/") || rel.starts_with("templates/") {
                    continue;
                }
                let dst = docs_rel(&t.docs_root, &rel);
                map.insert(dst, path);
            }
        }
    }
    Ok(map.into_iter().collect())
}

fn expand_placeholders(text: &str, t: &Target) -> String {
    let spec = stack_mapping(&t.stack);
    text.replace("{{PRODUCT}}", &t.product)
        .replace("{{MODULE}}", &t.module)
        .replace("{{AREA}}", &t.module)
        .replace("{{STACK}}", &t.stack)
        .replace(
            "{{STACK_PRIMARY}}",
            spec.primary.first().copied().unwrap_or("shared/principles"),
        )
        .replace("{{DATE}}", &util::today_utc())
}

/// Known generic handbook filenames migrated out of repos into `Mat-Agh/knowledge`.
fn is_generic_handbook_rel(rel_under_knowledge: &str) -> bool {
    let norm = rel_under_knowledge.replace('\\', "/");
    if matches!(
        norm.as_str(),
        "README.md"
            | "16-documentation-link-map.md"
            | "00-engineering-principles.md"
            | "01-app-architecture.md"
            | "01-architecture-and-layers.md"
            | "01-kmp-module-structure.md"
            | "01-package-structure.md"
            | "01-product-documentation.md"
            | "01-service-architecture.md"
            | "02-kotlin-language.md"
            | "02-requirements-and-delivery.md"
            | "02-typescript-language.md"
            | "03-clean-architecture-layers.md"
            | "03-presentation-mvi.md"
            | "03-repository-model.md"
            | "03-ui-design-system.md"
            | "04-api-client.md"
            | "04-data-persistence.md"
            | "04-data-realtime.md"
            | "05-kafka-outbox-inbox.md"
            | "05-library-stack.md"
            | "06-ios.md"
            | "06-security-contracts.md"
            | "06-security.md"
            | "07-android-development.md"
            | "07-testing-and-quality.md"
            | "07-testing.md"
            | "08-build-and-ci.md"
            | "08-build-and-deployment.md"
            | "10-cryptography.md"
            | "10-testing-performance-security.md"
            | "11-build-system-gradle.md"
            | "12-client-cryptography.md"
    ) {
        return true;
    }
    let Some((dir, file)) = norm.split_once('/') else {
        return false;
    };
    let leaf = file.rsplit('/').next().unwrap_or(file);
    match dir {
        "principles" => matches!(
            leaf,
            "README.md" | "documentation.md" | "engineering.md" | "evidence-and-done.md"
        ),
        "api" => matches!(
            leaf,
            "README.md" | "errors.md" | "events.md" | "http-conventions.md"
        ),
        "security" => matches!(
            leaf,
            "README.md"
                | "cryptography.md"
                | "data-classification.md"
                | "threat-modeling.md"
                | "transport-and-identity.md"
        ),
        "cicd" => matches!(
            leaf,
            "README.md"
                | "artifacts-and-supply-chain.md"
                | "deployment-and-environments.md"
                | "gitflow-and-conventions.md"
                | "merge-requests-and-approval.md"
                | "pipeline-design.md"
                | "runners.md"
        ),
        "agentic" | "ai" => matches!(
            leaf,
            "README.md"
                | "agent-instructions.md"
                | "factory-workflow.md"
                | "knowledge-and-memory.md"
                | "multi-repo-workspaces.md"
                | "safety-and-trust.md"
        ),
        "rust" => matches!(leaf, "README.md" | "cli-tooling.md"),
        "python" => matches!(leaf, "README.md" | "package.md" | "packaging-and-uv.md"),
        "product" => matches!(
            leaf,
            "README.md"
                | "documentation.md"
                | "repository-model.md"
                | "requirements-and-delivery.md"
        ),
        "kotlin" | "typescript" | "javascript" => true,
        _ => false,
    }
}

fn is_generic_product_guide(name: &str) -> bool {
    matches!(
        name,
        "01-product-documentation.md"
            | "02-requirements-and-delivery.md"
            | "03-repository-model.md"
            | "16-documentation-link-map.md"
            | "DIAGRAMS_AND_EXPORTS.md"
            | "DOCUMENT_LIFECYCLE.md"
            | "HOW_THIS_REPOSITORY_WORKS.md"
            | "MAP_MAINTENANCE.md"
            | "REPOSITORY_ARCHITECTURE.md"
            | "SPRINT_WORKFLOW.md"
            | "WORKING_WITH_AI.md"
            | "WRITING_GUIDE.md"
    )
}

fn docs_readme_path(t: &Target) -> String {
    let dr = t.docs_root.trim_end_matches('/');
    if matches!(t.stack.as_str(), "product" | "product-docs")
        && t.root.join("development/README.md").exists()
    {
        return "development/README.md".to_string();
    }
    if dr == "." {
        "README.md".to_string()
    } else {
        format!("{dr}/README.md")
    }
}

fn legacy_knowledge_actions(t: &Target) -> (Vec<Relocation>, Vec<String>) {
    let mut relocate = Vec::new();
    let mut prune = Vec::new();
    let dr = t.docs_root.trim_end_matches('/');

    let mut knowledge_dirs: Vec<(PathBuf, String)> = Vec::new();
    let code_knowledge = if dr == "." {
        ("knowledge".to_string(), "".to_string())
    } else {
        (format!("{dr}/knowledge"), format!("{dr}/"))
    };
    if t.root.join(&code_knowledge.0).is_dir() {
        knowledge_dirs.push((t.root.join(&code_knowledge.0), code_knowledge.1));
    }
    if (t.stack == "product-docs" || t.stack == "product")
        && t.root.join("development/knowledge").is_dir()
    {
        knowledge_dirs.push((
            t.root.join("development/knowledge"),
            "development/".to_string(),
        ));
    }

    for (kdir, dest_prefix) in knowledge_dirs {
        let mut files = Vec::new();
        let _ = walk_dir_files(&kdir, &mut files);
        for abs in files {
            let rel_repo = abs
                .strip_prefix(&t.root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let rel_k = abs
                .strip_prefix(&kdir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");

            if let Some(rest) = rel_k.strip_prefix("reference/") {
                relocate.push(Relocation {
                    from: rel_repo,
                    to: format!("{dest_prefix}reference/{rest}"),
                    reason: "project reference documentation",
                });
            } else if rel_k == "09-tools-scripts-and-commands.md" {
                relocate.push(Relocation {
                    from: rel_repo,
                    to: format!("{dest_prefix}reference/tools-and-commands.md"),
                    reason: "project verified tools and commands",
                });
            } else if rel_k == "15-code-samples-index.md" {
                relocate.push(Relocation {
                    from: rel_repo,
                    to: format!("{dest_prefix}reference/code-samples-index.md"),
                    reason: "project code samples index",
                });
            } else if (rel_k.starts_with("DEV_SETUP") && rel_k.ends_with(".md"))
                || rel_k == "CICD.md"
                || rel_k == "ANDROID_ACCEPTANCE_TEST.md"
            {
                relocate.push(Relocation {
                    from: rel_repo,
                    to: format!("{dest_prefix}{rel_k}"),
                    reason: "project-specific setup, CI, or QA guide",
                });
            } else if is_generic_handbook_rel(&rel_k) {
                prune.push(rel_repo);
            } else {
                relocate.push(Relocation {
                    from: rel_repo,
                    to: format!("{dest_prefix}reference/migrated/{rel_k}"),
                    reason: "custom project doc preserved during migration",
                });
            }
        }
    }

    if (t.stack == "product-docs" || t.stack == "product")
        && let Ok(entries) = fs::read_dir(t.root.join("development"))
    {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
                && is_generic_product_guide(name)
            {
                prune.push(format!("development/{name}"));
            }
        }
    }

    (relocate, prune)
}

/// Inspect a repository against its stack scaffolds and external knowledge links.
pub fn plan(factory: &Path, t: &Target) -> Result<Plan, String> {
    let entries = scaffold_entries(factory, t)?;
    let mut missing = Vec::new();
    let mut present = Vec::new();

    for (dst, _) in entries {
        let full = t.root.join(&dst);
        if full.exists() {
            present.push(dst);
        } else {
            missing.push(dst);
        }
    }

    let (relocate, prune_legacy) = legacy_knowledge_actions(t);
    let mut missing_external_links = Vec::new();
    let readme_rel = docs_readme_path(t);
    let readme_full = t.root.join(&readme_rel);
    if !readme_full.exists()
        || !fs::read_to_string(&readme_full)
            .is_ok_and(|s| s.contains(KNOWLEDGE_START) && s.contains(DEFAULT_KNOWLEDGE_REPO))
    {
        missing_external_links.push(readme_rel);
    }
    let agents_full = t.root.join("AGENTS.md");
    if agents_full.exists()
        && !fs::read_to_string(&agents_full).is_ok_and(|s| s.contains(DEFAULT_KNOWLEDGE_REPO))
    {
        missing_external_links.push("AGENTS.md".to_string());
    }

    Ok(Plan {
        missing,
        present,
        relocate,
        prune_legacy,
        missing_external_links,
    })
}

fn render_knowledge_block(t: &Target, rel: &KnowledgeRelease) -> String {
    let spec = stack_mapping(&t.stack);
    let mut out = format!(
        "{KNOWLEDGE_START}\n## Engineering knowledge (`{}`)\n\n",
        rel.repo
    );
    out.push_str(&format!(
        "Reusable engineering standards, stack handbooks, templates, and AI workflows live in [`{}`]({}) ([latest release]({}), synced `{}`).\n\n",
        rel.repo,
        rel.repo_url(),
        rel.latest_url(),
        rel.tag
    ));
    out.push_str(&format!(
        "- **Knowledge router:** [MAP.md]({}) · [Philosophy]({}) · [Contributing]({}) · [Skill guide]({})\n",
        rel.blob_url("MAP.md"),
        rel.blob_url("PHILOSOPHY.md"),
        rel.blob_url("CONTRIBUTING.md"),
        rel.blob_url("skills/HOW_TO_WRITE_SKILLS.md"),
    ));
    let primary_links: Vec<String> = spec
        .primary
        .iter()
        .map(|p| format!("[`{p}/`]({})", rel.tree_url(p)))
        .collect();
    let shared_links: Vec<String> = spec
        .shared
        .iter()
        .map(|p| format!("[`{p}/`]({})", rel.tree_url(p)))
        .collect();
    out.push_str(&format!(
        "- **Primary stack (`{}`):** {}\n",
        t.stack,
        primary_links.join(" · ")
    ));
    out.push_str(&format!(
        "- **Shared foundations:** {}\n",
        shared_links.join(" · ")
    ));
    out.push_str(&format!(
        "- **Templates & skills:** [`templates/`]({}) · [`skills/`]({})\n",
        rel.tree_url("templates"),
        rel.tree_url("skills"),
    ));
    if matches!(t.stack.as_str(), "product" | "product-docs") {
        out.push_str(&format!(
            "- **Product templates & examples:** [`stacks/product/templates/`]({})\n",
            rel.tree_url("stacks/product/templates"),
        ));
    }
    out.push_str(&format!("{KNOWLEDGE_END}\n"));
    out
}

fn upsert_marked_block(existing: &str, block: &str) -> String {
    if let (Some(start), Some(end)) = (existing.find(KNOWLEDGE_START), existing.find(KNOWLEDGE_END))
    {
        let after_end = existing[end..]
            .find('\n')
            .map_or(existing.len(), |i| end + i + 1);
        let mut updated = String::with_capacity(existing.len() + block.len());
        updated.push_str(&existing[..start]);
        updated.push_str(block);
        updated.push_str(&existing[after_end..]);
        return updated;
    }
    let sep = if existing.is_empty() || existing.ends_with("\n\n") {
        ""
    } else if existing.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    format!("{existing}{sep}{block}")
}

fn upsert_agents_knowledge_block(existing: &str, t: &Target, rel: &KnowledgeRelease) -> String {
    let spec = stack_mapping(&t.stack);
    let docs_idx = docs_readme_path(t);
    let primary_links: Vec<String> = spec
        .primary
        .iter()
        .map(|p| format!("[`{p}`]({})", rel.tree_url(p)))
        .collect();
    let block = format!(
        "{KNOWLEDGE_START}\n### Engineering knowledge\n\n- Project docs index: [`{docs_idx}`]({docs_idx})\n- Stack knowledge (`{}`): {} (from [`{}`]({}) [{tag}]({}))\n{KNOWLEDGE_END}\n",
        t.stack,
        primary_links.join(", "),
        rel.repo,
        rel.latest_url(),
        rel.tag_url(),
        tag = rel.tag,
    );
    upsert_marked_block(existing, &block)
}

fn update_descriptor_knowledge(
    yaml_path: &Path,
    t: &Target,
    rel: &KnowledgeRelease,
) -> Result<bool, String> {
    let text =
        fs::read_to_string(yaml_path).map_err(|e| format!("{}: {e}", yaml_path.display()))?;
    let spec = stack_mapping(&t.stack);
    let section = format!(
        "knowledge:\n  repo: {}\n  release: {}\n  latest_url: {}\n  stack: {}\n  stacks_paths: {}\n",
        rel.repo,
        rel.tag,
        rel.latest_url(),
        t.stack,
        spec.primary.join(", "),
    );
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::with_capacity(lines.len() + 6);
    let mut i = 0;
    let mut replaced = false;
    while i < lines.len() {
        let trimmed = lines[i].trim_end();
        if trimmed == "knowledge:" || trimmed.starts_with("knowledge:") {
            out.push(section.trim_end().to_string());
            replaced = true;
            i += 1;
            while i < lines.len() {
                let next = lines[i];
                if next.trim().is_empty() || next.starts_with(' ') || next.starts_with('\t') {
                    i += 1;
                } else {
                    break;
                }
            }
            continue;
        }
        out.push(lines[i].to_string());
        i += 1;
    }
    let mut updated = out.join("\n");
    if text.ends_with('\n') || !updated.ends_with('\n') {
        updated.push('\n');
    }
    if !replaced {
        if !updated.ends_with("\n\n") && !updated.trim().is_empty() {
            updated.push('\n');
        }
        updated.push_str(&section);
    }
    if updated != text {
        fs::write(yaml_path, updated).map_err(|e| format!("{}: {e}", yaml_path.display()))?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Update external `Mat-Agh/knowledge` links in `docs/README.md`, `AGENTS.md`, and `.factory/factory.yaml`.
pub fn sync_external_links(
    root: &Path,
    t: &Target,
    rel: &KnowledgeRelease,
    dry_run: bool,
) -> Result<Vec<String>, String> {
    let mut touched = Vec::new();
    let readme_rel = docs_readme_path(t);
    let readme_path = root.join(&readme_rel);
    if readme_path.exists() {
        let before = fs::read_to_string(&readme_path).map_err(|e| e.to_string())?;
        let block = render_knowledge_block(t, rel);
        let after = upsert_marked_block(&before, &block);
        if after != before {
            if !dry_run {
                fs::write(&readme_path, after).map_err(|e| e.to_string())?;
            }
            touched.push(readme_rel);
        }
    }
    if matches!(t.stack.as_str(), "product" | "product-docs") && root.join("README.md").exists() {
        let root_readme = root.join("README.md");
        let before = fs::read_to_string(&root_readme).map_err(|e| e.to_string())?;
        let block = render_knowledge_block(t, rel);
        let after = upsert_marked_block(&before, &block);
        if after != before {
            if !dry_run {
                fs::write(&root_readme, after).map_err(|e| e.to_string())?;
            }
            touched.push("README.md".to_string());
        }
    }
    let agents_path = root.join("AGENTS.md");
    if agents_path.exists() {
        let before = fs::read_to_string(&agents_path).map_err(|e| e.to_string())?;
        let after = upsert_agents_knowledge_block(&before, t, rel);
        if after != before {
            if !dry_run {
                fs::write(&agents_path, after).map_err(|e| e.to_string())?;
            }
            touched.push("AGENTS.md".to_string());
        }
    }
    let yaml_path = root.join(".factory/factory.yaml");
    if yaml_path.exists() && !dry_run && update_descriptor_knowledge(&yaml_path, t, rel)? {
        touched.push(".factory/factory.yaml".to_string());
    }
    Ok(touched)
}

#[derive(Debug, Default)]
pub struct InitReport {
    pub created: Vec<String>,
    pub skipped: Vec<String>,
    pub linked: Vec<String>,
}

/// Scaffold missing project-only docs and wire `Mat-Agh/knowledge` links.
pub fn init(factory: &Path, t: &Target, files_only: bool) -> Result<InitReport, String> {
    let offline = env::var("PRODUCT_FACTORY_OFFLINE").is_ok();
    init_with_options(factory, t, files_only, None, offline)
}

/// Scaffold missing project-only docs with explicit external-release resolution controls.
pub fn init_with_options(
    factory: &Path,
    t: &Target,
    files_only: bool,
    tag_override: Option<&str>,
    offline: bool,
) -> Result<InitReport, String> {
    let entries = scaffold_entries(factory, t)?;
    let mut created = Vec::new();
    let mut skipped = Vec::new();

    for (dst, src) in entries {
        let full = t.root.join(&dst);
        if full.exists() {
            skipped.push(dst);
            continue;
        }
        if !discovery::local_path(&t.root, Path::new(&dst)) {
            return Err(format!("Refusing unsafe scaffold destination: {dst}"));
        }
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let raw = fs::read_to_string(&src).map_err(|e| format!("{}: {e}", src.display()))?;
        let body = expand_placeholders(&raw, t);
        fs::write(&full, body).map_err(|e| format!("{}: {e}", full.display()))?;
        created.push(dst);
    }

    let linked = if files_only {
        vec![]
    } else {
        let rel = resolve_release(&t.root, tag_override, offline);
        sync_external_links(&t.root, t, &rel, false)?
    };

    Ok(InitReport {
        created,
        skipped,
        linked,
    })
}

fn is_git_tracked(root: &Path, rel: &str) -> bool {
    Command::new("git")
        .args(["ls-files", "--error-unmatch", rel])
        .current_dir(root)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn git_or_fs_move(root: &Path, from_rel: &str, to_rel: &str) -> Result<bool, String> {
    let from = root.join(from_rel);
    let to = root.join(to_rel);
    if !from.exists() {
        return Ok(false);
    }
    if to.exists() {
        if fs::read(&from).ok() == fs::read(&to).ok() {
            let _ = fs::remove_file(&from);
            return Ok(true);
        }
        return Ok(false);
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    if root.join(".git").exists()
        && is_git_tracked(root, from_rel)
        && util::run("git", &["mv", from_rel, to_rel], Some(root))
    {
        return Ok(true);
    }
    fs::rename(&from, &to).map_err(|e| format!("move {from_rel} -> {to_rel}: {e}"))?;
    Ok(true)
}

fn remove_empty_dirs_bottom_up(dir: &Path) {
    if !dir.is_dir() {
        return;
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                remove_empty_dirs_bottom_up(&p);
            }
        }
    }
    let is_empty = fs::read_dir(dir)
        .map(|mut it| it.next().is_none())
        .unwrap_or(false);
    if is_empty {
        let _ = fs::remove_dir(dir);
    }
}

fn relative_link(from_file: &str, to_file: &str) -> String {
    let from_dir = Path::new(from_file).parent().unwrap_or(Path::new(""));
    let from_parts: Vec<_> = from_dir.components().collect();
    let to_parts: Vec<_> = Path::new(to_file).components().collect();
    let common = from_parts
        .iter()
        .zip(&to_parts)
        .take_while(|(a, b)| a == b)
        .count();
    let mut parts = Vec::new();
    for _ in common..from_parts.len() {
        parts.push("..".to_string());
    }
    for comp in &to_parts[common..] {
        parts.push(comp.as_os_str().to_string_lossy().into_owned());
    }
    if parts.is_empty() {
        if to_file.is_empty() {
            ".".to_string()
        } else {
            Path::new(to_file)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(to_file)
                .to_string()
        }
    } else {
        parts.join("/")
    }
}

enum RepoRelResolution {
    Inside(String),
    Outside { up_from_root: usize, tail: String },
}

fn resolve_relative_path(from_dir: &str, rel_target: &str) -> RepoRelResolution {
    let mut segs: Vec<String> = from_dir
        .split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .map(str::to_string)
        .collect();
    let mut outside_up = 0usize;
    for comp in rel_target.split('/') {
        match comp {
            "" | "." => {}
            ".." => {
                if segs.pop().is_none() {
                    outside_up += 1;
                }
            }
            other => segs.push(other.to_string()),
        }
    }
    let tail = segs.join("/");
    if outside_up > 0 {
        RepoRelResolution::Outside {
            up_from_root: outside_up,
            tail,
        }
    } else {
        RepoRelResolution::Inside(tail)
    }
}

fn format_outside_link(from_file: &str, up_from_root: usize, tail: &str) -> String {
    let depth = Path::new(from_file)
        .parent()
        .map(|p| p.components().count())
        .unwrap_or(0);
    let mut parts = vec!["..".to_string(); depth + up_from_root];
    if !tail.is_empty() {
        parts.push(tail.to_string());
    }
    parts.join("/")
}

fn external_replacement_for_pruned(
    rel_repo: &str,
    t: &Target,
    release: &KnowledgeRelease,
) -> String {
    let leaf = rel_repo.rsplit('/').next().unwrap_or(rel_repo);
    let spec = stack_mapping(&t.stack);
    let primary = spec.primary.first().copied().unwrap_or("shared/principles");
    if leaf == "16-documentation-link-map.md" {
        return release.blob_url("MAP.md");
    }
    if rel_repo.contains("/principles/") || leaf == "00-engineering-principles.md" {
        return release.blob_url("shared/principles/README.md");
    }
    if rel_repo.contains("/api/") {
        return release.blob_url("shared/api/README.md");
    }
    if rel_repo.contains("/security/") || leaf.contains("security") || leaf.contains("cryptography")
    {
        return release.blob_url("shared/security/README.md");
    }
    if rel_repo.contains("/cicd/") {
        return release.blob_url("shared/cicd/README.md");
    }
    if rel_repo.contains("/agentic/") {
        return release.blob_url("stacks/ai/README.md");
    }
    if rel_repo.contains("/rust/") {
        return release.blob_url("stacks/rust/README.md");
    }
    if rel_repo.contains("/python/") {
        return release.blob_url("stacks/python/README.md");
    }
    release.tree_url(primary)
}

fn collect_repo_markdown_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if matches!(
                name,
                ".git"
                    | ".factory"
                    | "target"
                    | "node_modules"
                    | "build"
                    | ".gradle"
                    | ".venv"
                    | "venv"
            ) || (p != root && p.join(".git").exists())
            {
                continue;
            }
            collect_repo_markdown_files(root, &p, out);
        } else if p.is_file() && p.extension().is_some_and(|e| e == "md") {
            out.push(p);
        }
    }
}

fn rewrite_markdown_links(
    root: &Path,
    relocated: &BTreeMap<String, String>,
    pruned: &BTreeSet<String>,
    t: &Target,
    release: &KnowledgeRelease,
    dry_run: bool,
) -> Result<Vec<String>, String> {
    if relocated.is_empty() && pruned.is_empty() {
        return Ok(vec![]);
    }
    let orig_by_current: BTreeMap<&str, &str> = relocated
        .iter()
        .map(|(old_p, new_p)| (new_p.as_str(), old_p.as_str()))
        .collect();
    let mut md_files = Vec::new();
    collect_repo_markdown_files(root, root, &mut md_files);
    md_files.sort();
    let mut rewritten = Vec::new();
    let dr = t.docs_root.trim_end_matches('/');

    for path in md_files {
        let file_rel = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let (orig_rel, target_rel) = if dry_run {
            let target = relocated
                .get(&file_rel)
                .map(String::as_str)
                .unwrap_or(file_rel.as_str());
            (file_rel.as_str(), target)
        } else {
            let orig = orig_by_current
                .get(file_rel.as_str())
                .copied()
                .unwrap_or(file_rel.as_str());
            (orig, file_rel.as_str())
        };
        let orig_dir = Path::new(orig_rel)
            .parent()
            .unwrap_or(Path::new(""))
            .to_string_lossy()
            .replace('\\', "/");
        let file_moved = orig_rel != target_rel;

        let original = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Compute fenced code ranges so code snippets are left untouched.
        let fence_ranges: Vec<(usize, usize)> = FENCE_RE
            .find_iter(&original)
            .map(|m| (m.start(), m.end()))
            .collect();

        let mut next = String::with_capacity(original.len());
        let mut cursor = 0;
        let mut changed = false;

        for caps in LINK_RE.captures_iter(&original) {
            let full_match = caps.get(0).unwrap();
            let in_fence = fence_ranges
                .iter()
                .any(|(s, e)| full_match.start() >= *s && full_match.end() <= *e);
            if in_fence {
                continue;
            }
            let prefix = &caps[1];
            let raw_target = &caps[2];
            let suffix = &caps[3];
            if SCHEME_RE.is_match(raw_target)
                || raw_target.starts_with('#')
                || raw_target.starts_with('/')
                || raw_target.starts_with('<')
            {
                continue;
            }
            let (base_target, frag) = raw_target
                .split_once('#')
                .map_or((raw_target, ""), |(b, f)| (b, f));
            if base_target.is_empty() {
                continue;
            }
            let had_trailing_slash = base_target.ends_with('/');

            let replacement_base = match resolve_relative_path(&orig_dir, base_target) {
                RepoRelResolution::Inside(resolved_rel) => {
                    if let Some(new_rel) = relocated.get(&resolved_rel) {
                        Some(relative_link(target_rel, new_rel))
                    } else if pruned.contains(&resolved_rel) {
                        if resolved_rel == "development/knowledge/README.md"
                            && root.join("development/README.md").exists()
                        {
                            Some(relative_link(target_rel, "development/README.md"))
                        } else if resolved_rel.ends_with("/README.md")
                            && (resolved_rel.ends_with("/knowledge/README.md")
                                || resolved_rel == "development/knowledge/README.md")
                        {
                            Some(relative_link(target_rel, &docs_readme_path(t)))
                        } else {
                            Some(external_replacement_for_pruned(&resolved_rel, t, release))
                        }
                    } else if file_moved {
                        let mut rebased = relative_link(target_rel, &resolved_rel);
                        if had_trailing_slash && !rebased.ends_with('/') {
                            rebased.push('/');
                        }
                        Some(rebased)
                    } else {
                        None
                    }
                }
                RepoRelResolution::Outside { up_from_root, tail } => {
                    if file_moved {
                        let mut rebased = format_outside_link(target_rel, up_from_root, &tail);
                        if had_trailing_slash && !rebased.ends_with('/') {
                            rebased.push('/');
                        }
                        Some(rebased)
                    } else {
                        None
                    }
                }
            };

            if let Some(new_base) = replacement_base {
                let replacement = if frag.is_empty() || new_base.starts_with("https://") {
                    new_base
                } else {
                    format!("{new_base}#{frag}")
                };
                if replacement != raw_target {
                    next.push_str(&original[cursor..full_match.start()]);
                    next.push_str(prefix);
                    next.push_str(&replacement);
                    next.push_str(suffix);
                    cursor = full_match.end();
                    changed = true;
                }
            }
        }
        next.push_str(&original[cursor..]);

        // Also update inline backtick path mentions for relocated files in key entrypoints.
        let under_docs_root =
            dr != "." && !dr.is_empty() && file_rel.starts_with(&format!("{dr}/"));
        if matches!(
            file_rel.as_str(),
            "AGENTS.md" | "CLAUDE.md" | "CONTRIBUTING.md" | "CURRENT_STATE.md" | "README.md"
        ) || file_rel.starts_with("docs/")
            || file_rel.starts_with("development/")
            || under_docs_root
        {
            for (old_p, new_p) in relocated {
                let old_tick = format!("`{old_p}`");
                let new_tick = format!("`{new_p}`");
                if next.contains(&old_tick) {
                    next = next.replace(&old_tick, &new_tick);
                    changed = true;
                }
            }
        }

        if changed && next != original {
            if !dry_run {
                fs::write(&path, &next).map_err(|e| format!("{}: {e}", path.display()))?;
            }
            rewritten.push(file_rel);
        }
    }
    Ok(rewritten)
}

/// Synchronize a repository's project docs and external `Mat-Agh/knowledge` links.
pub fn sync(factory: &Path, t: &Target, opts: &SyncOptions) -> Result<SyncReport, String> {
    let release = resolve_release(&t.root, opts.tag.as_deref(), opts.offline);
    let mut report = SyncReport {
        release: Some(release.clone()),
        ..Default::default()
    };

    let dr = t.docs_root.trim_end_matches('/');
    let is_product_docs = matches!(t.stack.as_str(), "product" | "product-docs");
    let has_existing_product_docs = is_product_docs
        && (t.root.join(docs_readme_path(t)).is_file() || t.root.join("product").is_dir());

    let (relocate, prune) = legacy_knowledge_actions(t);
    let mut relocated_map = BTreeMap::new();
    let mut pruned_set = BTreeSet::new();

    // Relocate repository-specific docs BEFORE init() creates starter templates so
    // existing files like docs/knowledge/reference/README.md take precedence cleanly.
    for r in relocate {
        if opts.dry_run {
            relocated_map.insert(r.from.clone(), r.to.clone());
            report.relocated.push(r);
        } else {
            match git_or_fs_move(&t.root, &r.from, &r.to) {
                Ok(true) => {
                    relocated_map.insert(r.from.clone(), r.to.clone());
                    report.relocated.push(r);
                }
                Ok(false) => {
                    report.warnings.push(format!(
                        "kept {} because {} already exists with different content",
                        r.from, r.to
                    ));
                }
                Err(e) => report.warnings.push(e),
            }
        }
    }

    if !opts.dry_run && !has_existing_product_docs {
        let init_rep = init_with_options(factory, t, true, opts.tag.as_deref(), opts.offline)?;
        report.created = init_rep.created;
    }

    if !opts.keep_legacy {
        for p in prune {
            if opts.dry_run {
                pruned_set.insert(p.clone());
                report.pruned.push(p);
            } else {
                let full = t.root.join(&p);
                if full.is_file() {
                    fs::remove_file(&full).map_err(|e| format!("{}: {e}", full.display()))?;
                    pruned_set.insert(p.clone());
                    report.pruned.push(p);
                }
            }
        }
        if !opts.dry_run {
            if dr != "." {
                remove_empty_dirs_bottom_up(&t.root.join(dr).join("knowledge"));
            } else {
                remove_empty_dirs_bottom_up(&t.root.join("knowledge"));
            }
            remove_empty_dirs_bottom_up(&t.root.join("development/knowledge"));
        }
    }

    report.rewritten_files = rewrite_markdown_links(
        &t.root,
        &relocated_map,
        &pruned_set,
        t,
        &release,
        opts.dry_run,
    )?;
    report.updated_entrypoints = sync_external_links(&t.root, t, &release, opts.dry_run)?;

    // Existing bilingual product-docs trees maintain strict paired .fa.md indexes
    // verified by repo-specific tooling; do not inject .fa.md links into READMEs.
    if !opts.dry_run
        && !has_existing_product_docs
        && !is_product_docs
        && dr != "."
        && t.root.join(dr).is_dir()
    {
        let _ = docs_map::run(&docs_map::Options {
            root: util::git_root(&t.root),
            docs: dr.to_string(),
            fix: true,
            strict: false,
            allow: vec![],
        });
    }

    Ok(report)
}

pub fn main_stacks(_factory: &Path, json: bool) -> i32 {
    if json {
        let items: Vec<_> = STACK_MAPPINGS
            .iter()
            .map(|m| {
                serde_json::json!({
                    "stack": m.stack,
                    "primary": m.primary,
                    "shared": m.shared,
                    "summary": m.summary,
                    "latest_url": format!("https://github.com/{DEFAULT_KNOWLEDGE_REPO}/releases/latest"),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&items).unwrap_or_else(|_| "[]".to_string())
        );
        return 0;
    }
    println!("Knowledge source: https://github.com/{DEFAULT_KNOWLEDGE_REPO} (latest release)");
    println!();
    for m in STACK_MAPPINGS {
        println!(
            "{:<22} -> primary: {:<40} | shared: {}",
            m.stack,
            m.primary.join(", "),
            m.shared.join(", ")
        );
    }
    0
}

pub fn main_plan(
    factory: &Path,
    root: Option<PathBuf>,
    stack: Option<String>,
    docs: Option<String>,
    modules: bool,
    apply: bool,
    files_only: bool,
) -> i32 {
    let start = root.unwrap_or_else(|| env::current_dir().unwrap_or_default());
    let (roots, missing_checkouts) = discovery::roots(&start, modules);
    for m in &missing_checkouts {
        eprintln!(
            "missing submodule checkout (skipped): {}",
            util::rel(&start, m)
        );
    }
    for r in roots {
        let t = target(&r, stack.as_deref(), docs.as_deref());
        let label = util::rel(&start, &r);
        let spec = stack_mapping(&t.stack);
        println!(
            "== {} (stack: {}, docs_root: {}, external: {} -> {}) ==",
            label,
            t.stack,
            t.docs_root,
            DEFAULT_KNOWLEDGE_REPO,
            spec.primary.join(", ")
        );
        if apply {
            match init(factory, &t, files_only) {
                Ok(rep) => {
                    for p in &rep.created {
                        println!("  + {p}");
                    }
                    for p in &rep.linked {
                        println!("  ~ {p} (external knowledge links updated)");
                    }
                    println!(
                        "  {} created, {} external links updated, {} existing",
                        rep.created.len(),
                        rep.linked.len(),
                        rep.skipped.len()
                    );
                }
                Err(e) => {
                    eprintln!("FAIL {label}: {e}");
                    return 1;
                }
            }
        } else {
            match plan(factory, &t) {
                Ok(p) => {
                    for f in &p.missing {
                        println!("  + {f} (missing project scaffold)");
                    }
                    for r in &p.relocate {
                        println!("  > {} -> {} ({})", r.from, r.to, r.reason);
                    }
                    for g in &p.prune_legacy {
                        println!("  - {g} (legacy generic handbook -> Mat-Agh/knowledge)");
                    }
                    for e in &p.missing_external_links {
                        println!("  ~ {e} (missing/outdated Mat-Agh/knowledge link)");
                    }
                    println!(
                        "  {} present, {} missing scaffolds, {} relocations, {} legacy handbooks to prune, {} link updates",
                        p.present.len(),
                        p.missing.len(),
                        p.relocate.len(),
                        p.prune_legacy.len(),
                        p.missing_external_links.len()
                    );
                }
                Err(e) => {
                    eprintln!("FAIL {label}: {e}");
                    return 1;
                }
            }
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
pub fn main_sync(
    factory: &Path,
    root: Option<PathBuf>,
    stack: Option<String>,
    docs: Option<String>,
    modules: bool,
    tag: Option<String>,
    keep_legacy: bool,
    dry_run: bool,
    offline: bool,
) -> i32 {
    let start = root.unwrap_or_else(|| env::current_dir().unwrap_or_default());
    let (roots, missing_checkouts) = discovery::roots(&start, modules);
    for m in &missing_checkouts {
        eprintln!(
            "missing submodule checkout (skipped): {}",
            util::rel(&start, m)
        );
    }
    let opts = SyncOptions {
        tag,
        keep_legacy,
        dry_run,
        offline,
    };
    let mut exit = 0;
    for r in roots {
        let t = target(&r, stack.as_deref(), docs.as_deref());
        let label = util::rel(&start, &r);
        let spec = stack_mapping(&t.stack);
        println!(
            "== {} (stack: {}, docs_root: {}, external: {}) ==",
            label,
            t.stack,
            t.docs_root,
            spec.primary.join(", ")
        );
        match sync(factory, &t, &opts) {
            Ok(rep) => {
                if let Some(rel) = &rep.release {
                    println!(
                        "  source: {} @ {} ({})",
                        rel.repo,
                        rel.tag,
                        if rel.resolved_live {
                            "latest resolved live"
                        } else {
                            "configured/fallback"
                        }
                    );
                }
                for p in &rep.created {
                    println!("  + {p}");
                }
                for m in &rep.relocated {
                    println!("  > {} -> {}", m.from, m.to);
                }
                for p in &rep.pruned {
                    println!("  - {p}");
                }
                for f in &rep.rewritten_files {
                    println!("  ~ {f} (links updated)");
                }
                for e in &rep.updated_entrypoints {
                    println!("  * {e} (knowledge ref updated)");
                }
                for w in &rep.warnings {
                    eprintln!("  WARN: {w}");
                }
                println!(
                    "  summary{}: {} created, {} relocated, {} pruned, {} link-updated, {} entrypoint updates",
                    if dry_run { " (dry-run)" } else { "" },
                    rep.created.len(),
                    rep.relocated.len(),
                    rep.pruned.len(),
                    rep.rewritten_files.len(),
                    rep.updated_entrypoints.len()
                );
            }
            Err(e) => {
                eprintln!("FAIL {label}: {e}");
                exit = 1;
            }
        }
    }
    exit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factory_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf()
    }

    fn tmp_repo(name: &str) -> PathBuf {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let d = env::temp_dir().join(format!("pf-knowledge-{name}-{n}"));
        fs::create_dir_all(&d).unwrap();
        assert!(util::run("git", &["init", "-q"], Some(&d)));
        d
    }

    #[test]
    fn stack_mappings_cover_all_named_stacks() {
        for name in [
            "product",
            "business",
            "design",
            "test",
            "kotlin",
            "kmp-android-client",
            "spring-kotlin-service",
            "php",
            "javascript",
            "typescript-web",
            "python",
            "rust",
            "ai",
        ] {
            let m = stack_mapping(name);
            assert_eq!(m.stack, name);
            assert!(!m.primary.is_empty());
        }
        assert_eq!(stack_mapping("next").stack, "typescript-web");
        assert_eq!(stack_mapping("spring-boot").stack, "spring-kotlin-service");
    }

    #[test]
    fn init_scaffolds_project_docs_only_and_links_external_knowledge() {
        let f = factory_root();
        let d = tmp_repo("init");
        fs::write(d.join("AGENTS.md"), "# Agent instructions\n").unwrap();
        fs::write(d.join("pyproject.toml"), "[project]\nname = \"demo\"\n").unwrap();
        let t = target(&d, None, None);
        assert_eq!(t.stack, "python");

        let rep = init_with_options(&f, &t, false, Some("v1.0.0"), true).unwrap();

        assert!(d.join("CURRENT_STATE.md").is_file());
        assert!(d.join("docs/README.md").is_file());
        assert!(d.join("docs/reference/README.md").is_file());
        assert!(!d.join("docs/knowledge").exists());
        assert!(!rep.created.is_empty());

        let docs_readme = fs::read_to_string(d.join("docs/README.md")).unwrap();
        assert!(docs_readme.contains("Mat-Agh/knowledge"));
        assert!(docs_readme.contains("stacks/python"));
        assert!(docs_readme.contains("releases/latest"));

        let agents = fs::read_to_string(d.join("AGENTS.md")).unwrap();
        assert!(agents.contains("Mat-Agh/knowledge"));
        assert!(agents.contains("stacks/python"));

        fs::remove_dir_all(d).ok();
    }

    #[test]
    fn sync_preserves_project_docs_and_prunes_generic_copies() {
        let f = factory_root();
        let d = tmp_repo("sync");
        fs::write(
            d.join("Cargo.toml"),
            "[package]\nname = \"tool\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::create_dir_all(d.join("docs/knowledge/reference")).unwrap();
        fs::create_dir_all(d.join("docs/knowledge/api")).unwrap();
        fs::create_dir_all(d.join(".factory")).unwrap();
        fs::write(
            d.join(".factory/factory.yaml"),
            "factory:\n  version: 2\nproduct:\n  name: Demo\n",
        )
        .unwrap();
        fs::write(
            d.join("AGENTS.md"),
            "# Demo\nRead `docs/knowledge/09-tools-scripts-and-commands.md` and [symbols](docs/knowledge/reference/symbol-inventory.md) and [guide](docs/knowledge/00-engineering-principles.md).\n",
        )
        .unwrap();
        fs::write(
            d.join("docs/knowledge/00-engineering-principles.md"),
            "# Generic\n",
        )
        .unwrap();
        fs::write(d.join("docs/knowledge/api/events.md"), "# Generic events\n").unwrap();
        fs::write(
            d.join("docs/knowledge/09-tools-scripts-and-commands.md"),
            "# Project Tools\n`cargo test`\n",
        )
        .unwrap();
        fs::write(
            d.join("docs/knowledge/reference/symbol-inventory.md"),
            "# Custom Symbols\n",
        )
        .unwrap();
        fs::write(d.join("docs/knowledge/DEV_SETUP.md"), "# Local Dev Setup\n").unwrap();
        fs::write(d.join("docs/knowledge/CICD.md"), "# Repo CI\n").unwrap();
        fs::write(d.join("docs/knowledge/custom-note.md"), "# Keep me safe\n").unwrap();

        let rep = sync(
            &f,
            &target(&d, None, None),
            &SyncOptions {
                tag: Some("v1.0.0".to_string()),
                keep_legacy: false,
                dry_run: false,
                offline: true,
            },
        )
        .unwrap();

        assert!(!d.join("docs/knowledge").exists());
        assert!(d.join("docs/reference/symbol-inventory.md").is_file());
        assert!(d.join("docs/reference/tools-and-commands.md").is_file());
        assert!(d.join("docs/DEV_SETUP.md").is_file());
        assert!(d.join("docs/CICD.md").is_file());
        assert!(d.join("docs/reference/migrated/custom-note.md").is_file());
        assert!(!rep.pruned.is_empty());

        let agents = fs::read_to_string(d.join("AGENTS.md")).unwrap();
        assert!(agents.contains("docs/reference/tools-and-commands.md"));
        assert!(agents.contains("(docs/reference/symbol-inventory.md)"));
        assert!(agents.contains(
            "https://github.com/Mat-Agh/knowledge/blob/v1.0.0/shared/principles/README.md"
        ));
        assert!(agents.contains("stacks/rust"));

        let yaml = fs::read_to_string(d.join(".factory/factory.yaml")).unwrap();
        assert!(yaml.contains("knowledge:\n  repo: Mat-Agh/knowledge\n  release: v1.0.0"));

        // Second sync is idempotent.
        let rep2 = sync(
            &f,
            &target(&d, None, None),
            &SyncOptions {
                tag: Some("v1.0.0".to_string()),
                keep_legacy: false,
                dry_run: false,
                offline: true,
            },
        )
        .unwrap();
        assert!(rep2.created.is_empty());
        assert!(rep2.relocated.is_empty());
        assert!(rep2.pruned.is_empty());
        assert!(rep2.updated_entrypoints.is_empty());

        fs::remove_dir_all(d).ok();
    }

    #[test]
    fn sync_rebases_moved_file_links_and_preserves_reference_readme() {
        let f = factory_root();
        let d = tmp_repo("rebase-links");
        fs::write(
            d.join("build.gradle.kts"),
            "plugins { kotlin(\"jvm\") version \"2.0.0\" }\n",
        )
        .unwrap();
        fs::create_dir_all(d.join("docs/knowledge/reference")).unwrap();
        fs::create_dir_all(d.join("docs/architecture")).unwrap();
        fs::write(
            d.join("docs/architecture/BACKEND_OVERVIEW.md"),
            "# Backend\n",
        )
        .unwrap();
        fs::write(
            d.join("docs/knowledge/reference/README.md"),
            "# Custom Repo Reference\n\nKeep this custom index.\n",
        )
        .unwrap();
        fs::write(
            d.join("docs/knowledge/08-build-ci.md"),
            "# Build & CI\n\nSee [Backend](../architecture/BACKEND_OVERVIEW.md) and [L7](file:///abs/Main.kt#L7).\n",
        )
        .unwrap();
        fs::write(
            d.join("docs/knowledge/CICD.md"),
            concat!(
                "# CI/CD\n\n",
                "- [Backend](../architecture/BACKEND_OVERVIEW.md)\n",
                "- [Build](08-build-ci.md)\n",
                "- [Guide](00-engineering-principles.md)\n",
                "- [Client](../../../Daria-Connect/docs/README.md)\n",
            ),
        )
        .unwrap();
        fs::write(
            d.join("docs/knowledge/00-engineering-principles.md"),
            "# Generic\n",
        )
        .unwrap();

        let rep = sync(
            &f,
            &target(&d, Some("spring-kotlin-service"), Some("docs")),
            &SyncOptions {
                tag: Some("v1.1.0".to_string()),
                keep_legacy: false,
                dry_run: false,
                offline: true,
            },
        )
        .unwrap();

        assert!(rep.warnings.is_empty(), "warnings: {:?}", rep.warnings);
        assert!(!d.join("docs/knowledge").exists());
        let ref_readme = fs::read_to_string(d.join("docs/reference/README.md")).unwrap();
        assert!(ref_readme.contains("Custom Repo Reference"));

        let cicd = fs::read_to_string(d.join("docs/CICD.md")).unwrap();
        assert!(
            cicd.contains("(architecture/BACKEND_OVERVIEW.md)"),
            "{cicd}"
        );
        assert!(
            cicd.contains("(reference/migrated/08-build-ci.md)"),
            "{cicd}"
        );
        assert!(
            cicd.contains(
                "https://github.com/Mat-Agh/knowledge/blob/v1.1.0/shared/principles/README.md"
            ),
            "{cicd}"
        );
        assert!(
            cicd.contains("(../../Daria-Connect/docs/README.md)"),
            "{cicd}"
        );

        let build_ci =
            fs::read_to_string(d.join("docs/reference/migrated/08-build-ci.md")).unwrap();
        assert!(
            build_ci.contains("(../../architecture/BACKEND_OVERVIEW.md)"),
            "{build_ci}"
        );
        assert!(build_ci.contains("(file:///abs/Main.kt#L7)"), "{build_ci}");

        fs::remove_dir_all(d).ok();
    }

    #[test]
    fn sync_preserves_bilingual_product_docs_index_and_targets_development_readme() {
        let f = factory_root();
        let d = tmp_repo("product-docs");
        fs::create_dir_all(d.join("product")).unwrap();
        fs::create_dir_all(d.join("development/knowledge")).unwrap();
        fs::write(d.join("README.md"), "# Product Repo\n").unwrap();
        fs::write(d.join("AGENTS.md"), "# Agents\n").unwrap();
        fs::write(d.join("development/README.md"), "# Development\n").unwrap();
        fs::write(d.join("development/knowledge/CICD.md"), "# CI\n").unwrap();
        let prod_readme = "# Product\n\n- [Vision](VISION.md)\n";
        fs::write(d.join("product/README.md"), prod_readme).unwrap();
        fs::write(d.join("product/README.fa.md"), "# محصول\n").unwrap();
        fs::write(d.join("product/VISION.md"), "# Vision\n").unwrap();
        fs::write(d.join("product/VISION.fa.md"), "# چشم‌انداز\n").unwrap();

        let rep = sync(
            &f,
            &target(&d, Some("product-docs"), Some("product")),
            &SyncOptions {
                tag: Some("v1.1.0".to_string()),
                keep_legacy: false,
                dry_run: false,
                offline: true,
            },
        )
        .unwrap();

        assert!(rep.created.is_empty());
        assert!(
            !d.join("product/architecture/CONFORMANCE_LEDGER.md")
                .exists()
        );
        assert!(!d.join("product/reference").exists());
        assert_eq!(
            fs::read_to_string(d.join("product/README.md")).unwrap(),
            prod_readme
        );
        assert!(d.join("development/CICD.md").is_file());
        assert!(!d.join("development/knowledge").exists());
        let dev_readme = fs::read_to_string(d.join("development/README.md")).unwrap();
        assert!(dev_readme.contains("Mat-Agh/knowledge"));

        fs::remove_dir_all(d).ok();
    }
}
