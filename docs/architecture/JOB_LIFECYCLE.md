# Job lifecycle

**Status:** Active — v2.0
**Last updated:** 2026-11-19

The shared coordinator procedure is
[`SKILL.md`](../../kit/.claude/skills/factory/SKILL.md).
[`pf job`](../../cli/src/job.rs) owns job claims, dynamic lane derivation, local Git
preparation and evidence transitions.

## State machine

`job.json.stage` is the state. The coordinator invokes `pf job advance` with
the expected stage and round. The CLI reads the exact verdicts, checks the
worktree commit, filters according to `profiles.enabled`, and atomically persists
the result.

In Factory v2, stages are dynamically pruned based on `profiles.enabled` in
`.factory/factory.yaml`:
- If `product-manager` is disabled, `spec` and `discovery` are pruned; requirements fall back to `coordinator` (during triage) or `engineer`.
- If `designer` is disabled, `design` is pruned; `engineer` follows living samples in `docs/development/15-code-samples-index.md`.
- If `tech-lead` is disabled, `plan` is authored directly by `engineer`, and `coordinator` acts as gatekeeper.
- If all reviewers are disabled, `review` is skipped and `build` advances directly to gate / draft PR.
- If `tester` is disabled, `repro` and `qa` are pruned.
- When `tester` is enabled, it acts as a test scenario author and fixture maintainer; `qa.md` is non-blocking for gate clearance.

```mermaid
stateDiagram-v2
  direction TB
  [*] --> triage: claim job folder
  triage --> needs_human: blocking question or duplicate
  triage --> first: lane chosen, job branch prepared
  state "first stage of the lane" as first
  first --> discovery
  first --> repro
  first --> spec
  first --> design
  first --> plan
  first --> build
  first --> release
  discovery --> spec: READY
  spec --> design: READY, UI surface, design needed
  spec --> plan: READY
  design --> spec: design-change lane
  design --> plan: READY
  repro --> plan: REPRODUCED
  plan --> build: READY
  plan --> gate: spike, ADR only
  release --> gate: READY
  build --> review: READY, reviewers enabled
  build --> qa: READY, reviewers disabled & tester enabled
  build --> gate: READY, reviewers & tester disabled
  review --> build: CHANGES, resumes below max
  review --> qa: all PASS, tester enabled
  review --> gate: all PASS, tester disabled
  review --> needs_human: CHANGES, resumes at max
  qa --> build: FAIL, resumes below max
  qa --> gate: PASS / READY / COMPLETE / SCENARIOS DOCUMENTED
  qa --> needs_human: FAIL, resumes at max
  gate --> pr_open: READY opens PR, ESCALATE opens draft
  gate --> needs_human: no PR allowed or no remote
  discovery --> needs_human: BLOCKED
  spec --> needs_human: BLOCKED
  design --> needs_human: BLOCKED
  plan --> needs_human: BLOCKED
  build --> needs_human: BLOCKED
  repro --> needs_human: NOT REPRODUCED
  needs_human --> build: rework, resumes reset
  pr_open --> build: rework
```

## Checkout policy

In `worktree` mode (the default), each job uses an isolated checkout.
In `in-place` mode, `pf job prepare` requires a clean base checkout and creates
the job branch there. The saved `worktree` field identifies the actual
checkout in either mode. A parked job holds its checkout until the operator switches the clean
checkout to the base branch. Resume or rework requires the recorded job branch.

## Guards

| Guard | Enforced by |
|---|---|
| A stage starts only after the previous artifact exists and its first line is a valid verdict | `pf job advance`. Missing or invalid evidence leaves the stage unchanged |
| A review round finishes only when every enabled lens file exists | `pf job advance` waits for valid verdicts from all enabled lenses on the pinned commit |
| Non-blocking QA verdict | `pf job advance` accepts PASS, READY, COMPLETE, or SCENARIOS DOCUMENTED from `qa.md` |
| `resumes ≤ limits.max_resumes` (default 2) | `job.json.resumes` counter, shared by review and QA failures |
| Concurrency ≤ `limits.max_parallel_jobs` | workspace file lock and active-job count |
| Job ids are unique | workspace lock and monotonic numbering |
| Backlog lines are claimed once | workspace lock. The claimed line records its job ID |
| PRs never merge automatically | guard hook plus branch protection. The gate's best outcome is "PR open" |

## Lanes

