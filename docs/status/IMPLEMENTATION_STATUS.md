# Product Factory implementation status

**Status:** Active audit record
**Last updated:** 2026-12-02
**Factory revision:** CLI 3.0.2 Product Factory v3.0.2 release (see [EVOLUTION_LOG](EVOLUTION_LOG.md))

This page is the evidence map of what exists, what has been verified, and what is
still open. Update it in the same commit as any change to a component or its
verification. "Implemented" means the code or procedure exists. "Verified" means
there is recorded evidence that it works.

## Summary

| Area | State |
|---|---|
| Rules, roles, procedure | Rust-backed dynamic state transitions verified with modular profile filtering. Dynamic degraded fallbacks, local role memory, living symbol inventory, and non-blocking QA implemented and verified |
| Mechanical enforcement | Guard hook (`pf guard`, Rust) passes 80/80 (the original 73 match the Python guard on 117 inputs); follows the project branch template and blocks hook bypasses; fails closed without `pf`. Branch protection depends on each product |
| Distribution and portability | `pf install`, `pf doctor`, `pf mirror bundle` (with restore) and `pf export` verified on scratch setups. Brownfield repo ingestion (`pf scan` / `pf bootstrap`) implemented |
| Documentation | All docs under `docs/`, one connected tree. Link map at `docs/development/16-documentation-link-map.md` guides agent navigation. `pf docs-map --strict` and `pf diagrams check` pass |
| Tooling | One Rust CLI (`pf`); no Python, bash scripts or external routers. 40 tests (33 unit + 7 job integration tests), Clippy clean |
| **Phase 1 exit (roadmap)** | **Open.** Codex reached a verified local gate after terminal-assisted Git preparation. Claude Code delivery and hosted PR acceptance remain open |

## Components

| Component | Implemented | Verified | Evidence | Remaining |
|---|---|---|---|---|
| [COMP-001](../components/COMP-001-coordinator-skill.md) Coordinator skill | yes | mechanical paths | Dynamic lane derivation respecting `profiles.enabled`, degraded fallbacks, token-efficient lanes, and non-blocking QA | Run native Claude Code and Codex roles against v2 criteria |
| [COMP-002](../components/COMP-002-agent-protocol.md) Agent protocol | yes | partially | Local role memory (`.factory/memory/<role>.md`), link-map navigation, living symbol inventory upkeep | Observe agents in a live lane |
| [COMP-003](../components/COMP-003-role-agents.md) Role agents | yes | partially | Banned Opus and Fable; Sonnet, Haiku, and DeepSeek used; tester refactored to test scenario & script authoring | Observe each role in the pilot |
| [COMP-004](../components/COMP-004-guard-hook.md) Guard hook | yes (Rust) | unit + differential | `cargo test`: 73 policy cases; identical decisions and messages to the Python guard on 117 inputs; tested with and without `pf` on PATH | Observe it blocking inside a live Claude Code session |
| [COMP-005](../components/COMP-005-project-descriptor.md) Descriptor | yes (schema v2) | unit | Parsed by `cli/src/descriptor.rs` with `profiles.enabled` evaluation | `/factory init` on a real repo |
| [COMP-006](../components/COMP-006-backlog-and-dashboard.md) Backlog and dashboard | yes | yes (local) | Standard 6 Kanban columns, Markdown status sections (`## Ready`, `## In Progress`, `## Done`), loopback dashboard with HEAD, OPTIONS, and CORS support | Observe live model-driven jobs |
| [COMP-007](../components/COMP-007-installer.md) Installer | yes (Rust) | yes | `--profile` flag support, `.factory/memory/` gitignored, direct model configuration without external proxies, Cursor `/factory` skill and `.cursor/rules/product-factory.mdc` install + user skill link | Review Client and Front-End chapter conflicts |
| [COMP-008](../components/COMP-008-doctor.md) Doctor | yes (Rust) | yes | Machine, Factory and project checks healthy with CLI 2.0.0 | Run in updated projects |
| [COMP-009](../components/COMP-009-backup-tools.md) Mirror and export | yes (Rust) | yes (local) | Bundle written, verified and cloned back; export against a scratch config | Add the first second-host mirror |
| [COMP-010](../components/COMP-010-operator-profile.md) Operator profile | yes | n/a | Distilled from Hermes `USER.md`/`SOUL.md` | Keep current |
| [COMP-011](../components/COMP-011-adapters.md) Adapters | Codex, Antigravity, Cursor kits and manual adapters | partially | Direct provider execution (Anthropic, DeepSeek, local endpoints) without Honcho, Multica, or 9Router; Cursor `/factory` skill + rule + agents generated | Add DeepSeek credit and repeat live probes |
| [COMP-012](../components/COMP-012-docs-gate.md) Docs map | yes | yes | `pf docs-map --fix --strict` on this repo: every folder has a README, every doc reachable from `docs/README.md` | Run on a real product |
| [COMP-014](../components/COMP-014-diagrams.md) Diagrams | yes | yes | Inline Mermaid blocks lint clean and parse with Mermaid CLI 11 | Confirm live rendering |
| [COMP-015](../components/COMP-015-pf-cli.md) `pf` CLI | yes | yes | CLI 2.0.0 with dynamic stage engine, brownfield scanner (`pf scan`), role memory CLI, and router-free provider execution; 42 Rust tests pass | Live end-to-end job |
| [COMP-016](../components/COMP-016-session-integration.md) Session integration and memory | yes | partially | Local file role memory (`.factory/memory/<role>.md`) and auto-memory inspection | Observe a live Claude session routing through `/factory` |
| [COMP-017](../components/COMP-017-adoption.md) Adoption | yes | partially | Brownfield repo ingestion (`pf scan` / `pf bootstrap`) and read-only audit | Run live delivery |
| [COMP-018](../components/COMP-018-knowledge-structure.md) Knowledge structure | yes | yes (unit + sync tests) | External `Mat-Agh/knowledge` mapping for all 10 named stacks, `pf knowledge sync` relocation/pruning/link-rewriting, and `docs/reference/` living inventory | Run live migration across existing project workspaces |
| [COMP-013](../components/COMP-013-constitution.md) Constitution | v2.0 | n/a | Active — v2.0 modular roles, token-efficient lanes, local file memory, non-blocking QA | Revisit after pilot retro |

