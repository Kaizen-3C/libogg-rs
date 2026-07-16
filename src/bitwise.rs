// Names and control flow deliberately mirror upstream libogg C (bitwise.c/framing.c)
// so the port diffs side-by-side against the reference; see README "API shape".
#![allow(non_camel_case_types)]
#![allow(non_snake_case)] // oggpackB_* is upstream's MSb-variant naming

pub const BUFFER_INCREMENT: usize = 256;

pub static MASK: &[u32] = &[
    0x00000000, 0x00000001, 0x00000003, 0x00000007, 0x0000000f, 0x0000001f, 0x0000003f, 0x0000007f,
    0x000000ff, 0x000001ff, 0x000003ff, 0x000007ff, 0x00000fff, 0x00001fff, 0x00003fff, 0x00007fff,
    0x0000ffff, 0x0001ffff, 0x0003ffff, 0x0007ffff, 0x000fffff, 0x001fffff, 0x003fffff, 0x007fffff,
    0x00ffffff, 0x01ffffff, 0x03ffffff, 0x07ffffff, 0x0fffffff, 0x1fffffff, 0x3fffffff, 0x7fffffff,
    0xffffffff,
];

pub static MASK8B: &[u8] = &[0x00, 0x80, 0xc0, 0xe0, 0xf0, 0xf8, 0xfc, 0xfe, 0xff];

#[derive(Clone)]
pub struct oggpack_buffer {
    pub endbyte: i64,
    pub endbit: i32,
    pub buffer: Option<Vec<u8>>,
    pub ptr: usize,
    pub storage: i64,
}

impl oggpack_buffer {
    fn new() -> Self {
        oggpack_buffer {
            endbyte: 0,
            endbit: 0,
            buffer: None,
            ptr: 0,
            storage: 0,
        }
    }
}

pub fn ogg_malloc(size: usize) -> Option<Vec<u8>> {
    let v = vec![0u8; size];
    Some(v)
}

pub fn ogg_realloc(mut v: Vec<u8>, new_size: usize) -> Option<Vec<u8>> {
    v.resize(new_size, 0);
    Some(v)
}

pub fn ogg_free(_v: Option<Vec<u8>>) {}

pub fn oggpack_writeinit(b: &mut oggpack_buffer) {
    *b = oggpack_buffer::new();
    if let Some(mut buf) = ogg_malloc(BUFFER_INCREMENT) {
        buf[0] = b'\0';
        b.ptr = 0;
        b.storage = BUFFER_INCREMENT as i64;
        b.buffer = Some(buf);
    }
}

pub fn oggpackB_writeinit(b: &mut oggpack_buffer) {
    oggpack_writeinit(b);
}

pub fn oggpack_writecheck(b: &oggpack_buffer) -> i32 {
    if b.buffer.is_none() || b.storage == 0 {
        -1
    } else {
        0
    }
}

pub fn oggpackB_writecheck(b: &oggpack_buffer) -> i32 {
    oggpack_writecheck(b)
}

pub fn oggpack_writetrunc(b: &mut oggpack_buffer, bits: i64) {
    let bytes = bits >> 3;
    if b.buffer.is_some() {
        let bits_rem = bits - bytes * 8;
        b.ptr = bytes as usize;
        b.endbit = bits_rem as i32;
        b.endbyte = bytes;
        if let Some(ref mut buf) = b.buffer {
            if (b.ptr) < buf.len() {
                buf[b.ptr] &= MASK[bits_rem as usize] as u8;
            }
        }
    }
}

pub fn oggpackB_writetrunc(b: &mut oggpack_buffer, bits: i64) {
    let bytes = bits >> 3;
    if b.buffer.is_some() {
        let bits_rem = bits - bytes * 8;
        b.ptr = bytes as usize;
        b.endbit = bits_rem as i32;
        b.endbyte = bytes;
        if let Some(ref mut buf) = b.buffer {
            if (b.ptr) < buf.len() {
                buf[b.ptr] &= MASK8B[bits_rem as usize];
            }
        }
    }
}

