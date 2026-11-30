//! Glass in any shape: signed distance fields made on the CPU from coverage
//! images, the atlas that keeps them for the GPU, and the corner data of
//! rounded polygons.
//!
//! A field stores, per texel, the signed distance to the outline in texels
//! (negative inside) and the direction in which the distance grows, so the
//! glass shader gets a smooth normal from one filtered lookup.

use std::collections::HashMap;

use crate::geometry::{Vec2, vec2};
use crate::icon::Icon;
use crate::material::GlassMask;

/// A finished field, with padding around the shape on every side.
pub(crate) struct Field {
    /// Size in texels, padding included.
    pub w: u32,
    pub h: u32,
    /// Texels of padding on each side.
    pub pad: u32,
    /// Distance, normal x, normal y and 0 per texel, as 16 bit floats.
    pub data: Vec<u16>,
    /// Largest distance from the outline inwards, in texels.
    pub thickness: f32,
}

/// Size of a field for a shape of `w` by `h`: the long side 128 texels, or
/// more for the short side to get `min`, but never more than `max`.
pub(crate) fn field_size(w: f32, h: f32, min: f32, max: f32) -> (u32, u32) {
    let (w, h) = (w.max(1.0), h.max(1.0));
    let (short, long) = (w.min(h), w.max(h));
    let k = (128.0 / long).max(min / short).min(max / long);
    (((w * k).round() as u32).max(4), ((h * k).round() as u32).max(4))
}

/// Supersampling of the coverage a field is computed from.
pub(crate) const SUPER: u32 = 4;

/// Padding of a field of `w` by `h` texels.
pub(crate) fn padding(w: u32, h: u32) -> u32 {
    (w.max(h) / 8).clamp(8, 32)
}

/// Builds a field of `w` by `h` texels (padding not included) from
/// `coverage`, `w * SUPER` by `h * SUPER` pixels with 0 outside and 255
/// inside.
pub(crate) fn build(coverage: &[u8], w: u32, h: u32) -> Field {
    let f = SUPER as usize;
    let pad = padding(w, h) as usize;
    let (tw, th) = (w as usize + 2 * pad, h as usize + 2 * pad);
    let (hw, hh) = (tw * f, th * f);
    let (cw, ch) = (w as usize * f, h as usize * f);
    debug_assert_eq!(coverage.len(), cw * ch);
    let inside = |x: usize, y: usize| {
        let (x, y) = (x.wrapping_sub(pad * f), y.wrapping_sub(pad * f));
        x < cw && y < ch && coverage[y * cw + x] >= 128
    };
    // Squared distance of every pixel to the nearest pixel inside, and to
    // the nearest pixel outside.
    let mut to_in = vec![0f64; hw * hh];
    let mut to_out = vec![0f64; hw * hh];
    for y in 0..hh {
        for x in 0..hw {
            let i = inside(x, y);
            to_in[y * hw + x] = if i { 0.0 } else { INF };
            to_out[y * hw + x] = if i { INF } else { 0.0 };
        }
    }
    edt(&mut to_in, hw, hh);
    edt(&mut to_out, hw, hh);
    // The outline runs halfway between a pixel inside and one outside. The
    // average over a block of pixels smooths their steps.
    let mut d = vec![0f32; tw * th];
    let norm = 1.0 / (f * f) as f64 / f as f64;
    for ty in 0..th {
        for tx in 0..tw {
            let mut sum = 0.0;
            for y in ty * f..(ty + 1) * f {
                for x in tx * f..(tx + 1) * f {
                    let i = y * hw + x;
                    sum += if to_in[i] == 0.0 { -(to_out[i].sqrt() - 0.5) } else { to_in[i].sqrt() - 0.5 };
                }
            }
            d[ty * tw + tx] = (sum * norm).clamp(-1e4, 1e4) as f32;
        }
    }
    let mut data = vec![0u16; tw * th * 4];
    let mut thickness = 0f32;
    let at = |x: isize, y: isize| {
        d[(y.clamp(0, th as isize - 1) as usize) * tw + x.clamp(0, tw as isize - 1) as usize]
    };
    for y in 0..th {
        for x in 0..tw {
            let (xi, yi) = (x as isize, y as isize);
            // Central differences, one-sided at the border of the field,
            // each divided by the distance its samples are apart so both
            // components keep the same scale.
            let (x0, x1) = (x.saturating_sub(1), (x + 1).min(tw - 1));
            let (y0, y1) = (y.saturating_sub(1), (y + 1).min(th - 1));
            let g = vec2(
                (at(x1 as isize, yi) - at(x0 as isize, yi)) / (x1 - x0).max(1) as f32,
                (at(xi, y1 as isize) - at(xi, y0 as isize)) / (y1 - y0).max(1) as f32,
            );
            let n = if g.length() > 1e-6 { g.normalized() } else { vec2(1.0, 0.0) };
            let v = d[y * tw + x];
            thickness = thickness.max(-v);
            let o = (y * tw + x) * 4;
            data[o] = f16(v);
            data[o + 1] = f16(n.x);
            data[o + 2] = f16(n.y);
        }
    }
    Field { w: tw as u32, h: th as u32, pad: pad as u32, data, thickness }
}

