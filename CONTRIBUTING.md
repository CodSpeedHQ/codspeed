# Contributing to CodSpeed Runner

## Initial Setup

After cloning, install the pre-commit hooks:

```bash
prek install
```

## Release Process

This repository holds two Cargo workspaces, each released on its own tags by its own dist config:

- the root one, whose only released crate is the main runner. Its other crates are linked into the
  runner's binary.
- `crates/codspeed-xmas`, the CLI of the xMas Performance Challenge.

### Workspace Structure

- **`codspeed-runner`**: The main CLI binary (`codspeed`)
- **`memtrack`**: Memory tracker, reached as `codspeed memtrack`
- **`exec-harness`**: Execution harness, reached as `codspeed exec-harness`
- **`runner-shared`**: Shared library used by other crates

`crates/codspeed-xmas` (`codspeed-xmas`, also installed as `xmas`) is outside this workspace: run
its `cargo` commands from its directory.

### Pinned binary hashes

Every binary the runner downloads at install time is SHA-256-pinned. The pins live in two places:

- **`src/binary_pins.rs`** — the patched valgrind `.deb` and the mongo-tracer installer. Each artifact keeps its version, URL template, and hash together in a pin record.
- **`src/executor/helpers/introspected_golang/go.sh`** — the go-runner installer published by [CodSpeedHQ/codspeed-go](https://github.com/CodSpeedHQ/codspeed-go), one `<version> <sha256>` row per release in the `GO_RUNNER_INSTALLER_SHA256S` table. `DEFAULT_GO_RUNNER_VERSION` (just below the table) selects the row used by default.

When you bump a pinned version (or add a new go-runner row), update the matching pin record / table row with the new version and its SHA-256.

#### Getting the hash from the verification test

The fastest way to get the right hash is to let the verification test tell you, instead of computing it by hand:

1. Add the new version with a **placeholder** hash — any 64 hex chars work (e.g. copy an existing row's hash).
2. Run the network-bound verification tests, which download every pinned URL and assert the bytes match the declared hash:

   ```bash
   GITHUB_ACTIONS=true cargo test all_pinned
   ```

   The `all_pinned` filter matches **both** tests at once — `all_pinned_binaries_match_their_declared_sha256` (the `src/binary_pins.rs` pins) and `all_pinned_go_runner_installers_match_their_declared_sha256` (the go-runner table). They are skipped unless `GITHUB_ACTIONS` is set.
3. The test fails with `expected <placeholder>, got <actual>`. Paste the `<actual>` value into the table row / pin record and re-run — it should now pass.

You can also compute a hash directly if you prefer:

```bash
curl -sL '<url>' | sha256sum
```

For valgrind, that is one hash per supported `(distro_version, arch)` combination. `src/binary_pins.rs` also holds `VALGRIND_CODSPEED_VERSION` (the upstream semver, used to detect an already-installed copy) and `VALGRIND_DEB_REV` (the `.deb` revision suffix); the `.deb` package version is `{VALGRIND_CODSPEED_VERSION}-{VALGRIND_DEB_REV}`. Bump `VALGRIND_CODSPEED_VERSION` for a new upstream release, and `VALGRIND_DEB_REV` when the same upstream is repackaged.

These tests also run in CI, but running them locally before opening the PR avoids a release-time round trip if a hash is wrong.

### Releasing the Main Runner

The main runner (`codspeed-runner`) is released on `v<version>` tags.

#### Pre-Release Check

Confirm the SHA-256 entries in the pin records in `src/binary_pins.rs` match the released
artifacts they point at.

#### Release Command

```bash
cargo release --execute <VERSION_BUMP>
```

Where `<VERSION_BUMP>` is one of: `alpha`, `beta`, `patch`, `minor`, or `major`.

**Examples:**

```bash
# Release a new minor version
cargo release --execute minor

# Release a patch version
cargo release --execute patch

# Release a beta version
cargo release --execute beta
```

### Release Flow Details

When you run `cargo release --execute <version>`, the following happens:

1. **cargo-release** bumps the version, creates a commit and a git tag, then pushes them to GitHub
2. **GitHub Actions release workflow** triggers on the tag:
   - `cargo-dist` builds artifacts for all platforms and creates the GitHub release with them
3. Only if it is a stable release:
   - Custom post announce job triggers action repo workflow

### Releasing codspeed-xmas

```bash
cd crates/codspeed-xmas
cargo release --execute <VERSION_BUMP>
```

This tags `codspeed-xmas-v<version>`, which `codspeed-xmas-release.yml` releases with the
`codspeed-xmas-installer.sh` and `codspeed-xmas-installer.ps1` installers. Its dist config is
`crates/codspeed-xmas/dist-workspace.toml`; regenerate the workflow from that directory. The
workflow carries hand edits marked `CUSTOM`, see its header. The runner's changelog skips these tags
and the `xmas`-scoped commits.

The runner's `release.yml` also starts on these tags, and fails at its plan step without
releasing anything.

GitHub marks a new stable release as the repository's latest, the release
`releases/latest/download/codspeed-runner-installer.sh` downloads from. `codspeed-xmas-release.yml`
creates its releases as drafts and publishes them with a PATCH that only sets `draft=false`, which
leaves the latest release alone (`--latest=false` does not). A last step fails the release if the
runner's release is no longer latest, after marking it latest again.

`https://xmas.codspeed.io/install.sh` and `https://xmas.codspeed.io/install.ps1` serve the installers of the newest
`codspeed-xmas` release.

## Known issue

- If one of the crates is currenlty in beta version, for example the runner is in beta version 4.4.2-beta.1, any alpha release will fail for the any crate, saying that only minor, major or patch releases is supported.

## Testing

- Some tests require `sudo` access. They are skipped by default unless the `GITHUB_ACTIONS` env var is set.
- The executor tests in `tests/executors.rs` install tools, `setcap` memtrack and load eBPF/perf, so they only build with the `executor-tests` feature. Run them in containers with `just test-integ [filter]` (needs Docker and [just](https://github.com/casey/just)), or on a host with passwordless sudo with `cargo test --features executor-tests --test executors`. To run them against an unreleased valgrind-codspeed, set `CODSPEED_VALGRIND_REF` to one of its branches, tags or full commit SHAs: `CODSPEED_VALGRIND_REF=<ref> just test-integ`. To run them against a valgrind-codspeed package, e.g. one built with `just docker-deb <ubuntu version>` in valgrind-codspeed, set `CODSPEED_VALGRIND_DEB` to its path. They run on Ubuntu 24.04 by default; set `CODSPEED_TEST_BASE_IMAGE` to run them on another base image: `CODSPEED_TEST_BASE_IMAGE=ubuntu:26.04 just test-integ`.
