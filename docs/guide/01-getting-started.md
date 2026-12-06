# 01 — Getting started

**Status:** Active
**Last updated:** 2026-10-19

This page takes you from an empty machine to a first pull request opened by the
factory. Follow it top to bottom. Each step gives the command to run and what you
should see. If you see something else, go to
[troubleshooting](06-troubleshooting.md).

Time: about 30 minutes for setup, then 10–40 minutes for the first job,
depending on its size.

If you already have the matching `pf` binary, put it on `PATH` and use
`pf install project <repo>`. Follow the source-build instructions below
when building the binary or setting up the checkout-linked user profile.

## 1. What you need

| Need | Why | Check |
|---|---|---|
| Hermes with an available model (Factory jobs) | Runs the coordinator and roles | `hermes --help` |
| A GitHub (or GitLab) account | Hosts the factory repo and your product, and receives the PRs | — |
| `git` 2.40+ | Branches and worktrees | `git --version` |
| `gh` (GitHub CLI), or `glab` for GitLab | Opens PRs and reads issues | `gh --version` |
| Rust toolchain (`cargo`) 1.89+ | Builds `pf`, the factory's one tool (guard hook, docs map, installer, doctor, dashboard) | `cargo --version` |
| A C linker (`build-essential` on Ubuntu, Xcode tools on macOS) | Needed by `cargo` to build `pf` | `cc --version` |
| Node.js 18+ (only if you install Claude Code with npm, or your product is a web app) | Claude Code, dev servers | `node --version` |
| A browser-automation CLI (optional, for products with pages) | Lets the UX/UI reviewers and QA look at the running app | see step 2 |

### Install them

**Ubuntu / Debian**

```bash
sudo apt update && sudo apt install -y git gh build-essential curl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y   # Rust, via rustup
source "$HOME/.cargo/env"
```

On older releases where `apt` has no `gh` package, follow
<https://github.com/cli/cli/blob/trunk/docs/install_linux.md>.