/// Scales an 8 bit image of `w` by `h` to `nw` by `nh` with bilinear
/// filtering.
pub(crate) fn resample(src: &[u8], w: u32, h: u32, nw: u32, nh: u32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut out = vec![0u8; (nw * nh) as usize];
    if w == 0 || h == 0 {
        return out;
    }
    let get = |x: isize, y: isize| -> f32 {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            0.0
        } else {
            src[y as usize * w + x as usize] as f32
        }
    };
    for y in 0..nh as usize {
        let sy = (y as f32 + 0.5) * h as f32 / nh as f32 - 0.5;
        let (y0, fy) = (sy.floor() as isize, sy - sy.floor());
        for x in 0..nw as usize {
            let sx = (x as f32 + 0.5) * w as f32 / nw as f32 - 0.5;
            let (x0, fx) = (sx.floor() as isize, sx - sx.floor());
            let top = get(x0, y0) * (1.0 - fx) + get(x0 + 1, y0) * fx;
            let bottom = get(x0, y0 + 1) * (1.0 - fx) + get(x0 + 1, y0 + 1) * fx;
            out[y * nw as usize + x] = (top * (1.0 - fy) + bottom * fy).round() as u8;
        }
    }
    out
}

const INF: f64 = 1e20;

/// Exact squared Euclidean distance transform (Felzenszwalb and
/// Huttenlocher): every 0 stays 0, every other value becomes the squared
/// distance to the nearest 0.
fn edt(grid: &mut [f64], w: usize, h: usize) {
    let n = w.max(h);
    let mut f = vec![0f64; n];
    let mut d = vec![0f64; n];
    let mut v = vec![0usize; n];
    let mut z = vec![0f64; n + 1];
    for x in 0..w {
        for y in 0..h {
            f[y] = grid[y * w + x];
        }
        edt_1d(&f[..h], &mut d, &mut v, &mut z);
        for y in 0..h {
            grid[y * w + x] = d[y];
        }
    }
    for y in 0..h {
        f[..w].copy_from_slice(&grid[y * w..(y + 1) * w]);
        edt_1d(&f[..w], &mut d, &mut v, &mut z);
        grid[y * w..(y + 1) * w].copy_from_slice(&d[..w]);
    }
}

fn edt_1d(f: &[f64], d: &mut [f64], v: &mut [usize], z: &mut [f64]) {
    let n = f.len();
    if n == 0 {
        return;
    }
    let mut k = 0;
    v[0] = 0;
    z[0] = -INF;
    z[1] = INF;
    let meet = |q: usize, p: usize| {
        let (qf, pf) = (q as f64, p as f64);
        ((f[q] + qf * qf) - (f[p] + pf * pf)) / (2.0 * (qf - pf))
    };
    for q in 1..n {
        let mut s = meet(q, v[k]);
        while s <= z[k] {
            k -= 1;
            s = meet(q, v[k]);
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = INF;
    }
    k = 0;
    for (q, out) in d.iter_mut().enumerate().take(n) {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let dq = q as f64 - v[k] as f64;
        *out = dq * dq + f[v[k]];
    }
}

/// Converts to a 16 bit float, rounding to nearest. Tiny values become 0 and
/// huge ones the largest finite value.
fn f16(v: f32) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xff) as i32 - 127 + 15;
    let man = b & 0x7f_ffff;
    if exp <= 0 {
        return sign;
    }
    if exp >= 31 {
        return sign | 0x7bff;
    }
    let mut h = ((exp as u32) << 10) | (man >> 13);
    if man & 0x1000 != 0 {
        h += 1;
    }
    sign | h.min(0x7bff) as u16
}

/// A field placed in the atlas.
pub(crate) struct Entry {
    /// Place in the atlas, padding included, in texels.
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub pad: u32,
    pub thickness: f32,
    pub data: Vec<u16>,
    /// The atlas generation it was added in. The renderer uploads entries
    /// newer than what it has.
    pub generation: u64,
}

