# COMP-007 — Installer

**Status:** Active
**Last updated:** 2026-12-06

`pf install project <repo>` adds shared documentation entrypoints, drafts the
descriptor if needed, prepares documentation and code navigation, and
installs the local dashboard. It preserves the descriptor, backlog, and
unmanaged host instructions. Independent modules are included by default.
Use `--root-only` for the workspace alone or
`pf install module <path> --workspace <root>` for one module.

`AGENTS.md` holds portable guidance and `CLAUDE.md` imports it. Existing
`GEMINI.md` or `.gemini/` configuration is a signal to add the Gemini import.
Claude Code's attribution setting is updated when the repository requests it
and Claude is detected, or when `--no-ai-attribution` is explicit.

Existing Hermes project context (`.hermes.md` or `HERMES.md`) enables the
role payload. Use `--hermes` to prepare it immediately. With a fresh generic
install, the Hermes-specific context file tells Hermes to load the payload
on its first delivery request using `pf install hermes <repo>`. The payload
lives in the ignored `.factory/hermes/` area and can be recreated on a clone.

Reinstalling removes recognized legacy project agents, coordinator entrypoints
and hook commands. Review warnings about customized legacy rules. Run
`pf install user` only if you want to import the Claude Code operator profile
or retire old user-level Factory symlinks. `--with-guard` is an explicit
opt-in for the user-level guard.

See the [project installation and upgrade guide](../guide/04-add-a-project.md).

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Components](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
