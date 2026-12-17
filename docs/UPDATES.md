# Updates

calculator-rs supports opt-in updates from [GitHub Releases](https://github.com/darshan-gowdaa/Calculator-rs/releases).

## How updates work

1. **Check**: Open **About -> Check for updates** or enable **Notify me** / **Install automatically** in **About -> Updates**. Automatic checks run at most once every 24 hours.
2. **Verify**: Before touching the installed executable, calculator-rs downloads `SHA256SUMS`, verifies the binary SHA-256 checksum and byte length, verifies any GitHub asset digest, and probes the staged executable with `--version` to confirm it matches the release tag.
3. **Stage and Rollback**: The previous binary is preserved alongside the executable as `calculator-rs.previous` (or `calculator-rs.previous.exe`) so you can roll back from **About -> Restore previous version**.

Your calculations, history, formulas, and notes are stored separately in `app.ron` and are never modified or sent over the network.
