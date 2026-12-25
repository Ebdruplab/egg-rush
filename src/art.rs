use crate::game::*;
use image::{Rgba, RgbaImage};
pub mod fair;
pub mod farm;
pub mod personality;
pub mod trail;
use personality::Face;
pub fn box_at(img: &mut RgbaImage, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let [_, r, g, b] = c.to_be_bytes();
    // Clip once per rectangle. Every row of an RGBA image is tightly packed,
    // so filling a span avoids one checked image lookup per destination pixel.
    let stride = img.width() as usize;
    let left = x.max(0) as usize;
    let right = x.saturating_add(w).min(img.width() as i32);
    if right <= x.max(0) {
        return;
    }
    let bottom = y.saturating_add(h).min(img.height() as i32);
    let (pixels, _) = img.as_mut().as_chunks_mut::<4>();
    for j in y.max(0)..bottom {
        let row = j as usize * stride;
        pixels[row + left..row + right as usize].fill([r, g, b, 255]);
    }
}
fn mix(a: u32, b: u32, t: i32) -> u32 {
    [0u32, 8, 16]
        .iter()
        .map(|&s| ((((a >> s) & 255) * (100 - t as u32) + ((b >> s) & 255) * t as u32) / 100) << s)
        .sum()
}
fn oval(im: &mut RgbaImage, x: i32, y: i32, w: i32, h: i32, c: u32) {
    for j in -h..=h {
        let r = (w as f32 * (1. - (j as f32 / (h as f32 + 0.25)).powi(2)).sqrt()).round() as i32;
        box_at(im, x - r, y + j, r * 2 + 1, 1, c)
    }
}
const INK: u32 = 0x342136;
pub fn hen(g: &Game, items: &[Item], clock: f64) -> RgbaImage {
    dressed_hen(g.coop.look, worn_layers(g, items), clock)
}
pub fn worn_layers<'a>(g: &Game, items: &'a [Item]) -> [Option<&'a Item>; 4] {
    // Resolve equipped IDs once. Missing custom files must not hide the comb.
    g.worn.each_ref().map(|id| {
        if id.is_empty() {
            None
        } else {
            items.iter().find(|it| &it.id == id)
        }
    })
}
pub fn dressed_hen(look: usize, layers: [Option<&Item>; 4], clock: f64) -> RgbaImage {
    expressive_hen(look, layers, clock, Face::Normal)
}
pub fn expressive_hen(
    look: usize,
    layers: [Option<&Item>; 4],
    clock: f64,
    face: Face,
) -> RgbaImage {
    let mut im = RgbaImage::new(48, 44);
    for (x, y, w, h, c) in [
        (39, 22, 6, 6, 0xfff0cc),
        (40, 28, 6, 4, 0xecc295),
        (35, 31, 6, 3, 0xecc295),
        (12, 9, 4, 4, 0xe63335),
        (17, 7, 4, 5, 0xff4938),
        (22, 9, 4, 4, 0xe63335),
        (23, 29, 17, 11, 0xe6b889),
        (17, 21, 12, 12, 0xfff8de),
    ] {
        if y < 10 && layers[3].is_some() {
            continue;
        }
        oval(&mut im, x, y, w + 1, h + 1, INK);
        oval(&mut im, x, y, w, h, c)
    }
    oval(&mut im, 21, 29, 14, 9, 0xfff8de);
    oval(&mut im, 24, 24, 6, 7, 0xfff8de);
    oval(&mut im, 30, 29, 7, 5, 0xb77250);
    oval(&mut im, 30, 28, 7, 5, 0xffdfa1);
    oval(&mut im, 30, 27, 6, 4, 0xfff8de);
    crate::coop::dye(&mut im, look, clock);
    for x in [9, 20] {
        match face {
            Face::Happy => {
                box_at(&mut im, x, 18, 3, 1, INK);
                for dx in [-1, 3] {
                    box_at(&mut im, x + dx, 19, 1, 2, INK);
                }
            }
            Face::Sleepy => box_at(&mut im, x - 1, 20, 5, 1, INK),
            Face::Normal | Face::Grumpy => {
                box_at(&mut im, x, 17, 3, 5, INK);
                box_at(&mut im, x, 17, 1, 1, 0xffffff);
                if face == Face::Grumpy {
                    for j in 0..3 {
                        box_at(
                            &mut im,
                            if x == 9 { 7 + j * 2 } else { 23 - j * 2 },
                            14 + j,
                            2,
                            2,
                            INK,
                        );
                    }
                }
            }
        }
        box_at(&mut im, if x == 9 { 7 } else { 21 }, 23, 4, 2, 0xff9a78)
    }
    oval(&mut im, 15, 26, 2, 2, 0xe03834);
    oval(&mut im, 15, 23, 4, 2, INK);
    oval(&mut im, 15, 23, 3, 1, 0xffa51b);
    box_at(&mut im, 14, 22, 3, 1, 0xffdf53);
    // Slots are in painter's order. Clothing keeps its own palette over dyed feathers.
    for it in layers.into_iter().flatten() {
        for &(x, y, c) in &it.pixels {
            box_at(&mut im, x, y, 1, 1, c)
        }
    }
    im
}
pub fn scene(tier: u32) -> (String, RgbaImage, farm::Palette) {
    let data = std::fs::read_to_string("backgrounds/realms.txt").unwrap();
    let lines: Vec<_> = data.lines().collect();
    let k = tier as usize % lines.len();
    let mut a = lines[k].split('|');
    let name = a.next().unwrap();
    let colors: Vec<_> = a.map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
    let [sky, haze, mtn, grass, roof, wall]: [u32; 6] = colors.try_into().unwrap();
    let dark = mix(mtn, INK, 55);
    let mut im = RgbaImage::new(220, 180);
    macro_rules! b {
        ($x:expr,$y:expr,$w:expr,$h:expr,$c:expr) => {
            box_at(&mut im, $x, $y, $w, $h, $c)
        };
    }
    for y in 0..110 {
        b!(0, y, 220, 1, mix(sky, haze, y * 9 / 10))
    }
    oval(&mut im, 166, 45, 15, 15, 0xfff8c7);
    for i in 1..16 {
        let x = (i * 67 + 23) % 228 - 12;
        let y = 27 + (i * 29) % 40;
        for j in 0..3 {
            b!(
                x + j * 4,
                y - j * 2,
                28 - j * 10,
                2,
                mix(haze, 0xffffff, 34)
            )
        }
    }
    if k == 14 || k == 16 {
        for x in 0..220 {
            let y = 21 + ((x as f32 / 14.).sin() * 9.) as i32;
            for j in 0..22 {
                b!(
                    x,
                    y + j,
                    1,
                    1,
                    mix(sky, if k == 14 { 0x6dffc1 } else { 0xd193fa }, j * 4)
                )
            }
        }
    }
    if matches!(k, 3 | 4 | 8 | 10 | 14 | 16) {
        for i in 0..90 {
            b!(i * 53 % 220, i * i * 7 % 110, 1, 1, 0xffffff)
        }
    }
    for x in 0i32..220 {
        let h = 51 + ((x + 10) % 82 - 41).abs() + ((x * 13) % 7) / 3;
        b!(x, h, 1, 70, mtn);
        if h < 63 {
            b!(x, h, 1, 62 - h + x % 4, 0xffefd9)
        }
        let y = 82 + ((x as f32 / 16.).sin() * 9.) as i32;
        b!(x, y, 1, 50, mix(mtn, dark, 48))
    }
    for x in (0..220).step_by(4) {
        let y = 88 + x * 19 % 14;
        for j in 0..7 {
            b!(x - j / 2, y + j, 1 + j, 2, dark)
        }
    }
    b!(0, 105, 220, 75, grass);
    for y in 106..180 {
        let x = 96 + ((y as f32 / 12.).sin() * 34.) as i32;
        let w = (y - 100) / 3;
        b!(x - w, y, w * 2, 1, mix(wall, grass, 20))
    }
    for i in 0..480 {
        let x = (i * 89 + i * i * 3) % 220;
        let y = 108 + (i * 43) % 72;
        b!(x, y, 2 + i % 4, 1, mix(grass, dark, 24 + i % 20));
        if i % 7 == 0 {
            b!(x, y - 1, 1, 2, 0xffed91)
        }
    }
    // The nearest two plots are built by buying the henhouse and feed mill.
    for i in 2..(2 + (k % 6) as i32) {
        let x = if i % 2 == 0 { 11 + i * 7 } else { 184 - i * 6 };
        let y = 88 - i * 2;
        b!(x, y, 26, 21, INK);
        b!(x + 1, y, 24, 19, wall);
        for j in [2, 12, 22] {
            b!(x + j, y, 2, 21, 0x713b36)
        }
        b!(x + 6, y + 7, 5, 6, dark);
        b!(x + 15, y + 9, 6, 12, 0x683638);
        b!(x + 18, y - 12, 4, 10, 0x794139);
        for j in 0..14 {
            b!(x + 10 - j, y - 13 + j, 6 + 2 * j, 2, INK);
            b!(
                x + 11 - j,
                y - 13 + j,
                4 + 2 * j,
                1,
                if j % 3 == 0 { mix(roof, INK, 20) } else { roof }
            )
        }
    }
    if k > 0 {
        let center = if k % 2 == 1 { 48 } else { 170 };
        let count = 2 + (k as i32 - 1) % 5;
        b!(center - 27, 76, 54, 24, dark);
        b!(center - 26, 77, 52, 21, mix(wall, dark, 30));
        for j in 0..7 {
            let x = center - 25 + j * 8;
            b!(x, 72, 5, 6, dark);
            b!(x + 1, 73, 3, 5, wall);
            b!(x, 79, 6, 2, wall);
            b!(x, 91, 5, 2, mix(wall, dark, 48));
        }
        oval(&mut im, center, 92, 7, 9, INK);
        b!(center - 7, 92, 15, 8, INK);
        for j in -2..=2 {
            b!(center + j * 2, 88, 1, 12, 0x885044)
        }
        for i in 0..count {
            let x = center - 26 + i * 52 / (count - 1);
            let y = 66 - (i * 17 % 22) - (k % 6) as i32 * 2;
            b!(x - 8, y, 17, 101 - y, dark);
            b!(x - 7, y, 14, 99 - y, wall);
            b!(x + 2, y, 5, 99 - y, mix(wall, dark, 37));
            for j in (y + 5..96).step_by(11) {
                b!(x - 3, j, 3, 5, INK);
                b!(x - 2, j + 1, 1, 3, 0xffbc41)
            }
            for j in 0..19 {
                b!(x - j / 2, y - 18 + j, j + 1, 1, roof);
                b!(x - j / 2, y - 18 + j, 1, 1, INK)
            }
            b!(x, y - 27, 1, 10, INK);
            b!(x + 1, y - 27, 9, 4, 0xe93539);
            b!(x + 1, y - 27, 6, 1, 0xffc15a)
        }
    }
    // Landmarks sit opposite the main keep.
    if k >= 6 {
        let x = if k % 2 == 0 { 43 } else { 177 };
        match k {
            18 => {
                for j in 0..7 {
                    let w = 22 - (j - 3i32).abs() * 3;
                    oval(&mut im, x, 97 - j * 7, w, 6, 0x743743);
                    oval(&mut im, x, 95 - j * 7, w - 1, 5, 0xffbb27);
                    b!(x - w + 5, 91 - j * 7, 8, 2, 0xfff08a)
                }
                oval(&mut im, x, 91, 6, 9, INK);
                for (u, v) in [(x - 16, 40), (x + 18, 59), (x + 7, 27)] {
                    b!(u - 2, v - 3, 6, 4, 0xffffff);
                    b!(u - 4, v, 8, 4, INK);
                    b!(u - 1, v, 2, 4, 0xffcc11)
                }
            }
            19 => {
                b!(x - 30, 102, 60, 12, 0x226490);
                for j in 0..60 {
                    let w = 8 + j / 12;
                    b!(
                        x - w,
                        45 + j,
                        2 * w,
                        1,
                        if j % 24 < 12 { 0xfff2d5 } else { 0xca3344 }
                    )
                }
                b!(x - 11, 34, 22, 12, INK);
                b!(x - 8, 36, 16, 8, 0xffe929);
                b!(x - 1, 35, 2, 10, INK);
                for j in 0..11 {
                    b!(x - j, 23 + j, j * 2 + 1, 1, roof)
                }
                b!(x - 3, 91, 6, 13, INK);
                for j in 0..6 {
                    b!(x - 15 - j * 3, 40 - j, 4, 1, 0xffef9c);
                    b!(x - 15 - j * 3, 40 + j, 4, 1, 0xffef9c)
                }
            }
            20 => {
                for (u, v, w) in [(x, 61, 24), (x + 23, 37, 11), (x - 22, 84, 12)] {
                    for j in 0..w {
                        b!(
                            u - w + j,
                            v + j,
                            2 * (w - j),
                            1,
                            if j % 4 == 0 { mtn } else { dark }
                        )
                    }
                    oval(&mut im, u, v, w, 4, 0xffffff);
                    b!(u - 5, v - 16, 10, 16, wall);
                    b!(u - 2, v - 10, 4, 6, dark);
                    for j in 0..11 {
                        b!(u - j / 2, v - 26 + j, j + 1, 1, roof)
                    }
                    b!(u + 5, v + 3, 3, 23, 0x84e8ff)
                }
            }
            21 => {
                for j in 0..4 {
                    let v = 94 - 16 * j;
                    let w = 23 - 3 * j;
                    b!(x - w + 4, v - 10, 2 * w - 8, 16, 0xcc3b30);
                    for dx in [-1, 0, 1] {
                        b!(x + dx * 7 - 2, v - 5, 4, 7, 0xffce53)
                    }
                    for a in -w..=w {
                        b!(x + a, v - 16 + a.abs() / 3, 1, 5, 0x124b48)
                    }
                    b!(x - w, v - 10, 2 * w, 2, 0xffbd3d)
                }
                b!(x, 19, 2, 15, 0xffdf7c)
            }
            22 => {
                oval(&mut im, x, 44, 24, 24, 0xfb885c);
                oval(&mut im, x, 44, 21, 21, 0xffefb5);
                oval(&mut im, x - 2, 42, 20, 20, 0x281638);
                for j in -2i32..=2 {
                    let h = 21 - j.abs() * 6;
                    b!(x + j * 10 - 3, 101 - h, 7, h, dark);
                    b!(x + j * 10 - 4, 98 - h, 9, 3, wall)
                }
                b!(x - 24, 101, 49, 5, roof)
            }
            23 => {
                for j in 0..6 {
                    b!(
                        x - 25 + j * 2,
                        102 - j * 3,
                        50 - j * 4,
                        4,
                        if j % 2 == 0 { roof } else { wall }
                    )
                }
                for j in 0..64 {
                    let w = ((1. - ((j as f32 - 32.) / 32.).powi(2)).sqrt()
                        * (14. + j as f32 * 0.15)) as i32;
                    b!(x - w, 22 + j, 2 * w + 1, 1, 0x833935);
                    if w > 1 {
                        b!(x - w + 1, 22 + j, 2 * w - 1, 1, 0xffad21);
                        b!(x - w + 1, 22 + j, w, 1, 0xffda41)
                    }
                    if w > 9 && j > 10 && j < 29 {
                        b!(x - w + 5, 22 + j, 4, 1, 0xfff6b6)
                    }
                }
                for (a, v) in [(-23, 33), (19, 21), (24, 63)] {
                    b!(x + a - 3, v, 7, 1, 0xffffff);
                    b!(x + a, v - 4, 1, 9, 0xffffff)
                }
            }
            6 | 13 => {
                b!(x - 5, 49, 11, 57, 0x542a37);
                for i in 0..15 {
                    let u = x + i * 19 % 39 - 19;
                    let v = 43 + i * 7 % 25;
                    oval(&mut im, u, v, 13, 11, dark);
                    oval(&mut im, u, v - 4, 12, 10, mix(grass, 0xffff65, 30));
                    b!(u, v - 1, 3, 3, if k == 6 { 0xef3d35 } else { 0xb73ef9 });
                    if k == 13 {
                        b!(u + 4, v + 3, 1, 29 - i, 0x225838)
                    }
                }
            }
            7 | 14 => {
                b!(x - 30, 95, 60, 18, 0x316897);
                for j in 0..20 {
                    b!(x - 30 + j * 17 % 55, 96 + j * 7 % 16, 5, 1, 0x84e8f4)
                }
                b!(x, 51, 2, 47, INK);
                for j in 0..32 {
                    b!(x + 3, 55 + j, j / 2 + 1, 1, wall);
                    b!(x - 2 - j / 2, 55 + j, j / 2 + 1, 1, roof)
                }
                for j in 0..10 {
                    b!(
                        x - 22 + j,
                        90 + j,
                        44 - 2 * j,
                        1,
                        if j < 2 { 0xffbc66 } else { 0x502e34 }
                    )
                }
                b!(x + 2, 50, 12, 5, 0xe73945);
            }
            8 | 16 => {
                for (offset, height) in [(-16, 37), (14, 45), (0, 66)] {
                    for j in 0..height {
                        let w = (j / 2).min(9);
                        b!(x + offset - w, 106 - height + j, 2 * w + 1, 1, INK);
                        if w > 0 {
                            b!(
                                x + offset - w + 1,
                                106 - height + j,
                                w,
                                1,
                                if k == 8 { 0xd098ff } else { 0x50ffff }
                            );
                            b!(x + offset + 1, 106 - height + j, w - 1, 1, roof)
                        }
                    }
                }
            }
            9 | 15 => {
                for j in 0..50 {
                    b!(x - 8 - j / 2, 52 + j, 16 + j, 1, dark);
                    b!(x - 6 - j / 3, 52 + j, 4, 1, 0xff682a);
                    b!(x + j / 4, 52 + j, 3, 1, 0xffc526)
                }
                for i in 0..9 {
                    oval(
                        &mut im,
                        x + i * 11 % 15 - 7,
                        44 - i * 3,
                        5 + i,
                        4,
                        mix(INK, haze, 35),
                    )
                }
                b!(x - 9, 51, 18, 3, 0xffbc27)
            }
            _ => {
                b!(x - 23, 99, 47, 6, dark);
                for i in -2..=2 {
                    b!(x + 8 * i - 2, 70, 5, 29, wall);
                    b!(x + 8 * i + 2, 70, 1, 29, roof)
                }
                oval(&mut im, x, 68, 21, 19, roof);
                oval(
                    &mut im,
                    x - 4,
                    65,
                    14,
                    14,
                    if k == 17 { 0xffc932 } else { haze },
                );
                b!(x - 23, 68, 47, 5, wall);
                b!(x - 22, 73, 45, 2, dark);
                b!(x - 1, 40, 3, 10, 0xffdc5c);
                b!(x - 4, 43, 9, 3, 0xffdc5c)
            }
        }
    }
    for x in [0, 215] {
        b!(x, 44, 6, 80, 0x502e34);
        for j in 0..16 {
            let xx = x + j * 7 % 28 - 12;
            let y = 35 + j * 13 % 36;
            oval(&mut im, xx, y, 14, 11, dark);
            oval(&mut im, xx, y - 4, 12, 8, mix(grass, dark, 38));
            oval(&mut im, xx, y - 6, 9, 5, grass)
        }
    }
    for x in [0, 163] {
        for y in [122, 130] {
            b!(x, y, 57, 4, 0x633435);
            b!(x, y, 57, 1, 0xd18a48)
        }
        for i in 0..4 {
            b!(x + i * 16, 116, 5, 21, 0x723931);
            b!(x + i * 16, 116, 3, 18, 0xedaa5e)
        }
    }
    oval(&mut im, 110, 148, 53, 8, dark);
    oval(&mut im, 110, 143, 49, 10, 0x793d25);
    oval(&mut im, 110, 141, 48, 8, 0xe09b35);
    for i in 0..60 {
        b!(
            64 + i * 13 % 84,
            138 + i * 17 % 10,
            8,
            1,
            if i % 2 == 0 { 0xffd75a } else { 0xb96223 }
        )
    }
    if tier >= lines.len() as u32 {
        let tint = (tier * 7363129) & 0xffffff;
        for pixel in im.pixels_mut() {
            let [r, g, b, _] = pixel.0;
            let [_, r, g, b] = mix(u32::from_be_bytes([0, r, g, b]), tint, 18).to_be_bytes();
            *pixel = Rgba([r, g, b, 255])
        }
    }
    let tint = |c| {
        if tier >= lines.len() as u32 {
            mix(c, (tier * 7363129) & 0xffffff, 18)
        } else {
            c
        }
    };
    (
        name.into(),
        im,
        farm::Palette {
            wall: tint(wall),
            roof: tint(roof),
            shadow: tint(mix(grass, dark, 53)),
        },
    )
}

