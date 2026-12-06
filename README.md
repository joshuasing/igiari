# igiari

[![Rust Build Status](https://github.com/joshuasing/igiari/actions/workflows/rust.yml/badge.svg)](https://github.com/joshuasing/igiari/actions/workflows/rust.yml)

`igiari`[^name] is a fast, security-focused review tool for dependency update pull requests.

> [!WARNING]
> igiari is in early development and is not ready for use yet. Feedback and suggestions are welcome!

## Planned features

- Triage: list open dependency pull requests from Renovate (other bots later) across a repository, a list of
  repositories, or an organisation, with CI and review status.
- Review queue: step through pull requests, and approve each one pinned to the reviewed commit.
- Diff verification: check that only the expected files and the claimed packages and versions changed, and that every
  commit was authored and signed by the expected bot.
- Supply-chain checks: registry checksums, provenance and attestations, and upstream source diffs between versions.
- GitHub Action: run the same checks in CI, and act as one of the required reviewers.

## Security model

- Pull requests are untrusted until verified. Titles and descriptions can be edited by anyone with write access, or a
  compromised bot, so igiari shows them for context and works out what changed from the diff.
- Approvals are pinned to the commit that was reviewed. If the pull request changes before you approve, igiari will ask
  you to review it again.

## Building

igiari requires the Rust toolchain pinned in `rust-toolchain.toml`, which rustup installs automatically.

```shell
cargo build --locked
```

igiari reads a GitHub token from `GH_TOKEN` or `GITHUB_TOKEN`, falling back to `gh auth token` from
the [GitHub CLI](https://cli.github.com/).

## Development

`make check` runs the same checks as CI: `cargo-deny`, `rustfmt`, `clippy` and the tests.

## License

igiari is licensed under the [ISC license](LICENSE).

[^name]: [異議あり](https://en.wiktionary.org/wiki/異議あり), Japanese for ["Objection!"](https://en.wikipedia.org/wiki/Ace_Attorney).
