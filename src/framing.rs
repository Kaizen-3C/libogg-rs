// Names and control flow deliberately mirror upstream libogg C (bitwise.c/framing.c)
// so the port diffs side-by-side against the reference; see README "API shape".
#![allow(non_camel_case_types)]
use crate::ogg_types::ogg_int64_t;
use crate::ogg_types::ogg_uint32_t;

// ==== Shared types ====

#[derive(Clone)]
pub struct ogg_iovec_t {
    pub iov_base: Vec<u8>,
    pub iov_len: usize,
}

#[derive(Clone)]
pub struct ogg_page {
    pub header: Vec<u8>,
    pub header_len: i64,
    pub body: Vec<u8>,
    pub body_len: i64,
}

impl Default for ogg_page {
    fn default() -> Self {
        Self::new()
    }
}

impl ogg_page {
    pub fn new() -> ogg_page {
        ogg_page {
            header: Vec::new(),
            header_len: 0,
            body: Vec::new(),
            body_len: 0,
        }
    }
}

#[derive(Clone)]
pub struct ogg_stream_state {
    pub body_data: Vec<u8>,
    pub body_storage: i64,
    pub body_fill: i64,
    pub body_returned: i64,

    pub lacing_vals: Vec<i32>,
    pub granule_vals: Vec<ogg_int64_t>,
    pub lacing_storage: i64,
    pub lacing_fill: i64,
    pub lacing_packet: i64,
    pub lacing_returned: i64,

    pub header: [u8; 282],
    pub header_fill: i32,

    pub e_o_s: i32,
    pub b_o_s: i32,
    pub serialno: i64,
    pub pageno: i64,
    pub packetno: ogg_int64_t,
    pub granulepos: ogg_int64_t,

    // readiness flag: in C, allocated buffers signal validity.
    pub allocated: bool,
}

impl Default for ogg_stream_state {
    fn default() -> Self {
        Self::new()
    }
}

impl ogg_stream_state {
    pub fn new() -> ogg_stream_state {
        ogg_stream_state {
            body_data: Vec::new(),
            body_storage: 0,
            body_fill: 0,
            body_returned: 0,
            lacing_vals: Vec::new(),
            granule_vals: Vec::new(),
            lacing_storage: 0,
            lacing_fill: 0,
            lacing_packet: 0,
            lacing_returned: 0,
            header: [0u8; 282],
            header_fill: 0,
            e_o_s: 0,
            b_o_s: 0,
            serialno: 0,
            pageno: 0,
            packetno: 0,
            granulepos: 0,
            allocated: false,
        }
    }
}

#[derive(Clone)]
pub struct ogg_packet {
    pub packet: Vec<u8>,
    pub bytes: i64,
    pub b_o_s: i64,
    pub e_o_s: i64,
    pub granulepos: ogg_int64_t,
    pub packetno: ogg_int64_t,
}

impl Default for ogg_packet {
    fn default() -> Self {
        Self::new()
    }
}

impl ogg_packet {
    pub fn new() -> ogg_packet {
        ogg_packet {
            packet: Vec::new(),
            bytes: 0,
            b_o_s: 0,
            e_o_s: 0,
            granulepos: 0,
            packetno: 0,
        }
    }
}

#[derive(Clone)]
pub struct ogg_sync_state {
    pub data: Vec<u8>,
    pub storage: i32,
    pub fill: i32,
    pub returned: i32,
    pub unsynced: i32,
    pub headerbytes: i32,
    pub bodybytes: i32,
}

impl Default for ogg_sync_state {
    fn default() -> Self {
        Self::new()
    }
}

impl ogg_sync_state {
    pub fn new() -> ogg_sync_state {
        ogg_sync_state {
            data: Vec::new(),
            storage: 0,
            fill: 0,
            returned: 0,
            unsynced: 0,
            headerbytes: 0,
            bodybytes: 0,
        }
    }
}

// ==== Page accessors ====

pub fn ogg_page_version(og: &ogg_page) -> i32 {
    og.header[4] as i32
}

pub fn ogg_page_continued(og: &ogg_page) -> i32 {
    (og.header[5] & 0x01) as i32
}

