//! `pf memory`: show a repository's Claude Code auto memory, so `/factory memory` can
//! promote durable knowledge into the repo.
//!
//! Location, per Claude Code's docs: `autoMemoryDirectory` from settings (local, then
//! project, then user; an absolute path or `~/…`), else
//! `<claude config dir>/projects/<project>/memory/`. `<project>` is the repository's
//! main checkout path with every non-alphanumeric character replaced by `-`, so all
//! worktrees of a repo share one directory.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::util;

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn expand(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => PathBuf::from(p),
    }
}

/// The repo's main checkout: the parent of the common `.git` dir when it is a normal
/// repo or a linked worktree; otherwise (submodules) the working tree's top level.
pub fn main_checkout(start: &Path) -> PathBuf {
    let s = start.to_string_lossy();
    if let Some(common) = util::output(
        "git",
        &[
            "-C",
            &s,
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ],
        None,
    ) {
        let c = PathBuf::from(common);
        if c.file_name().is_some_and(|n| n == ".git")
            && let Some(p) = c.parent()
        {
            return p.to_path_buf();
        }
    }
    util::git_root(start)
}

pub fn sanitize(p: &Path) -> String {
    p.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn setting(file: &Path) -> Option<String> {
    let v: Value = serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
    v.get("autoMemoryDirectory")?.as_str().map(str::to_string)
}

/// (directory, how it was chosen)
pub fn memory_dir(start: &Path) -> (PathBuf, String) {
    let root = main_checkout(start);
    for (file, scope) in [
        (
            root.join(".claude/settings.local.json"),
            "project-local settings",
        ),
        (root.join(".claude/settings.json"), "project settings"),
        (util::claude_home().join("settings.json"), "user settings"),
    ] {
        if let Some(d) = setting(&file) {
            return (expand(&d), format!("autoMemoryDirectory in {scope}"));
        }
    }
    let dir = util::claude_home()
        .join("projects")
        .join(sanitize(&root))
        .join("memory");
    (dir, format!("default for {}", root.display()))
}

fn frontmatter(text: &str) -> (Value, String) {
    let mut meta = serde_json::Map::new();
    let Some(rest) = text.strip_prefix("---\n") else {
        return (Value::Object(meta), text.to_string());
    };
    let Some(end) = rest.find("\n---") else {
        return (Value::Object(meta), text.to_string());
    };
    for line in rest[..end].lines() {
        let line = line.trim();
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim().trim_matches('"').replace("\\\"", "\"");
            if !v.is_empty() {
                meta.insert(k.trim().to_string(), Value::String(v.to_string()));
            }
        }
    }
    let body = rest[end + 4..].trim_start_matches(['-', '\n']).to_string();
    (Value::Object(meta), body)
}

pub fn collect(start: &Path) -> Value {
    let (dir, source) = memory_dir(start);
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "md")
                && p.file_name().is_some_and(|n| n != "MEMORY.md")
        })
        .collect();
    files.sort();
    let memories: Vec<Value> = files
        .iter()
        .map(|f| {
            let text = fs::read_to_string(f).unwrap_or_default();
            let (meta, body) = frontmatter(&text);
            let get = |k: &str| {
                meta.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            json!({
                "file": f.file_name().unwrap().to_string_lossy(),
                "name": get("name"),
                "description": get("description"),
                "type": if get("type").is_empty() { get("metadata.type") } else { get("type") },
                "modified": get("modified"),
                "body": body.trim(),
            })
        })
        .collect();
    json!({
        "dir": dir,
        "source": source,
        "exists": dir.is_dir(),
        "index": fs::read_to_string(dir.join("MEMORY.md")).unwrap_or_default(),
        "memories": memories,
    })
}

pub const ROLE_MEMORY_SECTIONS: [&str; 4] = [
    "1. Operational Gotchas & Environment Quirks",
    "2. Fragile Codebase Hotspots",
    "3. Repeated Rejection Patterns",
    "4. Staging Area for Git Docs",
];

pub fn role_memory_path(root: &Path, role: &str) -> PathBuf {
    root.join(".factory/memory").join(format!("{role}.md"))
}

pub fn scaffold_role(root: &Path, role: &str) -> Result<PathBuf, String> {
    let dir = root.join(".factory/memory");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{role}.md"));
    if !path.exists() {
        let content = format!(
            "# Role Memory: {role}\n\n## {}\n\n## {}\n\n## {}\n\n## {}\n",
            ROLE_MEMORY_SECTIONS[0],
            ROLE_MEMORY_SECTIONS[1],
            ROLE_MEMORY_SECTIONS[2],
            ROLE_MEMORY_SECTIONS[3]
        );
        fs::write(&path, content).map_err(|e| e.to_string())?;
    }
    Ok(path)
}

pub fn read_role(root: &Path, role: &str) -> Result<String, String> {
    let path = role_memory_path(root, role);
    if path.is_file() {
        fs::read_to_string(&path).map_err(|e| e.to_string())
    } else {
        Ok(String::new())
    }
}

