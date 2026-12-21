# ywiki grids

- `create` takes a JSON `title` and a `page` object identifying the destination.

## Commands requiring `--grid-id UUID`

Read the latest grid before changing it. Include its `revision` in edits that support version checks.

- `get` reads the grid. Restrict results with comma-separated `--only-cols` slugs or `--only-rows` IDs.
- `suggest-column` derives a slug from a title or checks an existing slug. Supply exactly one of `title` and `slug` in JSON. This is a read.
- `update` changes the title or default sort order.
- `clone` copies to `target`. Set `with_data` to true to include data.
- `delete` removes the grid.
- `add-rows` inserts a JSON `rows` array.
- `remove-rows` deletes rows identified by `row_ids`.
- `move-rows` repositions a block starting at `row_id`.
- `update-row --row-id ID` changes row properties such as color or pinning.
- `add-columns` inserts definitions in a `columns` array.
- `remove-columns` deletes columns named in `column_slugs`.
- `move-columns` moves a block starting at `column_slug` to `position`.
- `update-column --column-slug SLUG` changes column properties.
- `update-cells` takes a `cells` array with `row_id`, `column_slug` and `value` per edit.

```sh
ywiki grids suggest-column --grid-id 12345678-1234-4123-8123-123456789abc --data '{"title":"Due date"}' --dry-run
```
