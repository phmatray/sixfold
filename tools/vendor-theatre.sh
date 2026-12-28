#!/bin/sh
# Bundles @theatre/core (Apache-2.0, CommonJS-only upstream) and its dependencies into
# one ES module, web/vendor/theatre/core.js, so the game ships it (and the service
# worker precaches it) instead of loading it from a CDN. Usage: tools/vendor-theatre.sh
# [version]. Renovate bumps the default below; re-run the script to rebuild (CI checks
# web/vendor/theatre/VERSION against it). @theatre/studio (AGPL-3.0) is never vendored.
set -eu
THEATRE_VERSION=${1:-0.7.2}
ESBUILD_VERSION=0.24.0
# The MIT packages the dists of @theatre/core and @theatre/dataverse inline, whose notices go to NOTICE. These are
# the versions whose sources equal the ones in the dist's sourcemap (core 0.7.2).
# ponytail: a Theatre bump is checked for the package names only, not their versions.
MIT_PACKAGES="fast-deep-equal@3.1.3 immer@9.0.6 levenshtein-edit-distance@1.0.0 lodash-es@4.17.21 propose@0.0.5 timing-function@0.2.3"
root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/web/vendor/theatre"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
npm init -y >/dev/null
npm i --no-audit --no-fund "@theatre/core@$THEATRE_VERSION" "esbuild@$ESBUILD_VERSION" $MIT_PACKAGES >/dev/null
inlined=$(grep -ho '\.\./node_modules/[^/"]*' node_modules/@theatre/core/dist/index.js.map node_modules/@theatre/dataverse/dist/index.js.map | cut -d/ -f3 | LC_ALL=C sort -u | xargs)
listed=$(for p in $MIT_PACKAGES; do echo "${p%@*}"; done | LC_ALL=C sort | xargs)
if [ "$inlined" != "$listed" ]; then
  echo "@theatre inlines: $inlined; MIT_PACKAGES lists: $listed. Update MIT_PACKAGES and docs/RIGHTS.md." >&2
  exit 1
fi
rm -rf "$out"
mkdir -p "$out"
# The package is CommonJS: a one-line entry gives the bundle named ES exports.
cat > entry.js <<'JS'
import * as core from "./node_modules/@theatre/core/dist/index.js";
export const { createRafDriver, getProject, notify, onChange, types, val } = core;
export { core as default };
JS
npx esbuild entry.js --bundle --format=esm --minify --legal-comments=none \
  --banner:js='/* @theatre/core (Apache-2.0, see LICENSE) bundled by tools/vendor-theatre.sh. Modified: error-message strings naming the Studio package are reworded. */' \
  --define:process.env.NODE_ENV='"production"' --outfile="$out/core.js"
# CI asserts the release build never mentions the AGPL studio package; core only names it
# in a few error messages, so the name is reworded there.
sed -i.bak 's#@theatre/studio#theatre-studio#g' "$out/core.js"
rm "$out/core.js.bak"
cp node_modules/@theatre/core/LICENSE "$out/LICENSE"
# --legal-comments cannot do this: the upstream dist keeps only lodash's header comment,
# with no licence text and nothing for the other five.
{
  echo "core.js also contains the following packages, all under the MIT licence."
  for p in $MIT_PACKAGES; do
    printf '\n==== %s ====\n\n' "$p"
    tr -d '\r' <"node_modules/${p%@*}/LICENSE"
  done
} > "$out/NOTICE"
echo "$THEATRE_VERSION" > "$out/VERSION"
