<div align="center">

<img src="images/logo_512.png" alt="LullaDeck" width="120" />

# LullaDeck

### Windows system maintenance, repair, optimization, and real-time diagnostics suite

**Closed-source Windows utility built for fast system cleanup, recovery, service control, and live hardware telemetry.**

![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-0078D4?style=flat-square)
![Edition](https://img.shields.io/badge/Edition-Free%20%26%20PRO-00B4D8?style=flat-square)
![License](https://img.shields.io/badge/License-Proprietary-D4AF37?style=flat-square)

</div>

---

## Introduction

LullaDeck is built for Windows users, technicians, and power users who need direct control over system maintenance, repair, optimization, and live hardware monitoring without heavy background agents or fragmented tools. It combines everyday free utilities with optional PRO automation and deep diagnostics inside a single desktop interface.

## Overview

LullaDeck organizes Windows maintenance across dedicated sections for cleanup, app removal, SFC/DISM/CHKDSK repairs, services and startup entries, real-time system metrics, appearance customization, Windows tweaks, Defender controls, and network diagnostics. It runs locally on Windows and supports multiple interface languages and theme modes.

## Features

### Cleanup and Deep Uninstallation
- Purge Recycle Bin contents, temporary folders, Prefetch data, and DNS cache.
- Clean Windows Update caches, legacy Windows.old folders, and browser/thumbnail caches.
- Inspect installed applications and perform deep uninstallation with leftover cleanup.

### System Repair and Services
- Run SFC integrity checks, DISM image health commands, and CHKDSK scheduling, or restart Windows Explorer.
- Inspect, start, stop, and configure Windows services and startup entries, including service profiles.
- Re-enable or adjust critical Start/Search services when needed.

### Real-Time System and Optimization
- Monitor CPU, memory, GPU, and network metrics in real time alongside system hardware details and reports.
- Apply reversible Windows appearance, taskbar, Explorer, and performance tweaks.
- Manage Windows Defender state, preferences, and exclusions, or configure DNS settings and network tests.

## Why Choose PRO

- **Deeper Cleanup and Automation**: Unlocks advanced cleanup tools, deep application uninstallation, scheduled maintenance, and service profiles.
- **Expanded Hardware Diagnostics and Reports**: Enables detailed hardware diagnostics and report exports in HTML and TXT formats.
- **Direct Creator Support**: Provides direct contact with the author and team for PRO license assistance.

## User Interface

LullaDeck features a sidebar navigation layout with a live status console, light and dark theme support (including automatic modes), accent color options, and built-in translations for French, English, and Spanish.

## Project Structure

- LullaDeck/
  - images/
  - cursors/
  - src/
    - main.rs
    - actions.rs
    - admin.rs
    - i18n.rs
    - services.rs
    - session.rs
    - systeme.rs
    - theme.rs
    - uninstaller.rs
  - Cargo.toml
  - installer.iss
  - README.md

| File | Responsibility |
| :--- | :--- |
| `src/main.rs` | Application state, navigation views, background workers, and UI rendering |
| `src/actions.rs` | Cleanup, repair, optimization, Defender, cursor, and network operations |
| `src/admin.rs` | Administrator elevation, token privileges, theme detection, and autorun |
| `src/i18n.rs` | Multilingual UI strings and action translations across supported languages |
| `src/services.rs` | Windows service enumeration/control, profiles, and startup management |
| `src/session.rs` | Local profile persistence, preferences, aliases/PATH history, and PRO license binding |
| `src/systeme.rs` | Real-time CPU/RAM/GPU/network sampling, hardware details, and report export |
| `src/theme.rs` | Theme palette, accent colors, font setup, and image texture loading |
| `src/uninstaller.rs` | Installer detection and safe removal of applications and leftovers |

## Getting Started

### Prerequisites
- Windows 10 or Windows 11 (x64)
- Rust toolchain (`cargo` and `rustc`) and `x86_64-pc-windows-gnullvm` target for building from source
- Inno Setup 6 (`ISCC.exe`) if building the installer package

### Clone the Repository

    git clone https://github.com/Johanes-mg/LullaDeck.git
    cd LullaDeck

### Build

    cargo build --release

### Run / Install

    cargo run --release

## Design and Performance Architecture

- Offloads system inspection, service actions, and cleanup tasks to background threads to keep the UI responsive.
- Uses native Windows APIs where available for service control, registry checks, and live system sampling.
- Caches loaded textures and UI state to avoid redundant work during rendering.
- Operates locally without telemetry or background tracking agents.

## Data Storage and Privacy

- Stores local session settings and license state under the user profile (`%APPDATA%\LullaDeck\session.json`).
- Does not collect or transmit personal telemetry data to external servers.
- Keep a backup of exported profiles or diagnostic reports if moving between machines.

## Permissions and Runtime Dependencies

- Administrator privileges are requested to manage system services, registry policies, network settings, and system-level maintenance tasks.
- Expects PNG assets under `images/` and optional `.cur`/`.ani` files under `cursors/` alongside the executable when packaged.

## Roadmap

- [ ] Expand automated diagnostic checks and report templates
- [ ] Add additional startup and service profile presets
- [ ] Refine multilingual coverage across all views and messages

## Contributing

Contributions and feedback are welcome through issues and pull requests on the repository.

1. Fork the repository on GitHub.
2. Create a new branch for your change.
3. Implement your changes cleanly and test on Windows.
4. Run a release build to verify there are no compilation errors.
5. Open a pull request describing your changes.

## Author and Contact

- **Creator**: **Johanes-mg**
- **Team**: **Lullaby**
- **WhatsApp**: [Contact via WhatsApp](https://wa.me/261387587959?text=Hello%20Johanes%2C%20I%20would%20like%20to%20get%20LullaDeck%20PRO.)
- **Repository**: [github.com/Johanes-mg/LullaDeck](https://github.com/Johanes-mg/LullaDeck)

## License

Proprietary closed-source software. All rights reserved by **Johanes-mg** (**Lullaby**). Unauthorized copying, modification, decompilation, or redistribution is prohibited.

<div align="center">

**LullaDeck — Maintenance, repair, optimization, and live diagnostics for Windows.**

*Colorons le monde au-delà des lignes.*

</div>
