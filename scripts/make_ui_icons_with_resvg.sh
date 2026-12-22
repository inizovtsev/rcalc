#!/bin/bash

# This script converts svg icon to png using resvg tool (written in rust).
# Tool - https://github.com/linebender/resvg
# Just install it using `cargo install resvg`

INPUT="assets/desktop/calc-icon.svg"
OUTDIR="assets/desktop/icons"

sizes=(16 32 128 256)

for size in "${sizes[@]}"; do
  resvg \
    --width "${size}" \
    --height "${size}" \
    "$INPUT" \
    "$OUTDIR/${size}x${size}.png"
done

sizes_2x=(16 32 128 256)

for size in "${sizes_2x[@]}"; do
  size_2x=$(($size * 2))
  resvg \
    --width "${size_2x}" \
    --height "${size_2x}" \
    "$INPUT" \
    "$OUTDIR/${size}x${size}@2x.png"
done
