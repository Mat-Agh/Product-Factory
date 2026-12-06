# COMP-011 — Adapters

**Status:** Active
**Last updated:** 2026-12-06

[Hermes](../adapters/hermes.md) loads the coordinator through its own project
context and dispatches independent workers with canonical role prompts.
The routed worker CLI uses the same prompts and verdict contract. Native
Claude Code, Codex, Antigravity, Cursor and Gemini CLI sessions load the
[project documentation](../adapters/other-agents.md) through their normal
instruction files and own their planning and execution.

See [ADR-016](../decisions/ADR-016-hermes-only-orchestration.md) for the
runtime boundary and [the Hermes integration guide](../guide/08-hermes-agent-integration.md)
for providers and local role memory.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Components](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
