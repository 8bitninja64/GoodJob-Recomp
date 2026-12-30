//! The launcher's background and logo, from the title screen in the player's own copy. The game keeps both in one
//! Unity bundle of version 1.0.0, so their places in it are known.

use kirikae_loader::romfs::{self, Reader, RomFs};

use crate::{paths, sha256};

const BUNDLE: &str = "/Data/StreamingAssets/AssetBundles/textures/ui";
const BUNDLE_HASH: &str = "aff28cafa3a2a02b129ce16619d73e34bc8ca02ec0880d00226b18f99ccb169e";
/// The unpacked bundle: a file of objects, then the pictures' data.
const PICTURES_AT: usize = 253_528;
/// Width, height and place of the pictures, both stored bottom row first.
const LOGO: (usize, usize, usize) = (860, 630, 797_760);
const BACKGROUND: (usize, usize, usize) = (1920, 1080, 3_533_712);

const NAMES: [&str; 3] = ["background.png", "logo.png", "logo.rgba"];

pub fn ready() -> bool {
    NAMES.iter().all(|n| paths::launcher().join(n).is_file())
}

pub fn make(game: &RomFs) -> Result<(), String> {
    let mut r = Reader::open(game).map_err(|e| e.to_string())?;
    let file = romfs::lookup(&mut r, BUNDLE).map_err(|e| e.to_string())?.ok_or("the title screen's pictures are missing")?;
    let mut bundle = vec![0; file.size as usize];
    let mut at = 0;
    while at < bundle.len() {
        match r.read_at(file.offset + at as u64, &mut bundle[at..]) {
            Ok(n) if n > 0 => at += n,
            _ => return Err("the title screen's pictures cannot be read".into()),
        }
    }
    if sha256::hex(&bundle) != BUNDLE_HASH {
        return Err("the title screen's pictures are not those of version 1.0.0".into());
    }
    let data = unpack(&bundle).ok_or("the title screen's pictures cannot be unpacked")?;
    let pictures = data.get(PICTURES_AT..).ok_or("the title screen's pictures are too short")?;
    let part = |(w, h, at): (usize, usize, usize), bytes: usize| pictures.get(at..at + bytes).map(|d| (w, h, d)).ok_or("the title screen's pictures are too short");

    let (w, h, d) = part(LOGO, LOGO.0 * LOGO.1 * 4)?;
    let logo = flipped(d, w * 4);
    let (bw, bh, d) = part(BACKGROUND, BACKGROUND.0 * BACKGROUND.1 / 2)?;
    let background = flipped(&bc1(d, bw, bh), bw * 4);

    let dir = paths::launcher();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // For the F1 menu, which reads no PNG: width, height, then the pixels at half the size.
    let mut small = Vec::new();
    small.extend((w as u32 / 2).to_le_bytes());
    small.extend((h as u32 / 2).to_le_bytes());
    small.extend(half(&logo, w, h));
    for (name, bytes) in [("background.png", png(&background, bw, bh)), ("logo.png", png(&logo, w, h)), ("logo.rgba", small)] {
        let new = dir.join("picture.new");
        std::fs::write(&new, bytes).and_then(|()| std::fs::rename(&new, dir.join(name))).map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}

fn flipped(d: &[u8], row: usize) -> Vec<u8> {
    d.chunks_exact(row).rev().flatten().copied().collect()
}

/// Half the size, by the mean of four pixels weighted with their opacity.
fn half(d: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h / 2 {
        for x in 0..w / 2 {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| &d[((2 * y + b) * w + 2 * x + a) * 4..][..4]);
            let opaque: u32 = four.iter().map(|p| p[3] as u32).sum();
            for c in 0..3 {
                out.push(if opaque == 0 { 255 } else { (four.iter().map(|p| p[c] as u32 * p[3] as u32).sum::<u32>() / opaque) as u8 });
            }
            out.push((opaque / 4) as u8);
        }
    }
    out
}