The route is derived and enforced by `pf job prepare`, taking into account triage choices
and active `profiles.enabled`. A pause can occur during setup or a stage. Human rework returns to the role that owns the blocked artifact.

| Type | trivial | standard | cross-cutting |
|---|---|---|---|
| feature | triage → build → review(code, security*) → gate | triage → spec → design† → plan → build → review → qa → gate | as standard + ADR + all lenses, gate always ESCALATE |
| bug | as standard (reproduced first if tester enabled) | triage → repro → plan → build → review → qa → gate | as standard, always ESCALATE |
| design | — | triage → design → spec → plan → build → review → qa → gate | as standard, always ESCALATE |
| docs | triage → build → review(code) → gate | triage → spec → build → review(code) → gate | as standard, always ESCALATE |
| chore | triage → build → review(code, security) → gate | triage → plan → build → review(code, security) → gate | as standard, always ESCALATE |
| spike | — | triage → plan (investigation + ADR) → gate | same |
| idea | — | triage → discovery → spec (PRD) → design (concept) → plan (ADR + roadmap) → gate | same |
| release | — | triage → release → gate | same |

\* security runs on trivial work when code paths change. † design runs only when
the surface is `ui` and the spec says the design source is missing or must
change. Review lenses and stages are omitted when disabled in `profiles.enabled`.

## Artifact contract

| Artifact | Writer | First line | Read by |
|---|---|---|---|
| `job.json` | `pf job` | (JSON) | coordinator, dashboard, `/factory status` |
| `triage.md` | coordinator | `# Triage:` (no verdict; triage outcome is in `job.json`) | every agent |
| `discovery.md` | product-manager (or coordinator) | `STATUS: READY \| BLOCKED` | product-manager (spec), designer, tech-lead |
| `spec.md` | product-manager (or coordinator/engineer) | `STATUS: READY \| BLOCKED` | everyone downstream |
| `repro.md` | tester (if enabled) | `REPRODUCED \| NOT REPRODUCED` | tech-lead, engineer, tester (QA) |
| `design.md` | designer (if enabled) | `STATUS: READY \| BLOCKED` | tech-lead, engineer, reviewer-ux/ui |
| `plan.md` | tech-lead (or engineer) | `STATUS: READY \| BLOCKED` | engineer, reviewers, tester, gate |
| `build.md` | engineer | `STATUS: READY \| BLOCKED` | reviewers, tester, gate |
| `round-N/review-<lens>.md` | reviewer-<lens> (enabled lenses) | `VERDICT: PASS \| CHANGES` | coordinator, engineer, gate, the same lens in round N+1 |
| `qa.md` | tester (if enabled; non-blocking) | `VERDICT: PASS \| STATUS: READY \| VERDICT: COMPLETE \| STATUS: SCENARIOS DOCUMENTED \| VERDICT: FAIL` | coordinator, engineer, gate |
| `gate.md` | tech-lead (or coordinator in degraded mode) | `READY \| ESCALATE` | coordinator, human |
| `pr.md` | tech-lead (or coordinator in degraded mode) | (PR body) | coordinator → git host |
| `release.md` | release-manager | `STATUS: READY \| BLOCKED` | gate, human |
| `rework-<k>.md` | coordinator (your note, verbatim) | (free text) | engineer |
| `retro.md` | coordinator | (free text) | human, factory PR |

Changing any first-line format is a **breaking change** to the factory. See
[development/03-changing-the-factory.md](../development/03-changing-the-factory.md).

## Isolation per job

| Resource | Scheme |
|---|---|
| Branch | `vcs.branch_template` (new drafts use `{kind}/{job-id}`; older descriptors retain their configured naming) |
| Worktree | root module: `../<name>-factory/<job-id>/`; module: `../<name>-factory/<area>/<job-id>/`, outside the workspace. A module in a shared Git history uses the owning repository worktree plus the module subpath |
| Ports | `surfaces.ui.port_base + 10·n + k`, with k = 0 engineer, 1 ux, 2 ui, 3 tester, and n = the job number |
| Browser sessions | `<job-id>-<role>` |
| Engineer identity | named `engineer-<job-id>` for later handoff |

## Knowledge evidence

Claims made with the capture-enabled kit carry `knowledge_capture: true`.
Preparation records the owning module's docs root. Ready build artifacts
and direct-to-gate plan and release artifacts record capture. A passing code
review records its independent check, and the gate revalidates the capture
on the pinned commit. Claims without the field retain the original artifact
contract.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Architecture](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
