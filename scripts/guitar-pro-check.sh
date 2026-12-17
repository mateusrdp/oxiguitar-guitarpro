#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Mateus Rocha de Paula and the OxiGuitar contributors
#
# scripts/guitar-pro-check.sh [OUT]
#
# Writes the files for checking OxiGuitar's .gp and .gp5 writers in Guitar Pro or any
# other program: every reference song (fixtures/reference/) and the test
# song in every format (fixtures/gp/), each converted to .gp and to .gp5 by this
# build's Guitar Pro plugins, with what each conversion lost in
# OUT/conversions.txt. OUT is fixtures/guitar-pro-check/ by default, the
# copy kept in the repository (see its README.md and CONTRIBUTING.md).
#
# The conversion is OxiGuitar's command line, installed from the same git
# tag as the SDK (read from Cargo.toml; OXIGUITAR_TAG picks another) into
# target/check/ with the plugins built here beside it (the folder the
# program looks in: lib/oxiguitar/plugins).
set -eu
out=${1:-fixtures/guitar-pro-check}
sdk_tag=$(sed -n 's/^oxiguitar-plugin = {.* tag = "\(v[^"]*\)".*/\1/p' Cargo.toml)
tag=${OXIGUITAR_TAG:-$sdk_tag}
[ -n "$tag" ] || { echo "guitar-pro-check.sh: no SDK tag in Cargo.toml" >&2; exit 2; }
root=target/check
cli=$root/bin/oxiguitar-cli
cargo install --locked --root "$root" --git https://github.com/mateusrdp/oxiguitar --tag "$tag" oxiguitar-cli
./build-oxp.sh >/dev/null
mkdir -p "$root/lib/oxiguitar/plugins"
for f in dist/*.oxp; do
  name=$(basename "$f")
  cp "$f" "$root/lib/oxiguitar/plugins/${name%%-*}.oxp"
done
mkdir -p "$out"
rm -f "$out"/*.gp "$out"/*.gp5
{
  for f in fixtures/reference/*.gp; do
    "$cli" convert "$f" "$out/$(basename "$f")"
    "$cli" convert "$f" "$out/$(basename "$f" .gp).gp5"
  done
  for f in fixtures/gp/oxiguitar-test-song.*; do
    "$cli" convert "$f" "$out/test-song-from-${f##*.}.gp"
    "$cli" convert "$f" "$out/test-song-from-${f##*.}.gp5"
  done
} | sed "s|$(pwd)/||g" > "$out/conversions.txt"
set -- "$out"/*.gp "$out"/*.gp5
echo "$# files in $out"