/// BC1 blocks as RGBA.
fn bc1(d: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![255; w * h * 4];
    for (i, b) in d.chunks_exact(8).enumerate() {
        let (c0, c1) = (u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]));
        let rgb = |c: u16| {
            let (r, g, b) = ((c >> 11) as u32, (c >> 5 & 63) as u32, (c & 31) as u32);
            [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2]
        };
        let (a, z) = (rgb(c0), rgb(c1));
        let blend = |n: u32, m: u32| std::array::from_fn(|k| (a[k] * n + z[k] * m) / (n + m));
        let colors = if c0 > c1 { [a, z, blend(2, 1), blend(1, 2)] } else { [a, z, blend(1, 1), [0; 3]] };
        let bits = u32::from_le_bytes(b[4..8].try_into().unwrap());
        let (bx, by) = (i % (w / 4) * 4, i / (w / 4) * 4);
        for k in 0..16 {
            let at = ((by + k / 4) * w + bx + k % 4) * 4;
            for c in 0..3 {
                out[at + c] = colors[(bits >> (2 * k) & 3) as usize][c] as u8;
            }
        }
    }
    out
}

fn png(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let from = out.len();
        out.extend(name);
        out.extend(data);
        let sum = out[from..].iter().fold(!0u32, |c, &b| (0..8).fold(c ^ b as u32, |c, _| if c & 1 != 0 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }));
        out.extend((!sum).to_be_bytes());
    };
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &head);
    let rows: Vec<u8> = rgba.chunks_exact(w * 4).flat_map(|row| [0u8].iter().chain(row)).copied().collect();
    chunk(b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6));
    chunk(b"IEND", &[]);
    out
}

/// The contents of a UnityFS bundle, one block after the other.
fn unpack(b: &[u8]) -> Option<Vec<u8>> {
    let be32 = |b: &[u8], at: usize| b.get(at..at + 4).map(|v| u32::from_be_bytes(v.try_into().unwrap()) as usize);
    let mut at = b.strip_prefix(b"UnityFS\0").map(|_| 12)?;
    for _ in 0..2 {
        at += b.get(at..)?.iter().position(|c| *c == 0)? + 1;
    }
    at += 8; // the bundle's size
    let (packed, size, flags) = (be32(b, at)?, be32(b, at + 4)?, be32(b, at + 8)?);
    at += 12;
    let (list, mut data) = if flags & 0x80 != 0 { (b.get(b.len().checked_sub(packed)?..)?, at) } else { (b.get(at..at + packed)?, at + packed) };
    let list = unpack_block(list, size, flags)?;
    let mut out = Vec::new();
    for i in 0..be32(&list, 16)? {
        let (size, packed) = (be32(&list, 20 + 10 * i)?, be32(&list, 24 + 10 * i)?);
        let flags = u16::from_be_bytes(list.get(28 + 10 * i..30 + 10 * i)?.try_into().unwrap());
        out.extend(unpack_block(b.get(data..data + packed)?, size, flags as usize)?);
        data += packed;
    }
    Some(out)
}

fn unpack_block(d: &[u8], size: usize, flags: usize) -> Option<Vec<u8>> {
    let out = match flags & 63 {
        0 => d.to_vec(),
        1 => lzma(d, size)?,
        2 | 3 => lz4(d, size)?,
        _ => return None,
    };
    (out.len() == size).then_some(out)
}

/// Appends `n` bytes from `back` bytes before the end.
fn repeat(out: &mut Vec<u8>, back: usize, n: usize) -> Option<()> {
    let from = out.len().checked_sub(back).filter(|_| back > 0)?;
    for i in from..from + n {
        out.push(out[i]);
    }
    Some(())
}

