# Changelog

## Unreleased

### Added

- [MIT License](LICENSE) for the project.
- Exposed 62 Yandex Wiki REST methods through `ywiki`, with a command list via `ywiki catalog`, per-command help and an [agent skill](skills/ywiki/SKILL.md).
- Added OAuth authentication for Yandex 360 and Cloud, and IAM authentication for Cloud.
- Added offline request previews with `--dry-run` and explicit confirmation of writes with `--apply`.
- Added compact JSON output, JSON input from files or stdin, binary upload parts and attachment downloads.
