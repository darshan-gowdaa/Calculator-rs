# Contributing to calculator-rs

Thanks for wanting to help make **calculator-rs** better! Bug fixes, UI polish, performance wins, documentation cleanups, and new calculator/unit tests are all welcome.

## Getting Started

Make sure you have **Rust 1.98+** and the native toolchain for your OS (MSVC on Windows, Xcode CLT on macOS, or `clang` + GTK/Wayland/X11/Vulkan dev headers on Linux — see [check.yml](.github/workflows/check.yml)).

```sh
git clone https://github.com/darshan-gowdaa/Calculator-rs.git
cd Calculator-rs
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

## House Rules

- **Keep it offline and honest.** Calculations and notes belong strictly on the user's machine; external network requests should stay explicit, opt-in, or clearly documented.
- **No `unwrap()` outside tests.** Follow the crate `[lints]` and [clippy.toml](clippy.toml) setup cleanly — return errors, add `// SAFETY:` comments to every `unsafe` block, and prefer zero-allocation paths where hot UI code runs.
- **Keep PRs focused and tested.** Include unit or integration tests under `tests/` for calculation, unit, date, formula, or updater behavior changes, and keep changes small enough for a quick read.
- **Preserve attribution.** Keep the MIT copyright notice in [LICENSE](LICENSE) and third-party dependency notices in [licenses/](licenses/) untouched.
