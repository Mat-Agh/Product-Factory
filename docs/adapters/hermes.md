# Hermes adapter

**Status:** Active
**Last updated:** 2026-11-10

Open the installed checkout in Hermes. Its project context points to the Factory
coordinator in `.factory/hermes/coordinator/`. On first use, the context can
activate it with `pf install hermes <repo>`. Use `pf install project <repo> --hermes`
to prepare it before opening the checkout. The session accepts work, claims jobs and monitors their
artifacts through `pf job status` or `pf dashboard`.
[Hermes project context](https://hermes-agent.nousresearch.com/docs/user-guide/features/context-files)

A workspace with external Hermes routing can set `hermes.context: external`
as a nested descriptor setting. The installer also preserves existing
instructions that prohibit adding a root `HERMES.md`. In either case Hermes
keeps reading the workspace's normal instructions and uses the local coordinator
when its existing routing assigns a Factory delivery request.

For production installation, direct model routes and file-backed memory,
follow [guide 08](../guide/08-hermes-agent-integration.md). The Factory installer
collects non-secret route names with `--configure-models`; Hermes loads direct
credentials from the environment.

Native roles can use Hermes’s `delegate_task` with the installed role file and
Factory handoff. For cross-provider workers, configure model routes for the workspace.
`pf providers run` starts a Hermes worker with the assigned role's canonical
instructions, worktree and artifact path, injecting local role memory from
`.factory/memory/<role>.md`. Use direct provider keys (`ANTHROPIC_API_KEY`,
`DEEPSEEK_API_KEY`) or local endpoints. [Model routing](../guide/01-getting-started.md#model-routing)

Hermes loads `SOUL.md` from its own instance or profile. Factory's
project coordinator instructions and per-worker role prompts are scoped to the
checkout, so opening another project uses that project's rules.
[Hermes context files](https://hermes-agent.nousresearch.com/docs/user-guide/features/context-files)

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Adapters](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
