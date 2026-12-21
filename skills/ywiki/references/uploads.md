# ywiki uploads

- `create` starts a session. Supply `file_name` and the total byte count `file_size` in JSON. Keep the returned `session_id`.
- `abort-all` cancels all active uploads. Reserve it for explicitly requested bulk cancellation.

## Commands requiring `--session-id UUID`

- `get` checks session state.
- `part --part-number N --input PATH` sends one file or chunk. Number parts consecutively from 1, using 1 for a single file.
- `finish` completes the transfer. Link the finished session to the page using [attachments](attachments.md).
- `abort` cancels this session only.

```sh
ywiki uploads create --data '{"file_name":"report.pdf","file_size":1024}' --dry-run
```