// Compact shop sprites, with silhouettes tied to the stable producer row.
pub fn building(i: usize) -> RgbaImage {
    let mut im = RgbaImage::new(24, 24);
    let roof = [
        0xd94945, 0x4389ac, 0xe47c36, 0x9265cc, 0x469769, 0xaa4054, 0x5478d8, 0xefaf29,
    ][i % 8];
    macro_rules! r {
        ($x:expr,$y:expr,$w:expr,$h:expr,$c:expr) => {
            box_at(&mut im, $x, $y, $w, $h, $c)
        };
    }
    let wide = if i % 3 == 1 { 5 } else { 8 };
    r!(12 - wide, 10, 2 * wide, 11, 0xf5c78b);
    r!(10, 15, 4, 6, INK);
    r!(3, 21, 18, 1, 0xa47643);
    for j in 0..8 {
        let w = (j + wide - 6).max(0);
        r!(12 - w, 3 + j, w * 2 + 1, 1, roof)
    }
    for dx in [-4, 3] {
        r!(12 + dx, 12, 2, 3, 0x633552)
    }
    match i {
        0 | 1 | 3 | 7 | 8 | 24..=29 => {
            let shell = if i >= 24 { 0xffcf41 } else { 0xfff4da };
            oval(&mut im, 12, 12, 6, 7, INK);
            oval(&mut im, 12, 12, 5, 6, shell);
            if i % 2 == 0 {
                r!(10, 4, 5, 3, 0xe94339);
                r!(10, 10, 2, 2, INK);
                r!(6, 12, 5, 2, 0xfc8b14)
            } else {
                r!(9, 9, 2, 4, 0xffffff);
                r!(10, 8, 2, 2, 0xffffff)
            }
            if i >= 24 {
                for j in 0..3 {
                    r!(8 + j * 4, 1, 2, 4, 0xffdf62)
                }
            }
        }
        10 => {
            for j in 1..8 {
                for d in [-1, 1] {
                    r!(11 + d * j, 10 + j, 2, 2, 0xffeeaf);
                    r!(11 + d * j, 10 - j, 2, 2, 0xffeeaf)
                }
            }
            r!(11, 9, 3, 3, 0x663444)
        }
        11 | 12 | 18 => {
            r!(16, 4, 3, 6, 0xc37858);
            r!(17, 1, 4, 2, 0xc7b4b1);
            r!(10, 17, 4, 4, 0xff8222);
            r!(11, 18, 2, 3, 0xffef67)
        }
        13 | 21 => {
            r!(11, 0, 2, 6, 0xffd340);
            r!(9, 2, 6, 1, 0xffd340)
        }
        23 => {
            r!(10, 10, 5, 11, 0x864238);
            for (x, y) in [(7, 10), (17, 10), (12, 6)] {
                oval(&mut im, x, y, 5, 5, 0x31a869);
                oval(&mut im, x - 1, y - 2, 3, 3, 0x94de70)
            }
        }
        16 | 22 => {
            oval(&mut im, 12, 10, 5, 5, 0xf4a832);
            oval(&mut im, 12, 10, 3, 3, 0xffef8c);
            r!(11, 8, 2, 5, 0xab6532)
        }
        _ => {
            r!(11, 0, 1, 5, 0xedc588);
            r!(12, 0, 5, 3, roof);
            if i >= 14 {
                for x in [2, 18] {
                    r!(x, 9, 4, 12, 0xd39872);
                    r!(x, 6, 4, 4, roof);
                    r!(x + 1, 12, 2, 3, INK)
                }
            }
        }
    }
    im
}

