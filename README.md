<div align="center">

![calculator-rs — Tonal Blue Cover](docs/images/readme-hero.svg)

<br/>

<p align="center">
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases">
    <img src="https://shieldcn.dev/github/downloads/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF&logo=github&logoColor=60A5FA" alt="Downloads"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/stargazers">
    <img src="https://shieldcn.dev/github/stars/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF&logo=github&logoColor=93C5FD" alt="Stars"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/network/members">
    <img src="https://shieldcn.dev/github/forks/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF&logo=git&logoColor=60A5FA" alt="Forks"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest">
    <img src="https://shieldcn.dev/github/release/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=0078D4&valueColor=FFFFFF&logo=githubactions&logoColor=FFFFFF" alt="Latest Release"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest">
    <img src="https://shieldcn.dev/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-1F4975.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF" alt="Platforms"/>
  </a>
  <a href="Cargo.toml">
    <img src="https://shieldcn.dev/badge/Rust-1.98%2B-1F4975.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF&logo=rust&logoColor=93C5FD" alt="Rust 1.98+"/>
  </a>
  <a href="LICENSE">
    <img src="https://shieldcn.dev/badge/License-MIT-1F4975.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF" alt="MIT License"/>
  </a>
</p>

<p align="center">
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest">
    <img src="https://shieldcn.dev/badge/Download-Latest%20Release-0078D4.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=0F1722&labelTextColor=93C5FD&color=0078D4&valueColor=FFFFFF" alt="Download Latest Release"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest/download/calculator-rs-v0.10.0-windows-x86_64-setup.exe">
    <img src="https://shieldcn.dev/badge/Windows%20x64-Setup%20(.exe)-1F4975.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=1F4975&valueColor=FFFFFF" alt="Windows Setup Installer"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest/download/calculator-rs-v0.10.0-windows-x86_64.zip">
    <img src="https://shieldcn.dev/badge/Windows%20x64-Portable%20(.zip)-18222D.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=0F1722&labelTextColor=93C5FD&color=18222D&valueColor=FFFFFF" alt="Windows Portable ZIP"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/actions/workflows/check.yml">
    <img src="https://shieldcn.dev/badge/CI-Checks%20Workflow-18222D.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=0F1722&labelTextColor=93C5FD&color=18222D&valueColor=FFFFFF" alt="CI Checks Workflow"/>
  </a>
</p>

<p>
  Built in Rust by <a href="https://github.com/darshan-gowdaa">Darshan Gowda G S</a> (<a href="https://www.darshan-gowdaa.tech/">darshan-gowdaa.tech</a>). Runs locally offline on Windows, macOS, and Linux with GPU-accelerated GPUI rendering and Material 3 Expressive Tonal Blue theming.
</p>

</div>

> [!NOTE]
> All calculations, history, formulas, and math notes stay strictly local in `app.ron`. Optional startup exchange-rate sync uses `api.frankfurter.dev` with an offline fallback table, and self-updates verify SHA-256 manifests before replacing binaries.

> [!TIP]
> On Windows, you can bind the dedicated hardware Calculator keyboard key (`AppKey 18`) to launch **calculator-rs** during onboarding or from **Settings -> Windows Calculator key**, with one-click restoration of your previous mapping.

---

## Tonal Blue Showcase

The default palette uses Material 3 **Tonal Blue (`#0078D4`)** across dark, light, compact, and high-contrast modes, adapting smoothly from a single compact calculator window (`420 x 650`) to a full desktop workspace with inline history (`1200 x 810`).

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/images/calculator-dark.png" alt="calculator-rs Tonal Blue Dark Theme" />
      <br/>
      <strong>Expanded Dark Mode (Tonal Blue)</strong>
    </td>
    <td width="50%" align="center">
      <img src="docs/images/calculator-light.png" alt="calculator-rs Tonal Blue Light Theme" />
      <br/>
      <strong>Expanded Light Mode (Tonal Blue)</strong>
    </td>
  </tr>
</table>

---

## Highlights

