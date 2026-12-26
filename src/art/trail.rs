use super::{box_at, mix, oval, RgbaImage, INK};

pub fn chest(open: bool) -> RgbaImage {
    let mut im = RgbaImage::new(17, 15);
    let mut r = |x, y, w, h, c| box_at(&mut im, x, y, w, h, c);
    let y = if open { 0 } else { 3 };
    r(2, y, 13, 6, INK);
    r(1, y + 1, 15, 5, INK);
    r(2, y + 2, 13, 3, 0x9c4330);
    r(3, y + 1, 11, 1, 0xffb636);
    if open {
        r(3, 3, 11, 4, INK);
        for (x, v) in [(2, 6), (5, 4), (9, 5), (12, 4)] {
            r(x, v, 3, 4, 0xffbe24);
            r(x, v, 2, 2, 0xffffb3);
        }
    }
    r(0, 8, 17, 6, INK);
    r(1, 9, 15, 4, 0x963b2a);
    r(1, 9, 15, 1, 0xffd350);
    for x in [2, 13] {
        r(x, 9, 2, 4, 0xffae2a);
        if !open {
            r(x, 5, 2, 3, 0xffd350);
        }
    }
    r(6, 8, 5, 4, 0xffd350);
    r(8, 9, 1, 2, INK);
    im
}

// Two layers of ridges, a path and route-specific landmarks at map scale.
pub fn landscape(route: usize) -> RgbaImage {
    let mut im = RgbaImage::new(184, 27);
    let (sky, horizon, far, near, earth, trail) = [
        (0x52bad7, 0xffeda0, 0x6ab589, 0x317961, 0x70ab48, 0xffd580),
        (0x281e51, 0x9463c4, 0x593587, 0x372560, 0x674899, 0xb591e1),
        (0xbe4663, 0xffc367, 0xcd5d42, 0x702d46, 0x953839, 0xff9348),
    ][route];
    for y in 0..21 {
        box_at(&mut im, 0, y, 184, 1, mix(sky, horizon, y * 5));
    }
    if route != 1 {
        oval(&mut im, 132, 9, 6, 6, 0xfff6b6);
    }
    for x in 0i32..184 {
        let ridge = 6 + ((x + 7) % 39 - 20).abs() * 2 / 3;
        box_at(&mut im, x, ridge, 1, 15, far);
        let hill = 12 + ((x + 6) % 31 - 15).abs() / 2;
        box_at(&mut im, x, hill, 1, 10, near);
        if route == 1 {
            box_at(&mut im, x, 0, 1, 2 + (x % 17 - 8).abs() / 2, 0x241d49);
        }
    }
    for (x, h) in [
        (5, 20),
        (17, 14),
        (39, 10),
        (67, 16),
        (77, 11),
        (109, 13),
        (151, 15),
        (179, 20),
    ] {
        match route {
            0 => {
                box_at(&mut im, x - 1, 11, 3, 10, INK);
                for j in 0..h - 3 {
                    let r = j / 3 + j % 5 / 2;
                    box_at(&mut im, x - r, 20 - h + j, 1 + 2 * r, 1, 0x195455);
                    box_at(&mut im, x - r, 20 - h + j, r, 1, 0x289267);
                }
            }
            1 => {
                for j in 0..h {
                    let w = (j / 2).min(3);
                    box_at(&mut im, x - w, 20 - h + j, 1 + 2 * w, 1, 0x7854de);
                    box_at(&mut im, x - w, 20 - h + j, w, 1, 0x62dae7);
                    box_at(&mut im, x - w, 20 - h + j, 1, 1, 0xccffff);
                }
            }
            _ => {
                for j in 0..h {
                    let w = 3 + j * 2 / 3;
                    box_at(&mut im, x - w, 20 - h + j, w * 2, 1, 0x462339);
                    box_at(&mut im, x - j / 3, 20 - h + j, 2, 1, 0xf45332);
                    if j < 3 {
                        box_at(&mut im, x - 3, 20 - h + j, 6, 1, 0xffb639);
                    }
                }
            }
        }
    }
    box_at(&mut im, 0, 20, 184, 7, earth);
    box_at(&mut im, 0, 22, 184, 3, trail);
    for i in 0..42 {
        box_at(
            &mut im,
            (i * 43) % 184,
            19 + (i % 3) * 3,
            2,
            1,
            if i % 2 == 0 { near } else { horizon },
        );
    }
    im
}
