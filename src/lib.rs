//! # libogg-rs
//!
//! A memory-safe Rust port of the [libogg 1.3.6](https://xiph.org/ogg/) reference
//! implementation of the Ogg media container: the `oggpack`/`oggpackB` bit-packing
//! engines (`bitwise`) and the page/packet framing layer (`framing`).
//!
//! The port was produced by differential certification against the upstream C build:
//! both implementations are driven over a declared input envelope and their observable
//! output is byte-compared. See `README.md` for the methodology, the exact coverage of
//! the certification envelope, and its limits.
//!
//! The entire crate is `#![forbid(unsafe_code)]`.

#![forbid(unsafe_code)]

pub mod bitwise;
pub mod framing;
pub mod ogg_types;
