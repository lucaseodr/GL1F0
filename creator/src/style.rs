use super::{Clip, Result, Source};
use glifo::clip::GLYPHS;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub art: Vec<Vec<String>>,
    pub delay_ms: u32,
    pub palette: Vec<String>,
    pub ramp: String,
    pub gamma: f32,
    pub contrast: f32,
    pub invert: bool,
    pub stars: bool,
    pub dark_subject: Option<u8>,
    pub speed: f32,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            art: Vec::new(),
            delay_ms: 150,
            palette: vec![],
            ramp: " .:-+xoOX0%8#MW@".into(),
            gamma: 0.75,
            contrast: 1.,
            invert: false,
            stars: false,
            dark_subject: None,
            speed: 1.,
        }
    }
}

fn rgb(p: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, p[0], p[1], p[2]])
}
fn blend(a: [u8; 3], b: [u8; 3], v: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 * (1. - v) + b[i] as f32 * v).round() as u8)
}
fn light(p: [u8; 4]) -> f32 {
    (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.
}
fn map_color(colors: &[[u8; 3]], v: f32) -> [u8; 3] {
    let pos = v * (colors.len() - 1) as f32;
    let i = (pos as usize).min(colors.len() - 2);
    blend(colors[i], colors[i + 1], pos - i as f32)
}

impl Style {
    fn validate(&self) -> Result<Vec<[u8; 3]>> {
        if !(0.2..=3.).contains(&self.gamma)
            || !(0.1..=4.).contains(&self.contrast)
            || !(0.25..=4.).contains(&self.speed)
            || !(2..=64).contains(&self.ramp.len())
            || !self.ramp.bytes().all(|c| GLYPHS.contains(&c))
            || self.palette.len() == 1
            || self.palette.len() > 8
        {
            return Err("Receita inválida. Confira os limites e caracteres suportados".into());
        }
        self.palette
            .iter()
            .map(|hex| {
                let s = hex.trim_start_matches('#');
                if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("Use cores #RRGGBB".into());
                }
                let [_, r, g, b] = u32::from_str_radix(s, 16)?.to_be_bytes();
                Ok([r, g, b])
            })
            .collect()
    }
    fn artwork(&self, palette: &[[u8; 3]]) -> Result<Clip> {
        let h = self
            .art
            .first()
            .ok_or("Forneça uma mídia ou uma receita com art")?
            .len();
        let w = self.art[0].first().ok_or("Arte vazia")?.len();
        if !(1..=96).contains(&w) || !(1..=54).contains(&h) || !(20..=5000).contains(&self.delay_ms)
        {
            return Err("Arte ou intervalo fora dos limites".into());
        }
        let mut clip = Clip::new(w, h)?;
        for rows in &self.art {
            if rows.len() != h || rows.iter().any(|line| line.len() != w) {
                return Err("Todas as linhas e quadros devem ter o mesmo tamanho".into());
            }
            let cells = rows
                .iter()
                .flat_map(|row| row.bytes())
                .map(|glyph| {
                    let rank = GLYPHS.iter().position(|&v| v == glyph).unwrap_or(0);
                    let color = if palette.is_empty() {
                        [121, 242, 194]
                    } else {
                        map_color(palette, rank as f32 / (GLYPHS.len() - 1) as f32)
                    };
                    (glyph as u32) << 24 | rgb(color)
                })
                .collect::<Vec<_>>();
            clip.push((self.delay_ms as f32 / self.speed).round() as u32, &cells)?;
        }
        Ok(clip)
    }
    pub fn bake(&self, source: &Source) -> Result<Clip> {
        let palette = self.validate()?;
        if source.frames.is_empty() {
            return self.artwork(&palette);
        }
        if !self.art.is_empty() {
            return Err("Use art somente sem mídia de entrada".into());
        }
        let first = &source.frames.first().ok_or("Nenhum quadro decodificado")?.0;
        let (w, h) = (first.width() as usize, first.height() as usize);
        let (cw, ch) = if self.stars { (320, 120) } else { (w, h) };
        let mut clip = Clip::new(cw, ch)?;
        let mut words = vec![0; cw * ch];
        let mut time = 0.;
        for (img, delay) in &source.frames {
            let mask = self.dark_subject.map(|cut| subject(img, cut));
            if first.dimensions() != img.dimensions() {
                return Err("O vídeo mudou de proporção durante a reprodução".into());
            }
            for (i, cell) in words.iter_mut().enumerate() {
                let (x, y) = (i % cw, i / cw);
                let sx = x.wrapping_sub((cw - w) / 2);
                let sy = y.wrapping_sub((ch - h) / 2);
                *cell = if self.stars {
                    sky(x, y, time)
                } else {
                    0x20000000
                };
                if sx >= w || sy >= h {
                    continue;
                }
                let p = img.get_pixel(sx as u32, sy as u32).0;
                if p[3] == 0 {
                    continue;
                }
                let l = light(p);
                let v = if let Some(cut) = self.dark_subject {
                    if mask.as_ref().is_none_or(|m| !m[sy * w + sx]) {
                        continue;
                    }
                    (l * 255. / cut.max(1) as f32).min(1.)
                } else {
                    l
                };
                let v = if self.invert { 1. - v } else { v };
                let value = ((v - 0.5) * self.contrast + 0.5)
                    .clamp(0., 1.)
                    .powf(self.gamma);
                let glyph =
                    self.ramp.as_bytes()[(value * (self.ramp.len() - 1) as f32).round() as usize];
                let color = if palette.is_empty() {
                    let factor = (0.2 + value * 1.15) / l.max(0.035);
                    [p[0], p[1], p[2]].map(|n| (n as f32 * factor) as u8)
                } else {
                    map_color(&palette, value)
                };
                *cell = (glyph as u32) << 24 | rgb(blend([3, 5, 10], color, p[3] as f32 / 255.));
            }
            let ms = (*delay as f32 / self.speed).round().clamp(1., 60000.) as u32;
            clip.push(ms, &words)?;
            time += *delay as f32 / 1000.;
        }
        Ok(clip)
    }
}

