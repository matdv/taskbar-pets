#!/bin/sh
set -eu
cd "$(dirname "$(realpath "$0")")"
cargo build --locked
unit=taskbar-pets-local
if systemctl --user is-active --quiet "$unit"; then
    systemctl --user restart "$unit"
else
    systemd-run --user --collect --unit="$unit" --working-directory="$PWD" \
      --setenv=GDK_BACKEND=wayland --setenv=WAYLAND_DISPLAY="$WAYLAND_DISPLAY" \
      "$PWD/target/debug/taskbar-pets"
fi
