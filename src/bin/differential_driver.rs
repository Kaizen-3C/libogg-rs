use std::io::{self, BufRead};

use libogg_rs::bitwise::{
    oggpackB_adv, oggpackB_adv1, oggpackB_bits, oggpackB_bytes, oggpackB_get_buffer, oggpackB_look,
    oggpackB_look1, oggpackB_read, oggpackB_read1, oggpackB_readinit, oggpackB_reset,
    oggpackB_write, oggpackB_writealign, oggpackB_writecheck, oggpackB_writeclear,
    oggpackB_writecopy, oggpackB_writeinit, oggpackB_writetrunc, oggpack_adv, oggpack_adv1,
    oggpack_bits, oggpack_buffer, oggpack_bytes, oggpack_get_buffer, oggpack_look, oggpack_look1,
    oggpack_read, oggpack_read1, oggpack_readinit, oggpack_reset, oggpack_write,
    oggpack_writealign, oggpack_writecheck, oggpack_writeclear, oggpack_writecopy,
    oggpack_writeinit, oggpack_writetrunc,
};
use libogg_rs::framing::{
    ogg_iovec_t, ogg_packet, ogg_page, ogg_page_bos, ogg_page_continued, ogg_page_eos,
    ogg_page_granulepos, ogg_page_packets, ogg_page_pageno, ogg_page_serialno, ogg_page_version,
    ogg_stream_check, ogg_stream_clear, ogg_stream_eos, ogg_stream_flush, ogg_stream_flush_fill,
    ogg_stream_init, ogg_stream_iovecin, ogg_stream_packetin, ogg_stream_packetout,
    ogg_stream_packetpeek, ogg_stream_pagein, ogg_stream_pageout, ogg_stream_pageout_fill,
    ogg_stream_reset, ogg_stream_reset_serialno, ogg_stream_state, ogg_sync_buffer, ogg_sync_check,
    ogg_sync_clear, ogg_sync_init, ogg_sync_pageout, ogg_sync_pageseek, ogg_sync_reset,
    ogg_sync_state, ogg_sync_wrote,
};

fn hexval(c: char) -> i32 {
    if c.is_ascii_digit() {
        (c as i32) - ('0' as i32)
    } else if ('a'..='f').contains(&c) {
        (c as i32) - ('a' as i32) + 10
    } else if ('A'..='F').contains(&c) {
        (c as i32) - ('A' as i32) + 10
    } else {
        -1
    }
}

fn dump_buffer(o: &oggpack_buffer, msb: bool) {
    let buf = if msb {
        oggpackB_get_buffer(o)
    } else {
        oggpack_get_buffer(o)
    };
    let n = if msb {
        oggpackB_bytes(o)
    } else {
        oggpack_bytes(o)
    };

    match buf {
        None => println!("H -"),
        Some(b) => {
            print!("H ");
            for i in 0..n {
                print!("{:02x}", b[i as usize]);
            }
            println!();
        }
    }
}

