# ywiki pages

Use a wiki-relative slug such as `team/project`. For ID-based commands use the numeric `id` returned by a page read.

- `get --slug SLUG` reads by path. Request source text with `--fields content`.
- `get-by-id --page-id ID` reads by ID. Both reads support `--revision-id ID` for history.
- `create` takes JSON with `slug`, `title` and optional `content`.
- `descendants --slug SLUG` lists the subtree by path.
- `move` takes an `operations` array of source and target paths. Use `--server-dry-run true --apply` for a remote feasibility check.

## Commands requiring `--page-id ID`

- `update` changes supplied fields. A new `content` replaces the source. Include the current `revision` when editing from a snapshot.
- `append` inserts text at a body, section or anchor location.
- `clone` copies to the JSON `target` path.
- `delete` removes a page. Use `--recursive true` only if deletion includes descendants. Keep the returned `recovery_token` private.
- `grids` lists dynamic tables and their UUIDs.
- `descendants-by-id` lists the subtree by ID.
- `revisions` lists version history.
- `backlinks` lists referring pages.

```sh
ywiki pages get --slug team/project --fields content,last_revision_id --json
ywiki pages append --page-id 42 --data '{"content":"Release complete.","body":{"location":"bottom"}}' --dry-run
```