pub fn oggpack_write(b: &mut oggpack_buffer, value: u32, bits: i32) {
    if !(0..=32).contains(&bits) {
        oggpack_writeclear(b);
        return;
    }
    if b.endbyte >= b.storage - 4 {
        if b.buffer.is_none() {
            return;
        }
        if b.storage > i64::MAX - BUFFER_INCREMENT as i64 {
            oggpack_writeclear(b);
            return;
        }
        if let Some(buf) = b.buffer.take() {
            if let Some(new_buf) = ogg_realloc(buf, (b.storage + BUFFER_INCREMENT as i64) as usize)
            {
                b.buffer = Some(new_buf);
                b.storage += BUFFER_INCREMENT as i64;
            } else {
                oggpack_writeclear(b);
                return;
            }
        }
    }

    let value = value & MASK[bits as usize];
    let bits_total = bits + b.endbit;

    if let Some(ref mut buf) = b.buffer {
        if b.ptr < buf.len() {
            buf[b.ptr] |= (value << b.endbit) as u8;
        }

        if bits_total >= 8 {
            if b.ptr + 1 < buf.len() {
                buf[b.ptr + 1] = (value >> (8 - b.endbit)) as u8;
            }
            if bits_total >= 16 {
                if b.ptr + 2 < buf.len() {
                    buf[b.ptr + 2] = (value >> (16 - b.endbit)) as u8;
                }
                if bits_total >= 24 {
                    if b.ptr + 3 < buf.len() {
                        buf[b.ptr + 3] = (value >> (24 - b.endbit)) as u8;
                    }
                    if bits_total >= 32 && b.ptr + 4 < buf.len() {
                        if b.endbit != 0 {
                            buf[b.ptr + 4] = (value >> (32 - b.endbit)) as u8;
                        } else {
                            buf[b.ptr + 4] = 0;
                        }
                    }
                }
            }
        }
    }

    b.endbyte += (bits_total / 8) as i64;
    b.ptr += (bits_total / 8) as usize;
    b.endbit = bits_total & 7;
}

pub fn oggpackB_write(b: &mut oggpack_buffer, value: u32, bits: i32) {
    if !(0..=32).contains(&bits) {
        oggpack_writeclear(b);
        return;
    }
    if b.endbyte >= b.storage - 4 {
        if b.buffer.is_none() {
            return;
        }
        if b.storage > i64::MAX - BUFFER_INCREMENT as i64 {
            oggpack_writeclear(b);
            return;
        }
        if let Some(buf) = b.buffer.take() {
            if let Some(new_buf) = ogg_realloc(buf, (b.storage + BUFFER_INCREMENT as i64) as usize)
            {
                b.buffer = Some(new_buf);
                b.storage += BUFFER_INCREMENT as i64;
            } else {
                oggpack_writeclear(b);
                return;
            }
        }
    }

    let value = (value & MASK[bits as usize]) << (32 - bits);
    let bits_total = bits + b.endbit;

    if let Some(ref mut buf) = b.buffer {
        if b.ptr < buf.len() {
            buf[b.ptr] |= (value >> (24 + b.endbit)) as u8;
        }

        if bits_total >= 8 {
            if b.ptr + 1 < buf.len() {
                buf[b.ptr + 1] = (value >> (16 + b.endbit)) as u8;
            }
            if bits_total >= 16 {
                if b.ptr + 2 < buf.len() {
                    buf[b.ptr + 2] = (value >> (8 + b.endbit)) as u8;
                }
                if bits_total >= 24 {
                    if b.ptr + 3 < buf.len() {
                        buf[b.ptr + 3] = (value >> (b.endbit)) as u8;
                    }
                    if bits_total >= 32 && b.ptr + 4 < buf.len() {
                        if b.endbit != 0 {
                            buf[b.ptr + 4] = (value << (8 - b.endbit)) as u8;
                        } else {
                            buf[b.ptr + 4] = 0;
                        }
                    }
                }
            }
        }
    }

    b.endbyte += (bits_total / 8) as i64;
    b.ptr += (bits_total / 8) as usize;
    b.endbit = bits_total & 7;
}

pub fn oggpack_writealign(b: &mut oggpack_buffer) {
    let bits = 8 - b.endbit;
    if bits < 8 {
        oggpack_write(b, 0, bits);
    }
}

pub fn oggpackB_writealign(b: &mut oggpack_buffer) {
    let bits = 8 - b.endbit;
    if bits < 8 {
        oggpackB_write(b, 0, bits);
    }
}

