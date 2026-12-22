#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

# The header shows the workspace path: a neutral one keeps the home directory out of the GIF.
stage=/tmp/lazyweek-demo
mkdir "$stage"
trap 'rm -rf "$stage"' EXIT

demo/bin/make-workspace "$stage"
mkdir -p demo/var/record doc/images

PATH="$PWD/target/release:$PATH" LAZYWEEK_CONFIG="$stage/config.toml" vhs demo/record/demo.tape
cp demo/var/record/demo.gif doc/images/demo.gif

ls -la doc/images
