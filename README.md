# libogg-rs

A memory-safe Rust port of **libogg 1.3.6** — the Xiph.Org reference implementation of the
Ogg media container — covering the complete `src/bitwise.c` (oggpack/oggpackB bit-packing)
and `src/framing.c` (page/packet framing, CRC, sync/resync) translation units.

The entire crate is **`#![forbid(unsafe_code)]`** and has **zero dependencies**.

## Provenance

- Ported from `libogg-1.3.6.tar.gz`, sha256
  `83e6704730683d004d20e21b8f7f55dcb3383cdf84c0daedf30bde175f774638`
  (downloads.xiph.org), the current upstream release (June 2025).
- Licensed BSD-3-Clause, identical to upstream; see `LICENSE` (upstream `COPYING` with the
  original Xiph.Org copyright retained).

## Certification methodology

This port was not reviewed into correctness — it was **measured** into it. The C sources and
the Rust port are both driven by an identical op-script harness over a declared input
envelope, and their complete observable stdout is **byte-compared** against the upstream C
build (clang -O2, from the pinned tarball):

| Envelope | Cases | What it exercises | Result |
|---|---|---|---|
| `tests/vectors/bitwise_*` | 380 | every read/write width 0–32 (LSb + MSb), buffer growth across the 256-byte increment, aligned/unaligned `writecopy` straddling growth boundaries, `writetrunc`/`writealign` edges, read/look/adv past end, dead-state semantics after invalid widths, `reset` mid-stream, 120 seeded random op soups | **380/380 byte-identical** |
| `tests/vectors/framing_*` | 202 | page round-trips at every packet-size boundary (0, 254/255/256 lacing edges, 4096 page fill, 65025 spanning threshold, 130 000-byte continued pages), granulepos −1/0/2⁶²/2⁶³−1, bos/eos, pageout-vs-flush interleavings, `pageout_fill`/`flush_fill` at varied fill targets, `iovecin` scatter-gather input, `eos`/`check` queries, `reset`/`reset_serialno`, a second decoder path (`sync_pageout` + `packetpeek` + `page_version` + `sync_reset`/`check`), CRC corruption at every interesting header offset, truncation, mid-stream capture with resync, 1-byte-at-a-time sync feeding, 80 seeded random op soups | **202/202 byte-identical** |

Run it yourself: `cargo test` replays both envelopes through the crate's
`differential_driver` binary and compares against the checked-in golden outputs (which were
produced by the C reference; regenerate them from an upstream build to verify independently).

Divergence-rich details the differential pins down include the C driver's 32-bit `(int)`
print semantics, granulepos assignment only to page-final packets, `b_o_s = 256` as set by
`ogg_stream_pagein`, hole signaling (`packetout` → −1) after CRC-failed pages, and cursor
dead-state (−1 forever) after out-of-envelope reads.

## Coverage honesty

Byte-differential certification covers what the envelope drives. Status by API:

**Certified** (driven by the envelope): all `oggpack_*`/`oggpackB_*` functions including
`reset`; `ogg_stream_init/clear/packetin/iovecin/pageout/pageout_fill/flush/flush_fill/pagein/`
`packetout/packetpeek/reset/reset_serialno/eos/check`; `ogg_sync_init/clear/buffer/wrote/`
`pageseek/pageout/reset/check`; `ogg_page_checksum_set` (via flush); all
`ogg_page_{version,serialno,pageno,granulepos,bos,eos,continued,packets}` accessors.

**Ported, compiles, NOT differentially certified** — allocation/teardown functions with no
observable behavior to differentiate (they free memory or duplicate a certified path):
`ogg_stream_destroy` / `ogg_sync_destroy` (free + call the certified `clear`),
`ogg_packet_clear` (frees the packet body). These have no output an envelope can compare;
they are covered by the crate's ownership model (Rust drops), not by differential.

## API shape

This is a *safe-Rust* port, not an FFI shim: buffers are `Vec<u8>`/slices, out-params are
`&mut`, and C's `NULL`-buffer states map to `Option`. Function names and observable
semantics track upstream 1:1 so a reader can diff against `bitwise.c`/`framing.c`
side-by-side. It is **not** ABI-compatible with C callers (that would be a `-sys`-style
wrapper on top, out of scope here).

## Layout

- `src/bitwise.rs` — `bitwise.c` port (LSb + MSb engines)
- `src/framing.rs` — `framing.c` port (streams, pages, sync, CRC)
- `src/ogg_types.rs` — the `os_types.h` integer typedefs
- `src/bin/differential_driver.rs` — the certification op-script driver (mirrors the C
  harness driver line-for-line)
- `tests/differential.rs` + `tests/vectors/` — full envelope replay
