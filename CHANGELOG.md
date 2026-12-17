# Changelog

All notable changes to **calculator-rs** are documented here.

## v0.1.0

### Highlights
- **Material 3 Expressive Tonal Blue UI**: Complete interface redesign built on GPUI with Material 3 color roles (`Tonal`, `Neutral`, and `Expressive`), dark/light/system/high-contrast modes, dynamic seed color extraction from custom images or Windows desktop wallpaper, and live window/taskbar icon recoloring.
- **Fast Startup & Low Footprint (`mimalloc`)**: Uses `mimalloc` global allocation, lazy workspace input entities, async HID probe, memoized formula/graph/notes evaluation, and fat LTO with size-optimized dependency compilation.
- **Responsive Compact & Expanded Windows**: Scales smoothly between a compact keypad view (`420 x 650`) and a full desktop workspace with inline history (`1200 x 810`), with smooth M3 motion that respects Windows reduced-motion settings.
- **All Eight Workspaces**:
  - **Standard & Scientific Calculator** with 28-digit exact `Decimal` precision, simplified fraction readouts, `2nd` layer functions, memory pills, and live keyboard/numpad key morph feedback.
  - **Unit Converter** across 13 categories including Angle conversion.
  - **Programmer Calculator** with 8/16/32/64-bit signed/unsigned support, HEX/DEC/OCT/BIN views, interactive bit grid, shifts/rotations, and ASCII readout.
  - **Graphing** (`f(x)`, `g(x)`, `h(x)`) with zoom, pan, trace crosshair, and root detection.
  - **Formulas** with built-in finance, tax, and travel templates plus JSON import/export.
  - **Math Notes** with named variables, inline mixed units/currencies, and a live running Sum pill.
  - **Date Calculation** for exact calendar intervals and calendar date arithmetic.
  - **Currency Converter** with automatic startup rate refreshes from `api.frankfurter.dev`, offline bundled fallback, tonal swap control, and a full searchable comparison table.
- **Windows Integration & Packaging**: Pure-Rust self-extracting setup installer (`tools/setup`) and cross-platform packager (`tools/packager`), Start Menu and Apps registration, integrated-GPU power preference (`GpuPreference=1`), Always on Top window pin, and optional Windows Calculator Key (`AppKey 18`) assignment and restoration.
- **Verified Self-Updates & Data Preservation**: Opt-in GitHub Releases updater with SHA-256 + executable version verification, rollback support, and automatic migration for legacy history and formula backups.
