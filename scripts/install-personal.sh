#!/usr/bin/env bash

# Builds this checkout and installs it as ~/Applications/Sheprd Personal.app, beside the released
# app, with the icon from the dotfiles.

set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

app="$HOME/Applications/Sheprd Personal.app"
icon="$HOME/.dotfiles/config/herdr/sheprd-icon.png"

if pgrep -f "^$app/Contents/MacOS/sheprd( |$)" >/dev/null; then
  echo "Error: Quit Sheprd Personal before installing." >&2
  exit 1
fi

env -u RUSTUP_TOOLCHAIN SHEPRD_PERSONAL_BUILD=1 just bundle release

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

echo "$app"
