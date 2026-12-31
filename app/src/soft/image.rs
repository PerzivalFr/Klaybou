use crate::ui::Picture;
use image::{DynamicImage, ImageReader, Limits, RgbaImage};
use std::io::Cursor;

const WIDEST: u32 = 1600;
const MOST_DOTS: u64 = 60_000_000;

pub fn decode(bytes: &[u8]) -> Option<Picture> { Some(within(if bytes.starts_with(b"\x89PNG") { png(bytes)? } else { other(bytes)? }, WIDEST)) }

fn other(bytes: &[u8]) -> Option<Picture> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MOST_DOTS * 8);
    reader.limits(limits);
    let image: DynamicImage = reader.decode().ok()?;
    premultiplied(image.into_rgba8())
}

fn png(bytes: &[u8]) -> Option<Picture> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    if reader.info().width as u64 * reader.info().height as u64 > MOST_DOTS { return None; }
    let mut raw = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut raw).ok()?;
    raw.truncate(info.buffer_size());
    let raw = if info.color_type == png::ColorType::GrayscaleAlpha { raw.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], p[1]]).collect() } else { raw };
    premultiplied(RgbaImage::from_raw(info.width, info.height, raw)?)
}

pub fn premultiplied(image: RgbaImage) -> Option<Picture> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 || w as u64 * h as u64 > MOST_DOTS { return None; }
    let mut pixels = image.into_raw();
    for p in pixels.as_chunks_mut::<4>().0 {
        let by = |c: u8| ((c as u32 * p[3] as u32 + 127) / 255) as u8;
        *p = [by(p[2]), by(p[1]), by(p[0]), p[3]];
    }
    Some(Picture { pixels, w, h })
}

fn within(picture: Picture, most: u32) -> Picture {
    if picture.w <= most { return picture; }
    let h = ((picture.h as u64 * most as u64) / picture.w as u64).max(1) as u32;
    Picture { pixels: crate::sprites::shrink(&picture.pixels, picture.w as usize, picture.h as usize, most as usize, h as usize), w: most, h }
}
