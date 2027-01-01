#!/usr/bin/env bash
# Starts the installed Zenith on a headless Sway with the benchmark harness's
# smoke test: it has to draw, reload its config and style, follow a monitor
# coming and going, and survive a broken config. Run it from the repository's
# root, for the harness.
#
#   start_installed.sh VERSION
set -euo pipefail

[ "$(zenith-bar --version)" = "zenith-bar $1" ]
cargo bench-bar --bin "$(command -v zenith-bar)" --preset bloom --renderer pixman \
  --require-compositor --smoke --settle 3 --window 5
