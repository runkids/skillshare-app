#!/usr/bin/env bash
# Compile the macOS app icon the way tauri-bundler does and check that it has a dark
# variant. The bundler only logs an error and ships the light icon.icns when actool is
# missing or older than Xcode 26, so a release build would not fail by itself.
# Needs macOS with Xcode 26 or later.
set -euo pipefail

icon="$(cd "$(dirname "$0")/.." && pwd)/src-tauri/icons/AppIcon.icon"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

actool --version --output-format human-readable-text
cp -R "$icon" "$out/Icon.icon"
mkdir "$out/car"
actool "$out/Icon.icon" --compile "$out/car" --app-icon Icon --include-all-app-icons \
  --accent-color AccentColor \
  --output-partial-info-plist "$out/info.plist" --output-format human-readable-text \
  --notices --warnings --enable-on-demand-resources NO --development-region en \
  --target-device mac --minimum-deployment-target 26.0 --platform macosx

info="$(assetutil --info "$out/car/Assets.car")"
for want in '"AssetType" : "Icon Image"' 'NSAppearanceNameDarkAqua'; do
  if ! grep -qF "$want" <<<"$info"; then
    echo "The compiled icon has no $want" >&2
    echo "$info" >&2
    exit 1
  fi
done
echo "The app icon compiles with a dark variant."
