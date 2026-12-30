#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
bin=${1:-target/release/crabtv}
version=$("$bin" version)
deb="crabtv_${version/-/\~}_amd64.deb"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
root=$tmp/package
install -Dm755 "$bin" "$root/usr/bin/crabtv"
install -Dm644 web/assets/crabtv.png "$root/usr/share/pixmaps/crabtv.png"
install -Dm644 web/assets/boot.wav "$root/usr/share/crabtv/boot.wav"
install -Dm644 apps.json "$root/usr/share/crabtv/apps.json"
install -Dm644 scripts/crabtv.desktop "$root/usr/share/applications/crabtv.desktop"
mkdir "$root/DEBIAN"
install -Dm755 scripts/prerm "$root/DEBIAN/prerm"
install -Dm755 scripts/verify "$root/usr/lib/crabtv/verify"
install -Dm755 scripts/update "$root/usr/lib/crabtv/update"
install -Dm644 scripts/release.pem "$root/usr/share/crabtv/release.pem"
install -Dm755 scripts/session "$root/usr/lib/crabtv/session"
install -Dm644 scripts/crabtv-session.desktop "$root/usr/share/xsessions/crabtv.desktop"
install -Dm644 scripts/openbox.xml "$root/usr/share/crabtv/openbox.xml"
cat > "$root/DEBIAN/control" <<EOF
Package: crabtv
Version: ${version/-/\~}
Architecture: amd64
Maintainer: CrabTV <MHAlberto@users.noreply.github.com>
Depends: xdotool, wireplumber, procps, coreutils, pipewire-bin, openbox, lxpolkit, pkexec, curl, openssl, ca-certificates, jq, x11-xserver-utils, x11-utils, accountsservice
Recommends: gnome-control-center
Description: Lanzador multimedia con mando web para sesiones Xorg
 Requiere Google Chrome para Linux instalado por separado.
EOF
dpkg-deb --root-owner-group -Zxz --build "$root" "$deb"
dpkg-deb -x "$deb" "$tmp/check"
export XDG_CONFIG_HOME=$tmp/config
cli=$tmp/check/usr/bin/crabtv
"$cli" xdg-on
"$cli" xdg-on
test -f "$XDG_CONFIG_HOME/autostart/crabtv.desktop"
"$cli" xdg-off
"$cli" xdg-off
test ! -f "$XDG_CONFIG_HOME/autostart/crabtv.desktop"
sha256sum "$deb" > SHA256SUMS
sha256sum -c SHA256SUMS
