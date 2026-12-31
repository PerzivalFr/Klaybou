use crate::gfx::{at, Painter};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Foundation::Numerics::Matrix3x2;

fn path(name: &str) -> &'static str {
    match name {
        "mic" => "M12,3 A3,3 0 0 1 15,6 L15,11 A3,3 0 0 1 9,11 L9,6 A3,3 0 0 1 12,3 Z M5.5,11.5 A6.5,6.5 0 0 0 18.5,11.5 M12,18 L12,21",
        "pen" => "M4,20 L5,15.5 L16.5,4 A2.1,2.1 0 0 1 19.5,4 L20,4.5 A2.1,2.1 0 0 1 20,7.5 L8.5,19 Z M14.5,6 L18,9.5",
        "close" => "M6,6 L18,18 M18,6 L6,18",
        "check" => "M5,12.5 L9.5,17 L19,7.5",
        "settings" => "M4,7 L13,7 M17,7 L20,7 M4,17 L7,17 M11,17 L20,17 M13,7 A2,2 0 1 0 17,7 A2,2 0 1 0 13,7 M7,17 A2,2 0 1 0 11,17 A2,2 0 1 0 7,17",
        "bars" => "M5,20 L5,14 M12,20 L12,5 M19,20 L19,11",
        "left" => "M14.5,6 L8.5,12 L14.5,18",
        "right" => "M9.5,6 L15.5,12 L9.5,18",
        "down" => "M6,9.5 L12,15.5 L18,9.5",
        "bin" => "M4.5,7 L19.5,7 M9,7 L9,5.5 A1,1 0 0 1 10,4.5 L14,4.5 A1,1 0 0 1 15,5.5 L15,7 M6.5,7 L7.4,18 A1.5,1.5 0 0 0 8.9,19.5 L15.1,19.5 A1.5,1.5 0 0 0 16.6,18 L17.5,7 M10.2,10.5 L10.5,16 M13.8,10.5 L13.5,16",
        "folder" => "M3.5,7 A2,2 0 0 1 5.5,5 L9.5,5 L11.5,7.5 L18.5,7.5 A2,2 0 0 1 20.5,9.5 L20.5,17 A2,2 0 0 1 18.5,19 L5.5,19 A2,2 0 0 1 3.5,17 Z",
        "open" => "M13,5 L19,5 L19,11 M19,5 L10.5,13.5 M17,14 L17,18 A1.5,1.5 0 0 1 15.5,19.5 L6.5,19.5 A1.5,1.5 0 0 1 5,18 L5,9 A1.5,1.5 0 0 1 6.5,7.5 L10.5,7.5",
        "mascot" => "M8,6 L16,6 A4,4 0 0 1 20,10 L20,13 A4,4 0 0 1 16,17 L8,17 A4,4 0 0 1 4,13 L4,10 A4,4 0 0 1 8,6 Z M9,10.5 L9,12 M15,10.5 L15,12 M7.5,17 L7.5,20 M16.5,17 L16.5,20",
        "screen" => "M5.5,5 L18.5,5 A2,2 0 0 1 20.5,7 L20.5,14.5 A2,2 0 0 1 18.5,16.5 L5.5,16.5 A2,2 0 0 1 3.5,14.5 L3.5,7 A2,2 0 0 1 5.5,5 Z M9,20 L15,20 M9.5,5 L9.5,7.5 L14.5,7.5 L14.5,5",
        "bell" => "M6,16.5 L6,11 A6,6 0 0 1 18,11 L18,16.5 L19.5,18 L4.5,18 Z M10,21 L14,21",
        "key" => "M6,6 L18,6 A2.5,2.5 0 0 1 20.5,8.5 L20.5,15.5 A2.5,2.5 0 0 1 18,18 L6,18 A2.5,2.5 0 0 1 3.5,15.5 L3.5,8.5 A2.5,2.5 0 0 1 6,6 Z M7.5,10 L7.6,10 M12,10 L12.1,10 M16.5,10 L16.6,10 M8,14 L16,14",
        "palette" => "M12,3.5 C7,3.5 3.5,7.2 3.5,12 C3.5,16.8 7.2,20.5 12,20.5 C13.6,20.5 14.3,19.5 14,18.2 C13.6,16.6 14.4,15.3 16,15.3 L17.6,15.3 C19.5,15.3 20.5,14 20.5,12 C20.5,7.2 17,3.5 12,3.5 Z M8,10.5 L8.1,10.5 M12,7.6 L12.1,7.6 M16,10.5 L16.1,10.5 M8.4,14.8 L8.5,14.8",
        "renew" => "M19.5,12 A7.5,7.5 0 1 1 17.2,6.6 M17.4,3.2 L17.4,6.9 L13.7,6.9",
        "seal" => "M12,3 L19,5.8 L19,11.4 C19,16 16,19.2 12,20.8 C8,19.2 5,16 5,11.4 L5,5.8 Z M8.7,11.9 L11.2,14.3 L15.4,9.7",
        "gift" => "M5,11 L19,11 L19,19 A1.5,1.5 0 0 1 17.5,20.5 L6.5,20.5 A1.5,1.5 0 0 1 5,19 Z M3.5,7.5 L20.5,7.5 L20.5,11 L3.5,11 Z M12,7.5 L12,20.5 M12,7.5 C9,7.5 7.5,6 7.5,4.8 C7.5,3.6 8.4,3 9.3,3 C11,3 12,5.5 12,7.5 C12,5.5 13,3 14.7,3 C15.6,3 16.5,3.6 16.5,4.8 C16.5,6 15,7.5 12,7.5",
        "power" => "M12,4 L12,11.5 M7.5,6.8 A7.5,7.5 0 1 0 16.5,6.8",
        "mute" => "M6,16.5 L6,11 A6,6 0 0 1 18,11 L18,16.5 L19.5,18 L4.5,18 Z M10,21 L14,21 M4,3.5 L20.5,20",
        "help" => "M3.5,12 A8.5,8.5 0 1 0 20.5,12 A8.5,8.5 0 1 0 3.5,12 M9.8,9.5 A2.3,2.3 0 1 1 13.1,11.7 C12.3,12.1 12,12.6 12,13.4 M12,16.5 L12.1,16.5",
        "dice" => "M8,4.5 L16,4.5 A3.5,3.5 0 0 1 19.5,8 L19.5,16 A3.5,3.5 0 0 1 16,19.5 L8,19.5 A3.5,3.5 0 0 1 4.5,16 L4.5,8 A3.5,3.5 0 0 1 8,4.5 Z M9,9 L9.1,9 M15,15 L15.1,15 M12,12 L12.1,12 M15,9 L15.1,9 M9,15 L9.1,15",
        "hang" => "M3.5,14.5 C3.5,11.5 7.5,9.5 12,9.5 C16.5,9.5 20.5,11.5 20.5,14.5 L20.5,15.7 A1,1 0 0 1 19.3,16.7 L16,16 A1,1 0 0 1 15.2,15 L15.2,13 A13,13 0 0 0 8.8,13 L8.8,15 A1,1 0 0 1 8,16 L4.7,16.7 A1,1 0 0 1 3.5,15.7 Z",
        "send" => "M4,12 L20,4 L14,20 L11,13 Z",
        "copy" => "M9,8 L18,8 A1.5,1.5 0 0 1 19.5,9.5 L19.5,18.5 A1.5,1.5 0 0 1 18,20 L9,20 A1.5,1.5 0 0 1 7.5,18.5 L7.5,9.5 A1.5,1.5 0 0 1 9,8 Z M4.5,15 L4.5,5.5 A1.5,1.5 0 0 1 6,4 L14.5,4",
        "share" => "M12,14 L12,4 M8,7.5 L12,4 L16,7.5 M5,13 L5,18 A2,2 0 0 0 7,20 L17,20 A2,2 0 0 0 19,18 L19,13",
        _ => "",
    }
}

