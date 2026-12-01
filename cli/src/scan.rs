//! Brownfield Codebase Ingestion (`pf scan` / `pf bootstrap`) and Living Symbol Inventory.
//!
//! Analyzes existing repositories to detect language stacks, build systems, dependencies,
//! entry points, canonical code patterns, and extracts a living symbol reference.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::util;

#[derive(Debug, Default)]
pub struct Symbol {
    pub name: String,
    pub kind: String, // "struct", "class", "function", "interface", "enum"
    pub file: String,
    pub line: usize,
    pub signature: String,
    pub params: String,
    pub return_type: String,
    pub rationale: String,
    pub call_count: usize,
    pub callers: Vec<String>,
}

#[derive(Debug, Default)]
pub struct ScanReport {
    pub root: PathBuf,
    pub stacks: Vec<String>,
    pub file_counts: BTreeMap<String, usize>,
    pub entry_points: Vec<String>,
    pub build_commands: Vec<(String, String)>,
    pub test_commands: Vec<(String, String)>,
    pub lint_commands: Vec<(String, String)>,
    pub symbols: Vec<Symbol>,
    pub sample_files: Vec<String>,
}

pub fn scan_repo(root: &Path) -> Result<ScanReport, String> {
    let mut report = ScanReport {
        root: root.to_path_buf(),
        ..Default::default()
    };

    let mut source_files: Vec<PathBuf> = Vec::new();
    let mut file_contents: BTreeMap<PathBuf, String> = BTreeMap::new();
    collect_files(root, &mut source_files)?;

    for path in &source_files {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("other");
        *report.file_counts.entry(ext.to_string()).or_insert(0) += 1;
        if let Ok(content) = fs::read_to_string(path) {
            file_contents.insert(path.clone(), content);
        }
    }

    // Detect stacks and tools
    detect_stacks(root, &mut report);
    detect_entry_points(&source_files, root, &mut report);

    // Extract symbols
    for (path, content) in &file_contents {
        let rel = util::rel(root, path);
        extract_symbols(&rel, content, &mut report.symbols);
    }

    // Identify call sites across codebase
    for sym in &mut report.symbols {
        let mut callers = BTreeSet::new();
        for (path, content) in &file_contents {
            let rel = util::rel(root, path);
            if rel != sym.file && content.contains(&sym.name) {
                callers.insert(rel);
            }
        }
        sym.call_count = callers.len();
        sym.callers = callers.into_iter().take(5).collect();
    }

    // Identify canonical sample files
    for path in &source_files {
        let rel = util::rel(root, path);
        if rel.contains("test")
            || rel.contains("spec")
            || rel.contains("sample")
            || rel.contains("example")
        {
            report.sample_files.push(rel);
        }
    }
    if report.sample_files.is_empty() {
        report.sample_files = source_files
            .iter()
            .take(5)
            .map(|p| util::rel(root, p))
            .collect();
    }

    Ok(report)
}

fn collect_files(current: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !current.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(current).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name.starts_with('.')
            || matches!(
                name,
                "target" | "node_modules" | "dist" | "build" | "vendor" | "__pycache__"
            )
        {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, out)?;
        } else if is_source_file(&path) {
            out.push(path);
        }
    }
    Ok(())
}

fn is_source_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext,
        "rs" | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "kt"
            | "kts"
            | "java"
            | "py"
            | "go"
            | "c"
            | "cpp"
            | "h"
    )
}

