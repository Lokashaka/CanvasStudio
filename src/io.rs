//! Format .cstudio dan PSD. Bekerja pada RawDoc (tanpa GL) supaya bisa jalan di thread lain.
use crate::engine::Props;
use crate::gl::Rect;
use crate::lang::{tf, tl};
use crate::pixels;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

/// Piksel premultiplied RGBA yang sudah dipotong ke kotak isinya.
#[derive(Clone)] pub struct Blob { pub rect: Rect, pub data: Data }
#[derive(Clone)] pub enum Data { Raw(Vec<u8>), Packed(Arc<Vec<u8>>) }
#[derive(Clone, Default)] pub struct RawLayer { pub p: Props, pub tex: Option<Blob>, pub mask: Option<Blob>, pub children: Vec<RawLayer> }
#[derive(Clone)] pub struct RawDoc { pub w: i32, pub h: i32, pub dpi: u32, pub paper: [f32; 3], pub paper_on: bool, pub active: u32, pub layers: Vec<RawLayer> }
type Res<X> = Result<X, String>;
fn es<E: std::fmt::Display>(e: E) -> String { e.to_string() }

pub fn pack(d: &[u8]) -> Vec<u8> { let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast()); e.write_all(d).unwrap(); e.finish().unwrap() }
fn unpack(d: &[u8], n: usize) -> Res<Vec<u8>> { let mut o = Vec::with_capacity(n); flate2::read::ZlibDecoder::new(d).take(n as u64 + 1).read_to_end(&mut o).map_err(es)?; if o.len() != n { return Err(tl("Data layer rusak.").into()); } Ok(o) }
/// Tulis ke file sementara dulu, supaya file lama tidak rusak bila proses terputus.
pub fn write_atomic(path: &Path, d: &[u8]) -> Res<()> { let mut t = path.as_os_str().to_owned(); t.push(".tmp"); std::fs::write(&t, d).map_err(es)?; std::fs::rename(&t, path).map_err(es) }

#[derive(Serialize, Deserialize)] struct JBlob { rect: Rect, off: usize, len: usize }
#[derive(Serialize, Deserialize)] struct JLayer { p: Props, tex: Option<JBlob>, mask: Option<JBlob>, children: Vec<JLayer> }
#[derive(Serialize, Deserialize)] struct JDoc { w: i32, h: i32, dpi: u32, paper: [f32; 3], paper_on: bool, active: u32, layers: Vec<JLayer> }
const MAGIC: &[u8] = b"CSTU1\n";
pub const MAX_SIDE: i32 = 16384;

pub fn encode(d: &RawDoc) -> Res<Vec<u8>> {
    fn blob(b: &Option<Blob>, out: &mut Vec<u8>) -> Option<JBlob> { let b = b.as_ref()?; let off = out.len(); match &b.data { Data::Raw(r) => out.extend(pack(r)), Data::Packed(p) => out.extend_from_slice(p) } Some(JBlob { rect: b.rect, off, len: out.len() - off }) }
    fn conv(l: &[RawLayer], out: &mut Vec<u8>) -> Vec<JLayer> { l.iter().map(|l| JLayer { p: l.p.clone(), tex: blob(&l.tex, out), mask: blob(&l.mask, out), children: conv(&l.children, out) }).collect() }
    let mut body = vec![]; let layers = conv(&d.layers, &mut body); let j = serde_json::to_vec(&JDoc { w: d.w, h: d.h, dpi: d.dpi, paper: d.paper, paper_on: d.paper_on, active: d.active, layers }).map_err(es)?;
    let mut o = MAGIC.to_vec(); o.extend((j.len() as u32).to_le_bytes()); o.extend(j); o.extend(body); Ok(o)
}
pub fn decode(d: &[u8]) -> Res<RawDoc> {
    let bad = || tl("File bukan dokumen CanvasStudio yang valid.").to_string(); if !d.starts_with(MAGIC) || d.len() < 10 { return Err(bad()); } let n = u32::from_le_bytes(d[6..10].try_into().unwrap()) as usize; let j: JDoc = serde_json::from_slice(d.get(10..10 + n).ok_or_else(bad)?).map_err(es)?; let body = &d[10 + n..];
    if j.w < 1 || j.h < 1 || j.w > MAX_SIDE || j.h > MAX_SIDE { return Err(bad()); }
    fn blob(b: Option<JBlob>, body: &[u8], w: i32, h: i32) -> Res<Option<Blob>> { let Some(b) = b else { return Ok(None) }; let r = b.rect; if r[0] < 0 || r[1] < 0 || r[2] > w || r[3] > h || r[2] < r[0] || r[3] < r[1] { return Err(tl("Kotak layer rusak.").into()); } let z = b.off.checked_add(b.len).and_then(|e| body.get(b.off..e)).ok_or(tl("File terpotong."))?; Ok(Some(Blob { rect: r, data: Data::Raw(unpack(z, ((r[2] - r[0]) * (r[3] - r[1]) * 4) as usize)?) })) }
    fn conv(l: Vec<JLayer>, b: &[u8], w: i32, h: i32) -> Res<Vec<RawLayer>> { l.into_iter().map(|l| Ok(RawLayer { p: l.p, tex: blob(l.tex, b, w, h)?, mask: blob(l.mask, b, w, h)?, children: conv(l.children, b, w, h)? })).collect() }
    Ok(RawDoc { w: j.w, h: j.h, dpi: j.dpi, paper: j.paper, paper_on: j.paper_on, active: j.active, layers: conv(j.layers, body, j.w, j.h)? })
}