**macOS** (with [Homebrew](https://brew.sh))

```bash
xcode-select --install          # C toolchain, once
brew install git gh rustup
rustup-init -y && source "$HOME/.cargo/env"
```

**Windows:** use WSL2 (`wsl --install` in an administrator PowerShell, then
reboot), and follow the Ubuntu steps inside WSL. The factory's CLI builds and runs there.

**Claude Code** (any OS; see <https://docs.claude.com/en/docs/claude-code/setup>
for the current method):

```bash
npm install -g @anthropic-ai/claude-code
claude          # first run opens a browser to sign in; then type /exit
```

## 2. Set up GitHub access

```bash
gh auth login        # choose GitHub.com → SSH → generate or pick a key → log in with browser
gh auth status       # expect: "Logged in to github.com account <you>"
```

Choosing SSH in `gh auth login` also uploads your SSH key, which `git clone
git@github.com:…` needs.

Optional, for products with pages: install the browser CLI named in your
product's `AGENTS.md`. The default is
[`agent-browser`](https://github.com/vercel-labs/agent-browser), installed by
following its README. Playwright works too (`npx playwright install`).

## 3. Get the factory

```bash
git clone git@github.com:Mat-Agh/product-factory.git "$HOME/Work/ProductFactory"
cd "$HOME/Work/ProductFactory"
cargo install --path cli     # builds pf and puts it in ~/.cargo/bin (about a minute the first time)
pf --version
pf install user
```

`pf install user` imports your operator documentation into Claude Code. Keep `pf` on your PATH for project documentation, health checks and Hermes jobs.

## 4. Check the machine

```bash
pf doctor
```

Every line should say `ok` or `note`. A `FAIL` line names what is missing. Fix
it and run the check again. `note` lines are suggestions, such as adding a
mirror remote.

## 5. Prepare a product repo

Use a real product, or start a tiny one for practice:

```bash
mkdir -p ~/Work/hello-factory && cd ~/Work/hello-factory
git init -b main && echo "# Hello Factory" > README.md
git add README.md && git commit -m "Initial commit"
gh repo create hello-factory --private --source . --remote origin --push
```

Install the kit into it:

```bash
pf install project ~/Work/hello-factory --install-graphify
```

The installer adds repository instructions, the draft descriptor, backlog and
dashboard. It preserves the documentation root, project rules and native IDE
workflows. It includes independent checkouts by default and supports
`--root-only`. `--install-graphify` provisions code indexing when needed.

Open the product in Claude Code, Codex or Antigravity to use that host's
workflow. Open it in Hermes for Factory orchestration. Hermes can prepare
its local coordinator on first use, or use `--hermes` to prepare it now.

## Model routing

On the first interactive Hermes-enabled install, Factory asks for a model route for each tier.
Run `pf providers setup` to revisit the choices, and `pf providers check` to
check the local prerequisites. In automation, pass `--build`, `--deep` and
`--economy` with the tiers you want to set. Each accepts `native` or
`provider:model-id`.

- `deep` covers product, design, tech lead, security and release roles.
  Routed workers request high reasoning effort.
- `build` covers engineering, QA and other review roles. Routed workers
  request medium effort.
- `economy` is optional and covers the code lens for trivial docs-only
  work with no security review. Routed workers request low effort.

Use model IDs or gateway aliases available on your account. Put credentials
in the environment of the IDE or terminal that launches `pf`.

| Route prefix | Local environment |
|---|---|
| `anthropic:` | `ANTHROPIC_API_KEY` |
| `openai-api:` | `OPENAI_API_KEY` |
| `gemini:` | `GEMINI_API_KEY` or `GOOGLE_API_KEY` |
| `router:` | `PF_ROUTER_URL` and `PF_ROUTER_API_KEY` |

For a local router, `pf` also accepts
`~/.config/product-factory/router.json` (or the same path under
`XDG_CONFIG_HOME`). It must be a regular, owner-private file (mode `0600`)
with `url` and `api_key` fields. Environment variables take precedence.
Hermes project registration can write this file from its existing private
credentials; the project checkout never stores the key.

The router endpoint can be any OpenAI-compatible gateway or local endpoint (Ollama/vLLM)
that supports tool calling. For a local endpoint,
set `PF_ROUTER_URL=http://localhost:11434/v1` or configure direct provider API keys (`ANTHROPIC_API_KEY`, `DEEPSEEK_API_KEY`).
The endpoint belongs to the machine's environment so a project
checkout cannot redirect a key. Native sign-in is handled by each host.
Project configuration stores model routes in `.factory/model-routes.json`.

For configured routes, `pf providers run <job-id> <role> --allow-api` launches
an independent Hermes worker in the job's module worktree. The coordinator
supplies `--allow-api` after the operator approves billable use. The worker
uses the installed role instructions and writes the normal stage artifact.
`pf job advance` remains the gate. Configured routes require Hermes on PATH,
and a missing dependency or credential blocks the role. `pf providers check`
checks local configuration. Model entitlement, tool support and the actual
cost depend on the provider. The worker has a turn and time limit.

## 6. Describe the product to the factory

The agents know nothing about your product beyond two files:

- **`AGENTS.md`**: how to set up, run, check and write code in this repo. Copy
  the structure of [examples/AGENTS.example.md](examples/AGENTS.example.md) and
  replace the commands with your real ones. The factory works only as well as
  this file is written.
- **`.factory/factory.yaml`**: where things are and what the policy is.
  Review the draft against the owning repositories' documentation, gates and
  Git conventions. Open Hermes and ask it to run Factory init if you want its
  setup checks. Review the changes, run `pf doctor` and commit the shared setup
  through the repository's normal review flow.

**Protect the base branch** so nothing can merge without you. On GitHub, open
Settings → Branches → Add rule for `main`, and turn on "Require a pull request
before merging". Free private repos may not offer this, in which case the guard
hook is the only mechanical protection.

## 7. Run the first job

Start small. In Hermes inside the product repo:

```
/factory Add a "Getting help" section to README.md that points to the issues page
```

You will see one line per step, for example:

```
001-readme-getting-help: triage → docs, trivial, surface none
001-readme-getting-help: build → STATUS: READY
001-readme-getting-help: round 1 — code PASS → gate
001-readme-getting-help: gate READY → PR https://github.com/<you>/hello-factory/pull/1
```

Open the PR, read the summary and evidence, and merge it yourself if you agree.

To watch jobs as they run, open a second terminal:

```bash
cd ~/Work/hello-factory && pf dashboard
```

Then open <http://127.0.0.1:8000/dashboard.html>.

## 8. Next steps

- Read [03-reading-a-job.md](03-reading-a-job.md) before your first larger job.
- Put a few requests in `.factory/backlog.md` and use `/factory next`.
- Run `/factory retro 001-readme-getting-help` to see how the factory proposes
  improvements to itself.
- Set up a mirror now, before you need one:
  [05-portability-and-recovery.md](05-portability-and-recovery.md).

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Operator guide](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