fn run_bitwise(msb: bool, tokens: Vec<String>) {
    let mut src: Vec<u8> = vec![0; 8192];
    let mut o = oggpack_buffer {
        endbyte: 0,
        endbit: 0,
        buffer: None,
        ptr: 0,
        storage: 0,
    };
    let mut r = oggpack_buffer {
        endbyte: 0,
        endbit: 0,
        buffer: None,
        ptr: 0,
        storage: 0,
    };

    let mut reading = false;
    let mut dumped = false;

    if msb {
        oggpackB_writeinit(&mut o);
    } else {
        oggpack_writeinit(&mut o);
    }

    let mut idx = 1;
    while idx < tokens.len() {
        let tok = &tokens[idx];
        if tok.is_empty() {
            idx += 1;
            continue;
        }

        match tok.chars().next().unwrap() {
            'w' => {
                idx += 1;
                let v: u32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                idx += 1;
                let n: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                if msb {
                    oggpackB_write(&mut o, v, n);
                } else {
                    oggpack_write(&mut o, v, n);
                }
            }
            'a' => {
                if msb {
                    oggpackB_writealign(&mut o);
                } else {
                    oggpack_writealign(&mut o);
                }
            }
            't' => {
                idx += 1;
                let mut n: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                let cur = if msb {
                    oggpackB_bits(&o)
                } else {
                    oggpack_bits(&o)
                };
                if n < 0 {
                    n = 0;
                }
                if n > cur {
                    n = cur;
                }
                if msb {
                    oggpackB_writetrunc(&mut o, n);
                } else {
                    oggpack_writetrunc(&mut o, n);
                }
            }
            'c' => {
                idx += 1;
                let hex = tokens.get(idx).cloned().unwrap_or_default();
                idx += 1;
                let mut n: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);

                let mut len: i64 = 0;
                let hex_chars: Vec<char> = hex.chars().collect();
                while 2 * len < (hex_chars.len() as i64)
                    && 2 * len + 1 < (hex_chars.len() as i64)
                    && len < 8192
                {
                    let hi = hexval(hex_chars[(2 * len) as usize]);
                    let lo = hexval(hex_chars[(2 * len + 1) as usize]);
                    if hi < 0 || lo < 0 {
                        break;
                    }
                    src[len as usize] = ((hi << 4) | lo) as u8;
                    len += 1;
                }

                if n < 0 {
                    n = 0;
                }
                if n > 8 * len {
                    n = 8 * len;
                }
                if msb {
                    oggpackB_writecopy(&mut o, &src[..len as usize], n);
                } else {
                    oggpack_writecopy(&mut o, &src[..len as usize], n);
                }
            }
            'k' => {
                let check = if msb {
                    oggpackB_writecheck(&o)
                } else {
                    oggpack_writecheck(&o)
                };
                println!("k {}", check);
            }
            'y' => {
                let bytes = if msb {
                    oggpackB_bytes(&o)
                } else {
                    oggpack_bytes(&o)
                };
                let bits = if msb {
                    oggpackB_bits(&o)
                } else {
                    oggpack_bits(&o)
                };
                println!("y {} {}", bytes, bits);
            }
            'R' => {
                dump_buffer(&o, msb);
                dumped = true;
                let buf = if msb {
                    oggpackB_get_buffer(&o)
                } else {
                    oggpack_get_buffer(&o)
                };
                if let Some(b) = buf {
                    let n = (if msb {
                        oggpackB_bytes(&o)
                    } else {
                        oggpack_bytes(&o)
                    }) as usize;
                    let n = n.min(b.len());
                    if msb {
                        oggpackB_readinit(&mut r, &b[..n]);
                    } else {
                        oggpack_readinit(&mut r, &b[..n]);
                    }
                    reading = true;
                }
            }
            'r' => {
                idx += 1;
                let n: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                if reading {
                    let val = if msb {
                        oggpackB_read(&mut r, n)
                    } else {
                        oggpack_read(&mut r, n)
                    };
                    println!("{}", val as i32);
                }
            }
            'l' => {
                idx += 1;
                let n: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                if reading {
                    let val = if msb {
                        oggpackB_look(&r, n)
                    } else {
                        oggpack_look(&r, n)
                    };
                    println!("{}", val as i32);
                }
            }
            '1' => {
                if reading {
                    let val = if msb {
                        oggpackB_read1(&mut r)
                    } else {
                        oggpack_read1(&mut r)
                    };
                    println!("{}", val as i32);
                }
            }
            'L' => {
                if reading {
                    let val = if msb {
                        oggpackB_look1(&r)
                    } else {
                        oggpack_look1(&r)
                    };
                    println!("{}", val as i32);
                }
            }
            'v' => {
                idx += 1;
                let n: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                if reading {
                    if msb {
                        oggpackB_adv(&mut r, n);
                    } else {
                        oggpack_adv(&mut r, n);
                    }
                }
            }
            'V' => {
                if reading {
                    if msb {
                        oggpackB_adv1(&mut r);
                    } else {
                        oggpack_adv1(&mut r);
                    }
                }
            }
            'z' if reading => {
                let bytes = if msb {
                    oggpackB_bytes(&r)
                } else {
                    oggpack_bytes(&r)
                };
                let bits = if msb {
                    oggpackB_bits(&r)
                } else {
                    oggpack_bits(&r)
                };
                println!("z {} {}", bytes, bits);
            }
            'E' => {
                if msb {
                    oggpackB_reset(&mut o);
                } else {
                    oggpack_reset(&mut o);
                }
            }
            _ => {}
        }
        idx += 1;
    }

    if !dumped {
        dump_buffer(&o, msb);
        let bytes = if msb {
            oggpackB_bytes(&o)
        } else {
            oggpack_bytes(&o)
        };
        let bits = if msb {
            oggpackB_bits(&o)
        } else {
            oggpack_bits(&o)
        };
        println!("y {} {}", bytes, bits);
    }

    if msb {
        oggpackB_writeclear(&mut o);
    } else {
        oggpack_writeclear(&mut o);
    }
}