- **Exact 28-digit decimal arithmetic** — Fixed-point `Decimal` calculations avoid binary floating-point surprises while still surfacing simplified fractions (`= 1/3`, `= 1 2/3`) and exact vs. approximate markers.
- **Standard & Scientific modes** — Clean keypad alongside a toggleable `2nd` scientific layer (`sin`, `cos`, `tan`, `sinh`, `cosh`, `tanh`, `ln`, `log`, `cbrt`, `nCr`, `nPr`, `10^x`, `2^x`, `mod`).
- **Keyboard-first workflow with live key feedback** — Press `Enter` or `=` to calculate, `Delete` or `Clear` for `CE` (Clear Entry), `F9` or `±` to negate numbers or trailing operands cleanly, `Up` / `Down` arrows to cycle calculation history (keeping your draft), and `Ctrl+1` through `Ctrl+8` to switch workspaces. Every keyboard or numpad stroke highlights and morphs its matching on-screen keypad button in sync with M3 Expressive motion.
- **Interactive Memory & History** — Recall `mem` from a clickable pill chip or clear with one tap; search, pin, copy, export CSV, undo clears, and import legacy history backups safely.
- **Material 3 Expressive Tonal Blue & Dynamic Color** — Pick System, Dark, Light, or High Contrast; switch between Tonal, Neutral, and Expressive color styles; extract palettes from custom images or Windows desktop wallpaper; and apply live window/shortcut recoloring with Windows reduced-motion support.
- **Windows Hardware & Installer Integration** — Pure-Rust setup installer (`tools/setup`) with Start Menu shortcut, `Uninstall` and `App Paths` registration, integrated-GPU power preference (`GpuPreference=1`), Always on Top window pin, and optional Windows Calculator Key (`AppKey 18`) assignment in Welcome and Settings.

---

## Onboarding, Compact & Accessibility

New installations greet you with an interactive onboarding flow to pick your Material 3 palette and check your Windows calculator key before launching straight into calculation.

<table>
  <tr>
    <td width="25%" align="center">
      <img src="docs/images/welcome-light.png" alt="Welcome Screen Light" />
      <br/>
      <strong>Welcome Setup (Light)</strong>
    </td>
    <td width="25%" align="center">
      <img src="docs/images/welcome-dark.png" alt="Welcome Screen Dark" />
      <br/>
      <strong>Welcome Setup (Dark)</strong>
    </td>
    <td width="25%" align="center">
      <img src="docs/images/calculator-compact.png" alt="Compact Window" />
      <br/>
      <strong>Compact Window</strong>
    </td>
    <td width="25%" align="center">
      <img src="docs/images/calculator-high-contrast.png" alt="High Contrast Mode" />
      <br/>
      <strong>High Contrast</strong>
    </td>
  </tr>
</table>

---

## calculator-rs vs. Windows Calculator

Measured side by side on the same Windows 11 x86_64 machine comparing **calculator-rs v0.10.0** (Rust + GPUI) against **Microsoft Windows Calculator (`11.2607.0.0`, X64)**.

### Features

| Capability | calculator-rs v0.10.0 | Windows Calculator (`11.2607.0.0`) |
| --- | --- | --- |
| Standard, Scientific, Programmer, Graphing, Date, Currency & 13 Unit Categories | Yes (all 8 workspaces) | Yes (all equivalent modes & converters) |
| Exact Decimal Precision & Fraction Display | 28-digit fixed `Decimal` + mixed fractions (`= 1 2/3`) | Arbitrary/32+ digit float + decimal output only |
| Interactive Math Notes (variables, inline mixed units & currency, running Sum) | Built in (`Ctrl+6`, multi-page notebook) | Not included |
| Custom Reusable Formulas & Built-in Finance Templates | Built in (`Ctrl+5`, JSON import/export) | Not included |
| Live Multi-Currency & All-Unit Comparison Table | Built in (scrollable ~30-currency list + live comparisons) | Single source-to-target conversion only |
| Numpad / Keyboard On-Screen Key Animation | M3 Expressive shape morph & tonal flash on keypress | Standard focus/hover highlight only |
| Dynamic Material 3 Expressive Theming | Tonal / Neutral / Expressive styles, wallpaper/image seed extraction, hex picker, auto-recolored taskbar icon | Light / Dark / System accent tint only |
| Keyboard Navigation & Shortcut Customization | Rebindable `Ctrl+1`..`8`, `Up`/`Down` history recall, `F9` negate, `Delete` `CE` | Fixed shortcuts only |
| Always on Top & Compact Window | Supported (`420 x 650` compact to `1200 x 810` expanded) | Keep-on-top compact mode supported |
| Hardware Windows Calculator Key (`AppKey 18`) Assignment | Built-in detection, toggle & restore in Welcome/Settings | Default target only |
| Cross-Platform Support | Windows (x64/ARM64), macOS (Intel/Apple Silicon), Linux (x64/ARM64) | Windows only |

