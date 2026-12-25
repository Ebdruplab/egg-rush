//! Short, cosmetic scenes. Positions are in sprite pixels, before UI scaling.
use super::{box_at, expressive_chick, oval, RgbaImage, INK};
use image::imageops::{flip_horizontal_in_place, overlay, resize, FilterType};
use std::f64::consts::TAU;

pub const PERSONALITIES: [(&str, &str); 12] = [
    ("Sleepyhead", "Naps through almost anything."),
    ("Butterfly chaser", "Swears the next one is catchable."),
    ("Daydreamer", "Blows bubbles just to watch them pop."),
    ("Sweetheart", "Sends little hearts to the hen."),
    ("Fearless knight", "Duels a very familiar rival."),
    ("Tiny terror", "Practices a fire-breathing roar."),
    ("Show-off", "Juggles a ring of glowing embers."),
    ("Stargazer", "Follows a wandering star."),
    ("Treasure hunter", "Digs up a prized truffle."),
    ("Timekeeper", "Marches to a very precise beat."),
    ("Snow maker", "Summons a private snowstorm."),
    ("Garden tender", "Coaxes a lucky clover into bloom."),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Normal,
    Happy,
    Grumpy,
    Sleepy,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Idle,
    Trick(f64),
    Cheer,
}

const GOLD: u32 = 0xffc239;
const LIGHT: u32 = 0xfff7ce;

fn sparkle(im: &mut RgbaImage, x: i32, y: i32, color: u32) {
    box_at(im, x - 1, y, 3, 1, color);
    box_at(im, x, y - 2, 1, 5, color);
    box_at(im, x, y, 1, 1, LIGHT);
}

fn heart(im: &mut RgbaImage, x: i32, y: i32) {
    for (dy, w) in [2, 3, 3, 2, 1, 0].into_iter().enumerate() {
        box_at(im, x - w, y + dy as i32, 2 * w + 1, 1, 0xb42458);
    }
    box_at(im, x - 2, y + 1, 5, 2, 0xff5882);
    box_at(im, x - 1, y + 3, 3, 1, 0xff5882);
    box_at(im, x - 2, y + 1, 2, 1, LIGHT);
    im.get_pixel_mut(x as u32, y as u32).0 = [0; 4];
}

fn butterfly(im: &mut RgbaImage, x: i32, y: i32, time: f64) {
    let span = 1 + ((time * 17.).sin().abs() * 3.) as i32;
    for side in [-1, 1] {
        oval(im, x + side * span, y - 1, span, 3, INK);
        oval(im, x + side * span, y - 1, span - 1, 2, 0xff8b38);
        oval(im, x + side * 2, y + 2, 1, 1, 0xffdf60);
        box_at(im, x + side, y - 4, 1, 1, INK);
    }
    box_at(im, x, y - 3, 1, 7, INK);
}

