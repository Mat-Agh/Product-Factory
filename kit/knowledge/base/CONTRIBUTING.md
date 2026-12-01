# Contributing to {{MODULE}}

**Status:** Active
**Last updated:** {{DATE}}

This must match the hooks and CI conventions for **{{MODULE}}**. Check
`AGENTS.md` and `docs/README.md` (and `docs/CICD.md` if present), plus
shared CI/CD rules in [`Mat-Agh/knowledge`](https://github.com/Mat-Agh/knowledge/releases/latest).

## Branches

Branch from the integration branch with a name that matches the repository's
branch rule. One change per branch.

## Commits

Follow the commit convention for this repository. Commit messages describe what
changed and why. Never bypass hooks (`--no-verify`, skip variables).

## Review and merge

Open a merge request into the integration branch. It needs a passing pipeline and
a human approval. Humans merge, tag, release and deploy.

## Before opening a change

- [ ] Quality gates from `AGENTS.md` / `.factory/factory.yaml` pass
- [ ] Contracts (API, events, schema) updated with the behaviour
- [ ] Docs updated: the feature doc, `docs/features/IMPLEMENTATION_STATUS.md`,
      `CURRENT_STATE.md` when what the repo contains changed
- [ ] A dated entry in `docs/history/DEVELOPMENT_LOG.md`
- [ ] No secrets, `.env` files or build output committed
- [ ] `git diff --check` is clean