pub fn append_role(root: &Path, role: &str, section: &str, entry: &str) -> Result<(), String> {
    let path = scaffold_role(root, role)?;
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let target_header = if section.starts_with("##") {
        section.to_string()
    } else {
        let matched = ROLE_MEMORY_SECTIONS
            .iter()
            .find(|s| s.to_lowercase().contains(&section.to_lowercase()))
            .copied()
            .unwrap_or(ROLE_MEMORY_SECTIONS[0]);
        format!("## {matched}")
    };
    let bullet = if entry.trim().starts_with('-') || entry.trim().starts_with('*') {
        entry.trim().to_string()
    } else {
        format!("- {}", entry.trim())
    };
    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let mut inserted = false;
    for i in 0..lines.len() {
        if lines[i].trim().eq_ignore_ascii_case(&target_header) {
            let mut insert_pos = i + 1;
            while insert_pos < lines.len() && !lines[insert_pos].trim().starts_with("## ") {
                insert_pos += 1;
            }
            lines.insert(insert_pos, bullet.clone());
            inserted = true;
            break;
        }
    }
    if !inserted {
        lines.push(format!("\n{target_header}\n{bullet}"));
    }
    let new_content = lines.join("\n") + "\n";
    crate::job::atomic_write(&path, &new_content)
}

#[derive(clap::Subcommand)]
pub enum MemoryCmd {
    /// Read a role's local memory file (.factory/memory/<role>.md)
    Role { role: String },
    /// Scaffold a role's local memory file if missing
    Scaffold { role: String },
    /// Append an observation or learning to a section in .factory/memory/<role>.md
    Append {
        role: String,
        #[arg(long)]
        section: String,
        #[arg(long)]
        entry: String,
    },
}

pub fn main(root: Option<PathBuf>, as_json: bool, action: Option<MemoryCmd>) -> i32 {
    let start = root.unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    if let Some(act) = action {
        match act {
            MemoryCmd::Role { role } => match read_role(&start, &role) {
                Ok(content) => {
                    if content.is_empty() {
                        println!("No memory recorded for {role}.");
                    } else {
                        print!("{content}");
                    }
                    0
                }
                Err(e) => {
                    eprintln!("Error reading memory for {role}: {e}");
                    1
                }
            },
            MemoryCmd::Scaffold { role } => match scaffold_role(&start, &role) {
                Ok(path) => {
                    println!("Scaffolded role memory: {}", path.display());
                    0
                }
                Err(e) => {
                    eprintln!("Error scaffolding memory for {role}: {e}");
                    1
                }
            },
            MemoryCmd::Append {
                role,
                section,
                entry,
            } => match append_role(&start, &role, &section, &entry) {
                Ok(()) => {
                    println!("Appended to {role} memory ({section}).");
                    0
                }
                Err(e) => {
                    eprintln!("Error appending memory for {role}: {e}");
                    1
                }
            },
        }
    } else {
        let v = collect(&start);
        if as_json {
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
            return 0;
        }
        println!(
            "Auto memory: {} ({})",
            v["dir"].as_str().unwrap_or(""),
            v["source"].as_str().unwrap_or("")
        );
        let mems = v["memories"].as_array().cloned().unwrap_or_default();
        if mems.is_empty() {
            println!("  no memories");
        }
        for m in &mems {
            println!(
                "  {:<10} {:<40} {}",
                m["type"].as_str().filter(|t| !t.is_empty()).unwrap_or("?"),
                m["file"].as_str().unwrap_or(""),
                m["description"].as_str().unwrap_or("")
            );
        }
        if !mems.is_empty() {
            println!("Promote durable knowledge into the repo with /factory memory.");
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_like_claude_code() {
        assert_eq!(
            sanitize(Path::new("/home/operator/work/example-app")),
            "-home-operator-work-example-app"
        );
        assert_eq!(
            sanitize(Path::new("/home/a/.config/x_y")),
            "-home-a--config-x-y"
        );
    }

    #[test]
    fn reads_frontmatter() {
        let (m, body) = frontmatter(
            "---\nname: x\ndescription: \"d\"\nmetadata:\n  type: feedback\n---\n\nBody line\n",
        );
        assert_eq!(m["name"], "x");
        assert_eq!(m["description"], "d");
        assert_eq!(m["type"], "feedback");
        assert_eq!(body.trim(), "Body line");
    }

    #[test]
    fn scaffolds_and_appends_role_memory() {
        let dir = std::env::temp_dir().join(format!(
            "pf-memory-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = scaffold_role(&dir, "engineer").unwrap();
        assert!(path.is_file());
        let initial = read_role(&dir, "engineer").unwrap();
        assert!(initial.contains("# Role Memory: engineer"));
        assert!(initial.contains("1. Operational Gotchas"));

        append_role(
            &dir,
            "engineer",
            "1. Operational Gotchas",
            "Port 5100 conflict with docker",
        )
        .unwrap();
        let updated = read_role(&dir, "engineer").unwrap();
        assert!(updated.contains("- Port 5100 conflict with docker"));
        let _ = fs::remove_dir_all(&dir);
    }
}
