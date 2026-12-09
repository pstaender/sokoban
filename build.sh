#!/bin/sh
# Builds one self-contained executable with the levels and settings baked in.
#
# Usage: ./build.sh [LEVEL_FILE] [CONFIG_FILE] [-- extra cargo arguments]
#   LEVEL_FILE   defaults to levels.sok
#   CONFIG_FILE  defaults to boxworks.cfg
# The result is written to dist/boxworks (dist/boxworks.exe on Windows targets).
#
# At run time a level file named on the command line still wins over the baked-in levels,
# and a boxworks.cfg next to where the game runs wins over the baked-in settings
# (the options screen saves there).
set -eu

root=$(cd "$(dirname "$0")" && pwd)
levels=$root/levels.sok
config=$root/boxworks.cfg
if [ $# -gt 0 ] && [ "$1" != "--" ]; then levels=$1; shift; fi
if [ $# -gt 0 ] && [ "$1" != "--" ]; then config=$1; shift; fi
if [ $# -gt 0 ] && [ "$1" = "--" ]; then shift; fi

for f in "$levels" "$config"; do
    if [ ! -f "$f" ]; then
        echo "build.sh: file not found: $f" >&2
        exit 1
    fi
done

# Absolute paths, so they still hold after changing to the project folder.
levels=$(cd "$(dirname "$levels")" && pwd)/$(basename "$levels")
config=$(cd "$(dirname "$config")" && pwd)/$(basename "$config")
cd "$root"

echo "Embedding levels:   $levels"
echo "Embedding settings: $config"

BOXWORKS_LEVELS=$levels BOXWORKS_CONFIG=$config cargo build --release "$@"

# Find the binary: target/release, or target/<triple>/release with --target.
bin=$(ls -t target/release/boxworks target/release/boxworks.exe target/*/release/boxworks target/*/release/boxworks.exe 2>/dev/null | head -n 1)
if [ -z "$bin" ]; then
    echo "build.sh: built executable not found under target/" >&2
    exit 1
fi

mkdir -p dist
cp "$bin" "dist/$(basename "$bin")"
echo "Built dist/$(basename "$bin")"
