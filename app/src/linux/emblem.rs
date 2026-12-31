use super::outline::shrunk;
use std::sync::OnceLock;

const FILE: &[u8] = include_bytes!("../../../art/icon/klaybou.png");

fn read() -> Option<(Vec<u8>, usize)> {
    let mut reader = png::Decoder::new(FILE).read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).ok()?;
    let square = info.width == info.height && info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight;
    square.then_some((pixels, info.width as usize))
}

pub fn sized(side: usize) -> Option<Vec<u8>> {
    static WHOLE: OnceLock<Option<(Vec<u8>, usize)>> = OnceLock::new();
    let (pixels, from) = WHOLE.get_or_init(read).as_ref()?;
    Some(shrunk(pixels, *from, side))
}
