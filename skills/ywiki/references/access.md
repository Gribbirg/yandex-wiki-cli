# ywiki access

Supply `--page-id ID` throughout. For an existing grant, use the ID from `access_lists.direct[].id` returned by a page read with `--fields access_lists`.

- `invite` reads the invitation link and its state.
- `enable-invite` activates an invitation with a role such as `--data '{"role":"reader"}'`.
- `disable-invite` deactivates the invitation.
- `delete-invite` removes the invitation.
- `grant` assigns a role to a user or group. Supply JSON with `role` and either `user` or `group`.
- `update --access-id ID` changes the role or inheritance in JSON.
- `revoke --access-id ID` removes one grant.
- `clear` removes all direct grants on this page.

For update, revoke and clear, use `--prevent-selflock true` to check for loss of access.