/// Every field made so far, packed in rows into one texture. Fields are never
/// removed; the CPU copy lets a new renderer, or a larger texture, upload
/// them again.
#[derive(Default)]
pub(crate) struct Atlas {
    /// Side of the texture in texels, 0 before the first field.
    pub size: u32,
    pub entries: Vec<Entry>,
    /// Counts the fields added.
    pub generation: u64,
    /// Rows as (top, height, filled width).
    rows: Vec<(u32, u32, u32)>,
    icons: HashMap<Icon, GlassMask>,
}

impl Atlas {
    /// Adds a field and returns its handle. `natural` is the size the mask
    /// reports through [`GlassMask::size`].
    pub fn add(&mut self, field: Field, natural: Vec2) -> GlassMask {
        let (x, y) = self.place(field.w, field.h);
        self.generation += 1;
        self.entries.push(Entry {
            x,
            y,
            w: field.w,
            h: field.h,
            pad: field.pad,
            thickness: field.thickness,
            data: field.data,
            generation: self.generation,
        });
        GlassMask { id: self.entries.len() as u32 - 1, size: natural }
    }

    pub fn get(&self, mask: GlassMask) -> Option<&Entry> {
        self.entries.get(mask.id as usize)
    }

    /// The field of `icon`, made the first time it is asked for.
    pub fn icon(&mut self, icon: Icon) -> GlassMask {
        if let Some(m) = self.icons.get(&icon) {
            return *m;
        }
        let n = 128;
        let (coverage, ..) = icon.rasterize(n * SUPER, Icon::STROKE);
        let m = self.add(build(&coverage, n, n), vec2(24.0, 24.0));
        self.icons.insert(icon, m);
        m
    }

    /// Finds room for `w` by `h` texels, growing the texture when full.
    fn place(&mut self, w: u32, h: u32) -> (u32, u32) {
        // One texel between fields.
        let (w, h) = (w + 1, h + 1);
        if self.size == 0 {
            self.size = w.max(h).next_power_of_two().max(1024);
        }
        loop {
            let size = self.size;
            if let Some(row) =
                self.rows.iter_mut().find(|r| r.1 >= h && r.1 <= h + h / 3 + 4 && r.2 + w <= size)
            {
                let x = row.2;
                row.2 += w;
                return (x, row.0);
            }
            let top = self.rows.last().map_or(0, |r| r.0 + r.1);
            if top + h <= size && w <= size {
                self.rows.push((top, h, w));
                return (0, top);
            }
            // Rows keep their place in a larger texture and can run further.
            self.size *= 2;
        }
    }
}

