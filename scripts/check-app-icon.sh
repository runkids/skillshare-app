#!/usr/bin/env bash
# Bundle the macOS app icon with the real Tauri bundler, around a stand-in binary so
# nothing is compiled, and check that the app gets the icon with its dark variant.
# The bundler only logs an error and ships the light icon.icns when actool is missing
# or older than Xcode 26, so a release build would not fail by itself.
# Needs macOS with Xcode 26 or later, and `pnpm install`.
set -euo pipefail
cd "$(dirname "$0")/.."

CARGO_TARGET_DIR="$(mktemp -d)"
export CARGO_TARGET_DIR
trap 'rm -rf "$CARGO_TARGET_DIR"' EXIT

mkdir "$CARGO_TARGET_DIR/debug"
cp /bin/ls "$CARGO_TARGET_DIR/debug/skillshare-app"
pnpm tauri bundle --debug --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'

contents="$CARGO_TARGET_DIR/debug/bundle/macos/skillshare.app/Contents"
plutil -extract CFBundleIconName raw "$contents/Info.plist"
if ! assetutil --info "$contents/Resources/Assets.car" | grep -q NSAppearanceNameDarkAqua; then
  echo "The bundled icon has no dark variant" >&2
  exit 1
fi
echo "The app icon is bundled with a dark variant."
