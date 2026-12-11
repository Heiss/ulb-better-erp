#!/bin/sh
# Builds the clickable preview of a running instance (okf/ops/preview.md).
#   tools/preview/make.sh <base-url> <out-dir> <password-file> <email=label>...
# The instance runs with demo data (`ulb demo:seed --password-file ...`); every
# account shares that password. The result is a folder of static files:
# index.html, data.js, shim.js and build/, publishable as an artifact.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
base=$1 out=$2 password_file=$3
shift 3
mkdir -p "$out"
out=$(cd "$out" && pwd)
PREVIEW_OUT=$out npx --prefix "$root" vp build -c "$here/vite.config.ts" > /dev/null
node "$here/record.cjs" "$base" "$out/recorded.json" "$(cat "$password_file")" "$@"
python3 "$here/build-site.py" "$out" "$out/recorded.json" "$root"
rm "$out/recorded.json"