pub fn boss(id: usize, flash: bool) -> RgbaImage {
    let (_, base, accent) = crate::progression::BOSSES[id];
    let mut im = RgbaImage::new(54, 48);
    let skin = if flash { mix(base, 0xffffff, 55) } else { base };
    let shadow = mix(base, INK, 48);
    macro_rules! r {
        ($x:expr,$y:expr,$w:expr,$h:expr,$c:expr) => {
            box_at(&mut im, $x, $y, $w, $h, $c)
        };
    }
    macro_rules! o {
        ($x:expr,$y:expr,$w:expr,$h:expr,$c:expr) => {
            oval(&mut im, $x, $y, $w, $h, $c)
        };
    }
    for side in [-1, 1] {
        let x = 27 + side * 13;
        match id {
            1 | 2 | 9 => {
                for j in 0..15 {
                    let u = 27 + side * (26 - j);
                    r!(u, 9 + j, 2, 19 - j / 2, INK);
                    r!(
                        u,
                        11 + j,
                        1,
                        14 - j / 2,
                        if j % 5 == 0 { accent } else { shadow }
                    );
                }
            }
            5 | 8 | 10 => {
                for j in 0..16 {
                    r!(x + side * 4 - j / 2, 4 + j, j + 1, 1, INK);
                    if j > 3 {
                        r!(x + side * 4 - j / 2 + 2, 5 + j, j - 3, 1, accent)
                    }
                }
            }
            7 => {
                for j in 0..19 {
                    r!(x + side * (j / 2), 19 - j, 3, 3, accent)
                }
                for j in [3, 8, 13] {
                    r!(x + side * (j / 2) - 3, 17 - j, 7, 2, accent);
                    r!(x + side * (j / 2) - 3, 13 - j, 2, 6, accent)
                }
            }
            _ => {}
        }
        o!(x, 41, 7, 4, INK);
        o!(x, 40, 6, 3, shadow);
    }
    let w = if id == 6 { 15 } else { 19 };
    o!(27, 28, w + 1, 17, INK);
    o!(27, 28, w, 16, shadow);
    o!(27, 25, w - 1, 13, skin);
    if id == 6 {
        o!(27, 18, 12, 13, skin);
        for j in 0..22 {
            r!(16 + j, 15 + j % 4, 1, 2, INK)
        }
    }
    if id == 0 || id == 11 {
        for x in [17, 27, 37] {
            o!(
                x,
                11,
                5,
                if x == 27 { 9 } else { 6 },
                if id == 11 { 0xf53436 } else { accent }
            )
        }
        if id == 0 {
            r!(12, 12, 31, 5, accent);
            r!(25, 11, 5, 5, 0xe9324c)
        }
    }
    if id == 4 {
        for j in 0..16 {
            r!(25 - j / 3, 1 + j, j + 1, 1, accent)
        }
        r!(4, 15, 46, 5, INK);
        r!(10, 14, 34, 3, accent)
    }
    if id == 3 || id == 10 {
        r!(9, 15, 37, 8, accent);
        r!(24, 9, 7, 21, accent);
        r!(10, 23, 35, 7, INK);
        for j in 0..5 {
            r!(18 + j * 4, 33, 2, 7, INK)
        }
    }
    if id == 2 || id == 9 {
        for x in [17, 23, 29, 35] {
            for j in 0..10 {
                r!(x - j / 4, 4 + j, 1 + j / 2, 1, accent)
            }
        }
    }
    if id == 8 {
        o!(27, 23, 9, 9, INK);
        o!(27, 23, 7, 7, 0xffeda8);
        o!(27, 23, 3, 5, INK);
        r!(26, 19, 2, 3, 0xffffff)
    } else {
        for d in [-1, 1] {
            let x = 27 + d * 9;
            r!(x - 3, 23, 7, 5, 0xffea65);
            r!(x - 1, 23, 3, 5, INK);
            for j in 0..8 {
                r!(x + d * (j - 4), 22 - j / 2, 2, 3, INK)
            }
        }
    }
    if id == 9 || id == 11 {
        for j in 0..8 {
            r!(19 + j, 29 + j, 17 - j * 2, 1, 0xffb127)
        }
    } else if id != 3 && id != 10 {
        r!(18, 33, 19, 5, INK);
        for x in [19, 32] {
            r!(x, 33, 3, 6, 0xffefcf);
            r!(x + 1, 39, 1, 2, 0xffefcf)
        }
    }
    im
}

