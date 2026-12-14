# Changelog

All notable changes to the pstsmith command line are recorded here, in the format of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The library's changes are in the repository's
[CHANGELOG.md](../../CHANGELOG.md).

## [Unreleased]

## [0.1.2] - 2026-12-14

Released with the library 0.1.2, which shares its version; the command line itself is unchanged. The library's two
fixes are on its reading path, which a conversion does not take.

## [0.1.1] - 2026-12-14

### Security

- Built with serde_json 1.0.157 instead of 1.0.154 (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659): a
  crafted `--manifest` file could overflow the stack while its property values were parsed.

## [0.1.0] - 2026-11-06

### Added

- `pstsmith convert INPUT...` for EML files, MBOX files, Maildir directories and Thunderbird or Apple Mail folders,
  with `-o`/`--output`, `--output-dir` and `--max-file-size`, `--excluded`, `--temp-dir` and `--json`. A conversion
  that does not fit one file says that `--output-dir` writes as many parts as needed. Stopped by Ctrl-C (on Unix also
  SIGTERM, SIGQUIT or SIGHUP), it removes what it created and its staging directory, also while it writes a file,
  and ends by the signal (SIGQUIT: exit 131, no core dump); a signal ignored at start (`nohup`) stays ignored.
- `pstsmith --manifest ITEMS.jsonl` for the JSONL manifest format, `--help` and `--version`.
