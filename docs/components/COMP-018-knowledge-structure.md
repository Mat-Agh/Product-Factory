# COMP-018 — External knowledge mapping and project docs structure

**Status:** Implemented — external `Mat-Agh/knowledge` mapping, scaffolding, and `pf knowledge sync`
**Last updated:** 2026-12-01
**Source:** [`cli/src/knowledge.rs`](../../cli/src/knowledge.rs), [`kit/knowledge/`](../../kit/knowledge/) (project scaffolds only), `/factory knowledge` in [`SKILL.md`](../../kit/.claude/skills/factory/SKILL.md), knowledge upkeep in [`protocol.md`](../../kit/.claude/skills/factory/protocol.md)
**Rule:** [CONSTITUTION §1](../governance/CONSTITUTION.md)
**Decisions:** [ADR-012](../decisions/ADR-012-knowledge-structure-per-stack.md), [ADR-013](../decisions/ADR-013-development-knowledge-library.md), [ADR-015](../decisions/ADR-015-external-knowledge-repository.md)

## Purpose

Every Factory-managed repository keeps **only project-specific documentation** under its own `docs/` (or configured `docs_root`): what this repository contains now (`CURRENT_STATE.md`), what happened (`history/DEVELOPMENT_LOG.md`), its architecture, decisions (`decisions/ADR-NNN-*.md`), features, API contracts, and generated living code references (`docs/reference/`).

Reusable engineering, language, framework, testing, design, business, product, and AI workflow knowledge is centralized publicly in [`Mat-Agh/knowledge`](https://github.com/Mat-Agh/knowledge) ([latest release](https://github.com/Mat-Agh/knowledge/releases/latest)) and referenced dynamically per stack rather than copied into each repo's `docs/knowledge/`.

## Stack-to-knowledge mapping

| Factory stack | Primary `Mat-Agh/knowledge` folder(s) | Shared foundations |
|---|---|---|
| `product`, `product-docs` | `stacks/product/`, `stacks/business/`, `stacks/design/` | `shared/principles/`, `shared/cicd/`, `stacks/ai/` |
| `business` | `stacks/business/` | `shared/principles/`, `stacks/product/` |
| `design` | `stacks/design/` | `shared/principles/`, `stacks/product/` |
| `test` | `stacks/test/` | `shared/principles/`, `shared/security/` |
| `kotlin` | `stacks/kotlin/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/`, `stacks/rust/` |
| `kmp-android-client` | `stacks/kotlin/client/`, `stacks/kotlin/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/`, `stacks/rust/` |
| `spring-kotlin-service` | `stacks/kotlin/backend/spring/`, `stacks/kotlin/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/`, `stacks/rust/` |
| `php` | `stacks/php/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/` |
| `javascript` | `stacks/javascript/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/` |
| `typescript-web` | `stacks/javascript/web/`, `stacks/javascript/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/` |
| `python` | `stacks/python/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/ai/`, `stacks/test/` |
| `harness-package` | `stacks/python/`, `stacks/ai/` | `shared/principles/`, `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/test/` |
| `rust` | `stacks/rust/` | `shared/principles/`, `shared/security/`, `shared/cicd/`, `stacks/test/`, `stacks/ai/` |
| `ai` | `stacks/ai/` | `shared/principles/`, `shared/security/`, `shared/cicd/` |
| `generic`, `workspace-router` | `shared/principles/`, `stacks/ai/` | `shared/api/`, `shared/security/`, `shared/cicd/`, `stacks/rust/` |

Run `pf knowledge stacks` (or `--json`) to inspect all mappings programmatically.

## Commands (`pf knowledge`)

| Command | Behavior |
|---|---|
| `pf knowledge stacks [--json]` | Print stack-to-folder mappings against `Mat-Agh/knowledge` |
| `pf knowledge plan [--modules]` | Report missing project scaffolds, missing/stale external knowledge links, project files ready to relocate out of `docs/knowledge/`, and copied generic handbooks eligible for pruning |
| `pf knowledge init [--modules] [--files-only]` | Create missing project scaffolds from `kit/knowledge/` and inject/update `<!-- product-factory-knowledge:start -->` links into `docs/README.md`, `AGENTS.md`, and `.factory/factory.yaml` |
| `pf knowledge sync [--modules] [--tag <tag>] [--dry-run] [--offline] [--keep-legacy]` | Resolve the latest `Mat-Agh/knowledge` release tag, scaffold missing project docs, relocate project-specific files (`reference/*`, `DEV_SETUP*`, `CICD.md`, `09-tools*`, `15-code-samples*`, `ANDROID_ACCEPTANCE_TEST.md`, or unknown custom docs) to `docs/` / `docs/reference/`, prune copied generic handbooks (when not `--keep-legacy`), rewrite internal Markdown links, update `.factory/factory.yaml` / `AGENTS.md` / `docs/README.md`, and run `pf docs-map --fix` |

## Local code graph & capture

Graphify indexing and `pf job knowledge <id>` continue to verify that jobs altering behavior, contracts, or dependencies update the repository's own committed project documentation (`CURRENT_STATE.md`, `history/DEVELOPMENT_LOG.md`, `docs/reference/`, `docs/api/`, `docs/decisions/`). Reusable stack-wide discoveries are noted as upstream candidates for `Mat-Agh/knowledge`.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Components](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
