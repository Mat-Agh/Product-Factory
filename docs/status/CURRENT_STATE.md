# Current repository state

**Status:** Active — Product Factory v3.0.1
**Last updated:** 2026-12-02

This repository owns the Product Factory: an agentic pipeline that takes a product
idea or request through triage, product, design, planning, build, parallel
review, QA and a gate to a pull request that a human merges. It also owns the
release lane, which produces a launch kit.

In Product Factory v3.0.0, all reusable development, product, business, design,
test, and stack handbooks moved out into the central public repository
[`Mat-Agh/knowledge`](https://github.com/Mat-Agh/knowledge), while Factory-managed
repositories keep only project-specific documentation under `docs/` and
synchronize latest-release links automatically via `pf knowledge sync`:

- **Rules:** [`CONSTITUTION.md`](../governance/CONSTITUTION.md) (v2.0).
- **Product Repository Architecture & Templates:** Updated based on the latest `develop`
  branch of the product repository (`Daria-Connect-Product`). Enforces the three temporal
  horizons (`lab/` future, `planning/` next, specification folders now: `foundation/`,
  `model/`, `requirements/`, `features/`, `catalog/`, `scenarios/`, `architecture/`, `data/`),
  top-level domains (`business/`, `product/`, `design/`, `development/`, `templates/`, `tools/`),
  standard domain skeletons, and the full library of 24 document templates and reference examples.
- **First-Class Cursor Support:** Operational bringing up of Cursor with full MCP parity
  from Claude (`GitLab`, `github`, `playwright`, `serena`, `figma`, `gitkraken`, `MCP_DOCKER`),
  skills, project/role memories, and comprehensive workflow/task management rules.
- **Modular Agent Roster & Adaptive Fallbacks:** profiles are configured via
  `profiles.enabled` in `.factory/factory.yaml` and `--profile` during installation.
  Mandatory roles (`coordinator`, `engineer`) are immutable. Optional roles
  (`product-manager`, `designer`, `tech-lead`, `reviewer-*`, `tester`, `release-manager`)
  gracefully degrade to coordinator or engineer without breaking the pipeline.
- **Intelligent, Token-Efficient Lane Selection:** lanes dynamically calibrate to
  Fast/Trivial, Standard, or Deep/Cross-cutting based on complexity, surface, and
  enabled roles. Strict token-budgeting prevents redundant reasoning loops and
  prohibits circular re-summarization of artifacts.
- **Local Role Memory:** local, gitignored memory files at `.factory/memory/<role>.md`
  track operational gotchas, fragile hotspots, review rejection patterns, and promotion
  candidates. They are injected into agent execution prompts and updated post-stage.
- **Router-Free Direct Execution:** legacy dependencies on Honcho, Multica, and 9Router
  are completely purged. Providers validate direct environment credentials
  (`ANTHROPIC_API_KEY`, `DEEPSEEK_API_KEY`) and local endpoints.
- **Strict Model Constraints:** Opus and Fable are strictly banned. Claude roles run on
  `claude-sonnet` (Sonnet 3.5/3.7) or `claude-haiku` (Haiku 3.5), and open-source / API
  workers run on DeepSeek (`deepseek-chat`, `deepseek-reasoner`).
- **Living Symbol Inventory:** automated symbol documentation under
  `docs/development/reference/symbol-inventory.md` tracks signatures, parameters,
  return types, rationale, and dependency call sites.
- **Brownfield Codebase Ingestion:** `pf scan` and `pf bootstrap` analyze existing
  codebases, extract build/test/lint commands into `09-tools...`, canonical samples
  into `15-code-samples...`, and populate the living symbol inventory.
- **Turnkey Native Kanban Task Management:** `.factory/backlog.md` with serialized
  claiming (`pf job claim --backlog`) supporting Markdown status sections (`## Ready`,
  `## In Progress`, `## Done`) and a native loopback dashboard (`pf dashboard`)
  displaying the 6 standard Kanban columns (`Product`, `Plan`, `Build`, `Review & QA`,
  `Gate / PR`, `Human & Done`).
- **Refined Tester Role:** `tester` authors and validates comprehensive test scenario
  matrices and automated test scripts (`tests/`), producing a non-blocking `qa.md`.
- **The kit** installed into products: the `/factory` coordinator skill, the
  shared agent protocol, role agents, wiring for the `pf guard` hook that blocks merges,
  tags, releases, force-pushes and discarding work, a project descriptor
  template, a backlog and a local dashboard.
- **The operator profile** (`docs/operator/USER.md`), which keeps preferences out of
  vendor memory.
- **Tooling:** one Rust CLI, `pf` (`cli/`). It covers the guard hook, docs map,
  diagrams, installer, doctor, mirror and bundle backups, memory management,
  brownfield scanner, and the dashboard server. There is no Python and no
  bash script.
- **Documentation:** everything is under `docs/`, one connected tree generated
  and checked by `pf docs-map`. Link map at `docs/development/16-documentation-link-map.md`
  serves as the primary navigation index for all agents.

**Verification state:** All 42 unit and integration tests in the Rust CLI pass cleanly.
Opus/Fable bans and modular profiles are verified. Local role memory and brownfield
scanning are verified.

The repository is hosted at `Mat-Agh/product-factory` (private) with no mirror
yet. Product code, product docs, job runtime state, credentials and Claude Code
memory exports are not stored here.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Status](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
