#!/bin/bash

INPUT="assets/desktop/calc-icon.svg"
OUTDIR="assets/desktop/icons"

sizes=(16 32 128 256)

APP=inkscape
MAC_OS_BIN="/Applications/Inkscape.app/Contents/MacOS/inkscape"

if [ -f "$MAC_OS_BIN" ]; then
    APP="$MAC_OS_BIN"
fi

for size in "${sizes[@]}"; do
  "$APP" "$INPUT" \
    --export-type=png \
    --export-width=$size \
    --export-height=$size \
    --export-filename="$OUTDIR/${size}x${size}.png"
done

sizes_2x=(16 32 128 256)

for size in "${sizes_2x[@]}"; do
  size_2x=$(($size * 2))
  "$APP" "$INPUT" \
    --export-type=png \
    --export-width=$size_2x \
    --export-height=$size_2x \
    --export-filename="$OUTDIR/${size}x${size}@2x.png"
done