### Memory, Size & Startup Comparison

Values reflect 3 consecutive cold/warm launch passes measured at idle (~2s after window handle creation) on Windows 11 x86_64:

| Metric | calculator-rs v0.10.0 | Windows Calculator (`11.2607.0.0`) | Notes |
| --- | --- | --- | --- |
| **Installer / Package Size** | **11.0 MiB** (`11,543,868 B` setup) / **10.3 MiB** (`.zip`) | **18.2 MiB** (`19,065,228 B` Appx package) | Pre-installed Store Appx also relies on shared OS XAML/WinUI frameworks |
| **Installed Binary Footprint** | **27.6 MiB** (`28,962,816 B` single `.exe`) | **18.2 MiB** Appx + system WinUI runtime | `calculator-rs` is completely standalone with zero OS framework dependencies |
| **Warm Startup to Window** | **202 ms** median (`202 ms` warm / `1096 ms` first load) | **216 ms** median (`206–227 ms`) | Measured via `MainWindowHandle` ready time |
| **Working Set RAM (Idle)** | **~92.5 MiB** (`96.8–98.2 MB`) | **~112.2 MiB** (`117.7 MB`) | ~17.6% lower total resident memory (`WorkingSet64`) for `calculator-rs` |
| **Private Memory (Commit)** | **~94.5 MiB** (`98.8–100.2 MB`) | **~62.8 MiB** (`65.7–65.9 MB`) | Windows Calculator shares system WinUI DLLs across OS processes |
| **Active Idle Threads** | **20 threads** | **27 threads** | Fewer background runtime threads in `calculator-rs` |

---

## All Eight Workspaces

Switch effortlessly between everyday calculation, conversions, programming, graphing, formulas, live math notes, dates, and currencies.

<table>
  <tr>
    <td width="33%" align="center">
      <img src="docs/images/notes-dark.png" alt="Math Notes Workspace" />
      <br/>
      <strong>Math Notes</strong>
      <br/>
      <sub>Line-by-line evaluation, named variables, unit & currency mix, and live running Sum pill.</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/images/graph-light.png" alt="Graph Workspace" />
      <br/>
      <strong>Plot a Graph</strong>
      <br/>
      <sub>Multi-curve <code>f(x)</code>, <code>g(x)</code>, <code>h(x)</code> plotting with root detection, zoom, pan, and trace crosshair.</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/images/programmer.png" alt="Programmer Workspace" />
      <br/>
      <strong>Programmer</strong>
      <br/>
      <sub>8 to 64-bit signed/unsigned, HEX/DEC/OCT/BIN, bit-toggle grid, RoL/RoR/NAND/NOR, and ASCII readout.</sub>
    </td>
  </tr>
  <tr>
    <td width="33%" align="center">
      <img src="docs/images/formulas-dark.png" alt="Formulas Workspace" />
      <br/>
      <strong>Formulas</strong>
      <br/>
      <sub>Built-in finance, tax, and travel templates plus custom reusable JSON formulas.</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/images/converter.png" alt="Unit Converter Workspace" />
      <br/>
      <strong>Unit Converter</strong>
      <br/>
      <sub>Length, mass, temperature, area, volume, speed, time, data, pressure, energy, power, angle, and force.</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/images/dates-dark.png" alt="Date Calculation Workspace" />
      <br/>
      <strong>Date Calculation</strong>
      <br/>
      <sub>Exact calendar intervals, weekday lookup, and date addition/subtraction across years, months, and days.</sub>
    </td>
  </tr>
  <tr>
    <td width="33%" align="center">
      <img src="docs/images/currency-light.png" alt="Currency Converter Workspace" />
      <br/>
      <strong>Currency Converter</strong>
      <br/>
      <sub>Auto-refreshed Frankfurter rates on launch with ~30 searchable currencies, tonal Swap control, and live multi-currency table.</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/images/settings-light.png" alt="Settings Light Mode" />
      <br/>
      <strong>Settings (Light)</strong>
      <br/>
      <sub>Material 3 connected sections for theme, tonal shades, number formatting, shortcuts, and hardware keys.</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/images/settings-dark.png" alt="Settings Dark Mode" />
      <br/>
      <strong>Settings (Dark)</strong>
      <br/>
      <sub>Wallpaper seed extraction, zoom scaling, custom hex color picker, and floating snackbar confirmations.</sub>
    </td>
  </tr>