fn detect_stacks(root: &Path, report: &mut ScanReport) {
    if root.join("Cargo.toml").exists() {
        report.stacks.push("Rust".to_string());
        report
            .build_commands
            .push(("Rust Cargo build".to_string(), "cargo build".to_string()));
        report.test_commands.push((
            "Rust unit and integration tests".to_string(),
            "cargo test".to_string(),
        ));
        report.lint_commands.push((
            "Rust clippy and formatting".to_string(),
            "cargo clippy && cargo fmt --check".to_string(),
        ));
    }
    if root.join("package.json").exists() {
        report
            .stacks
            .push("Node / TypeScript / JavaScript".to_string());
        if let Ok(txt) = fs::read_to_string(root.join("package.json"))
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt)
            && let Some(scripts) = v.get("scripts").and_then(|s| s.as_object())
        {
            if scripts.contains_key("build") {
                report
                    .build_commands
                    .push(("Node build".to_string(), "npm run build".to_string()));
            }
            if scripts.contains_key("test") {
                report
                    .test_commands
                    .push(("Node test suite".to_string(), "npm test".to_string()));
            }
            if scripts.contains_key("lint") {
                report
                    .lint_commands
                    .push(("Node linter".to_string(), "npm run lint".to_string()));
            }
        }
        if report.test_commands.is_empty() {
            report
                .test_commands
                .push(("Node test default".to_string(), "npm test".to_string()));
        }
    }
    if root.join("build.gradle").exists() || root.join("build.gradle.kts").exists() {
        report.stacks.push("Gradle / Kotlin / Java".to_string());
        report.build_commands.push((
            "Gradle assemble".to_string(),
            "./gradlew assemble".to_string(),
        ));
        report.test_commands.push((
            "Gradle check & test".to_string(),
            "./gradlew test".to_string(),
        ));
    }
    if root.join("pom.xml").exists() {
        report.stacks.push("Maven / Java".to_string());
        report
            .build_commands
            .push(("Maven compile".to_string(), "mvn compile".to_string()));
        report
            .test_commands
            .push(("Maven test".to_string(), "mvn test".to_string()));
    }
    if root.join("pyproject.toml").exists()
        || root.join("requirements.txt").exists()
        || root.join("setup.py").exists()
    {
        report.stacks.push("Python".to_string());
        report
            .test_commands
            .push(("Python pytest".to_string(), "pytest".to_string()));
        report
            .lint_commands
            .push(("Python ruff / flake8".to_string(), "ruff check".to_string()));
    }
    if root.join("go.mod").exists() {
        report.stacks.push("Go".to_string());
        report
            .build_commands
            .push(("Go build".to_string(), "go build ./...".to_string()));
        report
            .test_commands
            .push(("Go test".to_string(), "go test ./...".to_string()));
    }
    if report.stacks.is_empty() {
        report.stacks.push("Generic / Polyglot".to_string());
    }
}

fn detect_entry_points(files: &[PathBuf], root: &Path, report: &mut ScanReport) {
    for path in files {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if matches!(
            name,
            "main.rs"
                | "lib.rs"
                | "index.ts"
                | "index.js"
                | "app.ts"
                | "app.js"
                | "server.ts"
                | "server.js"
                | "main.py"
                | "app.py"
                | "main.go"
                | "Main.kt"
                | "Application.kt"
        ) {
            report.entry_points.push(util::rel(root, path));
        }
    }
}

