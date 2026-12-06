# 04 — Add a project

**Status:** Active
**Last updated:** 2026-11-10

1. Audit an existing repo with `pf audit <path>`. Review its native
   instructions, Git hooks, test gates and documentation authority.
2. Run `pf install project <path>`. Use `--hermes` to prepare Factory
   orchestration immediately, or let Hermes activate its local kit on first use.
3. Review the draft and preserve the owning repository's base branch,
   naming, docs root and commit policy. Add setup and test commands to `AGENTS.md`.
4. Run `pf doctor <path>` and commit the shared setup on the repository's
   usual review branch. Open the project in its native host.

## Multi-repo products

The full walkthrough, with commands, is [Multi-repo workspace guide](07-multi-repo-workspaces.md). In short:
Audit with `pf audit <workspace> --modules`. Install the workspace root,
review the generated module descriptor, then run
`pf install project <workspace>` from the workspace. The installer generates the module rules.

Set `layout: multi-repo` and `workspace_root` to the folder that holds the
module clones. Then add one `modules[]` entry per child repo, with its `area`
(used for the `repo::<area>` label), `path`, `agents_md`, `gates` and `tests`.
The [example descriptor](examples/workspace.factory.yaml) uses a docs module, a web app, a service and a mobile client. Install the kit at `workspace_root` and run
`/factory` there. Triage picks the module, and the job's worktree is created
from that module's clone, with the module's `vcs` settings, so the PR targets
that child repo.

## Several stacks in one Git history

Review the installer draft's module paths. Each Hermes job gets a branch in the owning Git repository. The default uses
a separate worktree. Set `vcs.checkout: in-place` when the repository works
in one clean checkout. The job diff is checked
against its module path. Keep shared contracts, root lockfiles and other
cross-module changes in a root job and sequence their dependents. Worktrees
isolate changes on disk. They can still conflict when branches are integrated.

## Updating a project to a newer factory

```bash
cd ~/Work/ProductFactory
git pull --ff-only
cargo install --path cli --locked
pf --version
pf install project ~/Work/MyApp
pf doctor ~/Work/MyApp
```

For a binary install, replace `pf` with the verified release binary before
running the project installer. The installer preserves `factory.yaml` and
`backlog.md`. Review and commit the kit changes, then reopen your AI session.
New Hermes jobs are enrolled in knowledge capture after the kit update. If an
earlier installer also reports `pf 1.0.0`, verify its SHA-256 checksum against
the current release and check that `pf job knowledge --help` is available.
Previously claimed jobs retain their original evidence requirements.
[Release downloads](https://github.com/Mat-Agh/product-factory/releases)

## Runtime entry points and code graphs

Run `pf install project <repo> --install-graphify` to prepare the shared
documentation and code index. [Runtime entrypoints](../adapters/README.md)
describe what each host reads. The documentation installer preserves the
project's existing doc root and authority map. Use `pf docs-map --docs <root>`
for projects that adopt Factory's README routing format.

Use `pf graph --root <repo> view` to open the local 3D code network and
`pf graph --root <repo> query "<symbol>"` for bounded agent context.
For a workspace with independent repositories, run `pf graph --root <workspace> view --modules` and open `.factory/graphify/workspace-view.html`. Switch between Brain cloud and Thought sphere in the viewer.
Select a node to inspect its source preview, contained symbols, outgoing uses and incoming references. Shift+drag pans; the buttons and wheel control zoom.
The canvas draws at most 400 files at once for responsiveness; its header shows
the drawn count alongside all indexed files and symbols. Search covers the full
index and lists matching classes and functions. Graphify extracts supported
code syntax; it is not a guarantee that every variable or line of every
language has a graph node. The source file is authoritative for exact coverage.
To keep all independent graphs and the combined workspace network current while
you work, run `pf graph --root <workspace> watch --modules`. The command is
safe to keep under a user service; it reindexes only after a Git or source
change.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Operator guide](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