// Return the visible chick's position, so clicking a moving chick follows it.
pub fn companion(id: usize, step: u8, clock: f64, action: Action) -> (RgbaImage, i32, i32) {
    let mut im = RgbaImage::new(43, 40);
    let mut x = 5 + ((clock * 1.6).sin() * 4.).round() as i32;
    let mut y = 14 - ((clock * 4.).sin().max(0.) * 2.4) as i32;
    let mut face = Face::Normal;
    let mut left = false;
    let mut sword = None;
    if action == Action::Cheer {
        face = Face::Happy;
        y = 14 - ((clock * 7.).sin().abs() * 8.) as i32;
        sparkle(&mut im, x + 24, y + 4, GOLD);
        sparkle(&mut im, x + 3, y + 1, LIGHT);
    }
    if let Action::Trick(t) = action {
        let wave = (t * TAU).sin();
        let hop = wave.abs();
        x = 6;
        match id {
            0 => {
                face = Face::Sleepy;
                y = 15 + (t * 3.).sin().round() as i32;
                for j in 0..2 {
                    let rise = ((t * 7. + j as f64 * 8.) % 16.) as i32;
                    let (u, v) = (24 + rise / 2, 17 - rise);
                    for (dy, w) in [(0, 4), (3, 4)] {
                        box_at(&mut im, u + 1, v + dy + 1, w, 1, INK);
                        box_at(&mut im, u, v + dy, w, 1, LIGHT);
                    }
                    for k in 1..3 {
                        box_at(&mut im, u + 3 - k, v + k, 1, 1, LIGHT);
                    }
                }
            }
            1 => {
                let path = (t * 3.).sin();
                let bx = 22 + (path * 13.) as i32;
                x = 9 + ((t * 3. - 0.75).sin() * 8.) as i32;
                y = 14 - (hop * 4.) as i32;
                left = bx < x + 12;
                butterfly(&mut im, bx, 7 + (wave * 2.) as i32, t);
            }
            2 => {
                for j in 0..4 {
                    let age = (t * 0.53 + j as f64 * 0.25) % 1.;
                    let u = 25 + (age * 11. + (t * 4. + j as f64).sin() * 3.) as i32;
                    let v = 26 - (age * 25.) as i32;
                    let r = 1 + (age * 4.) as i32;
                    if age > 0.88 {
                        sparkle(&mut im, u, v, 0x64edff);
                    } else {
                        for k in 0..24 {
                            let (s, c) = (k as f64 * TAU / 24.).sin_cos();
                            box_at(
                                &mut im,
                                u + (c * r as f64).round() as i32,
                                v + (s * r as f64).round() as i32,
                                1,
                                1,
                                if s > 0. { 0x429bd4 } else { 0xccffff },
                            );
                        }
                        box_at(&mut im, u - 1, v - r + 1, 2, 1, LIGHT);
                    }
                }
            }
            3 => {
                face = Face::Happy;
                left = true;
                x = 11;
                y = 14 - (hop * 3.) as i32;
                for j in 0..2 {
                    let age = (t * 0.65 + j as f64 * 0.5) % 1.;
                    heart(&mut im, 17 - (age * 13.) as i32, 22 - (age * 20.) as i32);
                }
            }
            4 => {
                face = Face::Grumpy;
                let thrust = wave.max(0.);
                x = 1 + (thrust * 3.) as i32;
                y = 14 - (thrust * 2.) as i32;
                // The rival wears the same equipment, down to the royal crown.
                oval(&mut im, 34, 22, 8, 12, INK);
                oval(&mut im, 34, 22, 7, 11, GOLD);
                oval(&mut im, 34, 22, 6, 10, 0xa2d7f0);
                box_at(&mut im, 33, 34, 3, 4, INK);
                box_at(&mut im, 30, 37, 9, 2, GOLD);
                let mut rival = resize(
                    &expressive_chick(id, step, face),
                    13,
                    14,
                    FilterType::Nearest,
                );
                flip_horizontal_in_place(&mut rival);
                overlay(&mut im, &rival, 28, (y + 2) as i64);
                sword = Some(thrust);
            }
            5 => {
                face = Face::Grumpy;
                x = 2 - (wave.max(0.) * 2.) as i32;
                y = 14;
                let reach = 2 + ((t * 3.).sin().max(0.) * 18.) as i32;
                for j in 0..reach {
                    let w = (j / 3).min((reach - j) / 2);
                    let v = 26 - j / 3 + ((t * 15. + j as f64).sin() * 1.5) as i32;
                    box_at(&mut im, 19 + j, v - w, 1, 2 * w + 1, 0xef3825);
                    box_at(&mut im, 19 + j, v - w / 2, 1, w + 1, GOLD);
                    box_at(&mut im, 19 + j, v, 1, 1, LIGHT);
                }
            }
            6 => {
                face = Face::Happy;
                for j in 0..7 {
                    let (s, c) = (t * 3.5 + j as f64 * TAU / 7.).sin_cos();
                    let u = 20 + (c * 17.) as i32;
                    let v = 19 + (s * 16.) as i32;
                    oval(&mut im, u, v, 2, 2, 0xea4930);
                    box_at(&mut im, u - 1, v - 1, 2, 2, GOLD);
                }
            }
            7 => {
                let u = 22 + ((t * 2.).cos() * 14.) as i32;
                left = u < 21;
                x = 9 + ((t * 2. - 0.7).cos() * 4.) as i32;
                let v = 7 + (wave * 2.) as i32;
                for j in -4i32..=4 {
                    let w = (4 - j.abs()).min(1) + i32::from(j.abs() <= 1);
                    box_at(&mut im, u - w, v + j, 2 * w + 1, 1, GOLD);
                }
                sparkle(&mut im, u, v, LIGHT);
                for j in 1..=4 {
                    let a = t * 2. - j as f64 * 0.22;
                    box_at(&mut im, 22 + (a.cos() * 14.) as i32, v + j, 1, 1, LIGHT);
                }
            }
            8 => {
                x = 3;
                y = 14 + (wave * 1.7) as i32;
                oval(&mut im, 31, 37, 9, 2, 0x7d4638);
                let lift = ((t * 2.8).sin().max(0.) * 13.) as i32;
                oval(&mut im, 32, 34 - lift, 4, 4, INK);
                oval(&mut im, 32, 34 - lift, 3, 3, 0x9a5c4c);
                box_at(&mut im, 30, 32 - lift, 2, 2, 0xffb978);
                if lift > 6 {
                    face = Face::Happy;
                    sparkle(&mut im, 37, 17, GOLD);
                }
            }
            9 => {
                let beat = (t * 4.).floor() as i32;
                x = 6 + if beat % 2 == 0 { 2 } else { -2 };
                y = 14 - ((t * TAU * 2.).sin().abs() * 3.) as i32;
                oval(&mut im, 33, 9, 7, 7, INK);
                oval(&mut im, 33, 9, 6, 6, LIGHT);
                let (s, c) = (beat as f64 * TAU / 12.).sin_cos();
                box_at(&mut im, 33, 9, 4, 1, INK);
                for j in 0..6 {
                    box_at(
                        &mut im,
                        33 + (s * j as f64).round() as i32,
                        9 - (c * j as f64).round() as i32,
                        1,
                        1,
                        0xd04334,
                    );
                }
            }
            10 => {
                face = Face::Happy;
                for j in 0..16 {
                    let u = 2 + j * 17 % 38 + (2. * (t * 3. + j as f64).sin()) as i32;
                    let v = (j * 13 + (t * 14.) as i32) % 39;
                    if j % 4 == 0 {
                        sparkle(&mut im, u, v, 0xaffbff);
                    } else {
                        box_at(&mut im, u, v, 1, 2, 0xffffff);
                    }
                }
            }
            _ => {
                x = 1;
                let v = 35 - (t.min(1.7) * 11.) as i32;
                box_at(&mut im, 33, v, 2, 38 - v, 0x1d7c41);
                for (dx, dy) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
                    oval(&mut im, 33 + dx, v + dy, 3, 3, 0x155741);
                    oval(&mut im, 33 + dx, v + dy - 1, 2, 2, 0x94ec4f);
                }
                if t > 1.5 {
                    face = Face::Happy;
                    sparkle(&mut im, 36 + (wave * 3.) as i32, v - 9, GOLD);
                }
            }
        }
    }
    let mut bird = expressive_chick(id, step, face);
    if left {
        flip_horizontal_in_place(&mut bird);
    }
    overlay(&mut im, &bird, x as i64, y as i64);
    if let Some(thrust) = sword {
        for j in 0..14 {
            let u = x + 12 + j;
            let v = y + 17 - (j as f64 * (0.85 - thrust * 0.5)) as i32;
            box_at(&mut im, u, v, 1, 3, INK);
            box_at(&mut im, u, v, 1, 2, if j < 4 { GOLD } else { 0xc4ecff });
        }
        box_at(&mut im, x + 15, y + 12, 2, 7, GOLD);
        if thrust > 0.75 {
            sparkle(&mut im, x + 26, y + 12, LIGHT);
        }
    }
    (im, x, y)
}