pub fn oggpack_writecopy_helper<F>(
    b: &mut oggpack_buffer,
    source: &[u8],
    bits: i64,
    w: F,
    msb: bool,
) where
    F: Fn(&mut oggpack_buffer, u32, i32),
{
    let bytes = bits / 8;
    let pbytes = (b.endbit as i64 + bits) / 8;
    let bits_rem = bits - bytes * 8;

    if b.endbyte + pbytes >= b.storage {
        if b.buffer.is_none() {
            return;
        }
        if b.storage > b.endbyte + pbytes + BUFFER_INCREMENT as i64 {
            return;
        }
        let new_storage = b.endbyte + pbytes + BUFFER_INCREMENT as i64;
        if let Some(buf) = b.buffer.take() {
            if let Some(new_buf) = ogg_realloc(buf, new_storage as usize) {
                b.buffer = Some(new_buf);
                b.storage = new_storage;
                b.ptr = b.endbyte as usize;
            } else {
                return;
            }
        }
    }

    if b.endbit != 0 {
        for i in 0..bytes {
            w(b, source[i as usize] as u32, 8);
        }
    } else {
        if let Some(ref mut buf) = b.buffer {
            let src_slice = &source[0..(bytes as usize)];
            let dst = &mut buf[b.ptr..(b.ptr + bytes as usize)];
            dst.copy_from_slice(src_slice);
        }
        b.ptr += bytes as usize;
        b.endbyte += bytes;
        if let Some(ref mut buf) = b.buffer {
            if b.ptr < buf.len() {
                buf[b.ptr] = 0;
            }
        }
    }

    if bits_rem != 0 {
        if msb {
            w(
                b,
                (source[bytes as usize] as u32) >> (8 - bits_rem),
                bits_rem as i32,
            );
        } else {
            w(b, source[bytes as usize] as u32, bits_rem as i32);
        }
    }
}

pub fn oggpack_writecopy(b: &mut oggpack_buffer, source: &[u8], bits: i64) {
    oggpack_writecopy_helper(b, source, bits, oggpack_write, false);
}

pub fn oggpackB_writecopy(b: &mut oggpack_buffer, source: &[u8], bits: i64) {
    oggpack_writecopy_helper(b, source, bits, oggpackB_write, true);
}

pub fn oggpack_reset(b: &mut oggpack_buffer) {
    if b.buffer.is_none() {
        return;
    }
    b.ptr = 0;
    if let Some(ref mut buf) = b.buffer {
        if !buf.is_empty() {
            buf[0] = 0;
        }
    }
    b.endbit = 0;
    b.endbyte = 0;
}

pub fn oggpackB_reset(b: &mut oggpack_buffer) {
    oggpack_reset(b);
}

pub fn oggpack_writeclear(b: &mut oggpack_buffer) {
    b.buffer = None;
    b.ptr = 0;
    b.storage = 0;
    b.endbyte = 0;
    b.endbit = 0;
}

pub fn oggpackB_writeclear(b: &mut oggpack_buffer) {
    oggpack_writeclear(b);
}

pub fn oggpack_readinit(b: &mut oggpack_buffer, buf: &[u8]) {
    *b = oggpack_buffer::new();
    b.buffer = Some(buf.to_vec());
    b.ptr = 0;
    b.storage = buf.len() as i64;
}

pub fn oggpackB_readinit(b: &mut oggpack_buffer, buf: &[u8]) {
    oggpack_readinit(b, buf);
}

pub fn oggpack_look(b: &oggpack_buffer, bits: i32) -> i64 {
    if !(0..=32).contains(&bits) {
        return -1;
    }

    let m = MASK[bits as usize];
    let bits_total = bits + b.endbit;

    if b.endbyte >= b.storage - 4 {
        if b.endbyte > b.storage - (((bits_total + 7) >> 3) as i64) {
            return -1;
        } else if bits_total == 0 {
            return 0;
        }
    }

    let mut ret: u32 = 0;

    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            ret = (buf[b.ptr] as u32) >> b.endbit;
        }

        if bits_total > 8 {
            if b.ptr + 1 < buf.len() {
                ret |= (buf[b.ptr + 1] as u32) << (8 - b.endbit);
            }
            if bits_total > 16 {
                if b.ptr + 2 < buf.len() {
                    ret |= (buf[b.ptr + 2] as u32) << (16 - b.endbit);
                }
                if bits_total > 24 {
                    if b.ptr + 3 < buf.len() {
                        ret |= (buf[b.ptr + 3] as u32) << (24 - b.endbit);
                    }
                    if bits_total > 32 && b.endbit != 0 && b.ptr + 4 < buf.len() {
                        ret |= (buf[b.ptr + 4] as u32) << (32 - b.endbit);
                    }
                }
            }
        }
    }

    (m & ret) as i64
}