pub fn ogg_page_bos(og: &ogg_page) -> i32 {
    (og.header[5] & 0x02) as i32
}

pub fn ogg_page_eos(og: &ogg_page) -> i32 {
    (og.header[5] & 0x04) as i32
}

pub fn ogg_page_granulepos(og: &ogg_page) -> ogg_int64_t {
    let page = &og.header;
    let mut granulepos: u64 = page[13] as u64;
    granulepos = (granulepos << 8) | (page[12] as u64);
    granulepos = (granulepos << 8) | (page[11] as u64);
    granulepos = (granulepos << 8) | (page[10] as u64);
    granulepos = (granulepos << 8) | (page[9] as u64);
    granulepos = (granulepos << 8) | (page[8] as u64);
    granulepos = (granulepos << 8) | (page[7] as u64);
    granulepos = (granulepos << 8) | (page[6] as u64);
    granulepos as ogg_int64_t
}

pub fn ogg_page_serialno(og: &ogg_page) -> i32 {
    ((og.header[14] as ogg_uint32_t)
        | ((og.header[15] as ogg_uint32_t) << 8)
        | ((og.header[16] as ogg_uint32_t) << 16)
        | ((og.header[17] as ogg_uint32_t) << 24)) as i32
}

pub fn ogg_page_pageno(og: &ogg_page) -> i64 {
    ((og.header[18] as ogg_uint32_t)
        | ((og.header[19] as ogg_uint32_t) << 8)
        | ((og.header[20] as ogg_uint32_t) << 16)
        | ((og.header[21] as ogg_uint32_t) << 24)) as i32 as i64
}

pub fn ogg_page_packets(og: &ogg_page) -> i32 {
    let n = og.header[26] as i32;
    let mut count = 0;
    let mut i = 0;
    while i < n {
        if og.header[(27 + i) as usize] < 255 {
            count += 1;
        }
        i += 1;
    }
    count
}

// ==== CRC ====

pub fn crc_build() -> [[ogg_uint32_t; 256]; 8] {
    let mut crc_lookup = [[0u32; 256]; 8];
    let polynomial: ogg_uint32_t = 0x04c11db7;
    let mut i = 0;
    while i <= 0xFF {
        let mut crc: ogg_uint32_t = (i as ogg_uint32_t) << 24;
        let mut j = 0;
        while j < 8 {
            crc = (crc << 1)
                ^ (if crc & (1u32 << 31) != 0 {
                    polynomial
                } else {
                    0
                });
            j += 1;
        }
        crc_lookup[0][i as usize] = crc;
        i += 1;
    }
    let mut i = 0;
    while i <= 0xFF {
        let mut j = 1;
        while j < 8 {
            crc_lookup[j][i as usize] = crc_lookup[0]
                [((crc_lookup[j - 1][i as usize] >> 24) & 0xFF) as usize]
                ^ (crc_lookup[j - 1][i as usize] << 8);
            j += 1;
        }
        i += 1;
    }
    crc_lookup
}

pub fn crc_table() -> &'static [[ogg_uint32_t; 256]; 8] {
    use std::sync::OnceLock;
    static TABLE: OnceLock<[[ogg_uint32_t; 256]; 8]> = OnceLock::new();
    TABLE.get_or_init(crc_build)
}

pub fn _os_update_crc(mut crc: ogg_uint32_t, buffer: &[u8], mut size: i32) -> ogg_uint32_t {
    let crc_lookup = crc_table();
    let mut pos = 0usize;
    while size >= 8 {
        crc ^= ((buffer[pos] as ogg_uint32_t) << 24)
            | ((buffer[pos + 1] as ogg_uint32_t) << 16)
            | ((buffer[pos + 2] as ogg_uint32_t) << 8)
            | (buffer[pos + 3] as ogg_uint32_t);

        crc = crc_lookup[7][(crc >> 24) as usize]
            ^ crc_lookup[6][((crc >> 16) & 0xFF) as usize]
            ^ crc_lookup[5][((crc >> 8) & 0xFF) as usize]
            ^ crc_lookup[4][(crc & 0xFF) as usize]
            ^ crc_lookup[3][buffer[pos + 4] as usize]
            ^ crc_lookup[2][buffer[pos + 5] as usize]
            ^ crc_lookup[1][buffer[pos + 6] as usize]
            ^ crc_lookup[0][buffer[pos + 7] as usize];

        pos += 8;
        size -= 8;
    }

    while size != 0 {
        size -= 1;
        crc = (crc << 8) ^ crc_lookup[0][(((crc >> 24) & 0xff) ^ (buffer[pos] as u32)) as usize];
        pos += 1;
    }
    crc
}

