# 08 — Run Product Factory through Hermes Agent Integration

**Status:** Active
**Last updated:** 2026-11-18

Use this guide when Hermes is the agent host for executing Product Factory roles
with direct model providers and local file-backed memory. External state daemons
and proxies are not required.

## Boundary of responsibility

Product Factory installs the project kit, project instructions, role prompts,
durable job artifacts, model-route choices and local code graph. Hermes provides
the machine-level agent execution runtime and tool loop. Product truth, task state,
review evidence, and code documentation remain strictly in the product repository.

Local operational learning is preserved in `.factory/memory/<role>.md` on the local machine
(gitignored), keeping private environment quirks out of the Git ledger.

The installer never asks for or writes an API token into the project. Its only
configuration is mapping the three capability tiers (deep reasoning, build workers,
and economy workers) to direct providers or local endpoints.

## Provider configuration

Set provider credentials in your local environment:

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
export DEEPSEEK_API_KEY="sk-..."
```

Permitted models:
- Claude: `claude-sonnet` (e.g. Sonnet 3.5/3.7), `claude-haiku` (e.g. Haiku 3.5).
- DeepSeek: `deepseek-chat`, `deepseek-reasoner` (R1).
- Local: Direct OpenAI-compatible endpoints (Ollama, vLLM).
- **Prohibited:** Under Product Factory v2 specifications, `claude-opus` and `fable` / `claude-fable` are strictly banned.

## Install and configure routes

Use the released `pf` binary and configure model routes:

```bash
pf install project /path/to/product --hermes --install-graphify --configure-models
```

Direct capability mapping in `.factory/model-routes.json`:

| Tier | Recommended Model | Capability |
|---|---|---|
| `deep` | `deepseek:deepseek-reasoner` or `anthropic:claude-sonnet-3-7-latest` | Complex reasoning, architecture, triage, security review |
| `build` | `deepseek:deepseek-chat` or `anthropic:claude-sonnet-3-5-latest` | High-throughput code generation, refactoring, test script authoring |
| `economy` | `anthropic:claude-haiku-3-5-latest` or `deepseek:deepseek-chat` | Fast checks, linting, trivial doc reviews, formatting |

In automation:

```bash
pf providers --root /path/to/product setup \
  --deep deepseek:deepseek-reasoner \
  --build deepseek:deepseek-chat \
  --economy deepseek:deepseek-chat
pf providers --root /path/to/product check
```

## Running Factory jobs from Hermes

Start Hermes rooted in your project repository:

```bash
cd /path/to/product
hermes chat
```

Hermes loads the project entrypoint from `.hermes.md` or `HERMES.md`.
On first use it can activate the coordinator through `pf install hermes <repo>`.
To run a job:

> Run a Factory job in this project for [outcome].
> Keep these constraints: [constraints]. Acceptance: [observable checks].

The coordinator triages the request, computes the adaptive role DAG based on enabled
profiles in `.factory/factory.yaml`, executes the lane, and validates artifacts via `pf job`.

To inspect progress in another terminal:

```bash
pf job status
pf dashboard                      # open http://127.0.0.1:8000/dashboard.html
```

## Role memory and operational context

Each role maintains an isolated, local file at `.factory/memory/<role>.md`:
1. Operational gotchas & environment quirks
2. Fragile codebase hotspots
3. Repeated rejection patterns seen in past reviews
4. Staging area for candidates to promote into git docs

When dispatching roles via `pf providers run <job> <role> --allow-api`, the runner
automatically injects `.factory/memory/<role>.md` into the agent's prompt.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Operator guide](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
