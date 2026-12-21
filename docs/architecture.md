# yandex-wiki-cli architecture

The executable builds a Clap command tree from [the embedded catalog](../src/operations.json). The same data drives help, request construction, offline previews and `ywiki catalog --json`. A catalog entry binds a command to a documented HTTP method, path, query fields, JSON fields and transfer mode. The `write` flag controls the local mutation guard. Search and column suggestions use POST for reads.

- [cli.rs](../src/cli.rs) declares the command groups and builds their flags. [main.rs](../src/main.rs) maps usage errors to exit 2 and runtime errors to exit 1.
- [request.rs](../src/request.rs) validates required inputs, selected field types, ranges and mutually exclusive fields. It percent-encodes path components. The service validates nested JSON schemas and permissions.
- [lib.rs](../src/lib.rs) dispatches previews before credential lookup or network access. Previews include submitted page content. Handle their output as private data.
- [transport.rs](../src/transport.rs) sends blocking requests over HTTPS to the fixed API host using reqwest and rustls. The client refuses redirects, streams files and creates downloads exclusively. A command performs one API operation. The caller follows cursors and polls tasks.
- [output.rs](../src/output.rs) writes a compact or pretty JSON result. Non-object responses use a result wrapper. Empty responses report the HTTP status. Downloads report the destination and length.

## Keeping coverage current

Run `node scripts/check-api.mjs` with Node.js 22+ to compare the catalog with the [official reference](https://yandex.ru/support/wiki/ru/api-ref/). For a local snapshot, use `--cache DIR` with index.html and each method's final URL component plus .html. The script compares URL sets, methods, routes, query parameters, top-level JSON fields and their required status. It depends on Yandex's HTML layout. Inspect any parsing failures against the original page.

When a method changes, review its body, access mode and binary handling, then update the relevant [preview fixture](../tests/fixtures/operations.jsonl) and [skill page](../skills/ywiki/SKILL.md). Run the checks in the [README](../README.md). Network tests use a local TCP server. A live read needs an authorized account and an organization ID.

See [the catalog decision](decisions/0001-operation-catalog.md).
