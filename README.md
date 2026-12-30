# yandex-wiki-cli

[Русский](README.ru.md)

`ywiki` lets you search Yandex Wiki, read and edit pages, work with grids and attachments, and manage access from a terminal. Run `ywiki catalog` to list all 62 [REST API methods](https://yandex.ru/support/wiki/ru/api-ref/) and their commands.

## Install the CLI and [agent skill](skills/ywiki/SKILL.md)

Building from source requires stable Rust with Cargo and edition 2024 support. Run one installer from the repository root.

| Shell | Command | Executable directory |
| --- | --- | --- |
| PowerShell 7 on Windows | `pwsh -File ./install.ps1` | `%LOCALAPPDATA%\Programs\ywiki` |
| POSIX shell on macOS or Linux | `sh ./install.sh` | `~/.local/bin` |

Git Bash on Windows delegates to PowerShell 7. Both installers copy the skill to `~/.agents/skills/ywiki` and `~/.claude/skills/ywiki`. Reopen the terminal and run `ywiki --help`. To test the install without changing PATH, add `-InstallHome DIR` or `--install-home DIR`. The binary goes in `DIR/.local/bin` and both skill copies stay under `DIR`.

## Connect to a Wiki

Follow the [Yandex access guide](https://yandex.ru/support/wiki/ru/api-ref/access). For read-only OAuth access, request `wiki:read`. Set exactly one organization variable and one token variable in the environment. Pass the raw token without a prefix.

| Organization | Organization ID | Token |
| --- | --- | --- |
| Yandex 360 | `WIKI_ORG_ID` | `WIKI_TOKEN` (OAuth) |
| Yandex Cloud | `WIKI_CLOUD_ORG_ID` | `WIKI_TOKEN` (OAuth) or `WIKI_IAM_TOKEN` (IAM) |

For example, enter a Yandex 360 OAuth token at a hidden prompt. Replace `123456` with your organization ID.

**PowerShell 7.4+**

```powershell
$env:WIKI_ORG_ID = '123456'
$env:WIKI_TOKEN = Read-Host 'Wiki OAuth token' -MaskInput
```

**Bash**

```bash
export WIKI_ORG_ID=123456
read -rsp 'Wiki OAuth token: ' WIKI_TOKEN && export WIKI_TOKEN
echo
```

## Find and read a page

```sh
ywiki users me
ywiki search --query "release notes"
ywiki --json pages get --slug team/releases --fields 'content,last_revision_id'
```

Use the page path relative to the Wiki root as the slug. Request `content` explicitly to include the page text. For advanced search, replace `--query` with `--data-file search.json` using the [search request schema](https://yandex.ru/support/wiki/ru/api-ref/search/search__search).

## Preview a change

```sh
ywiki pages create --dry-run --data '{"slug":"team/notes","title":"Notes","content":"First draft"}'
```

`--dry-run` previews the request offline. Check the target and body, then replace `--dry-run` with **`--apply`** to send a write. For `ywiki pages move`, `--server-dry-run true` asks the server to simulate a change and still requires `--apply`.

- Use `--data-file PATH` for JSON files or `--data-file -` for stdin. Keep API field names in JSON. Query flags use hyphens, for example `--is-silent true`.
- Use `ywiki uploads part --help` for binary input via `--input PATH`. Attachment downloads and previews require `--output` with a new file path.
- Use `--json` for one compact result object on stdout. Diagnostics go to stderr. Choose either `--quiet` or `--verbose`. Exit codes are 0 for success, 1 for command failure and 2 for usage errors.

## Development

Run `cargo run --locked -- --help` without installing. See the [architecture](docs/architecture.md) and [project rules](AGENTS.md). Before a pull request, run

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## License

[MIT](LICENSE)