</table>

---

## Keyboard Shortcuts

| Key | Action | Scope |
| --- | --- | --- |
| `Enter` or `=` | Evaluate expression and record in history | Calculator |
| `Delete` or `Clear` | `CE` — clear last operand / entry | Calculator |
| `Escape` | `AC` — clear expression or close active panel | Global |
| `F9` or `±` | Negate current value or trailing operand (`+/-`) | Calculator |
| `Up` / `Down` | Cycle calculation history and restore draft | Calculator |
| `Ctrl+1` .. `Ctrl+8` | Switch between all 8 workspaces | Global |
| `Ctrl+Shift+C` | Copy current result to clipboard | Global |
| `Ctrl+Plus` / `Ctrl+Minus` | Adjust UI zoom (`Ctrl+0` resets) | Global |
| `F1` | Open Help & shortcut reference (`Ctrl+,` for Settings) | Global |

Custom shortcuts can be reassigned or cleared directly from **Settings**.

---

## Installation & Building from Source

### Prebuilt Releases

Download the latest release for your platform from [GitHub Releases](https://github.com/darshan-gowdaa/Calculator-rs/releases/latest):

- **Windows (x86_64 & ARM64)** — Run the self-extracting `setup.exe` for Start Menu, Uninstall entry, `App Paths`, integrated GPU preference, and optional calculator-key mapping, or use the portable `.zip`.
- **macOS (Apple Silicon & Intel)** — Portable `.app` bundle and executable archive (unsigned; right-click to open if Gatekeeper prompts).
- **Linux (x86_64 & ARM64)** — Portable `.tar.gz` archive containing binary, `.desktop` file, and application icon.

### Build Locally

Requires **Rust 1.98+** and a platform C/C++ toolchain:

```sh
cargo test --locked
cargo build --release --locked
```

On Windows, you can package the release binary, portable ZIP, self-extracting Rust installer, and SHA-256 checksums into `dist/`:

```powershell
./scripts/package.ps1
```

Additional guides live under [docs/](docs/): [User Guide](docs/USER_GUIDE.md), [Architecture](docs/ARCHITECTURE.md), [Formulas](docs/FORMULAS.md), [History & Backups](docs/HISTORY.md), [Installation](docs/INSTALLATION.md), [Updates](docs/UPDATES.md), and [Releasing](docs/RELEASING.md).

---

## Behavior & Privacy Notes

- **Offline first** — Calculations, history, formulas, and math notes stay on your machine under your app data directory (`app.ron`). The only external network requests are optional silent exchange-rate refreshes from `api.frankfurter.dev` at launch (falling back cleanly to bundled rates when offline) and user-requested GitHub avatar/update checks.
- **Calculator key & themed icon** — Assigning the calculator key writes only the current user's `AppKey\18` registry mapping and preserves any previous target so it can be restored later; some vendor keyboards handle launch keys in firmware or companion drivers instead of Windows `AppKey`. Dynamic taskbar icons recolor automatically from your selected seed color; Windows Explorer/taskbar icon caches may refresh on next sign-in or restart.
- **Verified self-updates & releases** — Release builds check `darshan-gowdaa/Calculator-rs` GitHub Releases (when manually triggered or opted in), verify `SHA256SUMS` and executable `--version` output before staging, and preserve the previous binary for one-click rollback.

---

## Star History

<a href="https://www.star-history.com/?repos=darshan-gowdaa%2FCalculator-rs&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=darshan-gowdaa/Calculator-rs&type=date&theme=dark&legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=darshan-gowdaa/Calculator-rs&type=date&legend=top-left" />
    <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=darshan-gowdaa/Calculator-rs&type=date&legend=top-left" />
  </picture>
</a>

## License

Licensed under the MIT License. See [LICENSE](LICENSE) and [licenses/](licenses/) for third-party notices.
