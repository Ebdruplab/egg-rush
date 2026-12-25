//! Producer artwork lives on the realm's 220 x 180 pixel grid. The sky,
//! buildings and farmhands sit behind the playable hen and all input targets.
use super::{box_at, mix, oval, trail, Game, RgbaImage, INK};
use std::f64::consts::FRAC_PI_2;

const GOLD: u32 = 0xffc342;
const CREAM: u32 = 0xfff3cd;
const WOOD: u32 = 0x753935;
const RED: u32 = 0xe73d40;

#[derive(Clone, Copy)]
pub struct Palette {
    pub wall: u32,
    pub roof: u32,
    pub shadow: u32,
}

// Like save files, these use producers.txt row IDs, never shop positions.
pub fn description(id: usize) -> Option<&'static str> {
    const HINTS: [&str; 30] = [
        "Little chicks hop around the yard.",
        "Hens peck for grain beside the hay bales.",
        "A conveyor carries eggs across the fence.",
        "A glowing incubator warms an egg.",
        "Brass machinery drives the egg line.",
        "A chicken blasts off in a tiny rocket.",
        "A ringed planet rises over the farm.",
        "A trail of stars twinkles above the hen.",
        "Tiny moons orbit the roost.",
        "A timber henhouse fills the left plot.",
        "A working windmill turns on the right.",
        "A striped bakery opens beside the coop.",
        "A blacksmith lights a fire in the yard.",
        "An abbey bell swings in its tower.",
        "A farmer in a straw hat walks the fence.",
        "A watchtower flies the colors of your realm.",
        "The mint stacks up golden eggs.",
        "A floating coop drifts across the clouds.",
        "Blue sparks fly from the forge.",
        "A hatchling dragon circles the farm.",
        "A crystal spire rises behind the mill.",
        "A golden dome crowns the temple.",
        "A treasure chest appears near the mill.",
        "Orchard branches grow ripe red apples.",
        "A battlement protects the henhouse.",
        "A chicken knight patrols the yard.",
        "Royal banners decorate the fence.",
        "A crowned guard joins the patrol.",
        "A phoenix flies over the rooftops.",
        "A halo of light surrounds the sky egg.",
    ];
    HINTS.get(id).copied()
}

struct Farm<'a> {
    im: RgbaImage,
    levels: &'a [u32],
    colors: Palette,
    t: f64,
}

// The background moves in whole source pixels. Only rebuild those pixels at
// 24 Hz, independently of taps, moving targets and the foreground animation.
pub struct Scenery {
    land: RgbaImage,
    colors: Palette,
    levels: Vec<u32>,
    buddy: bool,
    frame: Option<u64>,
}

impl Scenery {
    pub fn new(land: RgbaImage, colors: Palette) -> Self {
        Self {
            land,
            colors,
            levels: Vec::new(),
            buddy: false,
            frame: None,
        }
    }

    pub fn paint(&mut self, backdrop: &mut RgbaImage, g: &Game, clock: f64, clear: bool) {
        let levels: &[u32] = if clear { &[] } else { &g.n };
        let buddy = g.coop.buddy > 0;
        let time = (clock * 24.) as u64;
        if self.levels == levels
            && self.buddy == buddy
            && self
                .frame
                .is_some_and(|last| last == time || !levels.iter().any(|&v| v > 0))
        {
            return;
        }
        self.levels.clear();
        self.levels.extend_from_slice(levels);
        self.buddy = buddy;
        self.frame = Some(time);
        let mut scene = self.land.clone();
        if levels.iter().any(|&v| v > 0) {
            scene = draw(scene, g, self.colors, clock);
        }
        // Nearest-neighbor 3x enlargement. Expand each scanline once.
        let stride = backdrop.width() as usize;
        let (dst, _) = backdrop.as_mut().as_chunks_mut::<4>();
        for (y, row) in scene.rows().enumerate() {
            let start = (76 + 3 * y) * stride + 18;
            let end = start + 660;
            for (p, run) in row.zip(dst[start..end].chunks_exact_mut(3)) {
                run.fill(p.0);
            }
            dst.copy_within(start..end, start + stride);
            dst.copy_within(start..end, start + 2 * stride);
        }
    }
}

