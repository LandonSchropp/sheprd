#!/usr/bin/env bash

# Builds this checkout, installs it as /Applications/Sheprd.app with the purple icon, and opens it.

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

app="/Applications/Sheprd.app"
icon="$PWD/assets/icons/sheprd-demo-1024.png"

env -u RUSTUP_TOOLCHAIN SHEPRD_PERSONAL_BUILD=1 just bundle release

# macOS ties permissions such as Screen Recording to the signature, and an ad-hoc one changes with
# every build. This self-signed certificate is in the login keychain, which has refused to sign
# while Sheprd was closed, so sign before waiting for it to quit.
codesign --force --sign "Sheprd Local Build" --preserve-metadata=identifier,entitlements \
  target/release/Sheprd.app

echo "Waiting for Sheprd to quit." >&2
while pgrep -f "^$app/Contents/MacOS/sheprd( |$)" >/dev/null; do
  sleep 1
done

rm -rf "$app"
ditto target/release/Sheprd.app "$app"

osascript -l JavaScript - "$icon" "$app" >/dev/null <<'JAVASCRIPT'
function run([icon, app]) {
  ObjC.import("AppKit");
  const image = $.NSImage.alloc.initWithContentsOfFile(icon);
  if (image.isNil() || !$.NSWorkspace.sharedWorkspace.setIconForFileOptions(image, app, 0)) {
    throw new Error("Could not set the icon.");
  }
}
JAVASCRIPT

open "$app"
echo "$app"
