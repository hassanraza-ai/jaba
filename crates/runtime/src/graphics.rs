//! Pure software rendering. Fonts are explicit inputs and optional for reports.
use super::*;
use crate::{
    standard::{Answer, BAD, RANGE, ints, list, string},
    systems::{LIMIT, bounded, texts},
};
use Data::{Array, Bool, Decimal, Int, Text};
use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, fontdb,
};
use jaba_catalog::Operation::{self, *};
use std::{env, fs};
use tiny_skia::{IntRect, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};

type Result<T> = std::result::Result<T, String>;
const INK: u32 = 0x12363c;
const GREEN: u32 = 0x007569;
const SOFT: u32 = 0xdcece5;
const WHITE: u32 = 0xffffff;
fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}
fn paint(c: u32) -> Paint<'static> {
    let mut p = Paint::default();
    let [r, g, b] = rgb(c);
    p.set_color_rgba8(r, g, b, 255);
    p
}
fn rect(p: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: u32) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        p.fill_rect(r, &paint(c), Transform::identity(), None)
    }
}
fn shape(
    fonts: &mut FontSystem,
    text: &str,
    size: i64,
    width: i64,
    right: bool,
) -> Result<(Buffer, i64, i64)> {
    if !(8..=128).contains(&size) || !(16..=4096).contains(&width) || text.len() > 4096 {
        return Err(RANGE.into());
    }
    let mut layout = Buffer::new(fonts, Metrics::new(size as f32, size as f32 * 1.55));
    layout.set_size(fonts, Some(width as f32), None);
    layout.set_text(
        fonts,
        text,
        &Attrs::new().family(Family::SansSerif),
        Shaping::Advanced,
    );
    for line in &mut layout.lines {
        line.set_align(Some(if right { Align::Right } else { Align::Left }));
    }
    layout.shape_until_scroll(fonts, false);
    let (mut w, mut h) = (0_f32, 0_f32);
    for run in layout.layout_runs() {
        if run.glyphs.iter().any(|g| g.glyph_id == 0) {
            return Err("د تورو ليکبڼه نشته".into());
        }
        w = w.max(run.line_w);
        h += run.line_height;
    }
    Ok((layout, w.ceil() as i64, h.ceil() as i64))
}
fn fonts() -> Result<FontSystem> {
    let mut db = fontdb::Database::new();
    let paths=env::var_os("JABA_FONTS").unwrap_or_else(||"/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf:/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf".into());
    for path in env::split_paths(&paths).take(16) {
        if let Ok(file) = fs::File::open(path)
            && let Ok(bytes) = bounded(file, LIMIT)
        {
            db.load_font_data(bytes)
        }
    }
    let family = db
        .faces()
        .find_map(|f| f.families.first().map(|p| p.0.clone()))
        .ok_or("JABA_FONTS — ليکبڼه نشته")?;
    db.set_sans_serif_family(family);
    Ok(FontSystem::new_with_locale_and_db("ps-PK".into(), db))
}
struct Canvas {
    p: Pixmap,
    fonts: FontSystem,
    cache: SwashCache,
}
impl Canvas {
    fn label(&mut self, s: &str, area: [i32; 4], size: i64, c: u32, right: bool) -> Result<()> {
        let [x, y, width, height] = area;
        let (buffer, _, h) = shape(&mut self.fonts, s, size, width.into(), right)?;
        if h > i64::from(height) {
            return Err(format!("ليک لنډ کړه — {s}"));
        }
        let top = y + (height - h as i32) / 2;
        let [r, g, b] = rgb(c);
        buffer.draw(
            &mut self.fonts,
            &mut self.cache,
            Color::rgb(r, g, b),
            |gx, gy, w, h, color| {
                let (x, y) = (x + gx, top + gy);
                if let Some(box_) = Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) {
                    let mut ink = Paint::default();
                    ink.set_color_rgba8(color.r(), color.g(), color.b(), color.a());
                    self.p.fill_rect(box_, &ink, Transform::identity(), None)
                }
            },
        );
        Ok(())
    }
}
fn rows<'a>(names: &'a [Data], scores: &[Data]) -> Result<(Vec<&'a str>, Vec<i64>)> {
    let names = texts(names)?;
    let scores = ints(scores)?;
    if names.is_empty()
        || names.len() != scores.len()
        || names.len() > 48
        || names
            .iter()
            .any(|n| n.trim().is_empty() || n.len() > 256 || n.contains(['\n', '\r']))
        || scores.iter().any(|v| !(0..=100).contains(v))
    {
        return Err("نومونه او نمرې وګوره".into());
    }
    Ok((names, scores))
}
fn save(p: Pixmap, path: &str) -> Answer {
    let png = p.encode_png().map_err(|e| e.to_string())?;
    if png.len() > LIMIT {
        return Err(RANGE.into());
    }
    fs::write(path, png).map_err(|e| format!("{path} — {e}"))?;
    Ok(Bool(true))
}
fn chart(path: &str, title: &str, names: Vec<&str>, scores: Vec<i64>, bars: bool) -> Answer {
    let height = 230 + names.len() as u32 * 76;
    let mut canvas = Canvas {
        p: Pixmap::new(960, height).ok_or(RANGE)?,
        fonts: fonts()?,
        cache: SwashCache::new(),
    };
    canvas.p.fill(tiny_skia::Color::WHITE);
    let high = if scores.iter().all(|&n| n <= 20) {
        20
    } else {
        100
    };
    let bottom = height as i32 - 70;
    rect(&mut canvas.p, 0., 0., 960., 98., INK);
    rect(&mut canvas.p, 40., 35., 5., 28., 0x80dfbc);
    canvas.label(
        "JABA   /   CLASS REPORT",
        [60, 0, 330, 98],
        17,
        0xb3eedc,
        false,
    )?;
    canvas.label(title, [400, 0, 520, 98], 32, WHITE, true)?;
    for i in 0..=4 {
        let x = 100 + i * 145;
        canvas.label(
            &(high * i / 4).to_string(),
            [x - 14, 103, 60, 46],
            16,
            0x46646a,
            false,
        )?;
        rect(
            &mut canvas.p,
            x as f32,
            150.,
            1.,
            (bottom - 160) as f32,
            SOFT,
        );
    }
    let mut last = None;
    for (i, (name, n)) in names.iter().zip(scores.iter()).enumerate() {
        let y = 188 + i as i32 * 76;
        canvas.label(name, [702, y - 37, 216, 74], 22, INK, true)?;
        canvas.label(&n.to_string(), [14, y - 29, 55, 58], 22, INK, true)?;
        let end = 100. + 580. * (*n as f32 / high as f32);
        if bars {
            rect(&mut canvas.p, 100., y as f32 - 12., 580., 24., 0xeff5f3);
            rect(&mut canvas.p, 100., y as f32 - 12., end - 100., 24., GREEN);
        } else {
            if let Some((x0, y0)) = last {
                let mut line = PathBuilder::new();
                line.move_to(x0, y0);
                line.line_to(end, y as f32);
                canvas.p.stroke_path(
                    &line.finish().ok_or(RANGE)?,
                    &paint(GREEN),
                    &Stroke {
                        width: 4.,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                )
            }
            canvas.p.fill_path(
                &PathBuilder::from_circle(end, y as f32, 8.).ok_or(RANGE)?,
                &paint(GREEN),
                tiny_skia::FillRule::Winding,
                Transform::identity(),
                None,
            );
            last = Some((end, y as f32))
        }
    }
    let total = scores.iter().sum::<i64>();
    rect(&mut canvas.p, 0., bottom as f32, 960., 70., SOFT);
    canvas.label(
        &format!(
            "Average   {:.2}   /   {high}",
            total as f64 / names.len() as f64
        ),
        [40, bottom, 500, 70],
        18,
        INK,
        false,
    )?;
    canvas.label(
        &format!("ټول   {total}"),
        [590, bottom, 330, 70],
        22,
        INK,
        true,
    )?;
    save(canvas.p, path)
}
fn load(path: &str) -> Result<Pixmap> {
    let bytes = bounded(
        fs::File::open(path).map_err(|e| format!("{path} — {e}"))?,
        LIMIT,
    )
    .map_err(|e| e.to_string())?;
    let size = bytes.get(16..24).ok_or("PNG")?;
    for dim in size.chunks_exact(4) {
        if !(1..=4096).contains(&u32::from_be_bytes(dim.try_into().map_err(|_| BAD)?)) {
            return Err(RANGE.into());
        }
    }
    Pixmap::decode_png(&bytes).map_err(|e| e.to_string())
}
fn rectangle(xs: &[Data]) -> Result<[i64; 4]> {
    let [x, y, w, h]: [i64; 4] = ints(xs)?.try_into().map_err(|_| BAD)?;
    if w <= 0 || h <= 0 {
        return Err(RANGE.into());
    }
    Ok([
        x,
        y,
        x.checked_add(w).ok_or(RANGE)?,
        y.checked_add(h).ok_or(RANGE)?,
    ])
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (Bars | Lines, [Text(path), Array(names), Array(scores), Text(title)]) => {
            let (names, scores) = rows(names, scores)?;
            chart(path, title, names, scores, op == Bars)
        }
        (Report, [Array(names), Array(scores)]) => {
            let (names, scores) = rows(names, scores)?;
            let mut output = String::new();
            for (name, n) in names.iter().zip(scores.iter()) {
                output.push_str(&format!("{name} — {n}\n"))
            }
            Ok(string(format!(
                "{output}ټول — {}",
                scores.iter().sum::<i64>()
            )))
        }
        (ImageSize, [Text(path)]) => {
            let p = load(path)?;
            Ok(list([Int(p.width().into()), Int(p.height().into())]))
        }
        (Pixel, [Text(path), Int(x), Int(y)]) => {
            let c = load(path)?
                .pixel(
                    u32::try_from(*x).map_err(|_| RANGE)?,
                    u32::try_from(*y).map_err(|_| RANGE)?,
                )
                .ok_or(RANGE)?
                .demultiply();
            Ok(list(
                [c.red(), c.green(), c.blue(), c.alpha()].map(|v| Int(v.into())),
            ))
        }
        (Crop, [Text(src), Text(dst), Array(region)]) => {
            let [x, y, r, b] = rectangle(region)?;
            let p = load(src)?;
            if x < 0 || y < 0 || r > i64::from(p.width()) || b > i64::from(p.height()) {
                return Err(RANGE.into());
            }
            let area = IntRect::from_ltrb(x as i32, y as i32, r as i32, b as i32).ok_or(RANGE)?;
            save(p.clone_rect(area).ok_or(RANGE)?, dst)
        }
        (Resize, [Text(src), Text(dst), Int(w @ 1..=4096), Int(h @ 1..=4096)]) => {
            let p = load(src)?;
            let mut out = Pixmap::new(*w as u32, *h as u32).ok_or(RANGE)?;
            let transform =
                Transform::from_scale(*w as f32 / p.width() as f32, *h as f32 / p.height() as f32);
            let paint = PixmapPaint {
                quality: tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            };
            out.draw_pixmap(0, 0, p.as_ref(), &paint, transform, None);
            save(out, dst)
        }
        (Measure, [Text(text), Int(size), Int(width)]) => {
            let (_, w, h) = shape(&mut fonts()?, text, *size, *width, true)?;
            Ok(list([Int(w), Int(h)]))
        }
        (Intersection, [Array(a), Array(b)]) => {
            let [x, y, r, t] = rectangle(a)?;
            let [x2, y2, r2, t2] = rectangle(b)?;
            Ok(Bool(x < r2 && x2 < r && y < t2 && y2 < t))
        }
        (Distance, [Array(a), Array(b)]) => {
            let [x, y]: [i64; 2] = ints(a)?.try_into().map_err(|_| BAD)?;
            let [u, v]: [i64; 2] = ints(b)?.try_into().map_err(|_| BAD)?;
            let length = (x.abs_diff(u) as f64).hypot(y.abs_diff(v) as f64) * 1e6;
            if length >= i64::MAX as f64 {
                return Err(RANGE.into());
            }
            Ok(Decimal(length.round() as i64))
        }
        _ => Err(BAD.into()),
    }
}
