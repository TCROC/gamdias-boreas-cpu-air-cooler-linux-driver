#!/usr/bin/env bash
# Removes everything that install.sh added.
set -euo pipefail

if [[ -e /etc/systemd/system/boreas.service ]]; then
    sudo systemctl disable --now boreas.service
fi
sudo rm -f /etc/systemd/system/boreas.service /etc/udev/rules.d/99-boreas.rules
sudo rm -rf --one-file-system /usr/local/lib/boreas
sudo systemctl daemon-reload
sudo udevadm control --reload
sudo udevadm trigger --action=change --subsystem-match=hidraw --settle
echo "Removed. The display keeps its last number until the PC is powered off."
