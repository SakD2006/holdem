#!/bin/sh
# Gathers the files for the Zenodo record (see ZENODO-README.md) into trainer/runs/zenodo/, with
# checksums. Upload the folder's files to Zenodo by hand; then put the DOI in main.tex (Data and
# Code Availability) and the cover letter, and the release tag in ZENODO-README.md.
set -eu
cd "$(dirname "$0")/../../../trainer/runs"
out=zenodo
mkdir -p "$out"
for f in abstraction-h200.bin bp-h200-2000000.bin bp-h200-20000000.bin bp-h200-60000000.bin bp-deep.bin \
         abstraction-50.bin slumbot-deep.jsonl; do
  [ -f "$f" ] || { echo "missing $f" >&2; exit 1; }
  cp -p "$f" "$out/"
done
cp ../../docs/paper-access/release/ZENODO-README.md "$out/README.md"
(cd "$out" && shasum -a 256 *.bin *.jsonl > SHA256SUMS)
du -sh "$out"
cat "$out/SHA256SUMS"
