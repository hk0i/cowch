#!/bin/sh
# Downloads hero portraits and role icons from overwatch.blizzard.com into icon-sources/ (git-ignored).
# Rank tier icons are not published there; add them by hand as icon-sources/rank/<tier>.png.
set -eu
out="${1:-icon-sources}"
site="https://overwatch.blizzard.com/en-us"
mkdir -p "$out/hero" "$out/role"
page=$(curl -fsSL "$site/heroes/")
echo "$page" | grep -o 'alt="[^"]*" slot="media" src="https://d15f34w2p8l1cc.cloudfront.net/overwatch/[^"]*\.png"' |
  sed -E 's/alt="([^"]*)".*src="([^"]*)"/\1 \2/' | sort -u |
  while read -r name url; do curl -fsSL -o "$out/hero/$name.png" "$url"; done
curl -fsSL "$site/season/" | grep -o 'https://blz-contentstack-images.akamaized.net/[^"]*/\(Tank\|Damage\|Support\)\.svg' | sort -u |
  while read -r url; do
    role=$(basename "$url" .svg | tr 'A-Z' 'a-z')
    # White glyph on black, like the in-game white glyph on a darker team colour.
    curl -fsSL "$url" | sed 's|width="40" height="40"|width="128" height="128"|; s|viewBox="0 0 40 40" fill="none"\([^>]*\)>|&<rect width="40" height="40" fill="black"/>|' >"$out/role/$role.svg"
    # macOS sips rasterises SVG without extra tools.
    sips -s format png "$out/role/$role.svg" --out "$out/role/$role.png" >/dev/null
    rm "$out/role/$role.svg"
  done
echo "heroes: $(ls "$out/hero" | wc -l), roles: $(ls "$out/role" | wc -l)"
