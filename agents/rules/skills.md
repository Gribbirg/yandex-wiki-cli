# Agent skill

Keep the skill in [skills/ywiki](../../skills/ywiki/SKILL.md) aligned with the executable. Update examples, flags, output fields and failure handling alongside CLI changes. Check the examples against the built binary and keep both README translations in sync.

Mirror the public command tree, one page per group. Keep only essential shared guidance and direct commands in `SKILL.md`. On each page, name each direct command in backticks, give its purpose and link each subgroup to its own page. Keep leaf commands on their parent's page. Flags and positional arguments do not create groups.

Use the full path below the executable for filenames. For example, link `config` to `references/config.md`, then link `config profile` from there to `config/profile.md`. If a group also runs by itself, explain that invocation alongside its children. Give sibling groups separate pages even when they share child names. Omit `references/` for a flat CLI.

Check each level against `--help` and run `cargo test --test skill`. Install into a temporary home and verify both skill copies, including nested pages. Keep user-specific paths and credentials out of examples.