pub fn ogg_page_checksum_set(og: &mut ogg_page) {
    let _ = crc_table();
    let mut crc_reg: ogg_uint32_t = 0;

    og.header[22] = 0;
    og.header[23] = 0;
    og.header[24] = 0;
    og.header[25] = 0;

    crc_reg = _os_update_crc(crc_reg, &og.header, og.header_len as i32);
    crc_reg = _os_update_crc(crc_reg, &og.body, og.body_len as i32);

    og.header[22] = (crc_reg & 0xff) as u8;
    og.header[23] = ((crc_reg >> 8) & 0xff) as u8;
    og.header[24] = ((crc_reg >> 16) & 0xff) as u8;
    og.header[25] = ((crc_reg >> 24) & 0xff) as u8;
}

// ==== stream init/clear ====

pub fn ogg_stream_init(os: &mut ogg_stream_state, serialno: i32) -> i32 {
    *os = ogg_stream_state::new();
    os.body_storage = 16 * 1024;
    os.lacing_storage = 1024;

    os.body_data = vec![0u8; os.body_storage as usize];
    os.lacing_vals = vec![0i32; os.lacing_storage as usize];
    os.granule_vals = vec![0i64; os.lacing_storage as usize];

    os.allocated = true;
    os.serialno = serialno as i64;
    0
}

pub fn ogg_stream_check(os: &ogg_stream_state) -> i32 {
    if !os.allocated {
        return -1;
    }
    0
}

pub fn ogg_stream_clear(os: &mut ogg_stream_state) -> i32 {
    *os = ogg_stream_state::new();
    0
}

pub fn ogg_stream_destroy(os: &mut ogg_stream_state) -> i32 {
    ogg_stream_clear(os);
    0
}

// ==== buffer expansion ====

pub fn _os_body_expand(os: &mut ogg_stream_state, needed: i64) -> i32 {
    if os.body_storage - needed <= os.body_fill {
        if os.body_storage > i64::MAX - needed {
            ogg_stream_clear(os);
            return -1;
        }
        let mut body_storage = os.body_storage + needed;
        if body_storage < i64::MAX - 1024 {
            body_storage += 1024;
        }
        os.body_data.resize(body_storage as usize, 0);
        os.body_storage = body_storage;
    }
    0
}

pub fn _os_lacing_expand(os: &mut ogg_stream_state, needed: i64) -> i32 {
    if os.lacing_storage - needed <= os.lacing_fill {
        if os.lacing_storage > i64::MAX - needed {
            ogg_stream_clear(os);
            return -1;
        }
        let mut lacing_storage = os.lacing_storage + needed;
        if lacing_storage < i64::MAX - 32 {
            lacing_storage += 32;
        }
        os.lacing_vals.resize(lacing_storage as usize, 0);
        os.granule_vals.resize(lacing_storage as usize, 0);
        os.lacing_storage = lacing_storage;
    }
    0
}

// ==== encode ====

