# COMP-016 — Project session integration and memory

**Status:** Active
**Last updated:** 2026-12-06

`AGENTS.md` describes the owning repository, code conventions and docs.
Claude Code imports it from `CLAUDE.md`. `pf rules sync` adds documentation,
test and VCS routing for each module in Claude Code's path-scoped format.
Codex and Antigravity discover the shared instructions directly. Their own
agent and task management features remain in charge of their sessions.

Hermes reads `.hermes.md` or `HERMES.md`. Factory puts the link to the
coordinator there and stores roles under `.factory/hermes/roles/`. Job state
and evidence stay with the workspace descriptor. Roles store operational
notes in the ignored `.factory/memory/<role>.md`.

`pf memory` inventories older Claude Code auto memory for operator review.
Promote durable team knowledge to the repository through the owning project's
review process. Keep user preferences and machine-local observations private.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Components](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