pub fn oggpackB_look(b: &oggpack_buffer, bits: i32) -> i64 {
    let m = 32 - bits;

    if !(0..=32).contains(&m) {
        return -1;
    }

    let bits_total = bits + b.endbit;

    if b.endbyte >= b.storage - 4 {
        if b.endbyte > b.storage - (((bits_total + 7) >> 3) as i64) {
            return -1;
        } else if bits_total == 0 {
            return 0;
        }
    }

    let mut ret: u32 = 0;

    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            ret = (buf[b.ptr] as u32) << (24 + b.endbit);
        }

        if bits_total > 8 {
            if b.ptr + 1 < buf.len() {
                ret |= (buf[b.ptr + 1] as u32) << (16 + b.endbit);
            }
            if bits_total > 16 {
                if b.ptr + 2 < buf.len() {
                    ret |= (buf[b.ptr + 2] as u32) << (8 + b.endbit);
                }
                if bits_total > 24 {
                    if b.ptr + 3 < buf.len() {
                        ret |= (buf[b.ptr + 3] as u32) << (b.endbit);
                    }
                    if bits_total > 32 && b.endbit != 0 && b.ptr + 4 < buf.len() {
                        ret |= (buf[b.ptr + 4] as u32) >> (8 - b.endbit);
                    }
                }
            }
        }
    }

    let m_shift = (m >> 1) as u32;
    let m_shift_plus = ((m + 1) >> 1) as u32;
    ((ret >> m_shift) >> m_shift_plus) as i64
}

pub fn oggpack_look1(b: &oggpack_buffer) -> i64 {
    if b.endbyte >= b.storage {
        return -1;
    }
    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            return ((buf[b.ptr] as i64) >> b.endbit) & 1;
        }
    }
    -1
}

pub fn oggpackB_look1(b: &oggpack_buffer) -> i64 {
    if b.endbyte >= b.storage {
        return -1;
    }
    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            return ((buf[b.ptr] as i64) >> (7 - b.endbit)) & 1;
        }
    }
    -1
}

pub fn oggpack_adv(b: &mut oggpack_buffer, bits: i32) {
    let bits_total = bits + b.endbit;

    if b.endbyte > b.storage - (((bits_total + 7) >> 3) as i64) {
        b.ptr = 0;
        b.endbyte = b.storage;
        b.endbit = 1;
        return;
    }

    b.ptr += (bits_total / 8) as usize;
    b.endbyte += (bits_total / 8) as i64;
    b.endbit = bits_total & 7;
}

pub fn oggpackB_adv(b: &mut oggpack_buffer, bits: i32) {
    oggpack_adv(b, bits);
}

pub fn oggpack_adv1(b: &mut oggpack_buffer) {
    b.endbit += 1;
    if b.endbit > 7 {
        b.endbit = 0;
        b.ptr += 1;
        b.endbyte += 1;
    }
}

pub fn oggpackB_adv1(b: &mut oggpack_buffer) {
    oggpack_adv1(b);
}

pub fn oggpack_read(b: &mut oggpack_buffer, bits: i32) -> i64 {
    if !(0..=32).contains(&bits) {
        b.ptr = 0;
        b.endbyte = b.storage;
        b.endbit = 1;
        return -1;
    }

    let m = MASK[bits as usize];
    let bits_total = bits + b.endbit;

    if b.endbyte >= b.storage - 4 {
        if b.endbyte > b.storage - (((bits_total + 7) >> 3) as i64) {
            b.ptr = 0;
            b.endbyte = b.storage;
            b.endbit = 1;
            return -1;
        } else if bits_total == 0 {
            return 0;
        }
    }

    let mut ret: u32 = 0;

    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            ret = (buf[b.ptr] as u32) >> b.endbit;
        }

        if bits_total > 8 {
            if b.ptr + 1 < buf.len() {
                ret |= (buf[b.ptr + 1] as u32) << (8 - b.endbit);
            }
            if bits_total > 16 {
                if b.ptr + 2 < buf.len() {
                    ret |= (buf[b.ptr + 2] as u32) << (16 - b.endbit);
                }
                if bits_total > 24 {
                    if b.ptr + 3 < buf.len() {
                        ret |= (buf[b.ptr + 3] as u32) << (24 - b.endbit);
                    }
                    if bits_total > 32 && b.endbit != 0 && b.ptr + 4 < buf.len() {
                        ret |= (buf[b.ptr + 4] as u32) << (32 - b.endbit);
                    }
                }
            }
        }
    }

    ret &= m;
    b.ptr += (bits_total / 8) as usize;
    b.endbyte += (bits_total / 8) as i64;
    b.endbit = bits_total & 7;
    ret as i64
}

