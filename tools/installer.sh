#!/usr/bin/env bash
# Cold Freight @VERSION@ for Linux x86_64, glibc 2.35 or newer.
# This file carries a compressed, checksummed game after the shell script.
set -euo pipefail
case "${1:-}" in
  ""|--check|--uninstall) ;;
  --help|-h)
    echo "bash Cold-Freight.run [--check | --uninstall]"
    echo "Installs the game and launcher for your account. Profiles are kept on removal."
    exit 0 ;;
  *) echo "Unknown option. Try --help." >&2; exit 2 ;;
esac
if [[ ! -f $0 ]]; then
  echo "Save Cold-Freight.run to a file before running it." >&2
  exit 1
fi
echo "Cold Freight @VERSION@  /  Linux x86_64"
stage=$(mktemp -d "${TMPDIR:-/tmp}/cold-freight.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
start=$(awk '/^# __COLD_FREIGHT_DATA__$/ { print NR+1; exit }' "$0")
if [[ -z $start ]]; then echo "Incomplete download." >&2; exit 1; fi
tail -n +"$start" "$0" | base64 --decode > "$stage/game.tgz"
sum=$(sha256sum < "$stage/game.tgz")
if [[ ${sum%% *} != @SHA256@ ]]; then
  echo "Incomplete or damaged installer. Download the release again." >&2
  exit 1
fi
if [[ ${1:-} == --check ]]; then
  echo "Game archive verified."
  exit 0
fi
tar -xzf "$stage/game.tgz" --no-same-owner --no-same-permissions -C "$stage"
cd "$stage"
if [[ ${1:-} == --uninstall ]]; then
  bash tools/install-user --uninstall
else
  bash tools/install-user cold-freight
fi
exit 0
# __COLD_FREIGHT_DATA__