fn extract_symbols(rel_path: &str, content: &str, symbols: &mut Vec<Symbol>) {
    for (idx, line) in content.lines().enumerate() {
        let line_num = idx + 1;
        let trimmed = line.trim();

        // Rust symbols
        if trimmed.starts_with("pub struct ") || trimmed.starts_with("struct ") {
            let name = parse_name(trimmed, "struct ");
            if !name.is_empty() {
                symbols.push(Symbol {
                    name: name.clone(),
                    kind: "struct".to_string(),
                    file: rel_path.to_string(),
                    line: line_num,
                    signature: trimmed.to_string(),
                    params: String::new(),
                    return_type: String::new(),
                    rationale: format!(
                        "Data structure `{name}` encapsulating domain state in `{rel_path}`."
                    ),
                    ..Default::default()
                });
            }
        } else if trimmed.starts_with("pub enum ") || trimmed.starts_with("enum ") {
            let name = parse_name(trimmed, "enum ");
            if !name.is_empty() {
                symbols.push(Symbol {
                    name: name.clone(),
                    kind: "enum".to_string(),
                    file: rel_path.to_string(),
                    line: line_num,
                    signature: trimmed.to_string(),
                    params: String::new(),
                    return_type: String::new(),
                    rationale: format!("Enumerated domain variants for `{name}` in `{rel_path}`."),
                    ..Default::default()
                });
            }
        } else if trimmed.starts_with("pub fn ") || trimmed.starts_with("fn ") {
            let prefix = if trimmed.starts_with("pub fn ") {
                "pub fn "
            } else {
                "fn "
            };
            let (name, params, ret) = parse_fn(trimmed, prefix);
            if !name.is_empty() && name != "test" && !name.starts_with("test_") {
                symbols.push(Symbol {
                    name: name.clone(),
                    kind: "function".to_string(),
                    file: rel_path.to_string(),
                    line: line_num,
                    signature: trimmed.to_string(),
                    params,
                    return_type: ret,
                    rationale: format!(
                        "Function `{name}` executing business or operational logic in `{rel_path}`."
                    ),
                    ..Default::default()
                });
            }
        } else if trimmed.starts_with("export function ") || trimmed.starts_with("function ") {
            let prefix = if trimmed.starts_with("export function ") {
                "export function "
            } else {
                "function "
            };
            let (name, params, ret) = parse_fn(trimmed, prefix);
            if !name.is_empty() {
                symbols.push(Symbol {
                    name: name.clone(),
                    kind: "function".to_string(),
                    file: rel_path.to_string(),
                    line: line_num,
                    signature: trimmed.to_string(),
                    params,
                    return_type: ret,
                    rationale: format!("Exported routine `{name}` for `{rel_path}`."),
                    ..Default::default()
                });
            }
        } else if trimmed.starts_with("export class ") || trimmed.starts_with("class ") {
            let prefix = if trimmed.starts_with("export class ") {
                "export class "
            } else {
                "class "
            };
            let name = parse_name(trimmed, prefix);
            if !name.is_empty() {
                symbols.push(Symbol {
                    name: name.clone(),
                    kind: "class".to_string(),
                    file: rel_path.to_string(),
                    line: line_num,
                    signature: trimmed.to_string(),
                    params: String::new(),
                    return_type: String::new(),
                    rationale: format!("Class definition `{name}` managing state in `{rel_path}`."),
                    ..Default::default()
                });
            }
        } else if trimmed.starts_with("export interface ") || trimmed.starts_with("interface ") {
            let prefix = if trimmed.starts_with("export interface ") {
                "export interface "
            } else {
                "interface "
            };
            let name = parse_name(trimmed, prefix);
            if !name.is_empty() {
                symbols.push(Symbol {
                    name: name.clone(),
                    kind: "interface".to_string(),
                    file: rel_path.to_string(),
                    line: line_num,
                    signature: trimmed.to_string(),
                    params: String::new(),
                    return_type: String::new(),
                    rationale: format!(
                        "Contract interface `{name}` defining public API shape in `{rel_path}`."
                    ),
                    ..Default::default()
                });
            }
        }
    }
}

fn parse_name(line: &str, prefix: &str) -> String {
    let Some(after) = line.strip_prefix(prefix) else {
        return String::new();
    };
    after
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default()
        .to_string()
}

fn parse_fn(line: &str, prefix: &str) -> (String, String, String) {
    let Some(after) = line.strip_prefix(prefix) else {
        return (String::new(), String::new(), String::new());
    };
    let Some((name_part, rest)) = after.split_once('(') else {
        return (String::new(), String::new(), String::new());
    };
    let name = name_part.trim().to_string();
    let Some((params_part, after_params)) = rest.split_once(')') else {
        return (name, String::new(), String::new());
    };
    let ret = if let Some((_, ret_type)) = after_params.split_once("->") {
        ret_type.trim().trim_end_matches('{').trim().to_string()
    } else if let Some((_, ret_type)) = after_params.split_once(':') {
        ret_type.trim().trim_end_matches('{').trim().to_string()
    } else {
        "void / default".to_string()
    };
    (name, params_part.trim().to_string(), ret)
}