fn lz4(d: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(size);
    let mut at = 0;
    let mut next = || {
        at += 1;
        d.get(at - 1).map(|b| *b as usize)
    };
    while out.len() < size {
        let token = next()?;
        let mut long = |n: usize| {
            let mut n = n;
            if n == 15 {
                loop {
                    let more = next()?;
                    n += more;
                    if more != 255 {
                        break;
                    }
                }
            }
            Some(n)
        };
        let literals = long(token >> 4)?;
        for _ in 0..literals {
            out.push(next()? as u8);
        }
        if out.len() >= size {
            break;
        }
        let back = next()? | next()? << 8;
        let mut n = token & 15;
        if n == 15 {
            loop {
                let more = next()?;
                n += more;
                if more != 255 {
                    break;
                }
            }
        }
        repeat(&mut out, back, n + 4)?;
    }
    Some(out)
}

/// The range decoder of LZMA.
struct Bits<'a> {
    d: &'a [u8],
    at: usize,
    range: u32,
    code: u32,
}

impl Bits<'_> {
    fn settle(&mut self) -> Option<()> {
        if self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | *self.d.get(self.at)? as u32;
            self.at += 1;
        }
        Some(())
    }

    fn bit(&mut self, p: &mut u16) -> Option<usize> {
        self.settle()?;
        let bound = (self.range >> 11) * *p as u32;
        if self.code < bound {
            self.range = bound;
            *p += (2048 - *p) >> 5;
            Some(0)
        } else {
            self.range -= bound;
            self.code -= bound;
            *p -= *p >> 5;
            Some(1)
        }
    }

    fn even(&mut self, n: usize) -> Option<usize> {
        let mut v = 0;
        for _ in 0..n {
            self.settle()?;
            self.range >>= 1;
            let one = self.code >= self.range;
            if one {
                self.code -= self.range;
            }
            v = v << 1 | one as usize;
        }
        Some(v)
    }

    fn tree(&mut self, p: &mut [u16], n: usize) -> Option<usize> {
        let mut m = 1;
        for _ in 0..n {
            m = m << 1 | self.bit(&mut p[m])?;
        }
        Some(m - (1 << n))
    }

    fn tree_reversed(&mut self, p: &mut [u16], n: usize) -> Option<usize> {
        let (mut m, mut v) = (1, 0);
        for i in 0..n {
            let b = self.bit(&mut p[m])?;
            m = m << 1 | b;
            v |= b << i;
        }
        Some(v)
    }
}

const EVEN: u16 = 1024;

struct Lengths {
    choice: [u16; 2],
    low: [[u16; 8]; 16],
    mid: [[u16; 8]; 16],
    high: [u16; 256],
}

impl Lengths {
    fn new() -> Lengths {
        Lengths { choice: [EVEN; 2], low: [[EVEN; 8]; 16], mid: [[EVEN; 8]; 16], high: [EVEN; 256] }
    }

    fn read(&mut self, r: &mut Bits, place: usize) -> Option<usize> {
        if r.bit(&mut self.choice[0])? == 0 {
            return Some(2 + r.tree(&mut self.low[place], 3)?);
        }
        if r.bit(&mut self.choice[1])? == 0 {
            return Some(10 + r.tree(&mut self.mid[place], 3)?);
        }
        Some(18 + r.tree(&mut self.high, 8)?)
    }
}

