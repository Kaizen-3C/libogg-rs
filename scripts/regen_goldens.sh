#!/usr/bin/env bash
# Rebuild the C reference from the UPSTREAM libogg tarball and verify the differential claim
# from first principles:
#   1. download libogg-1.3.6.tar.gz from downloads.xiph.org (or use $OGG_TARBALL), pin sha256
#   2. assemble the harness C sources: verbatim upstream bitwise.c/framing.c cores + the
#      6-line include preludes in cref/ (the only adaptation; see HARNESS.md)
#   3. compile with the op-script driver (cref/main.c)
#   4. run the C reference over tests/vectors/*_inputs.txt and byte-compare its output
#      against (a) the Rust differential_driver and (b) the checked-in goldens
# Exits nonzero on any mismatch.
set -euo pipefail
cd "$(dirname "$0")/.."

SHA=83e6704730683d004d20e21b8f7f55dcb3383cdf84c0daedf30bde175f774638
URL=https://downloads.xiph.org/releases/ogg/libogg-1.3.6.tar.gz
BUILD=cref/_build
CC="${CC:-clang}"
mkdir -p "$BUILD"

TARBALL="${OGG_TARBALL:-$BUILD/libogg-1.3.6.tar.gz}"
if [ ! -f "$TARBALL" ]; then
  echo "== downloading $URL"
  curl -sSL -o "$TARBALL" "$URL"
fi
echo "$SHA  $TARBALL" | sha256sum -c -

cp "$TARBALL" "$BUILD/_ogg.tgz"   # relative path: keeps tar happy on Windows drive-letter paths
tar xzf "$BUILD/_ogg.tgz" -C "$BUILD"
UP="$BUILD/libogg-1.3.6"

echo "== assembling harness C sources from upstream (verbatim cores + include preludes)"
awk 'NR>=17 && NR<=526' "$UP/src/bitwise.c" | grep -v '^#include' > "$BUILD/bitwise_core.c"
cat cref/bitwise_prelude.c "$BUILD/bitwise_core.c" > "$BUILD/bitwise.c"
awk 'NR>=31 && NR<=1012' "$UP/src/framing.c" | grep -v '#include <ogg/ogg.h>' > "$BUILD/framing_core.c"
cat cref/framing_prelude.c "$BUILD/framing_core.c" > "$BUILD/framing.c"
sed 's|#include <ogg/os_types.h>|#include "ogg_types.h"|' "$UP/src/crctable.h" > "$BUILD/crctable.h"
cp cref/main.c cref/ogg_types.h cref/bitwise.h cref/framing.h "$BUILD/"

echo "== compiling C reference ($CC)"
"$CC" -O2 -D_CRT_SECURE_NO_WARNINGS -I"$BUILD" -o "$BUILD/cref_driver" \
  "$BUILD/bitwise.c" "$BUILD/framing.c" "$BUILD/main.c"

echo "== building Rust driver"
cargo build --release --quiet
RUST_DRV=target/release/differential_driver
[ -x "$RUST_DRV" ] || RUST_DRV=target/release/differential_driver.exe

fail=0
for name in bitwise framing; do
  inp="tests/vectors/${name}_inputs.txt"
  gold="tests/vectors/${name}_golden.txt"
  "$BUILD/cref_driver" < "$inp" | tr -d '\r' > "$BUILD/${name}_c.out"
  "$RUST_DRV"          < "$inp" | tr -d '\r' > "$BUILD/${name}_rs.out"
  tr -d '\r' < "$gold" > "$BUILD/${name}_gold.norm"
  if cmp -s "$BUILD/${name}_c.out" "$BUILD/${name}_rs.out"; then
    echo "OK  $name: upstream-built C == Rust ($(wc -l < "$inp") cases)"
  else
    echo "FAIL $name: upstream-built C != Rust"; fail=1
  fi
  if cmp -s "$BUILD/${name}_c.out" "$BUILD/${name}_gold.norm"; then
    echo "OK  $name: upstream-built C == checked-in golden"
  else
    echo "FAIL $name: upstream-built C != checked-in golden"; fail=1
  fi
done
exit $fail
