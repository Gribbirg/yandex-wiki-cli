# 0001. Embed the operation catalog

Accepted locally on 2026-12-21.

The [Wiki REST reference](https://yandex.ru/support/wiki/ru/api-ref/) includes many operations with shared flags and some domain-specific input constraints. The CLI must expose each operation in help and let users preview the resulting request offline.

We considered hand-written commands for every endpoint and a generic HTTP command. We chose a reviewed JSON catalog with a Clap builder and explicit validation for special cases. Structured bodies remain JSON, so clients can express arbitrary nested filters and cell values. This keeps command names stable when documentation headings change. The cost is maintaining the catalog, independent fixtures and a documentation check. The CLI never fetches a schema during a user request.
