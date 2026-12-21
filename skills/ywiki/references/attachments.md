# ywiki attachments

Save downloads and previews with `--output NEWFILE` using an unused path.

- `download-by-url --url team/project/.files/report.pdf --output report.pdf` saves a file by its wiki-relative link.

## Commands requiring `--page-id ID`

- `list` returns attached files. Use `results[].id` as the file ID.
- `attach` links completed uploads. Supply their session IDs in the JSON array `upload_sessions`.
- `get --file-id ID` reads metadata.
- `download --file-id ID --output NEWFILE` saves the original.
- `preview --file-id ID --output NEWFILE` saves a preview.
- `delete --file-id ID` removes the attachment.