pub fn ogg_stream_iovecin(
    os: &mut ogg_stream_state,
    iov: &[ogg_iovec_t],
    count: i32,
    e_o_s: i64,
    granulepos: ogg_int64_t,
) -> i32 {
    let mut bytes: i64 = 0;

    if ogg_stream_check(os) != 0 {
        return -1;
    }
    // !iov case: in Rust the slice always exists; caller passes count.

    let mut i = 0;
    while i < count {
        let ilen = iov[i as usize].iov_len as i64;
        if (iov[i as usize].iov_len as u64) > (i64::MAX as u64) {
            return -1;
        }
        if bytes > i64::MAX - ilen {
            return -1;
        }
        bytes += ilen;
        i += 1;
    }
    let lacing_vals: i64 = bytes / 255 + 1;

    if os.body_returned != 0 {
        os.body_fill -= os.body_returned;
        if os.body_fill != 0 {
            let br = os.body_returned as usize;
            let fill = os.body_fill as usize;
            os.body_data.copy_within(br..br + fill, 0);
        }
        os.body_returned = 0;
    }

    if _os_body_expand(os, bytes) != 0 || _os_lacing_expand(os, lacing_vals) != 0 {
        return -1;
    }

    let mut i = 0;
    while i < count {
        let iv = &iov[i as usize];
        let dst = os.body_fill as usize;
        let len = iv.iov_len;
        os.body_data[dst..dst + len].copy_from_slice(&iv.iov_base[..len]);
        os.body_fill += iv.iov_len as i64;
        i += 1;
    }

    let lf = os.lacing_fill;
    let mut i: i64 = 0;
    while i < lacing_vals - 1 {
        os.lacing_vals[(lf + i) as usize] = 255;
        os.granule_vals[(lf + i) as usize] = os.granulepos;
        i += 1;
    }
    os.lacing_vals[(lf + i) as usize] = (bytes % 255) as i32;
    os.granule_vals[(lf + i) as usize] = granulepos;
    os.granulepos = granulepos;

    os.lacing_vals[lf as usize] |= 0x100;

    os.lacing_fill += lacing_vals;

    os.packetno += 1;

    if e_o_s != 0 {
        os.e_o_s = 1;
    }

    0
}

pub fn ogg_stream_packetin(os: &mut ogg_stream_state, op: &ogg_packet) -> i32 {
    let iov = ogg_iovec_t {
        iov_base: op.packet.clone(),
        iov_len: op.bytes as usize,
    };
    let arr = [iov];
    ogg_stream_iovecin(os, &arr, 1, op.e_o_s, op.granulepos)
}

pub fn ogg_stream_flush_i(
    os: &mut ogg_stream_state,
    og: &mut ogg_page,
    mut force: i32,
    nfill: i32,
) -> i32 {
    let mut i: i32;
    let mut vals: i32;

    let mut bytes: i32 = 0;
    let mut acc: i64 = 0;
    let mut granule_pos: ogg_int64_t = -1;

    if ogg_stream_check(os) != 0 {
        return 0;
    }
    let maxvals: i32 = if os.lacing_fill > 255 {
        255
    } else {
        os.lacing_fill as i32
    };
    if maxvals == 0 {
        return 0;
    }

    if os.b_o_s == 0 {
        granule_pos = 0;
        vals = 0;
        while vals < maxvals {
            if (os.lacing_vals[vals as usize] & 0x0ff) < 255 {
                vals += 1;
                break;
            }
            vals += 1;
        }
    } else {
        let mut packets_done = 0;
        let mut packet_just_done = 0;
        vals = 0;
        while vals < maxvals {
            if acc > (nfill as i64) && packet_just_done >= 4 {
                force = 1;
                break;
            }
            acc += (os.lacing_vals[vals as usize] & 0x0ff) as i64;
            if (os.lacing_vals[vals as usize] & 0xff) < 255 {
                granule_pos = os.granule_vals[vals as usize];
                packets_done += 1;
                packet_just_done = packets_done;
            } else {
                packet_just_done = 0;
            }
            vals += 1;
        }
        if vals == 255 {
            force = 1;
        }
    }

    if force == 0 {
        return 0;
    }

    os.header[0] = b'O';
    os.header[1] = b'g';
    os.header[2] = b'g';
    os.header[3] = b'S';

    os.header[4] = 0x00;

    os.header[5] = 0x00;
    if (os.lacing_vals[0] & 0x100) == 0 {
        os.header[5] |= 0x01;
    }
    if os.b_o_s == 0 {
        os.header[5] |= 0x02;
    }
    if os.e_o_s != 0 && os.lacing_fill == (vals as i64) {
        os.header[5] |= 0x04;
    }
    os.b_o_s = 1;

    i = 6;
    while i < 14 {
        os.header[i as usize] = (granule_pos & 0xff) as u8;
        granule_pos = ((granule_pos as u64) >> 8) as i64;
        i += 1;
    }

    {
        let mut serialno = os.serialno;
        i = 14;
        while i < 18 {
            os.header[i as usize] = (serialno & 0xff) as u8;
            serialno >>= 8;
            i += 1;
        }
    }

    if os.pageno == -1 {
        os.pageno = 0;
    }
    {
        let mut pageno = os.pageno;
        os.pageno += 1;
        i = 18;
        while i < 22 {
            os.header[i as usize] = (pageno & 0xff) as u8;
            pageno >>= 8;
            i += 1;
        }
    }

    os.header[22] = 0;
    os.header[23] = 0;
    os.header[24] = 0;
    os.header[25] = 0;

    os.header[26] = (vals & 0xff) as u8;
    i = 0;
    while i < vals {
        let v = (os.lacing_vals[i as usize] & 0xff) as u8;
        os.header[(i + 27) as usize] = v;
        bytes += v as i32;
        i += 1;
    }

    // set up ogg_page: copy header and body slices
    let header_len = vals + 27;
    og.header = os.header[..header_len as usize].to_vec();
    // pad to allow checksum indices 22..25 always valid (they are within header_len)
    og.header_len = header_len as i64;
    os.header_fill = header_len;

    let bstart = os.body_returned as usize;
    og.body = os.body_data[bstart..bstart + bytes as usize].to_vec();
    og.body_len = bytes as i64;

    os.lacing_fill -= vals as i64;
    {
        let lf = os.lacing_fill as usize;
        let v = vals as usize;
        os.lacing_vals.copy_within(v..v + lf, 0);
        os.granule_vals.copy_within(v..v + lf, 0);
    }
    os.body_returned += bytes as i64;

    ogg_page_checksum_set(og);

    // reflect any header changes (checksum) back is not needed since og owns copy;
    // but C's og->header points into os->header. We must copy checksum back to os->header
    // to preserve that the working header holds the crc. Copy back:
    for k in 0..header_len as usize {
        os.header[k] = og.header[k];
    }

    1
}

