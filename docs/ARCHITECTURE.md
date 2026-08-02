# Architecture

The application is split into a boring, testable center and thin hardware edges:

```text
Cardputer keyboard ──> Input adapter ──> Editor / file commands
                                            │
Cardputer display  <── View model <─────────┤
                                            │
microSD FAT32      <── Storage adapter <────┘
Wi-Fi HTTP (later) <── Authenticated API
```

`pda-core` never knows which board it runs on. This is useful because the Cardputer and Cardputer
Advanced keyboards are electrically different, while editing and filename rules are identical.

## Secure-by-design decisions

- Treat keyboard, SD contents, filenames, and future HTTP requests as untrusted input.
- Only simple Markdown basenames are accepted; paths, traversal, alternate extensions, and control
  characters are rejected.
- Save to a sibling temporary file and rename it, preserving the previous file until a complete
  replacement exists.
- Never format an SD card automatically after a mount failure.
- Keep Wi-Fi disabled until explicitly configured. Do not compile credentials into firmware or
  commit them. The planned file server binds only after local opt-in, uses a random per-device
  token, limits request/file sizes, and exposes only `/notes`.
- Rust `unsafe` is forbidden in application crates. Any unavoidable ESP-IDF FFI remains confined to
  the hardware adapter and is documented at each call site.

## Hardware facts (original Cardputer)

- MCU: ESP32-S3 (Xtensa), 240×135 ST7789 display.
- microSD SPI: SCK 40, MISO 39, MOSI 14, CS 12.
- keyboard selector outputs: GPIO 8, 9, 11; inputs: GPIO 13, 15, 3, 4, 5, 6, 7.

These values come from M5Stack's current official examples and keyboard implementation. They belong
in one board module rather than being scattered through the application.

