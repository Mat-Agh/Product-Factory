# COMP-005 — Project descriptor

**Status:** Implemented — schema version 2
**Last updated:** 2026-11-19
**Source:** [`kit/.factory/factory.yaml`](../../kit/.factory/factory.yaml) (template)
**Decisions:** [ADR-007](../decisions/ADR-007-truth-in-product-repo.md)

## Purpose

`.factory/factory.yaml` is the only project-specific file the factory reads
besides `AGENTS.md`. The descriptor says **where** things are and **what the
policy is**. `AGENTS.md` says **how**: commands, conventions, docs map.
Duplicating either one in the other is a defect.

## Schema (version 2)

| Key | Type | Default | Used by | Meaning |
|---|---|---|---|---|
| `factory.version` | int | 2 | coordinator | Schema version. Bump it on breaking changes |
| `factory.source` | URL | factory repo | `/factory retro` | Where improvement PRs go |
| `profiles.enabled` | list | `[coordinator, engineer, product-manager, designer, tech-lead, reviewer-code, reviewer-security, reviewer-ux, reviewer-ui, tester, release-manager]` | coordinator, `pf job` | Enabled role profiles. Coordinator and engineer are mandatory |
| `product.name`, `product.one_liner` | string | — | product-manager, release-manager | Identity |
| `product.locales` | list | `[en]` | product-manager, designer, reviewer-ux, tester, release-manager | Copy, RTL and release-note pairs |
| `product.themes` | list | `[light]` | designer, reviewer-ui | Theme pairs to check |
| `layout` | `single-repo \| multi-repo` | single-repo | coordinator, tech-lead | Module model |
| `workspace_root` | path | `.` | coordinator | Multi-repo: the folder holding module clones |
| `modules[].area` | string | `app` | triage | Matches `area::`/`repo::` labels |
| `modules[].path` | path | `.` | coordinator, `pf job` | Independent checkout or directory in the shared Git history, relative to the descriptor root |
| `modules[].owner_role` | role | engineer | tech-lead | Who implements there |
| `modules[].stack` | stack name | manifest detection | `pf knowledge`, audit, doctor | Knowledge template: spring-kotlin-service, kmp-android-client, typescript-web, product-docs, generic |
| `modules[].docs` | inline map | rebase shared paths | coordinator, roles | Optional worktree-relative overrides for `prd_dir`, `adr_dir` and `design_dir` |
| `modules[].docs_root` | path | detected layout | every agent, `pf knowledge`, `pf docs-map --docs` | Where the module keeps its docs (for example `doc` or `product`) |
| `modules[].agents_md` | path | `AGENTS.md` | every agent | The module's live instructions |
| `modules[].gates` | `see AGENTS.md` or list | see AGENTS.md | engineer, reviewer-code, tester | Quality gates |
| `modules[].tests` | `yes \| no` | yes | product-manager, engineer, tester | `no` means the module forbids unit tests, so acceptance is manual and documented |
| `modules[].vcs` | map | — | coordinator | Per-module host, remote, base branch, checkout placement and PR setting. Branch shapes follow the workspace guard policy |
| `vcs.host` | `github \| gitlab` | github | coordinator | Which CLI opens the PR or MR |
| `vcs.remote` | string | origin | coordinator | Push target |
| `vcs.base_branch` | string | main | coordinator, tech-lead | PR target. Never committed to |
| `vcs.branch_template` | string | `{kind}/{job-id}` in new drafts | coordinator, guard, rules | Job branch name. `{kind}/{job-id}` follows GitFlow-style conventions. The guard allows pushes and deletes only to this shape |
| `hermes.context` | string | unset | installer | Set `external` to keep existing Hermes context routing and omit a generated root context file |
| `vcs.checkout` | string | `worktree` | `pf job prepare` | `in-place` uses the clean owning checkout and reserves it for one job. Worktree jobs use separate directories |
| `vcs.branch_kinds` | inline map | feature→feature, bug→fix, design→feature, docs→docs, chore→chore, spike→docs, idea→docs, release→chore | coordinator, guard | `{kind}` per job type |
| `vcs.commit_convention` | `none \| conventional` | none | engineer, coordinator | Commit subject style the repo's hooks require |
| `vcs.open_pr` | bool | true | coordinator | `false` means stop at a local branch |
| `vcs.human_merge` | bool | true | — | Documentation of the constitutional rule. Not a switch |
| `vcs.attribution` | `default \| none` | default | `pf install`, coordinator, agents | `none` = no AI trailer or line in commits or PRs; `pf install` writes `"attribution": {"commit": "", "pr": "", "sessionUrl": false}` to `.claude/settings.json` |
| `docs.root` | path | detected layout | every agent, `pf docs-map` | Where all documentation lives (CONSTITUTION §1) |
| `docs.prd_dir`, `docs.adr_dir`, `docs.design_dir` | path | `docs/product`, `docs/adr`, `docs/design` | product-manager, tech-lead, designer | Where durable outputs land in the branch |
| `docs.changelog` | path | `CHANGELOG.md` | engineer, release-manager | Changelog |
| `docs.index` | path | `docs/README.md` | every agent | Link map instead of dump-reading |
| `design.source` | `repo \| figma:<key>` | repo | designer, reviewer-ui | Design source of truth |
| `design.require_source` | bool | false | designer | `true` means stop when a needed frame is missing |
| `surfaces.ui.dev_command` | string | see AGENTS.md | engineer, reviewers, tester | Must accept a port |
| `surfaces.ui.port_base` | int | 5100 | coordinator | Port scheme ([JOB_LIFECYCLE](../architecture/JOB_LIFECYCLE.md#isolation-per-job)) |
| `surfaces.ui.browser_tool` | `agent-browser \| playwright` | agent-browser | engineer, reviewers, tester | Browser CLI |
| `surfaces.api.contract` | path | none | tech-lead, reviewer-code | OpenAPI or other contract file |
| `acceptance.ledger` | path | none | tester | Where acceptance lines are recorded |
| `acceptance.gates` | list | `[]` | tester, gate | Extra product-level gates |
| `risk.escalate_paths` | globs | CI, migrations, auth, lockfiles, Docker, infra | tech-lead (gate), reviewer-security | Changes here always escalate |
| `release.drafts_dir` | path | `docs/launch` | release-manager | Announcement drafts. Never sent |
| `release.store_listing` | path | none | release-manager | Store metadata |
| `limits.max_resumes` | int | 2 | coordinator | Engineer resumes after round 1 |
| `limits.max_parallel_jobs` | int | 3 | coordinator | Concurrency cap |

## Verification

`/factory init` writes it and marks guesses with `# verify`. `pf doctor
<project>` checks that it exists and reads `vcs.base_branch` to check branch
protection. There is no schema validator yet (see
[IMPLEMENTATION_STATUS.md](../status/IMPLEMENTATION_STATUS.md)).

## Compatibility

Adding a key with a default is non-breaking. Renaming or removing a key, or
changing its meaning, is breaking: bump `factory.version`, describe the
migration in the evolution log, and update every agent that reads the key.

Native model overrides stay in the descriptor. API worker routes live in the
workspace's `.factory/model-routes.json`. Manage them with `pf providers setup`.
[Model routing](../guide/01-getting-started.md#model-routing)

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Components](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
