# Project scaffolds

**Status:** Active
**Last updated:** 2026-12-01

Repository-local project documentation scaffolds (`CURRENT_STATE.md`, `CONTRIBUTING.md`, `docs/README.md`, `architecture/`, `decisions/`, `features/`, `history/`, `reference/`, `sessions/`, `cross-project/`).

Generic engineering, stack, and process handbooks do **not** live inside target repositories anymore — they live centrally at [`Mat-Agh/knowledge`](https://github.com/Mat-Agh/knowledge) ([latest release](https://github.com/Mat-Agh/knowledge/releases/latest)) and are linked dynamically into `docs/README.md`, `AGENTS.md`, and `.factory/factory.yaml` by `pf knowledge init` / `pf knowledge sync`.

- `base/` — project scaffolds every repository receives
- `stacks/<name>/` — stack-specific project-local doc folders (for example `docs/api/`, `docs/security/`, `docs/data/`) overriding `base/`

Placeholders expanded when scaffolding missing files: `{{PRODUCT}}`, `{{MODULE}}`, `{{AREA}}`, `{{STACK}}`, `{{DATE}}`.

Scaffolds are created when missing and never overwrite existing repository content.