pub fn hatchling(id: usize, step: u8) -> RgbaImage {
    expressive_chick(id, step, Face::Normal)
}
pub fn expressive_chick(id: usize, step: u8, face: Face) -> RgbaImage {
    let mut im = RgbaImage::new(25, 25);
    let color = crate::coop::CHICKS[id].1;
    if face != Face::Sleepy {
        for x in [9, 16] {
            box_at(&mut im, x, 20, 3, 4, 0xf7871b)
        }
    }
    oval(&mut im, 12, 15, 10, 7, INK);
    oval(&mut im, 12, 15, 9, 6, color);
    oval(&mut im, 14, 10, 8, 7, INK);
    oval(&mut im, 14, 10, 7, 6, color);
    oval(&mut im, 7, 16, 4, 3, mix(color, INK, 20));
    for x in [11, 18] {
        match face {
            Face::Happy => {
                box_at(&mut im, x, 9, 2, 1, INK);
                box_at(&mut im, x - 1, 10, 1, 1, INK);
                box_at(&mut im, x + 2, 10, 1, 1, INK);
            }
            Face::Sleepy => box_at(&mut im, x - 1, 11, 4, 1, INK),
            Face::Normal | Face::Grumpy => {
                box_at(&mut im, x, 9, 2, 3, INK);
                if face == Face::Grumpy {
                    box_at(&mut im, x + if x == 11 { -1 } else { 1 }, 8, 2, 1, INK);
                }
            }
        }
    }
    box_at(&mut im, 13, 12, 4, 2, 0xff8725);
    match id {
        0 => box_at(&mut im, 13, 1, 3, 4, 0xf54837),
        1 => {
            oval(&mut im, 11, 3, 3, 1, 0x21833f);
            oval(&mut im, 16, 2, 2, 1, 0x46aa42)
        }
        2 => {
            oval(&mut im, 5, 4, 3, 3, 0xe1ffff);
            oval(&mut im, 5, 4, 2, 2, 0x87dffa)
        }
        3 => {
            oval(&mut im, 14, 4, 6, 2, 0x984839);
            oval(&mut im, 14, 2, 2, 2, 0xf54256)
        }
        4 => {
            box_at(&mut im, 7, 3, 15, 3, 0x433d6e);
            box_at(&mut im, 10, 0, 9, 4, 0x6860a7)
        }
        5 => {
            for y in [4, 8, 12, 16] {
                box_at(&mut im, 7 - y / 3, y, 3, 3, 0x267d65)
            }
        }
        6 => {
            for (x, y) in [(9, 2), (13, 0), (17, 2)] {
                box_at(&mut im, x, y, 3, 5, 0xc93232);
                box_at(&mut im, x, y + 2, 2, 3, 0xffdc46)
            }
        }
        7 => {
            oval(&mut im, 6, 4, 4, 4, 0xffef99);
            oval(&mut im, 8, 3, 3, 3, 0x535094)
        }
        8 => {
            box_at(&mut im, 11, 3, 6, 3, 0xffedc3);
            oval(&mut im, 14, 2, 7, 2, 0xa33841);
            for x in [9, 14, 18] {
                box_at(&mut im, x, 1, 2, 2, 0xffedc3)
            }
        }
        9 => {
            oval(&mut im, 6, 6, 5, 5, INK);
            oval(&mut im, 6, 6, 4, 4, 0xffefb5);
            box_at(&mut im, 6, 3, 1, 4, INK);
            box_at(&mut im, 6, 6, 3, 1, INK)
        }
        10 => {
            for x in [8, 13, 18] {
                box_at(&mut im, x, 1, 3, 6, 0xc6faff);
                box_at(&mut im, x + 1, 0, 1, 5, 0xffffff)
            }
        }
        _ => {
            for (x, y) in [(10, 4), (14, 2), (18, 4)] {
                oval(&mut im, x, y, 2, 2, 0x177849)
            }
        }
    }
    if step >= 5 {
        let trim = if step == 11 { 0xffcf41 } else { 0xcbd6ff };
        box_at(&mut im, 9, 15, 12, 2, 0x922447);
        box_at(&mut im, 14, 15, 3, 3, trim);
        for i in 0..3 {
            box_at(&mut im, 1 + i * 2, 11 + i * 2, 5, 2, trim)
        }
        if step == 11 {
            box_at(&mut im, 9, 5, 12, 2, trim);
            for x in [9, 14, 19] {
                box_at(&mut im, x, 2, 2, 4, trim)
            }
            box_at(&mut im, 14, 4, 2, 2, 0xff4486);
            box_at(&mut im, 2, 16, 6, 4, 0xb32c63)
        }
    }
    im
}
pub fn golden_egg() -> RgbaImage {
    let mut im = RgbaImage::new(22, 25);
    oval(&mut im, 11, 14, 9, 10, INK);
    oval(&mut im, 11, 10, 7, 9, INK);
    oval(&mut im, 11, 14, 8, 9, 0xf88717);
    oval(&mut im, 11, 11, 6, 9, 0xffd137);
    oval(&mut im, 10, 14, 7, 7, 0xffd137);
    oval(&mut im, 8, 9, 2, 4, 0xfffbc3);
    box_at(&mut im, 14, 12, 1, 7, 0xffffff);
    box_at(&mut im, 12, 15, 5, 1, 0xffffff);
    im
}