fn synth(dst: &mut [u8], len: usize, mut seed: u32) {
    for b in dst.iter_mut().take(len) {
        seed = seed.wrapping_mul(1103515245u32).wrapping_add(12345u32);
        *b = ((seed >> 16) & 0xff) as u8;
    }
}

fn fnv32(p: &[u8], n: i64) -> u32 {
    let mut h: u32 = 2166136261u32;
    for &byte in p.iter().take(n as usize) {
        h ^= byte as u32;
        h = h.wrapping_mul(16777619u32);
    }
    h
}

fn emit_page(og: &ogg_page) {
    let mut crc: u32 = 0;
    if og.header_len >= 26 {
        crc = (og.header[22] as u32)
            | ((og.header[23] as u32) << 8)
            | ((og.header[24] as u32) << 16)
            | ((og.header[25] as u32) << 24);
    }
    println!(
        "P {} {} {} {} {} {} {} {} {:08x}",
        og.header_len,
        og.body_len,
        ogg_page_pageno(og),
        ogg_page_granulepos(og),
        if ogg_page_bos(og) != 0 { 1 } else { 0 },
        if ogg_page_eos(og) != 0 { 1 } else { 0 },
        if ogg_page_continued(og) != 0 { 1 } else { 0 },
        ogg_page_packets(og),
        crc
    );
}

