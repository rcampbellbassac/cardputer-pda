# Cardputer PDA

A small, keyboard-first Markdown notebook for the original M5Stack Cardputer, written in Rust.
The goal is twofold: make a genuinely useful pocket PDA and keep the code approachable enough to
learn embedded Rust one layer at a time.

## Status: milestone 1 — hardware hello

- Tested, hardware-independent UTF-8 editor model
- Safe Markdown filename validation (including traversal prevention)
- Desktop CRUD simulator with atomic replacement
- Reproducible VS Code tasks and pinned project structure
- Native Rust/ESP-IDF firmware builds and boots on an original 8 MB Cardputer
- ST7789 display framebuffer and original GPIO keyboard scanner

The current device image is a non-destructive hardware test: it does not touch the SD card or enable
Wi-Fi. The next milestone connects the tested core to FAT32 storage and the on-device file
list/editor. The Advanced model will be a separate adapter because its keyboard uses a TCA8418
controller.

## Try the storage core now

```sh
cargo test --workspace
cargo run -p cardputer-pda-simulator -- write journal "# First entry"
cargo run -p cardputer-pda-simulator -- list
cargo run -p cardputer-pda-simulator -- read journal
cargo run -p cardputer-pda-simulator -- delete journal
```

The simulator's `sdcard/notes` folder behaves like the future `/notes` folder on a FAT32 card.

## Project map

- `crates/pda-core`: editor state and untrusted filename validation; no hardware dependencies.
- `crates/pda-simulator`: fast desktop feedback for SD-style CRUD behavior.
- `docs/ARCHITECTURE.md`: boundaries and security decisions.
- `docs/ROADMAP.md`: small, testable milestones.

## Development setup

Open this folder in VS Code and install the recommended extensions. Run **Terminal → Run Task →
Test core**. Firmware commands will use the Espressif environment from `~/export-esp.sh`.

The first-time machine setup uses Espressif's standard tools (`espup`, `espflash`, and `ldproxy`). To
reproduce it on another Debian/Ubuntu computer, see `docs/SETUP.md`.

The project is dual-licensed under MIT or Apache-2.0.
