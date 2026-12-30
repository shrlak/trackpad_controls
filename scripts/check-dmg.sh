#!/bin/bash
# Checks that a DMG holds a complete, signed app for both kinds of Mac.
set -euo pipefail

mount=$(mktemp -d)
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$mount" "$1"
trap 'hdiutil detach -quiet "$mount"' EXIT

app="$mount/Trackpad Controls.app"
binary="$app/Contents/MacOS/trackpad-controls"
test -L "$mount/Applications"
codesign --verify --deep --strict --verbose=2 "$app"
lipo "$binary" -verify_arch arm64 x86_64
/usr/libexec/PlistBuddy -c "Print :CFBundleShortVersionString" -c "Print :LSMinimumSystemVersion" "$app/Contents/Info.plist"
if strings "$binary" | grep -q E2E_FOLDER; then
  echo "The self-test ended up in a release build." >&2
  exit 1
fi
echo "The DMG is good."
