---
name: ywiki
description: Use the ywiki CLI to search or manage Yandex Wiki pages, grids, attachments, comments and access when working with wiki.yandex.ru or a Yandex Cloud organization.
---

# Yandex Wiki

- `ywiki catalog` lists API methods. Use `--help` on any command for its flags.
- `ywiki search --query 'release notes'` searches the wiki. For filters or pagination use `ywiki search --data '{"query":"release notes","cursor":2,"limit":10}'` instead. Search pages start at 1.
- [`pages`](references/pages.md) reads and edits pages, history and hierarchy.
- [`grids`](references/grids.md) manages dynamic tables and cells.
- [`comments`](references/comments.md) reads and edits discussions.
- [`resources`](references/resources.md) finds grids and files on a page.
- [`attachments`](references/attachments.md) links, downloads and removes files.
- [`uploads`](references/uploads.md) transfers files in one or more parts.
- [`access`](references/access.md) manages invitations and permissions.
- [`operations`](references/operations.md) checks asynchronous copies and moves.
- [`recovery`](references/recovery.md) restores deleted pages.
- [`spaces`](references/spaces.md) locates spaces.
- [`users`](references/users.md) checks the authenticated account.

## Run requests

Use the raw OAuth token in `WIKI_TOKEN` with either `WIKI_ORG_ID` or `WIKI_CLOUD_ORG_ID`. Cloud organizations can use `WIKI_IAM_TOKEN` in place of OAuth. Keep credentials out of commands and logs.

Supply JSON with `--data`, `--data-file PATH` or `--data-file -` for stdin. Keep API keys in snake_case. Query flags use hyphens and boolean values take explicit `true` or `false`. For paginated lists pass the returned `next_cursor` to `--cursor` until absent.

Use `--dry-run` for an offline preview. Use `--apply` for authorized writes. If a write times out, check the remote state before retrying.

Use `--json` for one compact result on stdout. Choose `--quiet` or `--verbose` for diagnostics. On failure read stderr. Exit 2 indicates invalid arguments and 1 indicates a runtime failure.