pub fn ogg_stream_flush(os: &mut ogg_stream_state, og: &mut ogg_page) -> i32 {
    ogg_stream_flush_i(os, og, 1, 4096)
}

pub fn ogg_stream_flush_fill(os: &mut ogg_stream_state, og: &mut ogg_page, nfill: i32) -> i32 {
    ogg_stream_flush_i(os, og, 1, nfill)
}

pub fn ogg_stream_pageout(os: &mut ogg_stream_state, og: &mut ogg_page) -> i32 {
    let mut force = 0;
    if ogg_stream_check(os) != 0 {
        return 0;
    }
    if os.lacing_fill != 0 && (os.e_o_s != 0 || os.b_o_s == 0) {
        force = 1;
    }
    ogg_stream_flush_i(os, og, force, 4096)
}

pub fn ogg_stream_pageout_fill(os: &mut ogg_stream_state, og: &mut ogg_page, nfill: i32) -> i32 {
    let mut force = 0;
    if ogg_stream_check(os) != 0 {
        return 0;
    }
    if os.lacing_fill != 0 && (os.e_o_s != 0 || os.b_o_s == 0) {
        force = 1;
    }
    ogg_stream_flush_i(os, og, force, nfill)
}

pub fn ogg_stream_eos(os: &ogg_stream_state) -> i32 {
    if ogg_stream_check(os) != 0 {
        return 1;
    }
    os.e_o_s
}

// ==== decode / sync ====

pub fn ogg_sync_init(oy: &mut ogg_sync_state) -> i32 {
    *oy = ogg_sync_state::new();
    0
}

pub fn ogg_sync_clear(oy: &mut ogg_sync_state) -> i32 {
    *oy = ogg_sync_state::new();
    0
}

pub fn ogg_sync_destroy(oy: &mut ogg_sync_state) -> i32 {
    ogg_sync_clear(oy);
    0
}

pub fn ogg_sync_check(oy: &ogg_sync_state) -> i32 {
    // In C: storage<0 indicates uninitialized. Our new() sets storage=0 and
    // ogg_sync_init zeroes everything, so storage==0 is 'ready'. We treat
    // a valid initialized state as ready.
    if oy.storage < 0 {
        return -1;
    }
    0
}

