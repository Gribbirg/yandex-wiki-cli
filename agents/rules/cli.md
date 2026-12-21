# Command line

Keep help, version and argument validation in clap. Preserve exit codes 0 for success, 1 for command failures and 2 for usage errors. Cover behavior changes with integration tests that invoke the built binary.

Write results to stdout. In JSON mode, emit one valid JSON object per successful invocation. Send diagnostics and failures to stderr. Quiet mode must preserve results and errors.

Validate inputs in dry runs and preview the intended result. Skip mutations, including directory creation. Test both successful and failing commands in isolated temporary directories when they touch files.