// A dark silhouette may contain bright eyes, teeth and highlights. Keep the
// main component and fill small enclosed holes without filling gaps between limbs.
fn subject(img: &image::RgbaImage, cut: u8) -> Vec<bool> {
    let w = img.width() as usize;
    let mut mask: Vec<_> = img
        .pixels()
        .map(|p| p[3] > 0 && light(p.0) * 255. <= cut as f32)
        .collect();
    let mut seen = vec![false; mask.len()];
    let mut group = Vec::new();
    for start in 0..mask.len() {
        if seen[start] {
            continue;
        }
        group.clear();
        group.push(start);
        seen[start] = true;
        let inside = mask[start];
        let mut border = false;
        let mut cursor = 0;
        while cursor < group.len() {
            let i = group[cursor];
            cursor += 1;
            for n in [i.wrapping_sub(w), i + w, i.wrapping_sub(1), i + 1] {
                if n >= mask.len() || (n % w).abs_diff(i % w) > 1 {
                    border = true;
                    continue;
                }
                if !seen[n] && mask[n] == inside {
                    seen[n] = true;
                    group.push(n);
                }
            }
        }
        if (inside && group.len() < mask.len() / 90)
            || (!inside && !border && group.len() < mask.len() / 100)
        {
            for &i in &group {
                mask[i] = !inside;
            }
        }
    }
    mask
}

fn sky(x: usize, y: usize, time: f32) -> u32 {
    let mut seed = ((y * 320 + x) as u32).wrapping_mul(2654435761);
    seed = (seed ^ (seed >> 15)).wrapping_mul(2246822519);
    let n = (seed & 65535) as f32 / 65535.;
    if seed >> 24 < 3 {
        let glow = 0.65 + 0.3 * (time * 1.8 + n * 31.).sin();
        let glyph = if n < 0.08 { b'+' } else { b'.' };
        return (glyph as u32) << 24 | rgb(blend([40, 61, 110], [177, 242, 255], glow));
    }
    let dx = (x as f32 - 160.) / 97.;
    let dy = (y as f32 - 56.) / 54.;
    let r = dx * dx + dy * dy;
    let glow = (1. - r * 0.52).max(0.);
    if n > glow * 0.62 {
        return 0x20000000;
    }
    let color = blend(
        [65, 217, 255],
        [170, 90, 255],
        (dx * 0.6 + 0.5).clamp(0., 1.),
    );
    0x2e000000 | rgb(blend([4, 8, 18], color, 0.53 * glow))
}