pub fn ogg_sync_buffer(oy: &mut ogg_sync_state, size: i64) -> i32 {
    // Returns the offset into oy.data at which caller may write, or -1 (NULL).
    if ogg_sync_check(oy) != 0 {
        return -1;
    }

    if oy.returned != 0 {
        oy.fill -= oy.returned;
        if oy.fill > 0 {
            let r = oy.returned as usize;
            let f = oy.fill as usize;
            oy.data.copy_within(r..r + f, 0);
        }
        oy.returned = 0;
    }

    if size > (oy.storage as i64) - (oy.fill as i64) {
        if size > (i32::MAX as i64) - 4096 - (oy.fill as i64) {
            ogg_sync_clear(oy);
            return -1;
        }
        let newsize: i64 = size + (oy.fill as i64) + 4096;
        oy.data.resize(newsize as usize, 0);
        oy.storage = newsize as i32;
    }

    oy.fill
}

pub fn ogg_sync_wrote(oy: &mut ogg_sync_state, bytes: i64) -> i32 {
    if ogg_sync_check(oy) != 0 {
        return -1;
    }
    if (oy.fill as i64) + bytes > (oy.storage as i64) {
        return -1;
    }
    oy.fill += bytes as i32;
    0
}

pub fn ogg_sync_pageseek(oy: &mut ogg_sync_state, og: &mut ogg_page) -> i64 {
    if ogg_sync_check(oy) != 0 {
        return 0;
    }

    let page_off = oy.returned as usize;
    let mut bytes = (oy.fill - oy.returned) as i64;

    if oy.headerbytes == 0 {
        if bytes < 27 {
            return 0;
        }
        if &oy.data[page_off..page_off + 4] != b"OggS" {
            return sync_fail(oy, page_off, bytes);
        }
        let headerbytes = oy.data[page_off + 26] as i32 + 27;
        if bytes < headerbytes as i64 {
            return 0;
        }
        let segs = oy.data[page_off + 26] as usize;
        for i in 0..segs {
            oy.bodybytes += oy.data[page_off + 27 + i] as i32;
        }
        oy.headerbytes = headerbytes;
    }

    if (oy.bodybytes + oy.headerbytes) as i64 > bytes {
        return 0;
    }

    {
        let mut chksum = [0u8; 4];
        chksum.copy_from_slice(&oy.data[page_off + 22..page_off + 26]);
        for k in 0..4 {
            oy.data[page_off + 22 + k] = 0;
        }

        let mut log = ogg_page::new();
        log.header = oy.data[page_off..page_off + oy.headerbytes as usize].to_vec();
        log.header_len = oy.headerbytes as i64;
        log.body = oy.data[page_off + oy.headerbytes as usize
            ..page_off + oy.headerbytes as usize + oy.bodybytes as usize]
            .to_vec();
        log.body_len = oy.bodybytes as i64;
        ogg_page_checksum_set(&mut log);

        // copy computed header (with crc) back into oy.data
        for k in 0..oy.headerbytes as usize {
            oy.data[page_off + k] = log.header[k];
        }

        if chksum != oy.data[page_off + 22..page_off + 26] {
            oy.data[page_off + 22..page_off + 26].copy_from_slice(&chksum);
            return sync_fail(oy, page_off, bytes);
        }
    }

    {
        let hb = oy.headerbytes as usize;
        let bb = oy.bodybytes as usize;
        og.header = oy.data[page_off..page_off + hb].to_vec();
        og.header_len = oy.headerbytes as i64;
        og.body = oy.data[page_off + hb..page_off + hb + bb].to_vec();
        og.body_len = oy.bodybytes as i64;

        oy.unsynced = 0;
        bytes = (oy.headerbytes + oy.bodybytes) as i64;
        oy.returned += bytes as i32;
        oy.headerbytes = 0;
        oy.bodybytes = 0;
        bytes
    }
}

