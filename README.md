# archivindex-truthsocial

![GitHub last commit][last-commit-badge]
[![build][build-badge]][build]
[![codecov][codecov-badge]][codecov]
[![license][license-badge]][agpl-3.0]
[![crates.io][crates-version-badge]][crates]
[![crates.io][crates-downloads-badge]][crates]
[![API Docs][docs-badge]][docs]

A Rust project for collecting and processing [Truth Social][truth-social] data, both from the live
HTTP API (based on [Mastodon][mastodon]) and from [Wayback Machine][wayback-machine] archives.

## Crates

| Crate                                               | Description                                                                   |
| --------------------------------------------------- | ----------------------------------------------------------------------------- |
| [`archivindex-truthsocial`](crates/core/)           | Core types for statuses, accounts, tags, and groups                           |
| [`archivindex-truthsocial-api`](crates/api/)        | HTTP client for the live API                                                  |
| [`archivindex-truthsocial-wbm`](crates/wbm/)        | Wayback Machine snapshot reading, validation, and merging                     |
| [`archivindex-truthsocial-api-cli`](tools/api-cli/) | Browser-assisted login, account and status lookups, group queries, and search |
| [`archivindex-truthsocial-wbm-cli`](tools/wbm-cli/) | Archive validation, compaction, merging, and CDX processing                   |

## Building

```bash
cargo build --release
```

`archivindex-truthsocial-api-cli` uses [chromiumoxide][chromiumoxide] to drive a browser and is
excluded from the default build. Build it explicitly:

```bash
cargo build --release -p archivindex-truthsocial-api-cli
```

## Exporting archived statuses

Export statuses from a zstd-compressed JSONL snapshot file written by `pack`, `compact`, or
`enhance`:

```bash
archivindex-truthsocial-wbm statuses --input snapshots.jsonl.zst > statuses.csv
```

The CSV has a header with columns `digest,user_id,screen_name,status_id`. Each complete status
object produces a row, including statuses in arrays and nested quotes, replies, and reblogs.
The digest identifies the containing snapshot, and the screen name is the author's `username`.
Repeated occurrences are retained. References containing only an ID do not produce rows.
Account captures are skipped. Unrecognized response bodies are logged and skipped; malformed
snapshot envelopes and read errors abort the command and may leave partial output.

## Development

CI checks the workspace configuration with `cargo archivindex-build check`. Install the checker
with:

```console
cargo install --locked --git https://github.com/travisbrown/archivindex --rev 8e94d61c4b8409f9f70aa3b5164f89789665e0c2 cargo-archivindex-build
```

Run `cargo archivindex-build sync` to apply shared workspace and formatter settings, then
`cargo archivindex-build check` to check the policy. Each publishable crate has its own README.
Check code, TOML, and Markdown formatting separately:

```console
cargo +nightly fmt --all -- --check
taplo fmt --check --diff
taplo lint
rumdl check .
```

The workspace requires Rust 1.100 or later. Run tests, lint checks, the documentation build, and
dependency checks with:

```console
cargo test --locked --workspace --all-features
cargo hack clippy --locked --workspace --feature-powerset --depth 2 --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cargo deny --workspace check
```

## Offline and live tests

Ordinary test runs use local fixtures and loopback servers. Tests that download snapshots from the
Wayback Machine are ignored by default, even when they can reuse a local cache. Run them explicitly
with `cargo test --locked --workspace --all-features -- --ignored`. These tests may contact the
archive. A test whose snapshot is unavailable returns early and passes.

## License

This project is licensed under the [GNU Affero General Public License, version 3
only](https://www.gnu.org/licenses/agpl-3.0.html). See [LICENSE](LICENSE) for the full text.

[agpl-3.0]: https://www.gnu.org/licenses/agpl-3.0.html
[build]: https://github.com/travisbrown/archivindex-truthsocial/actions/workflows/ci.yml
[build-badge]: https://github.com/travisbrown/archivindex-truthsocial/actions/workflows/ci.yml/badge.svg
[chromiumoxide]: https://github.com/mattsse/chromiumoxide
[codecov]: https://codecov.io/gh/travisbrown/archivindex-truthsocial
[codecov-badge]: https://codecov.io/gh/travisbrown/archivindex-truthsocial/branch/main/graph/badge.svg
[crates]: https://crates.io/crates/archivindex-truthsocial/
[crates-downloads-badge]: https://img.shields.io/crates/d/archivindex-truthsocial
[crates-version-badge]: https://img.shields.io/crates/v/archivindex-truthsocial.svg
[docs]: https://docs.rs/archivindex-truthsocial/
[docs-badge]: https://docs.rs/archivindex-truthsocial/badge.svg
[last-commit-badge]: https://img.shields.io/github/last-commit/travisbrown/archivindex-truthsocial
[license-badge]: https://img.shields.io/badge/license-AGPL--v3-blue
[mastodon]: https://joinmastodon.org/
[truth-social]: https://truthsocial.com/
[wayback-machine]: https://web.archive.org/