fn run_framing(tokens: Vec<String>) {
    const ACCUM_MAX: usize = 4 * 1024 * 1024;
    const PKT_MAX: usize = 256 * 1024;

    let mut accum = vec![0u8; ACCUM_MAX];
    let mut accum_len: usize;
    let mut pktbuf = vec![0u8; PKT_MAX];

    let mut os = ogg_stream_state::new();
    let serial: i32 = tokens.get(1).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
    let chunk: i64 = tokens.get(2).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
    let mut pno: i64 = 0;

    ogg_stream_init(&mut os, serial);

    accum_len = 0;
    let mut idx = 3;

    while idx < tokens.len() {
        let tok = &tokens[idx];
        if tok.is_empty() {
            idx += 1;
            continue;
        }

        match tok.chars().next().unwrap() {
            'p' | 'b' | 'e' => {
                let kind = tok.chars().next().unwrap();
                idx += 1;
                let len: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                idx += 1;
                let seed: u32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                idx += 1;
                let gp: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);

                let len = if len < 0 {
                    0
                } else if len > PKT_MAX as i64 {
                    PKT_MAX as i64
                } else {
                    len
                };

                synth(&mut pktbuf, len as usize, seed);

                let mut op = ogg_packet::new();
                op.packet = pktbuf[..len as usize].to_vec();
                op.bytes = len;
                op.b_o_s = if kind == 'b' { 1 } else { 0 };
                op.e_o_s = if kind == 'e' { 1 } else { 0 };
                op.granulepos = gp;
                op.packetno = pno;
                pno += 1;

                ogg_stream_packetin(&mut os, &op);
            }
            'g' => {
                let mut og = ogg_page::new();
                while ogg_stream_pageout(&mut os, &mut og) > 0 {
                    if accum_len + og.header_len as usize + og.body_len as usize <= ACCUM_MAX {
                        accum[accum_len..accum_len + og.header_len as usize]
                            .copy_from_slice(&og.header);
                        accum_len += og.header_len as usize;
                        accum[accum_len..accum_len + og.body_len as usize]
                            .copy_from_slice(&og.body);
                        accum_len += og.body_len as usize;
                    }
                    emit_page(&og);
                }
            }
            'f' => {
                let mut og = ogg_page::new();
                while ogg_stream_flush(&mut os, &mut og) > 0 {
                    if accum_len + og.header_len as usize + og.body_len as usize <= ACCUM_MAX {
                        accum[accum_len..accum_len + og.header_len as usize]
                            .copy_from_slice(&og.header);
                        accum_len += og.header_len as usize;
                        accum[accum_len..accum_len + og.body_len as usize]
                            .copy_from_slice(&og.body);
                        accum_len += og.body_len as usize;
                    }
                    emit_page(&og);
                }
            }
            'x' => {
                idx += 1;
                let n: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                if accum_len > 0 {
                    let pos = ((n % accum_len as i64) + accum_len as i64) % accum_len as i64;
                    accum[pos as usize] ^= 0xff;
                }
            }
            'T' => {
                idx += 1;
                let n: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                let n = if n < 0 { 0 } else { n };
                if (n as usize) < accum_len {
                    accum_len = n as usize;
                }
            }
            's' => {
                idx += 1;
                let n: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                let mut n = if n < 0 { 0 } else { n };
                if (n as usize) > accum_len {
                    n = accum_len as i64;
                }
                if n > 0 {
                    accum.copy_within(n as usize..accum_len, 0);
                }
                accum_len -= n as usize;
            }
            'i' => {
                idx += 1;
                let len: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                idx += 1;
                let seed: u32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                idx += 1;
                let gp: i64 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                let len = if len < 0 {
                    0
                } else if len > PKT_MAX as i64 {
                    PKT_MAX as i64
                } else {
                    len
                } as usize;
                synth(&mut pktbuf, len, seed);
                let half = len / 2;
                let iov = [
                    ogg_iovec_t {
                        iov_base: pktbuf[..half].to_vec(),
                        iov_len: half,
                    },
                    ogg_iovec_t {
                        iov_base: pktbuf[half..len].to_vec(),
                        iov_len: len - half,
                    },
                ];
                ogg_stream_iovecin(&mut os, &iov, 2, 0, gp);
                pno += 1;
            }
            'O' => {
                idx += 1;
                let nfill: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                let mut og = ogg_page::new();
                while ogg_stream_pageout_fill(&mut os, &mut og, nfill) > 0 {
                    if accum_len + og.header_len as usize + og.body_len as usize <= ACCUM_MAX {
                        accum[accum_len..accum_len + og.header_len as usize]
                            .copy_from_slice(&og.header);
                        accum_len += og.header_len as usize;
                        accum[accum_len..accum_len + og.body_len as usize]
                            .copy_from_slice(&og.body);
                        accum_len += og.body_len as usize;
                    }
                    emit_page(&og);
                }
            }
            'F' => {
                idx += 1;
                let nfill: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                let mut og = ogg_page::new();
                while ogg_stream_flush_fill(&mut os, &mut og, nfill) > 0 {
                    if accum_len + og.header_len as usize + og.body_len as usize <= ACCUM_MAX {
                        accum[accum_len..accum_len + og.header_len as usize]
                            .copy_from_slice(&og.header);
                        accum_len += og.header_len as usize;
                        accum[accum_len..accum_len + og.body_len as usize]
                            .copy_from_slice(&og.body);
                        accum_len += og.body_len as usize;
                    }
                    emit_page(&og);
                }
            }
            'Q' => {
                println!("Q {} {}", ogg_stream_eos(&os), ogg_stream_check(&os));
            }
            'Y' => {
                ogg_stream_reset(&mut os);
            }
            'W' => {
                idx += 1;
                let ser: i32 = tokens.get(idx).map(|s| s.parse().unwrap_or(0)).unwrap_or(0);
                ogg_stream_reset_serialno(&mut os, ser);
            }
            'd' => {
                let mut fed: i64 = 0;
                let mut step: i64 = if chunk <= 0 { accum_len as i64 } else { chunk };
                if step <= 0 {
                    step = 1;
                }
                let mut oy = ogg_sync_state::new();
                ogg_sync_init(&mut oy);
                let mut ds = ogg_stream_state::new();
                ogg_stream_init(&mut ds, serial);

                while fed < accum_len as i64 || fed == 0 {
                    let mut now = accum_len as i64 - fed;
                    if now > step {
                        now = step;
                    }
                    if now > 0 {
                        let buf_ret = ogg_sync_buffer(&mut oy, now);
                        if buf_ret < 0 {
                            break;
                        }
                        let buf_off = buf_ret as usize;
                        oy.data[buf_off..buf_off + now as usize]
                            .copy_from_slice(&accum[fed as usize..(fed + now) as usize]);
                        ogg_sync_wrote(&mut oy, now);
                        fed += now;
                    }

                    loop {
                        let mut og = ogg_page::new();
                        if ogg_sync_pageout(&mut oy, &mut og) <= 0 {
                            break;
                        }
                        println!(
                            "H {} {} {} {}",
                            ogg_page_version(&og),
                            ogg_page_serialno(&og),
                            ogg_page_pageno(&og),
                            ogg_page_packets(&og)
                        );
                        ogg_stream_pagein(&mut ds, &og);
                        loop {
                            let mut pp = ogg_packet::new();
                            let pk = ogg_stream_packetpeek(&mut ds, &mut pp);
                            let mut dp = ogg_packet::new();
                            let po = ogg_stream_packetout(&mut ds, &mut dp);
                            if po == 0 {
                                break;
                            }
                            if po < 0 {
                                println!("K -1");
                                continue;
                            }
                            let crc = fnv32(&dp.packet, dp.bytes);
                            println!(
                                "k {} {:08x} {} {} {} {} pk={}",
                                dp.bytes,
                                crc,
                                dp.granulepos,
                                dp.b_o_s,
                                dp.e_o_s,
                                dp.packetno,
                                if pk > 0 && pp.bytes == dp.bytes { 1 } else { 0 }
                            );
                        }
                    }

                    if accum_len == 0 {
                        break;
                    }
                }
                ogg_sync_reset(&mut oy);
                println!("qr {}", ogg_sync_check(&oy));
                ogg_stream_clear(&mut ds);
                ogg_sync_clear(&mut oy);
            }
            'D' => {
                let mut fed: i64 = 0;
                let mut step: i64 = if chunk <= 0 { accum_len as i64 } else { chunk };
                if step <= 0 {
                    step = 1;
                }

                let mut oy = ogg_sync_state::new();
                ogg_sync_init(&mut oy);
                let mut ds = ogg_stream_state::new();
                ogg_stream_init(&mut ds, serial);

                while fed < accum_len as i64 || fed == 0 {
                    let mut now = accum_len as i64 - fed;
                    if now > step {
                        now = step;
                    }
                    if now > 0 {
                        let buf_ret = ogg_sync_buffer(&mut oy, now);
                        if buf_ret < 0 {
                            break;
                        }
                        let buf_off = buf_ret as usize;
                        oy.data[buf_off..buf_off + now as usize]
                            .copy_from_slice(&accum[fed as usize..(fed + now) as usize]);
                        ogg_sync_wrote(&mut oy, now);
                        fed += now;
                    }

                    loop {
                        let mut og = ogg_page::new();
                        let ret = ogg_sync_pageseek(&mut oy, &mut og);
                        if ret == 0 {
                            break;
                        }
                        if ret < 0 {
                            println!("N {}", ret);
                            continue;
                        }
                        println!(
                            "G {} {} {} {} {} {} {} {}",
                            ret,
                            ogg_page_serialno(&og),
                            ogg_page_pageno(&og),
                            ogg_page_granulepos(&og),
                            if ogg_page_bos(&og) != 0 { 1 } else { 0 },
                            if ogg_page_eos(&og) != 0 { 1 } else { 0 },
                            if ogg_page_continued(&og) != 0 { 1 } else { 0 },
                            ogg_page_packets(&og)
                        );

                        let iret = ogg_stream_pagein(&mut ds, &og);
                        if iret != 0 {
                            println!("I {}", iret);
                        }

                        loop {
                            let mut dp = ogg_packet::new();
                            let pret = ogg_stream_packetout(&mut ds, &mut dp);
                            if pret == 0 {
                                break;
                            }
                            if pret < 0 {
                                println!("K -1");
                                continue;
                            }
                            let crc = fnv32(&dp.packet, dp.bytes);
                            println!(
                                "K {} {:08x} {} {} {} {}",
                                dp.bytes, crc, dp.granulepos, dp.b_o_s, dp.e_o_s, dp.packetno
                            );
                        }
                    }

                    if accum_len == 0 {
                        break;
                    }
                }

                ogg_stream_clear(&mut ds);
                ogg_sync_clear(&mut oy);
            }
            _ => {}
        }
        idx += 1;
    }

    ogg_stream_clear(&mut os);
}

fn main() {
    let stdin = io::stdin();
    let reader = stdin.lock();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        let tokens: Vec<String> = line
            .split([' ', '\t', '\r', '\n'])
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();

        if tokens.is_empty() {
            continue;
        }

        match tokens[0].chars().next() {
            Some('A') => run_bitwise(false, tokens),
            Some('B') => run_bitwise(true, tokens),
            Some('S') => run_framing(tokens),
            _ => {}
        }

        println!(".");
    }
}