pub fn sync_fail(oy: &mut ogg_sync_state, page_off: usize, bytes: i64) -> i64 {
    oy.headerbytes = 0;
    oy.bodybytes = 0;

    // search for possible capture: memchr for 'O' in page[1..bytes]
    let search_start = page_off + 1;
    let search_end = page_off + bytes as usize;
    let mut next_abs: usize = oy.fill as usize; // default: oy->data + oy->fill
    let mut found = false;
    let mut i = search_start;
    while i < search_end {
        if oy.data[i] == b'O' {
            next_abs = i;
            found = true;
            break;
        }
        i += 1;
    }
    if !found {
        next_abs = oy.fill as usize;
    }

    oy.returned = next_abs as i32;
    -((next_abs - page_off) as i64)
}

pub fn ogg_sync_pageout(oy: &mut ogg_sync_state, og: &mut ogg_page) -> i32 {
    if ogg_sync_check(oy) != 0 {
        return 0;
    }

    loop {
        let ret = ogg_sync_pageseek(oy, og);
        if ret > 0 {
            return 1;
        }
        if ret == 0 {
            return 0;
        }
        if oy.unsynced == 0 {
            oy.unsynced = 1;
            return -1;
        }
    }
}

pub fn ogg_stream_pagein(os: &mut ogg_stream_state, og: &ogg_page) -> i32 {
    let header = og.header.clone();
    let mut body = og.body.clone();
    let mut body_off: usize = 0;
    let mut bodysize: i64 = og.body_len;
    let mut segptr: i32 = 0;

    let version = ogg_page_version(og);
    let continued = ogg_page_continued(og);
    let mut bos = ogg_page_bos(og);
    let eos = ogg_page_eos(og);
    let granulepos = ogg_page_granulepos(og);
    let serialno = ogg_page_serialno(og);
    let pageno = ogg_page_pageno(og);
    let segments = header[26] as i32;

    if ogg_stream_check(os) != 0 {
        return -1;
    }

    {
        let lr = os.lacing_returned;
        let br = os.body_returned;

        if br != 0 {
            os.body_fill -= br;
            if os.body_fill != 0 {
                let b = br as usize;
                let f = os.body_fill as usize;
                os.body_data.copy_within(b..b + f, 0);
            }
            os.body_returned = 0;
        }

        if lr != 0 {
            if os.lacing_fill - lr != 0 {
                let l = lr as usize;
                let n = (os.lacing_fill - lr) as usize;
                os.lacing_vals.copy_within(l..l + n, 0);
                os.granule_vals.copy_within(l..l + n, 0);
            }
            os.lacing_fill -= lr;
            os.lacing_packet -= lr;
            os.lacing_returned = 0;
        }
    }

    if serialno != (os.serialno as i32) {
        return -1;
    }
    if version > 0 {
        return -1;
    }

    if _os_lacing_expand(os, (segments + 1) as i64) != 0 {
        return -1;
    }

    if pageno != os.pageno {
        let mut i = os.lacing_packet;
        while i < os.lacing_fill {
            os.body_fill -= (os.lacing_vals[i as usize] & 0xff) as i64;
            i += 1;
        }
        os.lacing_fill = os.lacing_packet;

        if os.pageno != -1 {
            os.lacing_vals[os.lacing_fill as usize] = 0x400;
            os.lacing_fill += 1;
            os.lacing_packet += 1;
        }
    }

    if continued != 0
        && (os.lacing_fill < 1
            || (os.lacing_vals[(os.lacing_fill - 1) as usize] & 0xff) < 255
            || os.lacing_vals[(os.lacing_fill - 1) as usize] == 0x400)
    {
        bos = 0;
        while segptr < segments {
            let val = header[(27 + segptr) as usize] as i32;
            body_off += val as usize;
            bodysize -= val as i64;
            if val < 255 {
                segptr += 1;
                break;
            }
            segptr += 1;
        }
    }

    if bodysize != 0 {
        if _os_body_expand(os, bodysize) != 0 {
            return -1;
        }
        let dst = os.body_fill as usize;
        let bsz = bodysize as usize;
        // account for shrink of body vec (only body_off..body_off+bsz used)
        let src = &mut body[body_off..body_off + bsz];
        os.body_data[dst..dst + bsz].copy_from_slice(src);
        os.body_fill += bodysize;
    }

    {
        let mut saved: i64 = -1;
        while segptr < segments {
            let val = header[(27 + segptr) as usize] as i32;
            os.lacing_vals[os.lacing_fill as usize] = val;
            os.granule_vals[os.lacing_fill as usize] = -1;

            if bos != 0 {
                os.lacing_vals[os.lacing_fill as usize] |= 0x100;
                bos = 0;
            }

            if val < 255 {
                saved = os.lacing_fill;
            }

            os.lacing_fill += 1;
            segptr += 1;

            if val < 255 {
                os.lacing_packet = os.lacing_fill;
            }
        }

        if saved != -1 {
            os.granule_vals[saved as usize] = granulepos;
        }
    }

    if eos != 0 {
        os.e_o_s = 1;
        if os.lacing_fill > 0 {
            os.lacing_vals[(os.lacing_fill - 1) as usize] |= 0x200;
        }
    }

    os.pageno = pageno + 1;

    0
}

