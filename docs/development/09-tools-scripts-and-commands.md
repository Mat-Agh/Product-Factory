# 09 — Tools and commands

**Status:** Active
**Last updated:** 2026-10-19

All factory tooling is one Rust binary, `pf` ([COMP-015](../components/COMP-015-pf-cli.md)).
Use it before inventing ad-hoc commands. `pf --help` and `pf <command> --help`
print usage.

## Subcommands

| Command | Purpose | Contract |
|---|---|---|
| `pf guard` | Claude Code PreToolUse hook (stdin JSON → exit 0 or 2) | [COMP-004](../components/COMP-004-guard-hook.md) |
| `pf guard --self-test` | Run the 80 policy cases | [COMP-004](../components/COMP-004-guard-hook.md) |
| `pf docs-map` | Docs tree check and live map generator | [COMP-012](../components/COMP-012-docs-gate.md) |
| `pf diagrams check \| validate` | Lint inline Mermaid blocks; parse them with the Mermaid CLI | [COMP-014](../components/COMP-014-diagrams.md) |
| `pf install project [--modules] \| user \| all` | Put the factory into a product (copy) or a user config (links) | [COMP-007](../components/COMP-007-installer.md) |
| `pf doctor [project]` | Health check; exit code = failures | [COMP-008](../components/COMP-008-doctor.md) |
| `pf mirror add \| push \| bundle` | Backup remotes and offline bundles | [COMP-009](../components/COMP-009-backup-tools.md) |
| `pf export` | Copy Claude Code memory into the repo for review | [COMP-009](../components/COMP-009-backup-tools.md) |
| `pf job` | Workspace intake, worktree preparation and persisted stage transitions | [Job lifecycle](../architecture/JOB_LIFECYCLE.md) |
| `pf dashboard` | Serve a product's `.factory/` on loopback | [COMP-006](../components/COMP-006-backlog-and-dashboard.md) |
| `pf install module` | Kit for one module repo of a multi-repo workspace | [COMP-016](../components/COMP-016-session-integration.md) |
| `pf rules sync` | Path-scoped module rules from the descriptor | [COMP-016](../components/COMP-016-session-integration.md) |
| `pf memory` | Show a repo's auto memory | [COMP-016](../components/COMP-016-session-integration.md) |
| `pf audit` | Inventory an existing project's agentic setup before adoption | [COMP-017](../components/COMP-017-adoption.md) |
| `pf knowledge stacks \| plan \| init \| sync` | Map stacks to `Mat-Agh/knowledge` latest release, scaffold project-only docs, relocate project refs, prune copied handbooks | [COMP-018](../components/COMP-018-knowledge-structure.md) |

## Samples

```bash
# Build and install pf
cargo install --path cli
cargo install --git ssh://git@github.com/Mat-Agh/product-factory.git pf

# Install the factory
pf install user                        # optional Claude Code operator documentation
pf install user --with-guard           # also guard every project on this machine
pf install hermes <checkout>           # activate only the local Hermes payload
pf install project ~/Work/MyApp
pf install all ~/Work/MyApp
pf install project ~/Work/MyWorkspace --no-ai-attribution   # draft workspace descriptor
pf install project ~/Work/MyWorkspace --modules             # after descriptor review
pf install module services/api --workspace ~/Work/MyWorkspace
pf rules sync                           # in the workspace
pf memory                               # this repo's auto memory
pf audit ~/Work/MyWorkspace/services/api   # adoption inventory (read-only)
pf audit . --modules --json             # whole workspace
pf knowledge stacks                     # list stacks mapped to Mat-Agh/knowledge
pf knowledge plan --modules             # project scaffolds, relocations, and external links per repo
pf knowledge init --root services/api   # scaffold project-only docs and external links
pf knowledge sync --modules             # sync to latest Mat-Agh/knowledge release and prune legacy generic copies
pf memory --json --root ~/Work/MyWorkspace
CLAUDE_CONFIG_DIR=/tmp/h pf install user

# Health
pf doctor
pf doctor ~/Work/MyApp

# Backups
pf mirror add gitlab git@gitlab.com:<you>/product-factory.git
pf mirror push
pf mirror bundle ~/Backups/product-factory

# Memory
pf export                               # then review .claude-export/<date>/ and delete it

# Gates (factory repo)
cd cli && cargo test --release && cargo clippy --release && cd ..
pf guard --self-test
pf docs-map --strict --allow kit/
pf docs-map --fix --strict --allow kit/
pf diagrams check
pf diagrams validate                    # after adding or editing a diagram (needs Node.js)

# Try the guard by hand
echo '{"tool_name":"Bash","tool_input":{"command":"git merge main"}}' | pf guard; echo "exit=$?"   # exit=2 with reason

# In a product
pf docs-map --fix
pf dashboard                            # http://127.0.0.1:8000/dashboard.html
pf graph watch --modules                # refresh every checkout and the combined graph after changes
head -n1 .factory/jobs/<id>/*.md .factory/jobs/<id>/round-*/*.md
git worktree list
```

## Environment variables

| Variable | Read by | Effect |
|---|---|---|
| `PRODUCT_FACTORY_HOME` | `pf install`, `doctor`, `mirror`, `export` | Factory checkout override (or pass `--factory <path>`). Project installs and knowledge can use the bundled kit |
| `CLAUDE_CONFIG_DIR` | `pf install user`, `doctor`, `export` | Claude config dir (default `~/.claude`) |
| `FACTORY_GUARD=off` | `pf guard` | Disable the guard for a human-driven session (set before starting `claude`) |
| `MMDC`, `MERMAID_CHROME` | `pf diagrams validate` | Mermaid CLI binary and Chrome binary to use |

## Cross-runtime commands

`pf install project <repo> [--root-only] [--install-graphify] [--configure-models]`
installs the runtime kits, can provision Graphify and can prompt for routing.
`pf graph refresh [--modules]`, `pf graph watch [--modules]`, `pf graph query <question>` and `pf graph view [--modules]` operate on the
checkout selected by `--root` or the current directory. The local graph view provides source previews, symbol-level directed relations, search, focus and zoom controls.
`pf providers setup`, `pf providers check` and `pf providers run <job-id> <role> --allow-api` select,
validate and dispatch the active role's route. Pass `--root` to select the
workspace. [Model routing](../guide/01-getting-started.md#model-routing)
The router route accepts private local router configuration when the launching
shell does not export `PF_ROUTER_URL` and `PF_ROUTER_API_KEY`.

Use `pf job knowledge <id>` from a Factory workspace to see committed change
signals and candidate documentation for the job. From a worktree, pass
`pf job --root <workspace> knowledge <id>`.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Factory development handbook](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