## Knowledge capture evidence (2026-11-10)

- New jobs on the updated kit checked dependency changes against committed
  documentation. A missing page or reviewer check stopped advancement, and a
  job started on the older kit could still advance.
- Detection of new practices outside the committed signals remains an agent
  and reviewer judgment. Shared pack promotion remains a separate docs job.

## Live runtime evidence (2026-11-10)

- Codex's configured default was unavailable to the signed-in account. An
  account-listed model started the coordinator. Its restricted session
  paused a fixture job when Git denied creation of its branch ref.
- After the fixture worktree was prepared from the terminal, Codex resumed the
  recorded job and ran the installed code reviewer. The reviewer found a
  missing date in the development log, wrote `VERDICT: CHANGES`, and the
  coordinator advanced the job to build round 2. After the fixture correction,
  a second native review passed and the job reached the gate. The live test
  timed out during tech-lead validation. A new Codex session resumed the gate,
  wrote a real `READY` verdict and recorded the local delivery. The Codex
  fixture used terminal-assisted Git preparation and commits.
- Claude Code registered the skill and all ten project roles, then declined
  model use on the logged-in subscription. Live Claude delivery and hosted
  PR delivery still need acceptance evidence.

## Open operator actions

| Action | Why | How |
|---|---|---|
| Add a second remote and an offline bundle | The account-loss guarantee needs a copy outside GitHub | [guide/05](../guide/05-portability-and-recovery.md) |
| Run live Claude Code delivery and a hosted PR check | The signed-in Claude subscription declined model use on retry. Hosted PR delivery needs an approved test repository | [development/04](../development/04-testing-and-verification.md#3-end-to-end-pilot) |
| Decide on repo visibility | It was created private by default | GitHub settings |
| Enable branch protection on product repos | The guard is only a second line | [guide/04](../guide/04-add-a-project.md) |

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Status](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