pub fn ogg_sync_reset(oy: &mut ogg_sync_state) -> i32 {
    if ogg_sync_check(oy) != 0 {
        return -1;
    }
    oy.fill = 0;
    oy.returned = 0;
    oy.unsynced = 0;
    oy.headerbytes = 0;
    oy.bodybytes = 0;
    0
}

pub fn ogg_stream_reset(os: &mut ogg_stream_state) -> i32 {
    if ogg_stream_check(os) != 0 {
        return -1;
    }
    os.body_fill = 0;
    os.body_returned = 0;
    os.lacing_fill = 0;
    os.lacing_packet = 0;
    os.lacing_returned = 0;
    os.header_fill = 0;
    os.e_o_s = 0;
    os.b_o_s = 0;
    os.pageno = -1;
    os.packetno = 0;
    os.granulepos = 0;
    0
}

pub fn ogg_stream_reset_serialno(os: &mut ogg_stream_state, serialno: i32) -> i32 {
    if ogg_stream_check(os) != 0 {
        return -1;
    }
    ogg_stream_reset(os);
    os.serialno = serialno as i64;
    0
}

pub fn _packetout(os: &mut ogg_stream_state, op: Option<&mut ogg_packet>, adv: i32) -> i32 {
    let mut ptr = os.lacing_returned;

    if os.lacing_packet <= ptr {
        return 0;
    }

    if os.lacing_vals[ptr as usize] & 0x400 != 0 {
        os.lacing_returned += 1;
        os.packetno += 1;
        return -1;
    }

    if op.is_none() && adv == 0 {
        return 1;
    }

    {
        let mut size = os.lacing_vals[ptr as usize] & 0xff;
        let mut bytes: i64 = size as i64;
        let mut eos = os.lacing_vals[ptr as usize] & 0x200;
        let bos = os.lacing_vals[ptr as usize] & 0x100;

        while size == 255 {
            ptr += 1;
            let val = os.lacing_vals[ptr as usize];
            size = val & 0xff;
            if val & 0x200 != 0 {
                eos = 0x200;
            }
            bytes += size as i64;
        }

        if let Some(op) = op {
            op.e_o_s = eos as i64;
            op.b_o_s = bos as i64;
            let start = os.body_returned as usize;
            op.packet = os.body_data[start..start + bytes as usize].to_vec();
            op.packetno = os.packetno;
            op.granulepos = os.granule_vals[ptr as usize];
            op.bytes = bytes;
        }

        if adv != 0 {
            os.body_returned += bytes;
            os.lacing_returned = ptr + 1;
            os.packetno += 1;
        }
    }
    1
}

pub fn ogg_stream_packetout(os: &mut ogg_stream_state, op: &mut ogg_packet) -> i32 {
    if ogg_stream_check(os) != 0 {
        return 0;
    }
    _packetout(os, Some(op), 1)
}

pub fn ogg_stream_packetpeek(os: &mut ogg_stream_state, op: &mut ogg_packet) -> i32 {
    if ogg_stream_check(os) != 0 {
        return 0;
    }
    _packetout(os, Some(op), 0)
}

pub fn ogg_packet_clear(op: &mut ogg_packet) {
    *op = ogg_packet::new();
}