pub fn draw(g: &Painter, name: &str, x: f32, y: f32, size: f32, argb: u32) {
    let zoom = size / 24.0;
    unsafe {
        let shape = g.gfx.factory.CreatePathGeometry().unwrap();
        let sink = shape.Open().unwrap();
        let mut open = false;
        let mut words = path(name).split_whitespace().peekable();
        let pair = |w: &str| w.split_once(',').map(|(a, b)| (a.parse::<f32>().unwrap_or(0.0), b.parse::<f32>().unwrap_or(0.0))).unwrap_or_default();
        let put = |p: (f32, f32)| at(x + p.0 * zoom, y + p.1 * zoom);
        while let Some(word) = words.next() {
            let (kind, rest) = word.split_at(1);
            match kind {
                "M" => {
                    if open { sink.EndFigure(D2D1_FIGURE_END_OPEN); }
                    sink.BeginFigure(put(pair(rest)), D2D1_FIGURE_BEGIN_HOLLOW);
                    open = true;
                }
                "L" => sink.AddLine(put(pair(rest))),
                "C" => {
                    let (b, c) = (pair(words.next().unwrap_or("")), pair(words.next().unwrap_or("")));
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: put(pair(rest)), point2: put(b), point3: put(c) });
                }
                "A" => {
                    let r = pair(rest);
                    let _ = words.next();
                    let large = words.next() == Some("1");
                    let sweep = words.next() == Some("1");
                    let end = pair(words.next().unwrap_or(""));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: put(end), size: D2D_SIZE_F { width: r.0 * zoom, height: r.1 * zoom }, rotationAngle: 0.0,
                        sweepDirection: if sweep { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                        arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                    });
                }
                "Z" if open => { sink.EndFigure(D2D1_FIGURE_END_CLOSED); open = false; }
                _ => {}
            }
        }
        if open { sink.EndFigure(D2D1_FIGURE_END_OPEN); }
        sink.Close().unwrap();
        let _ = Matrix3x2::identity();
        g.rt.DrawGeometry(&shape, &g.solid(argb), (1.85 * zoom).max(1.4), &g.round());
    }
}
