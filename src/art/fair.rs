//! Pixel art for Flock Mail and Egg Catch.
use super::{box_at, oval, RgbaImage, INK};
use crate::egg_catch::Kind;

pub fn envelope(ready: bool) -> RgbaImage {
    let mut im = RgbaImage::new(17, 13);
    box_at(&mut im, 0, 1, 17, 12, INK);
    box_at(&mut im, 1, 2, 15, 10, 0xf6bd72);
    for j in 0..6 {
        box_at(&mut im, 1 + j, 2 + j, 15 - 2 * j, 2, 0xa4563e);
        box_at(&mut im, 1 + j, 2 + j, 15 - 2 * j, 1, 0xfff0bf);
    }
    oval(&mut im, 8, 8, 2, 2, if ready { 0x16865c } else { 0xdb3750 });
    box_at(&mut im, 7, 7, 2, 1, 0xffe59a);
    im
}

pub fn basket(style: usize) -> RgbaImage {
    let mut im = RgbaImage::new(31, 18);
    let (dark, mid, light) = [
        (0x844033, 0xce703b, 0xffcd6b),
        (0x8e2857, 0xd5476c, 0xff9aa7),
        (0x245d76, 0x24a4a1, 0x83ffcc),
        (0x653787, 0x9951c8, 0xffce56),
    ][style];
    oval(&mut im, 15, 4, 15, 4, INK);
    oval(&mut im, 15, 4, 14, 3, light);
    oval(&mut im, 15, 4, 12, 2, 0x672e33);
    for j in 0..11 {
        let inset = 2 + j / 3;
        box_at(&mut im, inset, 7 + j, 31 - 2 * inset, 1, INK);
        if j == 10 {
            break;
        }
        box_at(&mut im, inset + 1, 7 + j, 29 - 2 * inset, 1, dark);
        if j % 3 != 2 {
            for x in inset + 1..30 - inset {
                let col = (x + j / 3 * 3) % 6;
                box_at(
                    &mut im,
                    x,
                    7 + j,
                    1,
                    1,
                    if col == 0 {
                        dark
                    } else if col < 3 {
                        light
                    } else {
                        mid
                    },
                );
            }
        }
    }
    box_at(&mut im, 1, 5, 29, 3, INK);
    box_at(&mut im, 2, 5, 27, 2, mid);
    box_at(&mut im, 2, 5, 27, 1, light);
    if style == 3 {
        for j in 0..3 {
            box_at(&mut im, 10 + j * 4, 7, 3, 5, 0xffb52b);
            box_at(&mut im, 11 + j * 4, 6, 1, 2, 0xfff89e);
        }
        box_at(&mut im, 10, 10, 11, 3, 0xffd047);
        box_at(&mut im, 14, 10, 3, 2, 0xed3163);
    }
    im
}

pub fn egg(kind: Kind) -> RgbaImage {
    let mut im = RgbaImage::new(15, 18);
    let (shade, shell, shine) = match kind {
        Kind::White => (0xeeb797, 0xfff4d6, 0xffffff),
        Kind::Gold => (0xe87920, 0xffc326, 0xfffa9f),
        Kind::Rotten => (0x43245c, 0x835197, 0xc98cb4),
    };
    oval(&mut im, 7, 10, 7, 7, INK);
    oval(&mut im, 7, 6, 5, 6, INK);
    oval(&mut im, 7, 10, 6, 6, shade);
    oval(&mut im, 7, 7, 4, 6, shell);
    oval(&mut im, 7, 9, 6, 5, shell);
    oval(&mut im, 5, 5, 1, 2, shine);
    if kind == Kind::Rotten {
        for j in 0..7 {
            box_at(&mut im, 3 + j, 6 + j, 2, 2, 0xd9ff74);
            box_at(&mut im, 10 - j, 6 + j, 2, 2, 0xd9ff74);
        }
    } else if kind == Kind::Gold {
        box_at(&mut im, 9, 7, 1, 7, 0xffffff);
        box_at(&mut im, 7, 10, 5, 1, 0xffffff);
    }
    im
}
