<div align="center">

![calculator-rs — Tonal Blue Cover](docs/images/readme-hero.svg)

<br/>

  <sub>What is calculator-rs? Its a fast, offline-first desktop calculator written in Rust with GPU-accelerated GPUI rendering and a clean Material 3 Expressive Tonal Blue look. Runs completely on your machine without collecting your data!</sub>
  <br/>

<br/>

<p align="center">
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases">
    <img src="https://shieldcn.dev/github/downloads/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=F59E0B&valueColor=18181B&logo=github&logoColor=FBBF24" alt="Downloads"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/stargazers">
    <img src="https://shieldcn.dev/github/stars/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=8B5CF6&valueColor=FFFFFF&logo=github&logoColor=C4B5FD" alt="Stars"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/network/members">
    <img src="https://shieldcn.dev/github/forks/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=10B981&valueColor=052E16&logo=git&logoColor=6EE7B7" alt="Forks"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest">
    <img src="https://shieldcn.dev/github/release/darshan-gowdaa/Calculator-rs.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=0078D4&valueColor=FFFFFF&logo=githubactions&logoColor=FFFFFF" alt="Release"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest">
    <img src="https://shieldcn.dev/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-06B6D4.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=06B6D4&valueColor=083344" alt="Platforms"/>
  </a>
  <a href="Cargo.toml">
    <img src="https://shieldcn.dev/badge/Rust-1.98%2B-F43F5E.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=F43F5E&valueColor=FFFFFF&logo=rust&logoColor=FDA4AF" alt="Rust 1.98+"/>
  </a>
  <a href="LICENSE">
    <img src="https://shieldcn.dev/badge/License-MIT-EC4899.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=18222D&labelTextColor=F8FAFC&color=EC4899&valueColor=FFFFFF" alt="MIT License"/>
  </a>
</p>

<p align="center">
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest">
    <img src="https://shieldcn.dev/badge/Download-Latest%20Release-0078D4.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=0F1722&labelTextColor=93C5FD&color=0078D4&valueColor=FFFFFF" alt="Download Latest Release"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest/download/calculator-rs-v0.1.0-windows-x86_64-setup.exe">
    <img src="https://shieldcn.dev/badge/Windows%20x64-Setup%20(.exe)-10B981.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=18222D&labelTextColor=6EE7B7&color=10B981&valueColor=052E16" alt="Windows Setup Installer"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest/download/calculator-rs-v0.1.0-windows-x86_64.zip">
    <img src="https://shieldcn.dev/badge/Windows%20x64-Portable%20(.zip)-8B5CF6.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=18222D&labelTextColor=C4B5FD&color=8B5CF6&valueColor=FFFFFF" alt="Windows Portable ZIP"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest/download/calculator-rs-v0.1.0-macos-aarch64.tar.gz">
    <img src="https://shieldcn.dev/badge/macOS-Apple%20Silicon%20%2F%20Intel-06B6D4.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=18222D&labelTextColor=67E8F9&color=06B6D4&valueColor=083344" alt="macOS Archive"/>
  </a>
  <a href="https://github.com/darshan-gowdaa/Calculator-rs/releases/latest/download/calculator-rs-v0.1.0-linux-x86_64.tar.gz">
    <img src="https://shieldcn.dev/badge/Linux-x64%20%2F%20ARM64-F59E0B.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=18222D&labelTextColor=FDE68A&color=F59E0B&valueColor=18181B" alt="Linux Archive"/>
  </a>
  <a href="https://www.darshan-gowdaa.tech/">
    <img src="https://shieldcn.dev/badge/Website-darshan--gowdaa.tech-F43F5E.svg?mode=dark&radius=999&font=geist&split=true&height=30&fontSize=13&labelColor=18222D&labelTextColor=FDA4AF&color=F43F5E&valueColor=FFFFFF" alt="Developer Website"/>
  </a>
</p>

</div>

> [!NOTE]
> No account needed and your calculations stay on your own machine in `app.ron`. The only network calls are optional startup exchange-rate sync from `api.frankfurter.dev` (with an offline fallback table) and opt-in update checks against GitHub Releases.