/// An LZMA stream with its five bytes of properties in front.
fn lzma(d: &[u8], size: usize) -> Option<Vec<u8>> {
    let (&props, d) = d.split_first()?;
    let (props, d) = (props as usize, d.get(4..)?);
    let (lc, lp, pb) = (props % 9, props / 9 % 5, props / 45);
    let mut r = Bits { d, at: 5, range: !0, code: u32::from_be_bytes(d.get(1..5)?.try_into().unwrap()) };
    let mut literal = vec![EVEN; 0x300 << (lc + lp)];
    let (mut is_match, mut is_rep0_long) = ([[EVEN; 16]; 12], [[EVEN; 16]; 12]);
    let (mut is_rep, mut is_rep0, mut is_rep1, mut is_rep2) = ([EVEN; 12], [EVEN; 12], [EVEN; 12], [EVEN; 12]);
    let (mut slots, mut special, mut align) = ([[EVEN; 64]; 4], [EVEN; 128], [EVEN; 16]);
    let (mut lengths, mut rep_lengths) = (Lengths::new(), Lengths::new());
    let (mut state, mut reps) = (0usize, [0usize; 4]);
    let mut out: Vec<u8> = Vec::with_capacity(size);
    while out.len() < size {
        let place = out.len() & ((1 << pb) - 1);
        if r.bit(&mut is_match[state][place])? == 0 {
            let before = out.last().copied().unwrap_or(0) as usize;
            let which = (out.len() & ((1 << lp) - 1)) << lc | before >> (8 - lc);
            let p = &mut literal[0x300 * which..][..0x300];
            let mut m = 1;
            if state >= 7 {
                let mut matched = *out.get(out.len().checked_sub(reps[0] + 1)?)? as usize;
                while m < 0x100 {
                    matched <<= 1;
                    let expected = matched & 0x100;
                    let b = r.bit(&mut p[0x100 + expected + m])?;
                    m = m << 1 | b;
                    if expected >> 8 != b {
                        break;
                    }
                }
            }
            while m < 0x100 {
                m = m << 1 | r.bit(&mut p[m])?;
            }
            out.push(m as u8);
            state = [0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 4, 5][state];
            continue;
        }
        let n;
        if r.bit(&mut is_rep[state])? != 0 {
            if r.bit(&mut is_rep0[state])? == 0 {
                if r.bit(&mut is_rep0_long[state][place])? == 0 {
                    state = if state < 7 { 9 } else { 11 };
                    repeat(&mut out, reps[0] + 1, 1)?;
                    continue;
                }
            } else {
                let k = if r.bit(&mut is_rep1[state])? == 0 { 1 } else { 2 + r.bit(&mut is_rep2[state])? };
                reps[..=k].rotate_right(1);
            }
            n = rep_lengths.read(&mut r, place)?;
            state = if state < 7 { 8 } else { 11 };
        } else {
            n = lengths.read(&mut r, place)?;
            state = if state < 7 { 7 } else { 10 };
            let slot = r.tree(&mut slots[(n - 2).min(3)], 6)?;
            let mut far = slot;
            if slot >= 4 {
                let bits = slot / 2 - 1;
                far = (2 | slot & 1) << bits;
                if slot < 14 {
                    far += r.tree_reversed(&mut special[far - slot..], bits)?;
                } else {
                    far += r.even(bits - 4)? << 4;
                    far += r.tree_reversed(&mut align, 4)?;
                }
            }
            reps.rotate_right(1);
            reps[0] = far;
        }
        let n = n.min(size - out.len());
        repeat(&mut out, reps[0] + 1, n)?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_lz4_and_lzma() {
        // "abc", then nine bytes from three before, then the last literals.
        assert_eq!(lz4(&[0x35, b'a', b'b', b'c', 3, 0, 0x10, b'!'], 13).unwrap(), b"abcabcabcabc!");
        // Python: lzma.compress(b"good job, " * 20 + b"done", format=FORMAT_ALONE) without its size field.
        let packed = [93, 0, 0, 1, 0, 0, 51, 155, 236, 200, 32, 45, 15, 71, 19, 92, 233, 140, 145, 12, 32, 161, 236, 75, 217, 85, 255, 255, 109, 216, 0, 0];
        assert_eq!(lzma(&packed, 204).unwrap(), [b"good job, ".repeat(20), b"done".to_vec()].concat());
        assert!(lzma(&packed[..12], 204).is_none(), "cut off");
    }

    #[test]
    fn four_colours_per_block() {
        // Red and blue, one row each of: first, second, two thirds, one third.
        let block = [0x00, 0xf8, 0x1f, 0x00, 0x00, 0x55, 0xaa, 0xff];
        let p = bc1(&block, 4, 4);
        assert_eq!((&p[0..4], &p[16..20], &p[32..36], &p[48..52]), (&[255, 0, 0, 255][..], &[0, 0, 255, 255][..], &[170, 0, 85, 255][..], &[85, 0, 170, 255][..]));
        assert_eq!(half(&p, 4, 4)[..4], [127, 0, 127, 255]);
    }
}