/// Writes the corners of a rounded polygon through `points` (in pixels) for
/// the shader, two entries per corner: the points where the rounding meets
/// the edge before and after it, then the center and radius of the
/// rounding. Returns the depth of the polygon: the distance from its middle
/// to the outline, or a guess when the middle lies outside.
pub(crate) fn push_polygon(
    out: &mut Vec<[f32; 4]>,
    n: usize,
    point: impl Fn(usize) -> Vec2,
    rounding: f32,
) -> f32 {
    for i in 0..n {
        let v = point(i);
        let a = point((i + n - 1) % n);
        let b = point((i + 1) % n);
        let (la, lb) = ((a - v).length(), (b - v).length());
        let mut corner = [[v.x, v.y, v.x, v.y], [v.x, v.y, 0.0, 0.0]];
        if rounding > 0.0 && la > 1e-4 && lb > 1e-4 {
            let (e1, e2) = ((a - v) / la, (b - v) / lb);
            let half = e1.dot(e2).clamp(-1.0, 1.0).acos() * 0.5;
            let tan = half.tan();
            if half < std::f32::consts::FRAC_PI_2 - 1e-3 && tan > 1e-4 {
                let t = (rounding / tan).min(la * 0.5).min(lb * 0.5);
                let r = t * tan;
                let (t1, t2) = (v + e1 * t, v + e2 * t);
                let c = v + (e1 + e2).normalized() * (r / half.sin());
                corner = [[t1.x, t1.y, t2.x, t2.y], [c.x, c.y, r, 0.0]];
            }
        }
        out.extend_from_slice(&corner);
    }
    // Depth at the average of the corners.
    let mut m = Vec2::ZERO;
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for i in 0..n {
        let p = point(i);
        m += p;
        lo = lo.min(p);
        hi = hi.max(p);
    }
    m = m / n.max(1) as f32;
    let mut best = f32::MAX;
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (point(i), point((i + 1) % n));
        let e = b - a;
        let w = m - a;
        let h = (w.dot(e) / e.dot(e).max(1e-9)).clamp(0.0, 1.0);
        best = best.min((w - e * h).length());
        if (a.y > m.y) != (b.y > m.y) && m.x < a.x + (m.y - a.y) / (b.y - a.y) * e.x {
            inside = !inside;
        }
    }
    let size = hi - lo;
    if inside { best } else { size.x.min(size.y) * 0.25 }.max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_round_trip() {
        let back = |h: u16| {
            let e = ((h >> 10) & 0x1f) as i32;
            let m = (h & 0x3ff) as f32;
            let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
            s * (1.0 + m / 1024.0) * 2f32.powi(e - 15)
        };
        for v in [1.0f32, -0.5, 3.25, 100.0, -17.125, 0.01] {
            assert!((back(f16(v)) - v).abs() <= v.abs() * 1e-3, "{v}");
        }
        assert_eq!(f16(0.0), 0);
        assert_eq!(f16(1e9), 0x7bff);
    }

    #[test]
    fn distance_transform_is_exact() {
        let (w, h) = (9, 7);
        let mut g = vec![INF; w * h];
        g[3 * w + 4] = 0.0;
        edt(&mut g, w, h);
        for y in 0..h {
            for x in 0..w {
                let want = (x as f64 - 4.0).powi(2) + (y as f64 - 3.0).powi(2);
                assert_eq!(g[y * w + x], want);
            }
        }
    }

    #[test]
    fn field_of_a_disc_measures_the_distance_to_its_outline() {
        let n = 64u32;
        let s = n * SUPER;
        let r = s as f32 * 0.4;
        let c = s as f32 * 0.5;
        let cov: Vec<u8> = (0..s * s)
            .map(|i| {
                let (x, y) = ((i % s) as f32 + 0.5 - c, (i / s) as f32 + 0.5 - c);
                if (x * x + y * y).sqrt() < r { 255 } else { 0 }
            })
            .collect();
        let f = build(&cov, n, n);
        assert_eq!(f.w, n + 2 * f.pad);
        let rt = r / SUPER as f32;
        assert!((f.thickness - rt).abs() < 1.0, "thickness {} against {rt}", f.thickness);
        let back = |h: u16| {
            let e = ((h >> 10) & 0x1f) as i32;
            let m = (h & 0x3ff) as f32;
            let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
            if e == 0 { 0.0 } else { s * (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
        };
        let ct = f.w as f32 * 0.5;
        for (x, y) in [(10u32, 40u32), (40, 40), (60, 20), (f.w - 1, 5)] {
            let o = ((y * f.w + x) * 4) as usize;
            let (px, py) = (x as f32 + 0.5 - ct, y as f32 + 0.5 - ct);
            let want = (px * px + py * py).sqrt() - rt;
            assert!((back(f.data[o]) - want).abs() < 0.6, "at {x} {y}: {} against {want}", back(f.data[o]));
            if want.abs() > 3.0 {
                // The normal points away from the center.
                let n = vec2(back(f.data[o + 1]), back(f.data[o + 2]));
                assert!(n.dot(vec2(px, py).normalized()) > 0.95);
            }
        }
    }

    #[test]
    fn rounded_corners_stay_on_their_edges() {
        let square = [vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 100.0), vec2(0.0, 100.0)];
        let mut out = Vec::new();
        let depth = push_polygon(&mut out, 4, |i| square[i], 10.0);
        assert_eq!(out.len(), 8);
        assert!((depth - 50.0).abs() < 1e-3);
        // The corner at (100, 0): from (90, 0) to (100, 10) around (90, 10).
        let [t, c] = [out[2], out[3]];
        assert!((t[0] - 90.0).abs() < 1e-3 && t[1].abs() < 1e-3);
        assert!((t[2] - 100.0).abs() < 1e-3 && (t[3] - 10.0).abs() < 1e-3);
        assert!((c[0] - 90.0).abs() < 1e-3 && (c[1] - 10.0).abs() < 1e-3 && (c[2] - 10.0).abs() < 1e-3);
        // A rounding larger than the edges allows shrinks.
        out.clear();
        push_polygon(&mut out, 4, |i| square[i], 500.0);
        assert!((out[3][2] - 50.0).abs() < 1e-3);
    }

    #[test]
    fn atlas_grows_and_keeps_its_fields() {
        let mut a = Atlas::default();
        let field =
            |n: u32| Field { w: n, h: n, pad: 1, data: vec![0; (n * n * 4) as usize], thickness: 1.0 };
        let first = a.add(field(600), vec2(1.0, 1.0));
        assert_eq!(a.size, 1024);
        let second = a.add(field(600), vec2(1.0, 1.0));
        assert_eq!(a.size, 2048);
        let (e1, e2) = (a.get(first).unwrap(), a.get(second).unwrap());
        assert_eq!((e1.x, e1.y), (0, 0));
        assert!(e2.x >= 601 || e2.y >= 601);
        assert!(e2.generation > e1.generation);
        // Icons are made once.
        let star = a.icon(Icon::Star);
        assert_eq!(a.icon(Icon::Star), star);
    }
}
