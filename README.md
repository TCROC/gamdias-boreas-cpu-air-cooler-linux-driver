# BOREAS cooler display for Linux

Shows the CPU temperature on the digital display of GAMDIAS BOREAS air coolers, including the Rosewill RWGCM2-51D.

This is a modified fork of [yanfuzhou/gamdias-boreas-cpu-air-cooler-linux-driver](https://github.com/yanfuzhou/gamdias-boreas-cpu-air-cooler-linux-driver) (changed December 2026). It is unofficial, and not affiliated with GAMDIAS or Rosewill.

| CPU Air Cooler | USB ID | Status |
|-|-|-|
| Rosewill RWGCM2-51D | `1B80:B554` | Tested with this fork |
| [GAMDIAS BOREAS M2-51D](https://www.gamdias.com/en/component/cooler/BOREAS_M2-51D) | `1B80:B554` | Supported by the original, not retested |
| [GAMDIAS BOREAS P2-62D](https://www.gamdias.com/en/component/cooler/BOREAS_P2-62D) | `1B80:B53A` | Supported by the original, not retested |

## What this fork changes

- No third-party packages, only the Rust standard library.
- The driver runs as a temporary, unprivileged user. systemd opens the display and hands over the connection, so the driver cannot open any hardware device or reach the network. It runs in its own nearly empty filesystem: it sees itself, the three shared libraries it needs, and what systemd provides (`/sys`, `/proc`, basic `/dev` entries and the logging sockets), but no other files or programs on the system.
- The display blinks when the CPU stays hot. This replaces the desktop notification, which could crash the driver.
- It starts, stops and reconnects along with the display.
- Options replace the JSON configuration file. Switching between temperature and fan speed on a timer was removed.

## Install

Needs Rust 1.85 or newer, and systemd 254 or newer.

```bash
./install/install.sh
```

Run it without `sudo`; it asks for your password when needed. It adds these files, and `./install/uninstall.sh` removes them:

- `/usr/local/lib/boreas/` (the program, in a folder that is all the service can see)
- `/etc/systemd/system/boreas.service`
- `/etc/udev/rules.d/99-boreas.rules`

The library paths in `boreas.service` are for Debian, Ubuntu and Pop!_OS on x86-64. The installer stops if they do not fit your system.

To update, pull the new version, review it, and run `install.sh` again.

## Settings

Run `sudo systemctl edit --full boreas`, change the `ExecStart=` line, then run `sudo systemctl restart boreas`. Running `install.sh` again restores the defaults.

| Option | Effect |
|-|-|
| `--fahrenheit` | Show °F instead of °C |
| `--fan` | Show the CPU fan speed instead of the temperature |
| `--alarm CELSIUS` | Blink after 3 seconds at or above this temperature (the service uses 95) |

## Troubleshooting

```bash
systemctl status boreas      # is it running?
journalctl -u boreas -b      # messages since boot
ls -l /dev/boreas            # was the display found?
```

To try it without installing, stop the service, then:

```bash
cargo build --release
sudo setfacl -m u:$USER:rw /dev/hidrawN      # N: see grep BOREAS /sys/class/hidraw/*/device/uevent
./target/release/boreas --device /dev/hidrawN --test
```

## Fan speed

The display only shows what it is sent. Fan speed comes from the motherboard, and Linux often needs an extra kernel module to read it. `--fan` uses the first fan of the first supported sensor chip, which may not be the CPU fan on every motherboard.

### Gigabytes Motherboards (IT87)

Gigabytes motherboards often use the IT87 Super I/O chip which requires a third-party driver:

```bash
# This is tested on Gigabytes B550M Gaming X Wifi 6 Motherboard
# Clone and install the driver
git clone https://github.com/frankcrawford/it87.git
cd it87
sudo ./dkms-install.sh

# Load the module
sudo modprobe it87 ignore_resource_conflict=1

# Make it load on boot
echo "it87" | sudo tee /etc/modules-load.d/it87.conf
echo "options it87 ignore_resource_conflict=1" | sudo tee /etc/modprobe.d/it87.conf

# Verify fan sensors appear
cat /sys/class/hwmon/hwmon*/name | grep it8689
```

### Other Motherboards

Run `sudo sensors-detect` from the `lm-sensors` package to identify and load the correct driver for your hardware.

## Protocol Documentation

The USB HID protocol was reverse-engineered from the Windows [ZEUS CAST](https://drive.google.com/drive/folders/10FubPWd7OuR8bmZIC5IZPwABQP7xhAXr) application.

### Packet Structure

| Byte | Field | Description |
|------|-------|-------------|
| 0 | Header | `0x3A` |
| 1 | Header | `0xB5` |
| 2 | Command | `0x01` |
| 3-6 | Digits | Display digits (0-9 or 0x20 for blank) |
| 7 | Decimal | `0x01` = show decimal point |
| 8 | Unit | `0x01` = Celsius, `0x00` = Fahrenheit |
| 9 | CPU Mode | `0x01` = CPU temp mode |
| 10 | Display Mode | `0x00` = temperature, `0x01` = fan |
| 11 | Flashing | `0x01` = flash display |
| 12 | Checksum | Sum of bytes 0-11 & 0xFF |

### Display Modes

**Temperature Mode** (byte 10 = 0x00):
- Digits represent value × 10 (e.g., 457 = 45.7°)
- Decimal point shown between digit 3 and 4
- Shows °C or °F icon based on byte 8

**Fan Mode** (byte 10 = 0x01):
- Digits represent RPM directly (e.g., 1234 = 1234 RPM)
- No decimal point
- Shows fan icon

## License

GNU General Public License v3.0 or later, see [COPYING](COPYING).

## Acknowledgments

- GAMDIAS BOREAS P2-62D Linux Driver by [Riaan Aspeling](https://github.com/RiaanAspeling/gamdias-boreas-P2-62D-linux)
- Protocol reverse-engineered from GAMDIAS [ZEUS CAST](https://drive.google.com/drive/folders/10FubPWd7OuR8bmZIC5IZPwABQP7xhAXr) Windows application
- Original Linux driver by [yanfuzhou](https://github.com/yanfuzhou/gamdias-boreas-cpu-air-cooler-linux-driver)