pub fn oggpackB_read(b: &mut oggpack_buffer, bits: i32) -> i64 {
    let m = 32 - bits;

    if !(0..=32).contains(&m) {
        b.ptr = 0;
        b.endbyte = b.storage;
        b.endbit = 1;
        return -1;
    }

    let bits_total = bits + b.endbit;

    if b.endbyte + 4 >= b.storage {
        if b.endbyte > b.storage - (((bits_total + 7) >> 3) as i64) {
            b.ptr = 0;
            b.endbyte = b.storage;
            b.endbit = 1;
            return -1;
        } else if bits_total == 0 {
            return 0;
        }
    }

    let mut ret: u32 = 0;

    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            ret = (buf[b.ptr] as u32) << (24 + b.endbit);
        }

        if bits_total > 8 {
            if b.ptr + 1 < buf.len() {
                ret |= (buf[b.ptr + 1] as u32) << (16 + b.endbit);
            }
            if bits_total > 16 {
                if b.ptr + 2 < buf.len() {
                    ret |= (buf[b.ptr + 2] as u32) << (8 + b.endbit);
                }
                if bits_total > 24 {
                    if b.ptr + 3 < buf.len() {
                        ret |= (buf[b.ptr + 3] as u32) << (b.endbit);
                    }
                    if bits_total > 32 && b.endbit != 0 && b.ptr + 4 < buf.len() {
                        ret |= (buf[b.ptr + 4] as u32) >> (8 - b.endbit);
                    }
                }
            }
        }
    }

    let m_shift = (m >> 1) as u32;
    let m_shift_plus = ((m + 1) >> 1) as u32;
    ret = (ret >> m_shift) >> m_shift_plus;

    b.ptr += (bits_total / 8) as usize;
    b.endbyte += (bits_total / 8) as i64;
    b.endbit = bits_total & 7;
    ret as i64
}

pub fn oggpack_read1(b: &mut oggpack_buffer) -> i64 {
    if b.endbyte >= b.storage {
        b.ptr = 0;
        b.endbyte = b.storage;
        b.endbit = 1;
        return -1;
    }

    let mut ret = 0i64;
    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            ret = ((buf[b.ptr] as i64) >> b.endbit) & 1;
        }
    }

    b.endbit += 1;
    if b.endbit > 7 {
        b.endbit = 0;
        b.ptr += 1;
        b.endbyte += 1;
    }
    ret
}

pub fn oggpackB_read1(b: &mut oggpack_buffer) -> i64 {
    if b.endbyte >= b.storage {
        b.ptr = 0;
        b.endbyte = b.storage;
        b.endbit = 1;
        return -1;
    }

    let mut ret = 0i64;
    if let Some(ref buf) = b.buffer {
        if b.ptr < buf.len() {
            ret = ((buf[b.ptr] as i64) >> (7 - b.endbit)) & 1;
        }
    }

    b.endbit += 1;
    if b.endbit > 7 {
        b.endbit = 0;
        b.ptr += 1;
        b.endbyte += 1;
    }
    ret
}

pub fn oggpack_bytes(b: &oggpack_buffer) -> i64 {
    b.endbyte + ((b.endbit + 7) / 8) as i64
}

pub fn oggpack_bits(b: &oggpack_buffer) -> i64 {
    b.endbyte * 8 + b.endbit as i64
}

pub fn oggpackB_bytes(b: &oggpack_buffer) -> i64 {
    oggpack_bytes(b)
}

pub fn oggpackB_bits(b: &oggpack_buffer) -> i64 {
    oggpack_bits(b)
}

pub fn oggpack_get_buffer(b: &oggpack_buffer) -> Option<Vec<u8>> {
    b.buffer.clone()
}

pub fn oggpackB_get_buffer(b: &oggpack_buffer) -> Option<Vec<u8>> {
    oggpack_get_buffer(b)
}
