# Development setup

This project uses Cargo directly rather than PlatformIO. That keeps the application in one language
and uses ESP-IDF for the mature Wi-Fi and FAT filesystem services we will need.

## One-time Linux setup

```sh
sudo apt install cmake ninja-build flex bison gperf ccache libffi-dev libssl-dev \
  dfu-util libusb-1.0-0 libudev-dev python3-pip python3-venv
cargo install espup espflash ldproxy
espup install
```

Every new terminal that builds firmware needs:

```sh
source ~/export-esp.sh
```

The VS Code firmware tasks do this automatically.

## Build and flash

With the Cardputer connected over USB:

```sh
cd firmware
source ~/export-esp.sh
cargo check
cargo build --release
espflash flash --port /dev/ttyACM0 target/xtensa-esp32s3-espidf/release/cardputer-pda-firmware
espflash monitor --port /dev/ttyACM0
```

Flashing replaces the application currently installed in internal flash. It does not erase or
format the microSD card. The current hardware-test image never accesses the microSD card.

## Recovery

If automatic reset into the bootloader fails, switch the Cardputer off, hold the `G0` button, switch
it on while still holding `G0`, then release the button and rerun the flash command.
