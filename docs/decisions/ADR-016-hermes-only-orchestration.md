# ADR-016 — Hermes orchestration and native IDE workflows

**Status:** Accepted
**Last updated:** 2026-12-06
**Date:** 2026-12-06

## Context

Claude Code, Codex, Antigravity and other IDEs provide their own planning,
task management and delegation. Running a second workflow in those sessions
made ownership and project state ambiguous. Teams also differ in how they
name branches, structure their docs, and use additional Git checkouts.

## Decision

Use native instruction discovery for shared repository documentation.
Factory's coordinator, role prompts, backlog claims and evidence gates
are available through Hermes project context. A generic install leaves a
Hermes context entrypoint. Hermes can use it to create the local role
payload on first use. Existing native agents, workflows and permission
settings remain under their original owners.

Draft purpose-based branch names for new projects. Keep existing project
branch and commit conventions, documentation roots and tool-owned output
directories. Hermes defaults to isolated worktrees and supports
`vcs.checkout: in-place` when the repository requires one clean checkout.
In-place jobs reserve the checkout during active work. After a pause or
submission the operator can switch the clean checkout to its base for another job. Follow the
repository's existing quality checks and human merge policy.

## Consequences

Reinstall the project kit to apply the new host boundary. Review customized
legacy rules when the installer reports them. Existing descriptors and job
records retain their branch naming and evidence requirements. Reopen the
project in its native host after installing.

This supersedes [ADR-001](ADR-001-claude-code-primary-runtime.md) and the
automatic Factory routing in [ADR-010](ADR-010-session-behaviour-and-memory.md).
[ADR-005](ADR-005-worktree-per-job.md) remains the default checkout policy.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Architecture decisions](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
