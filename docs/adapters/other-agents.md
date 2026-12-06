# Claude Code, Codex, Antigravity, Cursor and Gemini CLI

**Status:** Active
**Last updated:** 2026-12-06

Open the project in your IDE and use its built-in planning, tasks, agents and
review. Factory makes the repository's documentation and engineering conventions
discoverable in each host.

- Claude Code reads `CLAUDE.md`, which imports `AGENTS.md`. A multi-repo
  workspace can also expose path-scoped module instructions via `pf rules sync`.
- Codex, Antigravity and Cursor read `AGENTS.md` alongside their existing project
  instructions. Antigravity also supports its own `.agents/rules/` and
  `GEMINI.md` configuration.
- For an existing Gemini CLI setup, Factory preserves its `GEMINI.md` content and
  adds the `AGENTS.md` import if needed.

Use `pf knowledge plan --modules` for documentation coverage, `pf docs-map`
for navigation and `pf graph query` for code discovery. The native session
owns the work queue and delegates according to its own configuration.
See the [Hermes adapter](hermes.md) for Factory-coordinated delivery.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Adapters](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
