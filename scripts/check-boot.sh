#!/bin/bash
# Disposable Ubuntu CI only, inside a private mount namespace.
set -euo pipefail
[[ ${1:-} = ci && $EUID = 0 && $SUDO_UID -ge 1000 ]]
[[ "$(readlink /proc/self/ns/mnt)" != "$(readlink /proc/1/ns/mnt)" ]]
test ! -e /var/lib/crabtv/boot.json
mkdir -p /etc/gdm3
mount -t tmpfs tmpfs /etc/gdm3
mount -t tmpfs tmpfs /etc/X11
echo /usr/sbin/gdm3 > /etc/X11/default-display-manager
printf '[daemon]\n# AutomaticLoginEnable = true\n[security]\n' > /etc/gdm3/custom.conf
cp /etc/gdm3/custom.conf /etc/gdm3/before
busctl call org.freedesktop.Accounts /org/freedesktop/Accounts org.freedesktop.Accounts FindUserById x "$SUDO_UID"
readprop() {
 busctl get-property org.freedesktop.Accounts "/org/freedesktop/Accounts/User$SUDO_UID" org.freedesktop.Accounts.User "$1"
}
prev=$(readprop Session)
kind=$(readprop SessionType)
trap 'crabtv admin-off' EXIT
crabtv admin-on
grep -Fx "AutomaticLogin=$SUDO_USER" /etc/gdm3/custom.conf
test "$(readprop Session)" = 's "crabtv"'
test "$(readprop SessionType)" = 's "x11"'
crabtv tv-off
cmp /etc/gdm3/before /etc/gdm3/custom.conf
test "$(readprop Session)" = "$prev"
test "$(readprop SessionType)" = "$kind"
test ! -e /var/lib/crabtv/boot.json
