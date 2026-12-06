# 05 — Releases and versioning

**Status:** Active
**Last updated:** 2026-12-06

## Versions

The factory uses semantic versions for production releases. A signed `vX.Y.Z` tag identifies the tested source and its matching CLI binary. The older `v1` tag remains a historical release.

| Bump | When |
|---|---|
| MAJOR | Any breaking change ([03](03-changing-the-factory.md#breaking-changes)): artifact or verdict format, `job.json`, descriptor schema, agent names, commands |
| MINOR | New lane, agent, lens, command, descriptor key with a default, script |
| PATCH | Wording, checklists, bug fixes, docs |

The current published release is [`v3.0.3`](https://github.com/Mat-Agh/product-factory/releases/tag/v3.0.3). It fixes `pf knowledge sync` URI scheme preservation (`file:///` links in reference docs), link rebasing across relocated files, pre-scaffold preservation of `docs/reference/` indexes, and targeting `development/README.md` for existing bilingual `product-docs` trees. See the [implementation status](../status/IMPLEMENTATION_STATUS.md) for verified features and live checks.

## Releasing the factory

Prepare `v3.1.0` from `develop`. The update adds Hermes activation and an
in-place checkout option. It also retires Factory orchestration in native
IDE sessions. The existing job-state and artifact contracts stay compatible.
See [ADR-016](../decisions/ADR-016-hermes-only-orchestration.md) for the
runtime boundary.

1. Branch from `develop` and update the CLI version, implementation status,
   evolution log and upgrade notes together.
2. Run the [verification gates](04-testing-and-verification.md) and open a
   PR into `develop`. After the integration PR is merged, open the promotion
   PR from `develop` to `main` and verify its full diff and release version.
3. Build from the reviewed commit with
   `cargo build --release --locked --manifest-path cli/Cargo.toml`. Copy
   the binary to a clean environment without the source checkout, verify
   `pf --version`, install a scratch project and run its knowledge and
   doctor checks. Repeat for every platform whose binary will be attached.
4. After a human merges the promotion PR, rebuild or verify the binary against
   the final `main` release commit. A human signs and pushes the tag with
   `git tag -s vX.Y.Z -m "Product Factory vX.Y.Z"` and
   `git push origin vX.Y.Z`. Publish the GitHub release from that tag
   with the verified binaries, their SHA-256 checksums, and install
   instructions. Use the tagged checkout for source builds and user links.
5. Push the release to configured mirrors with `pf mirror push` and produce
   an offline backup with `pf mirror bundle`.

## Updating products

Each product records the factory revision it runs in `.factory/installed.lock`.

```bash
cd ~/Work/ProductFactory
git fetch --tags
git checkout v3.1.0              # after the signed release is published
cargo install --locked --path cli
pf install project ~/Work/MyApp
pf doctor ~/Work/MyApp
git -C ~/Work/MyApp diff          # review the generated changes
```

### Upgrading from an earlier v3 release

- Complete active delivery jobs before switching coordinators. Keep the
  workspace descriptor, backlog and existing job records.
- Reinstall to update shared instructions and retire recognized Factory
  workflow files. Review any customized legacy files the installer flags.
  If you previously used `pf install user`, rerun it to retire old global
  Factory links.
- Reopen each native IDE to load the updated project instructions. For a
  Hermes checkout, activate its coordinator with `pf install hermes <repo>`
  or let the project's Hermes context activate it. Keep established external
  Hermes routing when the project already uses it.
- Reuse the repository's existing branch convention. Set
  `vcs.checkout: in-place` when the product requires one clean checkout per
  repository. Keep the worktree default where it fits the team's workflow.

<!-- documentation-routing:start -->
## Documentation routing

- Parent: [Factory development handbook](README.md)
- Documentation home: [Product Factory documentation](../README.md)
- Agent guide: [AGENTS.md](../../AGENTS.md)
<!-- documentation-routing:end -->
