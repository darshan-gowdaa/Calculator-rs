# Security Policy

**calculator-rs** runs locally offline by default. Even so, features like GitHub release self-updates, exchange-rate fetching (`api.frankfurter.dev`), file imports/exports, and Windows registry/installer integration handle untrusted input and deserve careful review.

## Supported Versions

| Version | Supported |
| --- | --- |
| `0.10.x` | Yes |
| `< 0.10.0` | No |

## Reporting a Vulnerability

Please **do not open a public GitHub issue** for security bugs (such as update verification bypasses, installer privilege/path traversal issues, or malicious formula/history parsing crashes).

Instead, report issues privately to [Darshan Gowda G S](https://github.com/darshan-gowdaa) via GitHub Security Advisories (`Security -> Advisories -> Report a vulnerability`) or contact links at [darshan-gowdaa.tech](https://www.darshan-gowdaa.tech/).

Include:
- Steps to reproduce or a proof-of-concept file/payload.
- Which version, commit, and operating system you tested on.
- What impact it has (crash, arbitrary file write, hash bypass, etc.).

We will acknowledge reports promptly, validate fixes with tests under `tests/`, and release an update cleanly.