// ================= PSD =================
const KEYS: [(&str, &[u8; 4]); 24] = [("normal", b"norm"), ("darken", b"dark"), ("multiply", b"mul "), ("color-burn", b"idiv"), ("linear-burn", b"lbrn"), ("subtract", b"fsub"), ("lighten", b"lite"), ("screen", b"scrn"), ("color-dodge", b"div "), ("add", b"lddg"), ("overlay", b"over"), ("soft-light", b"sLit"), ("hard-light", b"hLit"), ("vivid-light", b"vLit"), ("linear-light", b"lLit"), ("pin-light", b"pLit"), ("difference", b"diff"), ("exclusion", b"smud"), ("divide", b"fdiv"), ("hue", b"hue "), ("saturation", b"sat "), ("color", b"colr"), ("luminosity", b"lum "), ("through", b"pass")];
fn key(m: &str) -> &'static [u8; 4] { KEYS.iter().find(|k| k.0 == m).map_or(if m == "glow-dodge" { b"div " } else { b"norm" }, |k| k.1) }
fn packbits(s: &[u8], o: &mut Vec<u8>) {
    let mut i = 0; while i < s.len() { let mut n = 1; while i + n < s.len() && n < 128 && s[i + n] == s[i] { n += 1; } if n >= 3 { o.push((257 - n) as u8); o.push(s[i]); i += n; continue; }
        let st = i; while i < s.len() && i - st < 128 { if i + 2 < s.len() && s[i] == s[i + 1] && s[i] == s[i + 2] { break; } i += 1; } o.push((i - st - 1) as u8); o.extend_from_slice(&s[st..i]); }
}
fn unpackbits(s: &[u8], n: usize) -> Vec<u8> { let mut o = Vec::with_capacity(n); let mut i = 0; while i < s.len() && o.len() < n { let c = s[i] as i8 as i32; i += 1; if c >= 0 { let e = (i + c as usize + 1).min(s.len()); o.extend_from_slice(&s[i..e]); i = e; } else if c != -128 { if let Some(&v) = s.get(i) { o.extend(std::iter::repeat_n(v, (1 - c) as usize)); } i += 1; } } o.resize(n, 0); o }
struct W(Vec<u8>);
impl W { fn u16(&mut self, v: u16) { self.0.extend(v.to_be_bytes()) } fn i16(&mut self, v: i16) { self.0.extend(v.to_be_bytes()) } fn u32(&mut self, v: u32) { self.0.extend(v.to_be_bytes()) } fn b(&mut self, v: &[u8]) { self.0.extend_from_slice(v) }
    fn block(&mut self, pad: usize, f: impl FnOnce(&mut W)) { let at = self.0.len(); self.u32(0); f(self); while (self.0.len() - at - 4) % pad != 0 { self.0.push(0); } let n = (self.0.len() - at - 4) as u32; self.0[at..at + 4].copy_from_slice(&n.to_be_bytes()); } }
