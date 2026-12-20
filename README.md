# cpu-mem-overlay

A tiny always-on-top Windows overlay that shows current CPU and memory usage. Borderless, click-through, and quiet when idle (event-loop parks between ticks).

Written in Rust with [`eframe`/`egui`](https://github.com/emilk/egui) and [`sysinfo`](https://github.com/GuillaumeGomez/sysinfo).

## Features

- Two-line readout: `CPU: NN%` and `MEM: NN%`, refreshing on a fixed cadence (default 1000 ms).
- RTSS-style bold, outlined text that stays readable on any background.
- Behaves like an on-screen display: always on top, click-through, never takes focus, no taskbar button or Alt+Tab entry, and restores itself if minimized.
- Tray icon with an `Exit` menu item.
- Anchored by default to the bottom-right of the primary monitor's work area (taskbar-aware), with bottom-left available via config.
- Fully configurable via a `cpu-mem-overlay.toml` file dropped next to the executable. All keys optional; missing or invalid values silently fall back to defaults.

## Prerequisites

You need Windows 11 x64 and:

| Tool | Why it is needed |
|------|------------------|
| Rust 1.92 or newer (stable) | Compiles the project; includes `cargo`, Rust's build tool and package manager |
| Visual Studio Build Tools with the **Desktop development with C++** workload | Provides the linker and Windows SDK that Rust uses on Windows |

You don't need to install any Rust packages yourself. `cargo` downloads the ones listed in `Cargo.toml` on the first build, so that build needs an internet connection.

### Step 1: Install the C++ build tools

Skip this step if you already have Visual Studio with the **Desktop development with C++** workload. Otherwise, run this in PowerShell and accept the administrator prompt. It is a download of several GB.

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

To install it by hand instead, download **Build Tools for Visual Studio** from <https://visualstudio.microsoft.com/downloads/> and select **Desktop development with C++** in the installer.

### Step 2: Install Rust

```powershell
winget install --id Rustlang.Rustup -e
```

Or download and run the installer from <https://rustup.rs>, accepting the default options.

### Step 3: Check the installation

Terminals that were already open don't know about Rust yet. Close them and open a **new** PowerShell window. If you use the terminal inside VS Code or another editor, close and reopen the whole editor, not just the terminal tab. Then run:

```powershell
rustup default stable
rustc --version
cargo --version
```

`rustc` should report 1.92 or newer. If it is older, run `rustup update stable`.

### Troubleshooting

- **`rustup` or `cargo` is not recognized**: the terminal was opened before Rust was installed. Restart it (and your editor, if the terminal is inside one). If it still fails, check that `%USERPROFILE%\.cargo\bin` is in your `PATH`.
- **`linker 'link.exe' not found`**: the C++ workload from step 1 is missing. Run the Visual Studio Installer, choose **Modify**, and add it.

## Build & run

Run these from the repository root:

```powershell
cargo build --release
cargo run --release
```

To close the overlay, right-click its tray icon and choose `Exit`.

The overlay is a regular topmost window, so it shows over the desktop, apps, and borderless or windowed games, but not over games in exclusive fullscreen.

## Configuration

Place `cpu-mem-overlay.toml` in the same directory as the built `cpu-mem-overlay.exe`:

```toml
refresh_interval_ms = 1000          # min 100
startup_position    = "bottom_right" # "bottom_right" or "bottom_left"
anchor_position     = [100, 100]     # optional exact virtual-screen pixels; off-screen rolls back to startup_position
background_color    = "#00000000"   # RGBA hex; alpha 00 = fully transparent
font_color          = "#FFFFFF"     # RGBA hex; black "#000000", white "#FFFFFF"
font_size           = 12.0          # max 256
draggable           = false         # click-drag to reposition for the session; true disables click-through
```

Behavior:

- Missing file → all defaults.
- Unparseable TOML → all defaults.
- Per-key invalid value → that key reverts to default; siblings still apply.
- Unknown keys are ignored (forward-compatible).
- Errors are silent — no log file, no on-screen indicator. Debug typos by observing whether the setting visibly took effect.

## Tests

```powershell
cargo test                              # all
cargo test cpu_some_hundred             # single test by substring
cargo clippy --all-targets -- -D warnings
cargo fmt
```

GUI behavior (borderless, always-on-top, anchor) is verified by eye against `specs/001-cpu-mem-overlay/contracts/ui-contract.md`.

## Project layout

Single-binary crate. The whole feature lives in `src/`:

- `src/main.rs` — window setup, `OverlayApp` (`impl eframe::App`), refresh loop, primary work-area lookup.
- `src/overlay_window.rs` — Win32 styles and timer that keep the overlay topmost and out of the app switcher.
- `src/osd_text.rs` — bold, outlined text rendering.
- `src/tray.rs` — tray icon and its `Exit` menu.
- `src/config.rs` — TOML parsing, validation, and defaults.
- `specs/` — Spec Kit artifacts (`spec.md`, `plan.md`, `tasks.md`) for each feature.
- `.specify/memory/constitution.md` — project gates (Rust best practices, unit tests, self-review, green tests).

## License

[MIT](LICENSE)
