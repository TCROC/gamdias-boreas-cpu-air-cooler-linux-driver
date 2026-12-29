#!/usr/bin/env bash
# Builds and installs the driver. Run it as yourself: only the steps that
# copy files into the system and start the service use sudo.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

if [[ $EUID -eq 0 ]]; then
    echo "Run this without sudo. It asks for your password when needed." >&2
    exit 1
fi

cargo build --release --locked
target=$(cargo metadata --format-version 1 --no-deps --offline |
    sed -E 's/.*"target_directory":"([^"]*)".*/\1/')

# The service hides every system file that it does not list, so make sure that
# it lists each shared library this build needs.
while read -r library; do
    if [[ ! -e $library ]] || ! grep -qxF "BindReadOnlyPaths=$library" install/boreas.service; then
        echo "install/boreas.service does not list a library this build needs: $library" >&2
        exit 1
    fi
done < <(ldd "$target/release/boreas" | grep -oE '/[^ ]+' | sed 's#^/lib/#/usr/lib/#')

# This folder is all the service can see, so nothing else belongs in it.
sudo install -o root -g root -m 755 -d /usr/local/lib/boreas
sudo install -o root -g root -m 755 "$target/release/boreas" /usr/local/lib/boreas/boreas
sudo install -o root -g root -m 644 install/99-boreas.rules /etc/udev/rules.d/99-boreas.rules
sudo install -o root -g root -m 644 install/boreas.service /etc/systemd/system/boreas.service

sudo udevadm control --reload
sudo udevadm trigger --action=change --subsystem-match=hidraw --settle
sudo systemctl daemon-reload

if [[ ! -e /dev/boreas ]]; then
    echo "The files are installed, but no supported display was found (see: lsusb | grep 1b80)." >&2
    exit 1
fi

sudo systemctl enable boreas.service
sudo systemctl restart boreas.service
sleep 2
systemctl --no-pager --lines=5 status boreas.service
