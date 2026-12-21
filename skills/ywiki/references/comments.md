# ywiki comments

Supply `--page-id ID` throughout.

- `list` reads page discussions. Use `--status-filter` to narrow results.
- `thread --comment-id ID` reads the discussion for one comment.
- `create` posts a JSON `body`. For replies use the relevant `thread_id` and `parent_id`.
- `update --comment-id ID` replaces the JSON `body`.
- `delete --comment-id ID` removes a comment.

```sh
ywiki comments create --page-id 42 --data '{"body":"Ready for review."}' --dry-run
```
