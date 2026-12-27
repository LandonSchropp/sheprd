#!/usr/bin/env bash

# Builds this checkout and installs it as /Applications/Sheprd.app, with the purple icon.

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

app="/Applications/Sheprd.app"
icon="$PWD/assets/icons/sheprd-demo-1024.png"

if pgrep -f "^$app/Contents/MacOS/sheprd( |$)" >/dev/null; then
  echo "Error: Quit Sheprd before installing." >&2
  exit 1
fi

env -u RUSTUP_TOOLCHAIN SHEPRD_PERSONAL_BUILD=1 just bundle release

rm -rf "$app"
ditto target/release/Sheprd.app "$app"

# macOS ties permissions such as Screen Recording to the signature, and an ad-hoc one changes with
# every build. This self-signed certificate is in the login keychain.
codesign --force --sign "Sheprd Local Build" --preserve-metadata=identifier,entitlements "$app"

osascript -l JavaScript - "$icon" "$app" >/dev/null <<'JAVASCRIPT'
function run([icon, app]) {
  ObjC.import("AppKit");
  const image = $.NSImage.alloc.initWithContentsOfFile(icon);
  if (image.isNil() || !$.NSWorkspace.sharedWorkspace.setIconForFileOptions(image, app, 0)) {
    throw new Error("Could not set the icon.");
  }
}
JAVASCRIPT

echo "$app"