fn draw(im: RgbaImage, g: &Game, colors: Palette, clock: f64) -> RgbaImage {
    let mut farm = Farm {
        im,
        levels: &g.n,
        colors,
        t: clock,
    };
    farm.sky();
    farm.skyline();
    if farm.has(5) {
        farm.rocket();
    }
    if farm.has(9) {
        farm.henhouse();
    }
    if farm.has(10) {
        farm.mill();
    }
    farm.workshops();
    farm.yard(g.coop.buddy > 0);
    farm.im
}

impl Farm<'_> {
    fn level(&self, id: usize) -> u32 {
        self.levels.get(id).copied().unwrap_or(0)
    }
    fn has(&self, id: usize) -> bool {
        self.level(id) > 0
    }
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        box_at(&mut self.im, x, y, w, h, color);
    }
    fn o(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        oval(&mut self.im, x, y, w, h, color);
    }

    fn henhouse(&mut self) {
        let Palette { wall, roof, shadow } = self.colors;
        self.o(24, 111, 21, 3, shadow);
        self.r(8, 88, 32, 23, INK);
        self.r(9, 89, 30, 20, wall);
        for y in (90..110).step_by(4) {
            self.r(9, y, 30, 1, mix(wall, WOOD, 26));
        }
        for x in [9, 17, 29, 37] {
            self.r(x, 90, 2, 20, WOOD);
        }
        for j in 0..17 {
            let w = 3 + j;
            self.r(24 - w, 73 + j, 2 * w + 1, 3, INK);
            self.r(
                25 - w,
                73 + j,
                2 * w - 1,
                1,
                if j % 4 == 3 { mix(roof, INK, 35) } else { roof },
            );
            self.r(25 - w, 73 + j, 2, 1, mix(roof, CREAM, 53));
        }
        self.r(6, 90, 37, 1, WOOD);
        self.o(24, 83, 5, 6, WOOD);
        self.o(24, 83, 4, 5, GOLD);
        self.o(23, 82, 2, 3, CREAM);
        self.r(19, 96, 10, 14, INK);
        self.r(20, 97, 8, 2, WOOD);
        for x in [12, 32] {
            self.r(x, 96, 4, 6, INK);
            self.r(x + 1, 97, 2, 4, GOLD);
        }
        for j in 0..6 {
            self.r(
                19 - j / 2,
                109 + j,
                10 + 2 * (j / 2),
                1,
                if j % 2 == 0 { WOOD } else { 0xf9af5d },
            );
        }
        if self.level(9) >= 10 {
            self.r(24, 68, 1, 6, INK);
            self.r(25, 68, 8, 3, RED);
            self.r(25, 68, 6, 1, GOLD);
        }
    }

    fn mill(&mut self) {
        let Palette { roof, wall, shadow } = self.colors;
        self.o(192, 111, 16, 3, shadow);
        for j in 0..33 {
            let w = 6 + j / 5;
            self.r(192 - w, 78 + j, w * 2 + 1, 1, INK);
            self.r(193 - w, 78 + j, w * 2 - 1, 1, wall);
            self.r(192 + w / 3, 78 + j, w - w / 3, 1, mix(wall, INK, 25));
            if j % 6 == 1 {
                self.r(189 - w / 2, 78 + j, 3, 1, mix(wall, WOOD, 38));
            }
        }
        for j in 0..12 {
            self.r(191 - j, 66 + j, j * 2 + 3, 2, INK);
            self.r(192 - j, 66 + j, j * 2 + 1, 1, roof);
            self.r(192 - j, 66 + j, 2, 1, mix(roof, CREAM, 50));
        }
        self.o(192, 103, 4, 4, INK);
        self.r(188, 103, 9, 8, INK);
        self.r(189, 103, 7, 7, WOOD);
        self.r(190, 105, 2, 1, GOLD);
        self.r(180, 95, 25, 2, WOOD);
        if self.level(10) >= 10 {
            self.r(180, 94, 25, 1, GOLD);
            for x in (180..205).step_by(4) {
                self.r(x, 91, 1, 4, WOOD);
            }
            self.r(180, 91, 25, 1, WOOD);
        }
        // Draw the spars and the sailcloth in a rotating local frame.
        for arm in 0..4 {
            let (s, c) = (self.t * 0.79 + arm as f64 * FRAC_PI_2 + 0.55).sin_cos();
            for d in 1..=19 {
                for w in 0..=if d > 5 { 4 } else { 0 } {
                    let x = 192 + (c * f64::from(d) - s * f64::from(w)).round() as i32;
                    let y = 81 + (s * f64::from(d) + c * f64::from(w)).round() as i32;
                    let color = match (d, w) {
                        (_, 0) | (19, _) => WOOD,
                        (6 | 12 | 18, _) | (_, 4) => 0xda9850,
                        _ => CREAM,
                    };
                    self.r(x, y, 2, 2, color);
                }
            }
        }
        self.o(192, 81, 3, 3, INK);
        self.o(192, 81, 2, 2, GOLD);
        self.r(191, 80, 2, 2, CREAM);
    }

    fn smoke(&mut self, x: i32, y: i32) {
        for p in 0..3 {
            let age = (self.t * 5. + p as f64 * 5.) % 15.;
            let u = x + (age * 0.4 + (age * 0.45).sin()) as i32;
            self.o(
                u,
                y - age as i32,
                1 + age as i32 / 6,
                1,
                mix(CREAM, self.colors.wall, age as i32 * 6),
            );
        }
    }

    fn workshops(&mut self) {
        if self.has(11) {
            self.r(51, 91, 4, 13, WOOD);
            self.smoke(53, 90);
            self.r(38, 101, 19, 14, INK);
            self.r(39, 101, 17, 13, 0x955235);
            for j in 0..7 {
                let x = 37 + j * 3;
                let c = if j % 2 == 0 { RED } else { CREAM };
                self.r(x, 97, 3, 7, c);
                self.r(x, 103, 3, 2, mix(c, INK, 26));
                self.r(x + 1, 105, 1, 1, INK);
            }
            self.r(40, 106, 15, 5, INK);
            for x in [42, 47, 52] {
                self.o(x, 109, 2, 1, GOLD);
                self.r(x - 1, 108, 2, 1, CREAM);
            }
            self.r(38, 111, 19, 1, 0xff9750);
        }
        if self.has(3) {
            let y = 104 + (self.t * 2.4).sin().round() as i32;
            self.o(171, 104, 8, 11, INK);
            self.o(171, 104, 7, 10, 0x489cc4);
            self.o(171, y, 4, 6, 0x86ffe2);
            self.o(170, y - 1, 2, 4, CREAM);
            self.r(166, 99, 1, 5, 0xdcffff);
            self.r(162, 111, 19, 5, INK);
            self.r(163, 112, 17, 2, 0x7284a9);
            self.r(170, 112, 3, 2, 0x86ffe2);
        }
        if self.has(12) || self.has(18) {
            self.r(3, 91, 5, 20, INK);
            self.r(4, 92, 3, 18, 0x985456);
            self.r(2, 90, 7, 2, WOOD);
            self.smoke(5, 89);
            self.o(9, 109, 8, 8, INK);
            self.o(9, 109, 7, 7, 0x92545d);
            self.o(9, 110, 5, 5, INK);
            for j in 0..8 {
                let h = 2 + ((self.t * 11. + f64::from(j) * 2.).sin() * 2. + 2.) as i32;
                self.r(
                    5 + j,
                    114 - h,
                    1,
                    h,
                    if self.has(18) { 0x58ecff } else { 0xff7025 },
                );
                self.r(5 + j, 112, 1, 2, CREAM);
            }
            if self.has(18) {
                for j in 0..5 {
                    self.r(
                        9 + j * 7 % 10,
                        105 - ((self.t * 13.) as i32 + j * 3) % 12,
                        1,
                        2,
                        0x8af9ff,
                    );
                }
            }
        }
        if self.has(2) {
            self.r(6, 123, 38, 6, INK);
            self.r(7, 124, 36, 4, 0x897085);
            for j in 0..6 {
                let x = 7 + (j * 6 + (self.t * 9.) as i32) % 35;
                self.r(x, 125, 2, 2, INK);
            }
            for j in 0..3 {
                let x = 10 + (j * 11 + (self.t * 9.) as i32) % 33;
                self.o(x, 119, 3, 4, WOOD);
                self.o(x, 119, 2, 3, CREAM);
                self.r(x, 120, 2, 2, 0xffd690);
            }
        }
        if self.has(4) {
            self.r(42, 117, 13, 14, INK);
            self.r(43, 118, 11, 12, 0x646588);
            for j in 0..8 {
                let (s, c) = (self.t * 1.8 + j as f64 * FRAC_PI_2 * 0.5).sin_cos();
                self.r(47 + (c * 6.) as i32, 123 + (s * 6.) as i32, 3, 3, GOLD);
            }
            self.o(48, 124, 5, 5, GOLD);
            self.o(48, 124, 3, 3, WOOD);
            self.r(47, 123, 3, 3, CREAM);
        }
    }

    fn skyline(&mut self) {
        let Palette { wall, roof, .. } = self.colors;
        if self.has(24) {
            self.r(7, 75, 58, 25, INK);
            self.r(8, 76, 56, 23, mix(wall, INK, 24));
            for x in (7..64).step_by(7) {
                self.r(x, 70, 5, 6, INK);
                self.r(x + 1, 71, 3, 5, wall);
                self.r(x, 77, 5, 2, wall);
            }
        }
        for (id, x, y) in [(15, 65, 60), (20, 179, 61), (13, 51, 71), (21, 14, 75)] {
            if !self.has(id) {
                continue;
            }
            self.r(x - 6, y, 13, 105 - y, INK);
            self.r(x - 5, y + 1, 11, 103 - y, wall);
            self.r(x + 2, y + 1, 4, 103 - y, mix(wall, INK, 28));
            self.r(x - 2, y + 4, 5, 8, INK);
            self.r(x - 1, y + 5, 2, 6, GOLD);
            if id == 13 {
                self.r(x - 4, y + 2, 9, 10, INK);
                let bell = x + ((self.t * 3.).sin() * 2.) as i32;
                self.o(bell, y + 7, 2, 3, GOLD);
                self.r(bell - 3, y + 9, 7, 1, CREAM);
            }
            if id == 21 {
                self.o(x, y, 8, 7, INK);
                self.o(x, y, 7, 6, GOLD);
                self.r(x - 4, y - 4, 2, 4, CREAM);
            } else {
                for j in 0..16 {
                    let w = j / 2;
                    self.r(x - w - 1, y - 16 + j, 2 * w + 3, 1, INK);
                    self.r(
                        x - w,
                        y - 16 + j,
                        2 * w + 1,
                        1,
                        if id == 20 { 0x7be6ed } else { roof },
                    );
                    self.r(x - w, y - 16 + j, 1, 1, CREAM);
                }
            }
            if id == 15 {
                self.r(x, y - 24, 1, 9, INK);
                for j in 0..10 {
                    let wave = (self.t * 4. - f64::from(j) / 3.).sin().round() as i32;
                    self.r(x + j + 1, y - 24 + wave, 1, 5, roof);
                    self.r(x + j + 1, y - 24 + wave, 1, 1, GOLD);
                }
            }
        }
        if self.has(23) {
            self.r(214, 87, 4, 27, WOOD);
            for (x, y) in [(208, 84), (218, 82), (214, 75)] {
                self.o(x, y, 9, 8, INK);
                self.o(x, y - 1, 8, 7, 0x34875a);
                self.o(x - 2, y - 4, 5, 3, 0x91cd4c);
                for dx in [-5, 2] {
                    self.o(x + dx, y, 2, 2, RED);
                    self.r(x + dx - 1, y - 1, 1, 1, CREAM);
                }
            }
        }
    }

    fn sky(&mut self) {
        if self.has(7) {
            for i in 0..20 {
                let x = 47 + i * 31 % 125;
                let y = 37 + i * 17 % 26;
                let w = 1 + (self.t * 2. + f64::from(i)).sin().round() as i32;
                self.r(x - w, y, 2 * w + 1, 1, CREAM);
                self.r(x, y - w, 1, 2 * w + 1, CREAM);
            }
        }
        if self.has(6) {
            self.o(135, 49, 8, 8, 0x494384);
            self.o(135, 49, 7, 7, 0x679ecb);
            self.o(133, 47, 5, 5, 0x98f1ef);
            for i in -13..=13 {
                self.r(135 + i, 50 - i / 3, 1, 2, GOLD);
                self.r(135 + i, 50 - i / 3, 1, 1, CREAM);
            }
        }
        if self.has(8) {
            for i in [0., 2.4, 4.5] {
                let (s, c) = (self.t * 0.6 + i).sin_cos();
                let x = 135 + (16. * c) as i32;
                let y = 49 + (s * 9.) as i32;
                self.o(x, y, 2, 2, 0xbd729c);
                self.o(x, y - 1, 1, 1, CREAM);
            }
        }
        if self.has(17) {
            let x = 77 + ((self.t * 0.45).sin() * 6.) as i32;
            let y = 49 + ((self.t * 1.3).sin() * 2.) as i32;
            self.r(x - 5, y - 6, 11, 7, self.colors.wall);
            self.r(x - 1, y - 4, 3, 5, WOOD);
            for j in 0..7 {
                self.r(x - j, y - 12 + j, 2 * j + 1, 1, self.colors.roof);
            }
            for j in -1..=1 {
                self.o(x + j * 6, y + 2, 5, 3, 0xacccf4);
                self.o(x + j * 6, y + 1, 5, 2, 0xffffff);
            }
        }
        if self.has(29) {
            let y = 46 + ((self.t * 1.8).sin() * 2.) as i32;
            self.o(109, y - 7, 7, 2, GOLD);
            self.o(109, y - 7, 5, 1, CREAM);
            self.o(109, y + 1, 5, 7, WOOD);
            self.o(109, y + 1, 4, 6, GOLD);
            self.r(107, y - 3, 2, 4, CREAM);
            self.r(103, y + 5, 13, 2, 0xd78033);
        }
        // Let the two fliers take turns crossing the gap between the hills.
        for (id, offset, color) in [(19, 0., 0x2fb68a), (28, 10., 0xff7730)] {
            let phase = (self.t + offset) % 20.;
            if !self.has(id) || phase > 10. {
                continue;
            }
            let x = (phase * 25.) as i32 - 15;
            let y = 55 + ((phase * 1.5).sin() * 6.) as i32;
            let flap = (self.t * 7.).sin();
            for j in 0..10 {
                self.r(x - j - 1, y - (j as f64 * flap) as i32, 3, 2, color);
                self.r(x - j - 1, y - (j as f64 * flap) as i32 + 2, 2, 1, INK);
                self.r(
                    x - j - 3,
                    y + 3 + j / 3,
                    2,
                    1,
                    if id == 28 { GOLD } else { color },
                );
            }
            self.o(x, y + 2, 6, 3, INK);
            self.o(x, y + 2, 5, 2, color);
            self.o(x + 5, y - 1, 3, 3, color);
            self.r(x + 5, y - 2, 2, 2, INK);
            self.r(x + 7, y, 3, 1, GOLD);
        }
    }

    fn rocket(&mut self) {
        let launch = (self.t % 14. - 6.).max(0.);
        self.r(163, 91, 16, 3, 0x545277);
        self.r(165, 94, 3, 15, INK);
        self.r(174, 94, 3, 15, INK);
        if launch > 3. {
            return;
        }
        let y = 79 - (launch * launch * 14.) as i32;
        for i in 0..7 {
            self.r(171 - i, y - 13 + i, 2 * i + 1, 1, RED);
            self.r(164 - i / 2, y + 3 + i, 15 + i, 1, RED);
        }
        self.r(165, y - 6, 13, 15, INK);
        self.r(166, y - 6, 11, 14, CREAM);
        self.o(171, y, 5, 5, 0x45406e);
        self.o(171, y, 4, 4, 0x85e2ef);
        self.o(171, y + 1, 3, 3, GOLD);
        self.r(172, y, 1, 2, INK);
        self.r(173, y + 2, 2, 1, 0xf36721);
        self.r(170, y - 3, 3, 2, RED);
        self.r(167, y + 9, 9, 3, 0x52415f);
        if launch > 0. {
            for j in 0..(12 + ((self.t * 40.).sin() * 3.) as i32) {
                let w = 4 - j / 3;
                self.r(171 - w, y + 12 + j, 2 * w + 1, 1, 0xff7926);
                self.r(171 - w / 2, y + 12 + j, w + 1, 1, CREAM);
            }
            for x in [166, 173] {
                self.smoke(x, 91);
            }
        }
    }

    fn yard(&mut self, buddy: bool) {
        if self.has(1) {
            for (x, y) in [(35, 115), (46, 115), (40, 109)] {
                if y == 109 && self.has(11) {
                    continue;
                }
                self.r(x, y, 12, 7, WOOD);
                self.r(x + 1, y, 10, 6, 0xe59a32);
                self.r(x + 1, y, 10, 2, 0xffdc64);
                for dx in [3, 9] {
                    self.r(x + dx, y, 1, 6, 0x996039);
                }
            }
            for j in 0..13 {
                self.r(8 + j * 7 % 43, 149 + j * 4 % 7, 2, 1, GOLD);
            }
        }
        if self.has(16) {
            for (x, y) in [(205, 107), (212, 107), (209, 100)] {
                self.o(x, y, 4, 5, WOOD);
                self.o(x, y, 3, 4, GOLD);
                self.r(x - 2, y - 2, 2, 3, CREAM);
            }
        }
        if self.has(22) {
            image::imageops::overlay(&mut self.im, &trail::chest(false), 200, 104);
        }
        if self.has(26) {
            for x in [8, 41, 171, 204] {
                self.r(x - 4, 121, 9, 1, GOLD);
                for j in 0i32..9 {
                    self.r(x - 4 + j, 122, 1, 14 - (j - 4).abs(), 0x9e264e);
                }
                self.o(x, 127, 2, 3, GOLD);
                self.r(x - 1, 125, 1, 2, CREAM);
            }
        }
        if self.has(14) {
            let (x, dir, step) = self.walk(if buddy { 197 } else { 170 }, 212, 0.8, 1.);
            self.o(x, 134, 5, 1, self.colors.shadow);
            self.r(x - 3, 130, 2, 4 - step, WOOD);
            self.r(x + 1, 130, 2, 3 + step, WOOD);
            self.r(x - 4, 124, 8, 7, INK);
            self.r(x - 3, 125, 6, 5, 0x437cb3);
            self.r(x - 3, 119, 7, 6, WOOD);
            self.r(x - 2 + dir, 120, 6, 4, 0xffba7f);
            self.r(x + 1 + dir * 2, 121, 1, 2, INK);
            self.r(x - 4, 116, 9, 4, GOLD);
            self.r(x - 7, 119, 15, 1, 0xe59525);
        }
        for (id, x, end, y, phase) in [
            (0, 8, 26, 141, 0.),
            (1, 15, 51, 156, 2.7),
            (25, 9, 18, 175, 0.8),
            (27, 202, 211, 175, 1.3),
        ] {
            if self.has(id) {
                self.chicken(id, x, end, y, phase);
            }
        }
        if self.level(0) >= 10 {
            self.chicken(0, 40, 54, 141, 1.7);
        }
        if self.level(1) >= 10 {
            self.chicken(1, if buddy { 201 } else { 173 }, 210, 152, 3.6);
        }
    }

    fn walk(&self, left: i32, right: i32, speed: f64, phase: f64) -> (i32, i32, i32) {
        let (s, c) = (self.t * speed + phase).sin_cos();
        let x = left + ((s + 1.) * 0.5 * f64::from(right - left)) as i32;
        (
            x,
            if c > 0. { 1 } else { -1 },
            ((self.t * 8. + phase) as i32) % 2,
        )
    }

    fn chicken(&mut self, id: usize, left: i32, right: i32, ground: i32, phase: f64) {
        let chick = id == 0;
        let (x, dir, step) = self.walk(left, right, if chick { 0.94 } else { 0.62 }, phase);
        let peck = id == 1 && (self.t + phase) % 3. < 0.55;
        let y = ground
            - if chick {
                ((self.t * 5. + phase).sin().max(0.) * 3.) as i32
            } else {
                0
            };
        let shell = if chick { GOLD } else { CREAM };
        self.o(x, ground, 6, 1, self.colors.shadow);
        for d in [-1, 1] {
            self.r(x + d * 2, y - 3, 1, 3 + d * step, WOOD);
        }
        let w = if chick { 4 } else { 6 };
        self.o(x, y - 5, w, 4, INK);
        self.o(x, y - 5, w - 1, 3, shell);
        self.o(x - dir * 2, y - 5, 2, 1, mix(shell, WOOD, 26));
        let u = x + if chick { 2 } else { 4 } * dir;
        let v = y - if chick {
            7
        } else if peck {
            4
        } else {
            10
        };
        self.o(u, v, 4, 4, INK);
        self.o(u, v, 3, 3, shell);
        self.r(u + dir, v - 1, 1, 2, INK);
        self.r(u + 4 * dir - 1, v + 1, 3, 2, 0xff8922);
        if id == 25 || id == 27 {
            let metal = if id == 27 { GOLD } else { 0xb7d8ed };
            self.r(u - 5, v - 5, 10, 4, INK);
            self.r(u - 4, v - 5, 8, 3, metal);
            self.r(u - 1, v - 7, 3, 3, RED);
            self.r(u - dir * 4 - 2, v - 7, 5, 1, RED);
            self.r(x - dir * 5, y - 18, 1, 17, WOOD);
            self.o(x - dir * 5, y - 18, 1, 2, metal);
            if id == 27 {
                for j in [-3, 0, 3] {
                    self.r(u + j, v - 8, 2, 4, GOLD);
                }
            }
        } else if !chick {
            self.r(u - 2, v - 5, 5, 2, RED);
            self.r(u, v - 6, 2, 1, RED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::scene, game::producers};

    fn frame(g: &Game, colors: Palette, clock: f64) -> RgbaImage {
        draw(RgbaImage::new(220, 180), g, colors, clock)
    }

    #[test]
    fn scenery_reuses_frames_but_reacts_to_purchases_and_resets() {
        let (_, land, colors) = scene(0);
        let mut scenery = Scenery::new(land, colors);
        let mut screen = RgbaImage::new(1100, 700);
        let mut g = Game {
            n: vec![0; 30],
            ..Default::default()
        };
        scenery.paint(&mut screen, &g, 0., false);
        let empty = screen.clone();
        g.n.fill(10);
        scenery.paint(&mut screen, &g, 0., false);
        let populated = screen.clone();
        assert!(populated != empty);
        scenery.paint(&mut screen, &g, 0.03, false);
        assert!(screen == populated);
        scenery.paint(&mut screen, &g, 1., false);
        assert!(screen != populated);
        scenery.paint(&mut screen, &g, 1., true);
        assert!(screen == empty);
        scenery.paint(&mut screen, &g, 1., false);
        assert!(screen != empty);
        g.n.fill(0);
        scenery.paint(&mut screen, &g, 1., false);
        assert!(screen == empty);
    }

    #[test]
    fn all_producers_have_art_and_the_farm_resets() {
        let p = producers();
        let palette = scene(0).2;
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        let empty = frame(&g, palette, 0.);
        for (id, producer) in p.iter().enumerate().take(30) {
            g.n[id] = 1;
            assert!(description(id).is_some());
            assert!(
                [2., 12.].iter().any(|&t| frame(&g, palette, t) != empty),
                "{}",
                producer.name
            );
            g.n[id] = 0;
        }
        g.earn(1e30);
        for id in [0, 1, 2, 5, 10, 14, 25] {
            g.buy(&p, id, 0);
            assert!(frame(&g, palette, 0.) != frame(&g, palette, 7.5));
            g.n[id] = 0;
        }
        g.n.fill(10);
        assert!(g.prestige());
        assert!(frame(&g, palette, 1.) == empty);
    }
}