fn plane(px: &[u8], w: usize, h: usize, c: usize) -> Vec<u8> { let mut counts = W(vec![]); let mut rows = vec![]; let mut line = vec![0; w]; for y in 0..h { for x in 0..w { line[x] = px[(y * w + x) * 4 + c]; } let s = rows.len(); packbits(&line, &mut rows); counts.u16((rows.len() - s) as u16); } counts.0.extend(rows); counts.0 }
fn raw(b: &Blob) -> Res<Vec<u8>> { match &b.data { Data::Raw(r) => Ok(r.clone()), Data::Packed(p) => unpack(p, ((b.rect[2] - b.rect[0]) * (b.rect[3] - b.rect[1]) * 4) as usize) } }

/// merged: hasil gabungan RGBA lurus seukuran dokumen
pub fn write_psd(d: &RawDoc, merged: &[u8]) -> Res<Vec<u8>> {
    enum Kind { Layer, Open(bool), End } let mut flat: Vec<(Option<&RawLayer>, Kind)> = vec![];
    fn walk<'a>(l: &'a [RawLayer], f: &mut Vec<(Option<&'a RawLayer>, Kind)>) { for x in l { if x.p.group { f.push((None, Kind::End)); walk(&x.children, f); f.push((Some(x), Kind::Open(x.p.open))); } else { f.push((Some(x), Kind::Layer)); } } }
    let paper; if d.paper_on { let mut p = vec![]; let c = d.paper.map(|v| (v * 255.0).round() as u8); for _ in 0..d.w * d.h { p.extend([c[0], c[1], c[2], 255]); } paper = RawLayer { p: Props { name: tl("Kertas").into(), ..Default::default() }, tex: Some(Blob { rect: [0, 0, d.w, d.h], data: Data::Raw(p) }), ..Default::default() }; flat.push((Some(&paper), Kind::Layer)); }
    walk(&d.layers, &mut flat); let mut o = W(vec![]); o.b(b"8BPS"); o.u16(1); o.b(&[0; 6]); o.u16(4); o.u32(d.h as u32); o.u32(d.w as u32); o.u16(8); o.u16(3); o.u32(0);
    o.block(1, |o| { o.b(b"8BIM"); o.u16(1005); o.u16(0); o.u32(16); for _ in 0..2 { o.u32(d.dpi << 16); o.u16(1); o.u16(1); } });
    let mut err = None;
    o.block(2, |o| { o.block(2, |o| {
        o.i16(-(flat.len() as i16)); let mut data = vec![]; let def = Props::default();
        for (l, k) in &flat {
            let p = l.map_or(&def, |l| &l.p); let (mut r, mut px) = ([0; 4], vec![]); if let Some(b) = l.and_then(|l| l.tex.as_ref()) { match raw(b) { Ok(v) => { px = v; pixels::unpremul(&mut px); r = b.rect; } Err(e) => err = Some(e) } } let (w, h) = ((r[2] - r[0]) as usize, (r[3] - r[1]) as usize);
            let mask = l.and_then(|l| l.mask.as_ref()); let mut ch: Vec<(i16, Vec<u8>)> = [(-1, 3), (0, 0), (1, 1), (2, 2)].iter().map(|&(id, c)| (id, plane(&px, w, h, c))).collect(); if let Some(m) = mask { match raw(m) { Ok(v) => ch.push((-2, plane(&v, (m.rect[2] - m.rect[0]) as usize, (m.rect[3] - m.rect[1]) as usize, 3))), Err(e) => err = Some(e) } }
            for i in [1, 0, 3, 2] { o.u32(r[i] as u32); } o.u16(ch.len() as u16); for (id, c) in &ch { o.i16(*id); o.u32(c.len() as u32 + 2); }
            o.b(b"8BIM"); o.b(key(if matches!(k, Kind::End) { "normal" } else { &p.mode })); o.b(&[(p.opacity * 255.0).round() as u8, p.clip as u8, (p.lock_alpha as u8) | if p.visible { 0 } else { 2 } | if matches!(k, Kind::Layer) { 0 } else { 24 }, 0]);
            o.block(1, |o| {
                if let Some(m) = mask { o.u32(20); for i in [1, 0, 3, 2] { o.u32(m.rect[i] as u32); } o.b(&[0, if p.mask_on { 0 } else { 2 }, 0, 0]); } else { o.u32(0); } o.u32(0);
                let name = if matches!(k, Kind::End) { "</Layer group>" } else { &p.name }; let asc: Vec<u8> = name.chars().take(60).map(|c| if c.is_ascii() { c as u8 } else { b'?' }).collect(); let s = o.0.len(); o.b(&[asc.len() as u8]); o.b(&asc); while (o.0.len() - s) % 4 != 0 { o.b(&[0]); }
                o.b(b"8BIMluni"); o.block(4, |o| { let u: Vec<u16> = name.encode_utf16().collect(); o.u32(u.len() as u32); for c in u { o.u16(c); } });
                let t = match k { Kind::Layer => 0, Kind::Open(true) => 1, Kind::Open(false) => 2, Kind::End => 3 }; if t > 0 { o.b(b"8BIMlsct"); o.block(4, |o| { o.u32(t); if t < 3 { o.b(b"8BIM"); o.b(key(&p.mode)); } }); }
            });
            for (_, c) in ch { data.extend(1u16.to_be_bytes()); data.extend(c); }
        }
        o.b(&data);
    }); o.u32(0); });
    if let Some(e) = err { return Err(e); }
    o.u16(1); let (w, h) = (d.w as usize, d.h as usize); let pl: Vec<_> = [0, 1, 2, 3].iter().map(|&c| plane(merged, w, h, c)).collect(); for p in &pl { o.b(&p[..h * 2]); } for p in &pl { o.b(&p[h * 2..]); } Ok(o.0)
}

struct Rd<'a> { d: &'a [u8], i: usize }
impl<'a> Rd<'a> { fn n(&mut self, n: usize) -> Res<&'a [u8]> { let s = self.i.checked_add(n).and_then(|e| self.d.get(self.i..e)).ok_or(tl("File PSD terpotong."))?; self.i += n; Ok(s) } fn u8(&mut self) -> Res<u8> { Ok(self.n(1)?[0]) } fn u16(&mut self) -> Res<u16> { Ok(u16::from_be_bytes(self.n(2)?.try_into().unwrap())) } fn u32(&mut self) -> Res<u32> { Ok(u32::from_be_bytes(self.n(4)?.try_into().unwrap())) } fn i32(&mut self) -> Res<i32> { Ok(self.u32()? as i32) } }
fn channel(d: &[u8], w: usize, h: usize) -> Res<Vec<u8>> { let mut r = Rd { d, i: 0 }; if w * h == 0 { return Ok(vec![]); } match r.u16()? { 0 => Ok(r.n(w * h)?.to_vec()), 1 => { let c: Vec<usize> = (0..h).map(|_| r.u16().map(|v| v as usize)).collect::<Res<_>>()?; let mut o = Vec::with_capacity(w * h); for n in c { o.extend(unpackbits(r.n(n)?, w)); } Ok(o) } k @ (2 | 3) => { let mut o = unpack(&d[2..], w * h)?; if k == 3 { for r in o.chunks_exact_mut(w) { for i in 1..w { r[i] = r[i].wrapping_add(r[i - 1]); } } } Ok(o) } k => Err(tf("Kompresi PSD jenis {0} belum didukung.", &[&k])) } }
/// Potong data kanal ke batas kanvas
pub fn crop(px: Vec<u8>, r: Rect, w: i32, h: i32) -> Option<Blob> { let q = crate::gl::clip(r, w, h)?; if q == r { return Some(Blob { rect: r, data: Data::Raw(px) }); } let mut o = vec![]; for y in q[1]..q[3] { let s = (((y - r[1]) * (r[2] - r[0]) + q[0] - r[0]) * 4) as usize; o.extend_from_slice(&px[s..s + ((q[2] - q[0]) * 4) as usize]); } Some(Blob { rect: q, data: Data::Raw(o) }) }
/// PSD selain RGB 8-bit hanya dibaca gambar gabungannya.
pub fn psd_is_flat(d: &[u8]) -> bool { d.get(22..26) != Some(&[0, 8, 0, 3]) }
pub fn read_psd(d: &[u8]) -> Res<RawDoc> {
    let mut r = Rd { d, i: 0 }; if r.n(4)? != b"8BPS" || r.u16()? != 1 { return Err(tl("Bukan file PSD yang didukung (PSB belum bisa).").into()); } r.n(6)?; let nch = r.u16()? as usize; let (h, w) = (r.i32()?, r.i32()?); let (depth, mode) = (r.u16()?, r.u16()?);
    let base = match mode { 1 => 1, 3 => 3, 4 => 4, _ => 0 }; if !matches!(depth, 8 | 16) || base == 0 || nch < base { return Err(tl("Mode warna PSD ini belum didukung. Simpan ulang sebagai RGB.").into()); } let flat = psd_is_flat(d); if w < 1 || h < 1 || w > MAX_SIDE || h > MAX_SIDE { return Err(tl("Ukuran PSD terlalu besar.").into()); }
    let n = r.u32()? as usize; r.n(n)?; let n = r.u32()? as usize; let res = r.n(n)?; let dpi = res.windows(6).position(|x| x == [b'8', b'B', b'I', b'M', 3, 237]).and_then(|i| res.get(i + 12..i + 14)).map_or(300, |b| u16::from_be_bytes([b[0], b[1]]) as u32); let dpi = if dpi == 0 { 300 } else { dpi };
    let n = r.u32()? as usize; let sec = r.n(n)?; let mut id = 1; let mut stack: Vec<Vec<RawLayer>> = vec![vec![]];
    if sec.len() > 4 && !flat {
        let mut s = Rd { d: sec, i: 0 }; let _ = s.u32()?; let count = (s.u16()? as i16).unsigned_abs(); struct Rec { rect: Rect, ch: Vec<(i16, usize)>, p: Props, sect: u32, mrect: Rect, mdef: u8 } let mut recs = vec![];
        for _ in 0..count {
            let (t, l, b, rr) = (s.i32()?, s.i32()?, s.i32()?, s.i32()?); let nc = s.u16()?; let ch = (0..nc).map(|_| Ok((s.u16()? as i16, s.u32()? as usize))).collect::<Res<Vec<_>>>()?; s.n(4)?; let bk = s.n(4)?; let (op, cl, fl) = (s.u8()?, s.u8()?, s.u8()?); s.u8()?; let mode = |k: &[u8]| KEYS.iter().find(|x| x.1 == k).map_or("normal", |x| x.0).to_string();
            let mut p = Props { id, mode: mode(bk), opacity: op as f32 / 255.0, clip: cl == 1, lock_alpha: fl & 1 == 1, visible: fl & 2 == 0, ..Default::default() }; id += 1;
            let n = s.u32()? as usize; let mut x = Rd { d: s.n(n)?, i: 0 }; let n = x.u32()? as usize; let mut m = Rd { d: x.n(n)?, i: 0 }; let (mut mrect, mut mdef) = ([0; 4], 0); if n >= 18 { let (t, l, b, rr) = (m.i32()?, m.i32()?, m.i32()?, m.i32()?); mrect = [l, t, rr, b]; mdef = m.u8()?; p.mask_on = m.u8()? & 2 == 0; } let n = x.u32()? as usize; x.n(n)?;
            let n = x.u8()? as usize; p.name = String::from_utf8_lossy(x.n(n)?).into(); x.n((4 - (n + 1) % 4) % 4)?; let mut sect = 0;
            while x.i + 12 <= x.d.len() { x.n(4)?; let k = x.n(4)?; let n = x.u32()? as usize; let mut y = Rd { d: x.n(n)?, i: 0 }; if n % 2 == 1 && x.i < x.d.len() { x.n(1)?; } if k == b"luni" { let c = y.u32()? as usize; let u: Vec<u16> = y.n(c * 2)?.chunks(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect(); p.name = String::from_utf16_lossy(&u).trim_end_matches('\0').into(); } else if k == b"lsct" { sect = y.u32()?; if n >= 12 { y.n(4)?; p.mode = mode(y.n(4)?); } } }
            recs.push(Rec { rect: [l, t, rr, b], ch, p, sect, mrect, mdef });
        }
        for mut c in recs {
            let (cw, ch) = (((c.rect[2] - c.rect[0]).max(0)) as usize, ((c.rect[3] - c.rect[1]).max(0)) as usize); if cw > 30000 || ch > 30000 { return Err(tl("Kotak layer PSD rusak.").into()); } let mut px = vec![255u8; cw * ch * 4]; let mut mask = None;
            for (id, n) in c.ch { let data = s.n(n)?; if id == -2 { let (mw, mh) = ((c.mrect[2] - c.mrect[0]).max(0) as usize, (c.mrect[3] - c.mrect[1]).max(0) as usize); let v = channel(data, mw, mh)?; let mut full = vec![0u8; (w * h * 4) as usize]; for (i, q) in full.chunks_exact_mut(4).enumerate() { let (x, y) = (i as i32 % w - c.mrect[0], i as i32 / w - c.mrect[1]); q[3] = if x >= 0 && y >= 0 && x < mw as i32 && y < mh as i32 { v[y as usize * mw + x as usize] } else { c.mdef }; } mask = Some(Blob { rect: [0, 0, w, h], data: Data::Raw(full) }); }
                else if (-1..3).contains(&id) { let k = if id < 0 { 3 } else { id as usize }; for (q, v) in px.chunks_exact_mut(4).zip(channel(data, cw, ch)?) { q[k] = v; } } }
            match c.sect { 3 => stack.push(vec![]), 1 | 2 => { let kids = if stack.len() > 1 { stack.pop().unwrap() } else { vec![] }; c.p.group = true; c.p.open = c.sect == 1; stack.last_mut().unwrap().push(RawLayer { p: c.p, tex: None, mask, children: kids }); } _ => { pixels::premul(&mut px); stack.last_mut().unwrap().push(RawLayer { p: c.p, tex: Some(crop(px, c.rect, w, h).unwrap_or(Blob { rect: [0; 4], data: Data::Raw(vec![]) })), mask, children: vec![] }); } }
        }
    }
    while stack.len() > 1 { let k = stack.pop().unwrap(); stack.last_mut().unwrap().extend(k); } let mut layers = stack.pop().unwrap();
    if layers.is_empty() { let (cw, ch) = (w as usize, h as usize); let comp = r.u16()?; if comp > 1 { return Err(tl("Kompresi gambar gabungan PSD ini belum didukung.").into()); } let bps = depth as usize / 8; let mut px = vec![255u8; cw * ch * 4]; let mut ink = vec![255u8; if base == 4 { cw * ch } else { 0 }]; let counts: Vec<usize> = if comp == 1 { (0..nch * ch).map(|_| r.u16().map(|v| v as usize)).collect::<Res<_>>()? } else { vec![] };
        for c in 0..nch.min(base + 1) { let mut pl = vec![]; if comp == 1 { for y in 0..ch { pl.extend(unpackbits(r.n(counts[c * ch + y])?, cw * bps)); } } else { pl = r.n(cw * ch * bps)?.to_vec(); } let pl = pl.into_iter().step_by(bps); if base == 4 && c == 3 { ink = pl.collect(); continue; } for (q, v) in px.chunks_exact_mut(4).zip(pl) { if c == base { q[3] = v; } else if base == 1 { q[..3].fill(v); } else { q[c] = v; } } } for (q, k) in px.chunks_exact_mut(4).zip(&ink) { for v in &mut q[..3] { *v = (*v as u32 * *k as u32 / 255) as u8; } } pixels::premul(&mut px); layers.push(RawLayer { p: Props { id, name: tl("Gambar").into(), ..Default::default() }, tex: Some(Blob { rect: [0, 0, w, h], data: Data::Raw(px) }), ..Default::default() }); }
    let active = layers.last().map_or(0, |l| l.p.id); Ok(RawDoc { w, h, dpi, paper: [1.0; 3], paper_on: false, active, layers })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    fn sample() -> RawDoc {
        let px = |r: Rect, f: fn(i32, i32) -> [u8; 4]| { let mut o = vec![]; for y in r[1]..r[3] { for x in r[0]..r[2] { o.extend(f(x, y)); } } Some(Blob { rect: r, data: Data::Raw(o) }) }; let l = |id, n: &str| RawLayer { p: Props { id, name: n.into(), ..Default::default() }, ..Default::default() };
        let mut a = l(1, "Garis é"); a.tex = px([3, 4, 40, 30], |x, y| if (x + y) % 5 == 0 { [255, 0, 0, 255] } else { [0, 0, 0, 0] }); let mut b = l(2, "Warna"); b.tex = px([0, 0, 64, 48], |x, _| [x as u8, 20, 30, 255]); b.p.mode = "multiply".into(); b.p.opacity = 0.6; b.p.clip = true; b.mask = px([0, 0, 64, 48], |x, _| [0, 0, 0, if x > 20 { 255 } else { 0 }]);
        let mut g = l(3, "Folder"); g.p.group = true; g.p.mode = "through".into(); g.children = vec![a, b]; let mut c = l(4, "Atas"); c.p.visible = false; c.tex = px([10, 10, 12, 12], |_, _| [0, 128, 0, 128]); RawDoc { w: 64, h: 48, dpi: 350, paper: [1.0, 0.5, 0.0], paper_on: false, active: 2, layers: vec![g, c] }
    }
    fn dump(l: &[RawLayer]) -> Vec<String> { l.iter().flat_map(|l| { let b = |b: &Option<Blob>| b.as_ref().map(|b| (b.rect, raw(b).unwrap().iter().fold(0u64, |a, &v| a.wrapping_mul(31).wrapping_add(v as u64)))); let mut v = vec![format!("{} {} {:.1} {} {} {:?} {:?}", l.p.name, l.p.mode, l.p.opacity, l.p.clip, l.p.visible, b(&l.tex), b(&l.mask))]; v.extend(dump(&l.children)); v }).collect() }
    #[test] fn cstudio_bolak_balik() { let d = sample(); let r = decode(&encode(&d).unwrap()).unwrap(); assert_eq!((r.w, r.h, r.dpi, r.active, r.paper), (64, 48, 350, 2, [1.0, 0.5, 0.0])); assert_eq!(dump(&d.layers), dump(&r.layers)); }
    #[test] fn psd_bolak_balik() { let d = sample(); let f = write_psd(&d, &vec![200; 64 * 48 * 4]).unwrap(); std::fs::write(std::env::temp_dir().join("canvasstudio_uji.psd"), &f).unwrap(); let r = read_psd(&f).unwrap(); assert_eq!((r.w, r.h, r.dpi), (64, 48, 350)); assert_eq!(dump(&d.layers), dump(&r.layers)); }
    #[test] fn file_rusak_tidak_panik() { let f = encode(&sample()).unwrap(); let p = write_psd(&sample(), &vec![9; 64 * 48 * 4]).unwrap(); for i in (0..p.len()).step_by(37) { let _ = read_psd(&p[..i]); let mut q = p.clone(); q[i] ^= 0x5a; let _ = read_psd(&q); } for i in (0..f.len()).step_by(7) { assert!(decode(&f[..i]).is_err()); } }
    #[test] fn packbits_ok() { for s in [&b""[..], b"a", b"aaaa", b"abcabcaaaaab", &[7; 400], &(0..=255).collect::<Vec<u8>>()] { let mut o = vec![]; packbits(s, &mut o); assert_eq!(unpackbits(&o, s.len()), s); } }
}
