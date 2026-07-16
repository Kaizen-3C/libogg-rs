# The differential harness

This document explains exactly how the correctness claim is produced, so it can be verified
without trusting this repository.

## The claim

The Rust port and upstream libogg 1.3.6, driven by the same op-script driver over the
582-case envelope in `tests/vectors/`, produce **byte-identical stdout**.

## How the C reference is built (`scripts/regen_goldens.sh`)

1. Download `libogg-1.3.6.tar.gz` from `downloads.xiph.org` and verify sha256
   `83e6704730683d004d20e21b8f7f55dcb3383cdf84c0daedf30bde175f774638`.
2. Extract the two library cores **verbatim** from the upstream tarball:
   - `src/bitwise.c` lines 17–526 (everything except the license banner and the
     `_V_SELFTEST` block), minus its `#include` lines;
   - `src/framing.c` lines 31–1012 (same principle), minus `#include <ogg/ogg.h>`;
   - `src/crctable.h` with its `<ogg/os_types.h>` include swapped for the local
     `ogg_types.h`.
3. Prepend the 6-line include preludes in `cref/*_prelude.c` (standard headers + the staged
   per-unit header). **These preludes and the header swap are the only adaptation of
   upstream code** — the assembly happens in the script from the downloaded tarball, so the
   verbatim-ness is checkable by reading ~10 lines of shell.
4. The staged headers (`cref/ogg_types.h`, `cref/bitwise.h`, `cref/framing.h`) carry the
   struct definitions and prototypes that upstream keeps in `ogg/ogg.h`/`ogg/os_types.h`,
   partitioned per translation unit; struct bodies are copied verbatim from `ogg.h`.
5. Compile with `cref/main.c`, the op-script driver.

The same driver logic exists in Rust as `src/bin/differential_driver.rs` (it is part of the
port and was certified with it). CI runs `scripts/regen_goldens.sh` on every commit: the
upstream-built C binary and the Rust binary replay both envelopes and are byte-compared
against each other and against the checked-in goldens.

## The op-script format

Each input line drives one independent scenario. First token routes it:

- `A <ops>` / `B <ops>` — the oggpack (LSb) / oggpackB (MSb) bit-packing engine:
  `w V N` write V in N bits · `a` writealign · `t N` writetrunc (clamped) ·
  `c HEX N` writecopy · `k` writecheck · `y` write stats · `R` dump buffer as hex +
  switch to reading · `r N` read · `l N` look · `1` read1 · `L` look1 · `v N` adv ·
  `V` adv1 · `z` read stats. Numeric results print as 32-bit signed int.
- `S SERIAL CHUNK <ops>` — the framing engine, round-trip:
  `p|b|e LEN SEED GP` packetin (body = LCG bytes from SEED; `b`/`e` set bos/eos) ·
  `g` pageout loop · `f` flush loop — emitted pages are appended to an accumulator and
  printed as `P <hlen> <blen> <pageno> <gp> <bos> <eos> <cont> <npkts> <crc>` ·
  `x N` corrupt accumulator byte · `T N` truncate · `s N` drop first N bytes ·
  `D` decode the accumulator through ogg_sync in CHUNK-byte feeds, printing `N <ret>`
  skips, `G …` recovered pages, `I <ret>` pagein rejections, and
  `K <bytes> <fnv32> <gp> <bos> <eos> <packetno>` recovered packets (`K -1` = hole).

Every line ends with a `.` separator. Full op semantics are documented at the top of
`cref/main.c`.

## Regenerating or extending the envelope

The envelope files are plain text; add lines (or new generators) and rerun
`scripts/regen_goldens.sh` — it rebuilds goldens from upstream C, so the reference is
always Xiph's code, never this port.
