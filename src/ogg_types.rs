// Names and control flow deliberately mirror upstream libogg C (bitwise.c/framing.c)
// so the port diffs side-by-side against the reference; see README "API shape".
#![allow(non_camel_case_types)]
pub type ogg_int16_t = i16;
pub type ogg_uint16_t = u16;
pub type ogg_int32_t = i32;
pub type ogg_uint32_t = u32;
pub type ogg_int64_t = i64;
pub type ogg_uint64_t = u64;