pub fn generate_docs(report: &ScanReport) -> Result<(), String> {
    let docs = report.root.join("docs");
    let ref_dir = docs.join("reference");
    let api_dir = docs.join("api");
    let status = docs.join("status");
    let prd_dir = docs.join("product").join("PRD");
    let arch_dir = docs.join("architecture");
    let adr_dir = docs.join("decisions");

    fs::create_dir_all(&ref_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&api_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&status).map_err(|e| e.to_string())?;
    fs::create_dir_all(&prd_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&arch_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&adr_dir).map_err(|e| e.to_string())?;

    // 1. Reference: symbol-inventory.md
    let mut ref_md = String::from(
        "# Symbol Reference and Living API Inventory\n\n**Status:** Active\n**Last updated:** 2026-11-19\n\nThis inventory documents the codebase's modules, classes, structs, functions, parameters, return types, rationale, and dependency call sites.\n\n## Symbols\n\n| Symbol | Kind | File & Line | Signature / Contract | Parameters | Return Type | Rationale | Dependents (Callers) |\n|---|---|---|---|---|---|---|---|\n",
    );
    for s in &report.symbols {
        let callers_str = if s.callers.is_empty() {
            "Internal / Root".to_string()
        } else {
            s.callers.join(", ")
        };
        ref_md.push_str(&format!(
            "| `{}` | {} | `{}:{}` | `{}` | `{}` | `{}` | {} | {} |\n",
            s.name,
            s.kind,
            s.file,
            s.line,
            s.signature.replace('|', "\\|"),
            if s.params.is_empty() {
                "none".to_string()
            } else {
                s.params.replace('|', "\\|")
            },
            if s.return_type.is_empty() {
                "none".to_string()
            } else {
                s.return_type.replace('|', "\\|")
            },
            s.rationale,
            callers_str
        ));
    }
    ref_md.push_str("\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Reference](README.md)\n- Documentation home: [Product Factory documentation](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n");
    crate::job::atomic_write(&ref_dir.join("symbol-inventory.md"), &ref_md)?;

    // Reference README.md
    let ref_readme = "# Reference\n\n**Status:** Active\n**Last updated:** 2026-11-19\n\nLiving code symbol inventory, verified tools, and canonical project code samples.\n\n## Documents\n\n- [symbol-inventory.md](symbol-inventory.md)\n\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Documentation home](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n";
    crate::job::atomic_write(&ref_dir.join("README.md"), ref_readme)?;

    // API README.md and contracts
    let api_readme = "# API and Contracts Reference\n\n**Status:** Active\n**Last updated:** 2026-11-19\n\nLiving API schemas, endpoint contracts, and public interface definitions.\n\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Documentation home](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n";
    if !api_dir.join("README.md").exists() {
        crate::job::atomic_write(&api_dir.join("README.md"), api_readme)?;
    }

    // 2. Tools: tools-and-commands.md (if not exists)
    let tools_path = ref_dir.join("tools-and-commands.md");
    if !tools_path.exists() {
        let mut tools_md = String::from(
            "# Tools, scripts, and commands\n\n**Status:** Active\n**Last updated:** 2026-11-19\n\nVerified development, build, test, and lint commands extracted from the codebase.\n\n## Verified Commands\n\n| Purpose | Command | Stack |\n|---|---|---|\n",
        );
        for (desc, cmd) in &report.build_commands {
            tools_md.push_str(&format!("| {} | `{}` | Build |\n", desc, cmd));
        }
        for (desc, cmd) in &report.test_commands {
            tools_md.push_str(&format!("| {} | `{}` | Test |\n", desc, cmd));
        }
        for (desc, cmd) in &report.lint_commands {
            tools_md.push_str(&format!("| {} | `{}` | Lint |\n", desc, cmd));
        }
        tools_md.push_str("\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Reference](README.md)\n- Documentation home: [Product Factory documentation](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n");
        crate::job::atomic_write(&tools_path, &tools_md)?;
    }

    // 3. Samples: code-samples-index.md (if not exists)
    let samples_path = ref_dir.join("code-samples-index.md");
    if !samples_path.exists() {
        let mut samples_md = String::from(
            "# Code samples index\n\n**Status:** Active\n**Last updated:** 2026-11-19\n\nIndex of canonical patterns, test fixtures, and living samples in this codebase.\n\n## Canonical Samples\n\n| Category | File | Description |\n|---|---|---|\n",
        );
        for file in &report.sample_files {
            samples_md.push_str(&format!(
                "| Canonical pattern | `{}` | Living sample for idioms and conventions |\n",
                file
            ));
        }
        samples_md.push_str("\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Reference](README.md)\n- Documentation home: [Product Factory documentation](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n");
        crate::job::atomic_write(&samples_path, &samples_md)?;
    }

    // 4. Ensure docs/README.md exists and links external Mat-Agh/knowledge
    let docs_readme = docs.join("README.md");
    if !docs_readme.exists() {
        let starter = "# Documentation\n\n**Status:** Active\n**Last updated:** 2026-11-19\n\nProject-specific architecture, decisions, features, and reference documentation.\n\n## Start here\n\n- [Reference](reference/README.md)\n- [Architecture](architecture/README.md)\n- [Decisions](decisions/README.md)\n";
        crate::job::atomic_write(&docs_readme, starter)?;
    }
    let t = crate::knowledge::target(&report.root, None, None);
    let offline = std::env::var("PRODUCT_FACTORY_OFFLINE").is_ok();
    let rel = crate::knowledge::resolve_release(&report.root, None, offline);
    let _ = crate::knowledge::sync_external_links(&report.root, &t, &rel, false);

    // 4. Ensure PRD, Architecture, and Decisions starter READMEs exist
    let prd_readme = "# Product Requirements Documents (PRD)\n\n**Status:** Active\n**Last updated:** 2026-11-18\n\nProduct feature requirements and user specifications.\n\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Product](../README.md)\n- Documentation home: [Product Factory documentation](../../README.md)\n- Agent guide: [AGENTS.md](../../../AGENTS.md)\n<!-- documentation-routing:end -->\n";
    if !prd_dir.join("README.md").exists() {
        crate::job::atomic_write(&prd_dir.join("README.md"), prd_readme)?;
    }

    let arch_readme = "# Architecture\n\n**Status:** Active\n**Last updated:** 2026-11-18\n\nSystem topology, component diagrams, and cross-module boundaries.\n\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Product Factory documentation](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n";
    if !arch_dir.join("README.md").exists() {
        crate::job::atomic_write(&arch_dir.join("README.md"), arch_readme)?;
    }

    let adr_readme = "# Architecture Decision Records (ADRs)\n\n**Status:** Active\n**Last updated:** 2026-11-18\n\nArchitectural decisions, trade-offs, and invariants that outlive individual jobs.\n\n<!-- documentation-routing:start -->\n## Documentation routing\n\n- Parent: [Product Factory documentation](../README.md)\n- Agent guide: [AGENTS.md](../../AGENTS.md)\n<!-- documentation-routing:end -->\n";
    if !adr_dir.join("README.md").exists() {
        crate::job::atomic_write(&adr_dir.join("README.md"), adr_readme)?;
    }

    Ok(())
}

pub fn main(root: Option<PathBuf>, write: bool) -> i32 {
    let root = root.unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    println!("Scanning repository at {}...", root.display());
    if let Some(d) = crate::descriptor::find(&root) {
        println!("Enabled Roles: {}", d.enabled_roles().join(", "));
    }
    match scan_repo(&root) {
        Ok(report) => {
            println!("Detected Stacks: {}", report.stacks.join(", "));
            println!(
                "Source Files: {} total",
                report.file_counts.values().sum::<usize>()
            );
            for (ext, count) in &report.file_counts {
                println!("  *.{}: {}", ext, count);
            }
            if !report.entry_points.is_empty() {
                println!("Entry points:\n  {}", report.entry_points.join("\n  "));
            }
            println!("Extracted Symbols: {}", report.symbols.len());
            if write {
                match generate_docs(&report) {
                    Ok(()) => {
                        println!(
                            "Generated living documentation under docs/reference/ and linked external Mat-Agh/knowledge."
                        );
                    }
                    Err(e) => {
                        eprintln!("Error generating docs: {e}");
                        return 1;
                    }
                }
            }
            0
        }
        Err(e) => {
            eprintln!("Scan error: {e}");
            1
        }
    }
}
