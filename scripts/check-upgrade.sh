#!/bin/bash
# CI only. Use a throwaway key for the unsigned candidate; never install that key.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && $XDG_CONFIG_HOME == "$RUNNER_TEMP/config" ]]
old=crabtv_0.1.0_amd64.deb
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
for file in "$old" "$old.sig"; do
  curl -fsSL --proto '=https' --retry 3 "https://github.com/MHAlberto/CrabTV/releases/download/v0.1.0/$file" -o "$tmp/$file"
done
bash scripts/verify "$tmp/$old" "$tmp/$old.sig" scripts/release.pem 0.1.0
sudo apt-get install -y "$tmp/$old"
crabtv xdg-on
mkdir -p "$XDG_CONFIG_HOME/crabtv"
echo '[{"id":"custom","name":"Favorito","url":"https://example.org/"}]' > "$XDG_CONFIG_HOME/crabtv/apps.json"
touch "$XDG_CONFIG_HOME/crabtv/muted"
cp -a "$XDG_CONFIG_HOME" "$tmp/before"
deb=$(echo ./crabtv_*_amd64.deb)
version=$(target/release/crabtv version)
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:prime256v1 -out "$tmp/key"
openssl pkey -in "$tmp/key" -pubout -out "$tmp/test.pem"
openssl dgst -sha256 -sign "$tmp/key" -out "$tmp/sig" "$deb"
if bash scripts/verify "$deb" "$tmp/sig" scripts/release.pem "$version"; then exit 1; fi
if bash scripts/verify "$deb" "$tmp/sig" "$tmp/test.pem" 0.0.0; then exit 1; fi
bash scripts/verify "$deb" "$tmp/sig" "$tmp/test.pem" "$version"
sudo apt-get install -y --only-upgrade "$deb"
test "$(crabtv version)" = "$version"
diff -ru "$tmp/before" "$XDG_CONFIG_HOME"
crabtv xdg-off
echo "Actualización 0.1.0 a $version verificada"