> [!TIP]
> Always download prebuilt binaries directly from the [releases page](https://github.com/darshan-gowdaa/Calculator-rs/releases) of this repo and verify them with `SHA256SUMS`. On Windows, you can bind your physical Calculator keyboard key (`AppKey 18`) right inside the onboarding flow or **Settings**.

**Full documentation:** [User Guide](docs/USER_GUIDE.md) | [Architecture](docs/ARCHITECTURE.md) | [Updates](docs/UPDATES.md) | [Releasing](docs/RELEASING.md)

---

## How to install?

1. Open the [latest release](https://github.com/darshan-gowdaa/Calculator-rs/releases/latest).
2. Download the package that matches your computer. On Windows 11/10 PCs, grab **Windows Setup (`.exe`)** for the Start Menu shortcut, integrated GPU preference, and optional hardware Calculator-key toggle, or grab the portable **`.zip`** if you prefer zero system changes.
3. Run the installer (or unzip anywhere) and open **calculator-rs**. No runtime frameworks or external installers are needed.
4. The first run greets you with a quick onboarding screen to pick your Material 3 palette and optionally claim your Windows Calculator key. All your existing history and formulas stay intact if you upgrade later.

| Build | Use it when |
| --- | --- |
| **Windows Setup (`.exe`)** | Almost every Windows PC; registers Start Menu, `App Paths`, Uninstall, and integrated GPU preference. |
| **Windows Portable (`.zip`)** | You want a standalone binary folder you can drop anywhere with zero registry changes. |
| **macOS / Linux (`.tar.gz`)** | You run Apple Silicon / Intel macOS or Linux x64 / ARM64 (artifacts built cleanly on CI). |

---

## Dynamic Themes & Color Personalization

Tonal Blue (`#0078D4`) is only the starting point. **calculator-rs** generates full Material 3 **Tonal**, **Neutral**, and **Expressive** palettes from any hex color, built-in color swatches and shades, any image file, or your current Windows desktop wallpaper — and automatically recolors your window and shortcut icons to match.

<div align="center">
  <img src="docs/images/theme-palettes.svg" alt="Material 3 Expressive Themes Showcase" />
</div>

<br/>

## Some Preview (Tonal Blue Showcase)

The default theme uses Material 3 **Tonal Blue (`#0078D4`)** across dark, light, compact, and high-contrast modes, adapting smoothly from a tight desktop pad (`420 x 650`) to an expanded workspace with inline history (`1200 x 810`).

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

## All Eight Workspaces

Everything sits one click (`Ctrl+1` .. `Ctrl+8`) away without switching apps.

<table>
  <tr>
    <td width="33%" align="center">
      <img src="docs/images/notes-dark.png" alt="Math Notes Workspace" />
      <br/>
      <strong>Math Notes</strong>
      <br/>
      <sub>20%+ faster zero-alloc line evaluation, live named variables, inline mixed units & currency, and running Sum pill.</sub>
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

## calculator-rs vs. Windows Calculator

Measured side by side on the same Windows 11 x86_64 machine comparing **calculator-rs v0.1.0** (Rust + GPUI + `mimalloc`) against **Microsoft Windows Calculator (`11.2607.0.0`, X64)**.

### Features

| Capability | calculator-rs v0.1.0 | Windows Calculator (`11.2607.0.0`) |
| --- | --- | --- |
| Standard, Scientific, Programmer, Graphing, Date, Currency & 13 Unit Categories | Yes (all 8 workspaces) | Yes (all equivalent modes & converters) |
| Exact Decimal Precision & Fraction Display | 28-digit fixed `Decimal` + mixed fractions (`= 1 2/3`) | Arbitrary/32+ digit float + decimal output only |
| Interactive Math Notes (variables, inline mixed units & currency, running Sum) | Built in (`Ctrl+6`, 20%+ lighter cached evaluation) | Not included |
| Custom Reusable Formulas & Built-in Finance Templates | Built in (`Ctrl+5`, JSON import/export) | Not included |
| Live Multi-Currency & All-Unit Comparison Table | Built in (scrollable ~30-currency list + live comparisons) | Single source-to-target conversion only |
| Numpad / Keyboard On-Screen Key Animation | M3 Expressive shape morph & tonal flash on keypress | Standard focus/hover highlight only |
| Dynamic Material 3 Expressive Theming | Tonal / Neutral / Expressive styles, wallpaper/image seed extraction, hex picker, auto-recolored taskbar icon | Light / Dark / System accent tint only |
| Keyboard Navigation & Shortcut Customization | Rebindable `Ctrl+1`..`8`, `Up`/`Down` history recall, `F9` negate, `Delete` `CE` | Fixed shortcuts only |
| Always on Top & Compact Window | Supported (`420 x 650` compact to `1200 x 810` expanded) | Keep-on-top compact mode supported |
| Hardware Windows Calculator Key (`AppKey 18`) Assignment | Built-in detection, toggle & restore in Welcome/Settings | Default target only |
| Cross-Platform Support | Windows (x64/ARM64), macOS (Intel/Apple Silicon), Linux (x64/ARM64) | Windows only |

### Memory, Size & Startup Comparison

Values reflect 3 consecutive launch passes measured at idle (~1.8s after window handle creation) on Windows 11 x86_64:

| Metric | calculator-rs v0.1.0 | Windows Calculator (`11.2607.0.0`) | Notes |
| --- | --- | --- | --- |
| **Installer / Package Size** | **6.3 MiB** (`6,628,510 B` setup) / **5.9 MiB** (`.zip`) | **18.2 MiB** (`19,065,228 B` Appx package) | Pre-installed Store Appx also relies on shared OS XAML/WinUI frameworks |
| **Installed Binary Footprint** | **14.0 MiB** (`14,672,384 B` single `.exe`) | **18.2 MiB** Appx + system WinUI runtime | Standalone LTO binary with zero OS framework dependencies |
| **Cold / Warm Launch to Window** | **321 ms** cold / **193 ms** warm (`192–194 ms`) | **216 ms** median | Measured via `MainWindowHandle` ready time |
| **Working Set RAM (Idle)** | **~97.5 MiB** (`101.9–102.5 MB`) | **~112.2 MiB** | `mimalloc` + deferred workspace inputs (`WorkingSet64`) |
| **Active Idle Threads** | **21 threads** | **27 threads** | Fewer background runtime threads in `calculator-rs` |

---

## FAQ

**Q: Does this send my calculations or notes anywhere?**

A: Nope. Everything you compute, pin, write in Math Notes, or save in custom formulas lives locally in `app.ron` inside your user data folder. It works completely offline.

**Q: How does auto currency updating work?**

A: When you launch **calculator-rs**, it refreshes exchange rates silently from `api.frankfurter.dev`. If you are offline or the server is unreachable, it seamlessly falls back to the cached/bundled rates table.

**Q: The physical Calculator key on my keyboard still opens Windows Calculator, why?**

A: Some vendor keyboards handle media/launch keys inside proprietary keyboard firmware or companion software instead of the standard Windows `AppKey\18` registry entry. For standard keyboards, toggling the Calculator key in Welcome or Settings works out of the box and preserves your original mapping so you can restore it anytime.

**Q: Are animations laggy on battery or remote desktop?**

A: Nope — **calculator-rs** reads your Windows reduced-motion accessibility setting automatically, prefers your integrated GPU (`GpuPreference=1`), and lets you toggle animations cleanly at any time.

**Q: How do self-updates and rollback work?**

A: Open **About -> Check for updates** (or choose automatic Notify / Install). Before touching anything, **calculator-rs** verifies `SHA256SUMS`, checks executable byte size & `--version` output, and saves a copy next to the executable so you can one-click restore the previous version if you ever want to go back.

**Q: Can I contribute or customize it?**

A: Ofc! Fork it, tweak it, and open a PR against `main`. All checks run cleanly across Windows, Ubuntu, and macOS via GitHub Actions.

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

---

## How to build it yourself

You only need this if you want to tweak the code or inspect the internals.

### What you need

- Windows, macOS, or Linux desktop
- **Rust 1.98+** (`rustup update stable`) and a native C/C++ build toolchain (`MSVC` on Windows, `clang` + GTK/Wayland/X11 dev headers on Linux, Xcode CLT on macOS)

### Steps

```sh
git clone https://github.com/darshan-gowdaa/Calculator-rs.git
cd Calculator-rs
cargo test --locked
cargo build --release --locked
```

On Windows, package the standalone binary, portable ZIP, self-extracting Rust installer, and `SHA256SUMS` into `dist/`:

```powershell
pwsh -NoProfile -File scripts/package.ps1
```

### Check your change

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

Use `--locked` so CI and local builds stay 100% deterministic.

---

## Forking calculator-rs

Forks are welcome — that is what open source is for. Just keep two simple things in mind:

- **Keep attribution.** Retain the MIT copyright notice in [LICENSE](LICENSE) and third-party notices under [licenses/](licenses/).
- **Keep it honest.** If you redistribute builds, update `REPOSITORY` in `src/updater.rs` to point to your own release repository so self-update never points to the wrong fork.

## License

Licensed under the MIT License. Created and maintained by [Darshan Gowda G S](https://github.com/darshan-gowdaa) ([darshan-gowdaa.tech](https://www.darshan-gowdaa.tech/)). See [LICENSE](LICENSE) and [licenses/](licenses/) for full legal notices.
