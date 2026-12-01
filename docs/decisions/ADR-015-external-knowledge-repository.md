# ADR-015 — Central public knowledge repository and project-only repository docs

**Status:** Accepted
**Date:** 2026-12-01
**Last updated:** 2026-12-01
**Amends:** [ADR-012](ADR-012-knowledge-structure-per-stack.md), [ADR-013](ADR-013-development-knowledge-library.md)

## Context

Shipping `docs/knowledge/` inside Product Factory and copying numbered generic handbooks (`00-engineering-principles.md`, `api/`, `security/`, `cicd/`, `agentic/`, stack chapters) into every managed repository mixed reusable engineering standards with repository-specific product state. Improving a shared rule required editing Factory AND importing diffs across every project repo, while non-Factory stacks (`python`, `php`, `javascript`, `business`, `design`, `test`, `ai`) lacked an organized, public home for standards and templates.

## Decision

1. **Public central knowledge repository (`Mat-Agh/knowledge`):** All reusable engineering, product, business, design, test, Kotlin, PHP, JavaScript, Python, Rust, and AI agentic handbooks, shared foundations, templates, and skill authoring guides live in `https://github.com/Mat-Agh/knowledge` (released under `vX.Y.Z` tags, starting at `v1.0.0`).
2. **Project-only documentation inside target repositories:** Target repos keep only project-specific state (`CURRENT_STATE.md`, `CONTRIBUTING.md`, `docs/README.md`, `architecture/`, `decisions/`, `features/`, `history/`, `reference/`, `api/`, `DEV_SETUP*`, `CICD.md`). `pf install`, `pf knowledge init`, and `pf scan --generate` never create copied generic `docs/knowledge/` handbooks.
3. **Latest release resolution & stack mapping:** `pf knowledge` maps every Factory stack identifier to its exact folders inside `Mat-Agh/knowledge`, resolves the latest release tag dynamically (with `releases/latest` and pinned tag fallbacks for offline use), and maintains structured links in `docs/README.md`, `AGENTS.md`, and `.factory/factory.yaml`.
4. **Safe synchronization (`pf knowledge sync`):** Migrates existing repos cleanly by relocating project-specific docs (`reference/*`, tools, code samples, `DEV_SETUP*`, `CICD.md`, custom notes) into `docs/` / `docs/reference/`, pruning only recognized copied generic handbooks, rewriting stale internal links, and updating `docs-map`.

## Consequences

- Zero duplicated generic stack handbooks inside Product Factory or product repositories.
- Product repos focus strictly on living project truth; cross-project standards evolve in one public repository (`Mat-Agh/knowledge`) without merge-conflict churn across product branches.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Architecture decisions](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
