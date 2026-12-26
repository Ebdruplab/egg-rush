use super::*;
use crate::honors::{Collection, Honor};
use image::imageops::{crop_imm, replace, resize, FilterType};

// Visual pairings for pieces outside the named ensembles in honors.txt.
// Stable IDs keep a look together when a price, tier or display name changes.
const MATCHING_LOOKS: &[(&str, &[&str])] = &[
    ("Blue", &["overalls", "scarf", "shades", "cap"]),
    ("Royal", &["mantle", "crown"]),
    ("Knight", &["armor", "ironhelm"]),
    ("Rose", &["silkruff", "roseplume"]),
    ("Frost", &["frostmail", "frost"]),
    ("Sunfire", &["phoenix", "suntie", "firemask", "suntiara"]),
    (
        "Forest",
        &["rangercoat", "leafchain", "leafmask", "foresthood"],
    ),
    (
        "Pirate",
        &["pirateapron", "sailorcollar", "tidegoggles", "pirateplume"],
    ),
    (
        "Amethyst",
        &["gemcape", "violetstar", "gemvisor", "runehat"],
    ),
    (
        "Dragon",
        &["drakemail", "dragonruff", "dragonpatch", "drakehelm"],
    ),
    ("Star", &["starmail", "starcharm", "starmask", "starhat"]),
    ("Sky", &["cloudrobe", "skyruff", "skylenses", "skyplume"]),
    ("Sand", &["sandapron", "sandtie", "sandmask", "suncirclet"]),
    (
        "Briar",
        &["briarcape", "thornheart", "briarpatch", "briarwreath"],
    ),
    (
        "Polar",
        &["polarmail", "polarcharm", "polarlenses", "aurorahood"],
    ),
    (
        "Flame",
        &["emberguard", "flamechain", "flamevisor", "flamehelm"],
    ),
    ("Astral", &["voidvest", "voidruff", "voidmask", "astralhat"]),
    ("Dawn", &["dawnplate", "dawntie", "dawnlenses", "dawncrown"]),
    (
        "Honey",
        &["honeyapron", "honeycharm", "honeyvisor", "honeywreath"],
    ),
    (
        "Admiral",
        &["admiralcape", "admiraltie", "admiralpatch", "admiralplume"],
    ),
    (
        "Silver",
        &["silvermail", "silverruff", "silverlenses", "silverhelm"],
    ),
    ("Jade", &["jadevest", "jadecharm", "jademask", "jadehood"]),
    (
        "Eclipse",
        &["eclipsecape", "eclipsechain", "eclipsevisor", "eclipsehat"],
    ),
    (
        "Golden",
        &["goldenmail", "goldenruff", "goldenmask", "goldentiara"],
    ),
];

struct Details<'a> {
    item: &'a Item,
    title: String,
    layers: [Option<&'a Item>; 4],
    honors: [Option<usize>; 2],
}

impl<'a> Details<'a> {
    fn new(item: &'a Item, items: &'a [Item], honors: &[Honor]) -> Self {
        let [set, realm] = [Collection::Set, Collection::Realm].map(|kind| {
            honors
                .iter()
                .position(|h| h.collection(kind).is_some_and(|ids| ids.contains(&item.id)))
        });
        let mut layers = [None; 4];
        let title = if let Some(i) = set {
            let ids = honors[i].collection(Collection::Set).unwrap();
            for piece in items.iter().filter(|v| ids.contains(&v.id)) {
                layers[piece.slot] = Some(piece);
            }
            honors[i].title.clone()
        } else if let Some((name, ids)) = MATCHING_LOOKS
            .iter()
            .find(|(_, ids)| ids.contains(&item.id.as_str()))
        {
            for piece in items.iter().filter(|v| ids.contains(&v.id.as_str())) {
                layers[piece.slot] = Some(piece);
            }
            format!("{name} look")
        } else {
            String::new()
        };
        // A custom piece can share a slot with an original set member.
        layers[item.slot] = Some(item);
        Self {
            item,
            title,
            layers,
            honors: [set, realm],
        }
    }

    fn matches(&self, piece: &Item) -> bool {
        self.layers[piece.slot].is_some_and(|v| v.id == piece.id)
    }
}

pub(super) struct Wardrobe {
    filter: usize,
    page: usize,
    selected: Option<usize>,
    scenery: RgbaImage,
}

impl Wardrobe {
    pub(super) fn new(backdrop: &RgbaImage) -> Self {
        Self {
            filter: 0,
            page: 0,
            selected: None,
            scenery: resize(
                &*crop_imm(backdrop, 18, 194, 660, 350),
                350,
                185,
                FilterType::Nearest,
            ),
        }
    }

    fn grid(&self, g: &Game, items: &[Item]) -> Grid {
        let mut counts = [0; 5];
        let mut ids = Vec::new();
        for (i, v) in items.iter().enumerate() {
            if g.owned.contains(&v.id) {
                counts[0] += 1;
                counts[v.slot + 1] += 1;
                if self.filter == 0 || self.filter == v.slot + 1 {
                    ids.push(i);
                }
            }
        }
        // Give small collections room for names. The compact view fits all
        // 160 built-in pieces, with additional pages for custom catalogs.
        let (cols, rows) = match ids.len() {
            0..=30 => (5, 6),
            31..=48 => (6, 8),
            49..=81 => (9, 9),
            _ => (14, 12),
        };
        let capacity = cols * rows;
        let pages = ids.len().div_ceil(capacity).max(1);
        let start = self.page.min(pages - 1) * capacity;
        Grid {
            ids: ids.into_iter().skip(start).take(capacity).collect(),
            counts,
            cols,
            rows,
            pages,
        }
    }
}

struct Grid {
    ids: Vec<usize>,
    counts: [usize; 5],
    cols: usize,
    rows: usize,
    pages: usize,
}

impl Grid {
    fn cell(&self, j: usize) -> (i32, i32, i32, i32) {
        let w = 700 / self.cols as i32;
        let h = 528 / self.rows as i32;
        let x = 18 + (j % self.cols) as i32 * w;
        let y = 124 + (j / self.cols) as i32 * h;
        (x, y, w - 4, h - 4)
    }

    fn at(&self, (x, y): (i32, i32)) -> Option<usize> {
        self.ids.iter().enumerate().find_map(|(j, &id)| {
            let (left, top, w, h) = self.cell(j);
            ((left..left + w).contains(&x) && (top..top + h).contains(&y)).then_some(id)
        })
    }
}

impl Ui {
    pub(super) fn shop_clothing(&mut self, g: &mut Game, id: usize, item: &Item) {
        g.wear(item);
        self.removed_preview = None;
        if g.worn[item.slot] == item.id {
            self.notify(format!("Wearing {}. Click again to remove.", item.name));
        } else if g.owned.contains(&item.id) {
            // Keep the unequipped hen visible until the pointer leaves this row.
            self.removed_preview = Some(id);
            self.notify(format!("Removed {}.", item.name));
        } else if g.tier < item.tier {
            self.notify(format!("Reach T{} to unlock {}.", item.tier, item.name));
        } else {
            self.notify(format!(
                "You need {} more eggs to buy {}.",
                fmt((item.cost - g.eggs).ceil()),
                item.name
            ));
        }
    }

    pub fn wardrobe_open(&self) -> bool {
        self.wardrobe.is_some()
    }

    pub fn close_wardrobe(&mut self) -> bool {
        self.wardrobe.take().is_some()
    }

    pub(super) fn wardrobe_input(&mut self, g: &mut Game, items: &[Item], x: i32, y: i32) {
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        if hit(914, 18, 170, 44) {
            self.close_wardrobe();
            return;
        }
        if hit(730, 18, 174, 44) {
            self.close_wardrobe();
            self.tab = 1;
            self.page = 0;
            self.filter = 0;
            return;
        }
        let wardrobe = self.wardrobe.as_mut().unwrap();
        for i in 0..CLOTHES_FILTERS.len() {
            if hit(18 + i as i32 * 140, 77, 136, 37) {
                wardrobe.filter = i;
                wardrobe.page = 0;
                wardrobe.selected = None;
                return;
            }
        }
        let grid = wardrobe.grid(g, items);
        if let Some(i) = grid.at((x, y)) {
            // Only already-owned pieces can reach this path, even after prestige.
            g.wear(&items[i]);
            wardrobe.selected = Some(i);
        } else if grid.pages > 1 {
            if hit(462, 657, 76, 33) {
                wardrobe.page = wardrobe.page.saturating_sub(1);
            } else if hit(638, 657, 76, 33) {
                wardrobe.page = (wardrobe.page + 1).min(grid.pages - 1);
            }
        }
    }

    // Trim transparent padding, then scale to the available space. Even a
    // custom design covering the full hen fits in the smallest grid cells.
    pub(super) fn garment(&mut self, item: &Item, cx: i32, cy: i32, width: i32, height: i32) {
        let (a, b, w, h) = item.bounds;
        let scale = (width * 100 / w).min(height * 100 / h).min(300);
        let left = cx - w * scale / 200;
        let top = cy - h * scale / 200;
        for &(px, py, c) in &item.pixels {
            let (x, y) = ((px - a) * scale, (py - b) * scale);
            self.rect(
                left + x / 100,
                top + y / 100,
                ((x + scale) / 100 - x / 100).max(1),
                ((y + scale) / 100 - y / 100).max(1),
                c,
            );
        }
    }

    pub(super) fn shop_details(&mut self, g: &Game, items: &[Item], i: usize) {
        let details = Details::new(&items[i], items, &self.honors);
        self.garment_details(g, &details, 317, 202);
    }

    fn garment_details(&mut self, g: &Game, details: &Details, x: i32, y: i32) {
        let v = details.item;
        let owned = |item: &Item| g.owned.contains(&item.id);
        let worn = |item: &Item| g.worn[item.slot] == item.id;
        self.panel(x, y, 354, 341, 0x241e35, 0xb28555);
        self.panel(x + 13, y + 13, 61, 55, BG, 0x795668);
        self.garment(v, x + 43, y + 40, 54, 46);
        self.label((x + 86, y + 35, 254), 23, GOLD, &v.name, false);
        let status = if worn(v) {
            "Worn"
        } else if owned(v) {
            "Owned"
        } else {
            "In shop"
        };
        self.text(
            x + 87,
            y + 59,
            15,
            FADE,
            &format!(
                "{}  /  T{}  /  {status}  /  Cosmetic",
                SLOTS[v.slot], v.tier
            ),
        );
        let y = y - 22;
        self.rect(x + 15, y + 105, 324, 2, 0x51384f);
        if details.title.is_empty() {
            self.text(x + 16, y + 138, 19, TEXT, "No matching set");
            self.text(
                x + 16,
                y + 164,
                15,
                FADE,
                "Mix this piece with any other slot.",
            );
            self.garment(v, x + 177, y + 223, 152, 86);
        } else {
            let pieces = details.layers.iter().flatten();
            let count = pieces.clone().filter(|v| owned(v)).count();
            let total = pieces.clone().count();
            self.label((x + 16, y + 134, 212), 18, TEXT, &details.title, false);
            self.text(
                x + 239,
                y + 133,
                15,
                if count == total { GREEN } else { GOLD },
                &format!("{count} / {total} owned"),
            );
            for (j, piece) in pieces.enumerate() {
                let row = y + 158 + 33 * j as i32;
                let current = piece.id == v.id;
                if current {
                    self.rect(x + 10, row - 14, 334, 30, 0x483143);
                }
                self.garment(piece, x + 37, row, 42, 24);
                self.label(
                    (x + 67, row + 5, 151),
                    15,
                    if current { GOLD } else { TEXT },
                    &piece.name,
                    false,
                );
                let (state, color) = if worn(piece) {
                    ("Worn".to_string(), GREEN)
                } else if owned(piece) {
                    ("Owned".to_string(), GREEN)
                } else if g.tier < piece.tier {
                    (format!("Needs T{}", piece.tier), FADE)
                } else {
                    (format!("{} eggs", fmt(piece.cost)), FADE)
                };
                self.label((x + 222, row + 5, 118), 14, color, &state, false);
            }
        }
        self.rect(x + 15, y + 276, 324, 2, 0x51384f);
        self.text(
            x + 16,
            y + 299,
            15,
            GOLD,
            "Collection honors   /   +1% production each",
        );
        for (j, &i) in details.honors.iter().flatten().enumerate() {
            let h = &self.honors[i];
            let title = h.title.clone();
            let (status, color) = if h.earned(g) {
                ("Earned".to_owned(), GREEN)
            } else {
                (format!("{} / {}", fmt(h.value(g)), fmt(h.goal)), TEXT)
            };
            let row = y + 325 + j as i32 * 23;
            self.label((x + 16, row, 224), 15, FADE, &title, false);
            self.text(x + 248, row, 15, color, &status);
        }
        if details.honors.iter().all(Option::is_none) {
            self.text(
                x + 16,
                y + 335,
                15,
                FADE,
                "No set or realm honor for this item.",
            );
        }
    }

    pub(super) fn draw_wardrobe(&mut self, g: &Game, items: &[Item], clock: f64) {
        self.rect(0, 0, 1100, 700, BG);
        self.text(18, 53, 40, GOLD, "Wardrobe");
        self.panel(730, 18, 174, 44, WOOD, 0xb28555);
        self.text(755, 47, 18, TEXT, "Clothes shop");
        self.panel(914, 18, 170, 44, 0x244640, GREEN);
        self.text(939, 47, 18, TEXT, "Back   /   Esc");
        self.panel(730, 77, 354, 222, 0x241e35, 0xb28555);
        let wardrobe = self.wardrobe.as_ref().unwrap();
        replace(&mut self.img, &wardrobe.scenery, 732, 112);
        let grid = wardrobe.grid(g, items);
        let (filter, page) = (wardrobe.filter, wardrobe.page);
        let hovered = grid.at(self.pointer);
        let focus = hovered
            .or(wardrobe.selected.filter(|i| grid.ids.contains(i)))
            .or_else(|| {
                grid.ids
                    .iter()
                    .copied()
                    .find(|&i| g.worn[items[i].slot] == items[i].id)
            })
            .or_else(|| grid.ids.first().copied());
        let details = focus.map(|i| Details::new(&items[i], items, &self.honors));
        let counts = grid.counts;
        self.text(
            249,
            45,
            18,
            TEXT,
            &format!("{} / {} owned", counts[0], items.len()),
        );
        if !grid.ids.is_empty() {
            self.text(468, 45, 16, GREEN, "Click to wear or remove");
        }
        for (i, title) in CLOTHES_FILTERS.iter().enumerate() {
            let x = 18 + i as i32 * 140;
            let active = filter == i;
            self.panel(
                x,
                77,
                136,
                37,
                if active { GOLD } else { WOOD },
                if active { GOLD } else { 0x74516a },
            );
            self.label(
                (x, 101, 136),
                16,
                if active { BG } else { TEXT },
                &format!("{title}  {}", counts[i]),
                true,
            );
        }
        for (j, &id) in grid.ids.iter().enumerate() {
            let v = &items[id];
            let (x, y, w, h) = grid.cell(j);
            let worn = g.worn[v.slot] == v.id;
            let matched = details.as_ref().is_some_and(|d| d.matches(v));
            let border = if focus == Some(id) {
                GOLD
            } else if worn {
                GREEN
            } else if matched {
                0xe7adef
            } else {
                0x594457
            };
            let fill = if worn {
                0x234541
            } else if matched {
                0x482f50
            } else {
                0x30273b
            };
            self.panel(x, y, w, h, fill, border);
            let names = grid.cols <= 6;
            let area = if names { h - 22 } else { h };
            self.garment(v, x + w / 2, y + area / 2, w - 8, area - 8);
            if names {
                let size = if grid.cols == 5 { 14 } else { 13 };
                self.label((x + 4, y + h - 10, w - 8), size, TEXT, &v.name, true);
            }
            if worn {
                self.rect(x + w - 13, y + 3, 10, 10, 0x143531);
                for (dx, dy) in [(0, 3), (2, 5), (4, 3), (6, 1)] {
                    self.rect(x + w - 12 + dx, y + 4 + dy, 3, 3, GREEN);
                }
            }
        }
        if grid.ids.is_empty() {
            self.label(
                (18, 336, 696),
                26,
                TEXT,
                if filter == 0 {
                    "Your wardrobe is empty"
                } else {
                    "No clothes in this slot yet"
                },
                true,
            );
            self.label(
                (18, 374, 696),
                17,
                FADE,
                "Visit the Clothes shop to add pieces to your wardrobe.",
                true,
            );
        } else {
            for (x, color, label) in [
                (19, GREEN, "Worn"),
                (111, 0xe7adef, "Matching"),
                (226, GOLD, "Inspecting"),
            ] {
                self.rect(x, 669, 10, 10, color);
                self.text(x + 18, 679, 15, FADE, label);
            }
        }
        if grid.pages > 1 {
            self.panel(462, 657, 76, 33, WOOD, 0xb28555);
            self.text(475, 679, 15, TEXT, "< Prev");
            self.label(
                (538, 679, 100),
                15,
                TEXT,
                &format!("{} / {}", page + 1, grid.pages),
                true,
            );
            self.panel(638, 657, 76, 33, WOOD, 0xb28555);
            self.text(651, 679, 15, TEXT, "Next >");
        } else if !grid.ids.is_empty() {
            self.text(443, 679, 15, FADE, "Hover over a piece for details");
        }
        let current = hen(g, items, clock);
        if let Some(details) = details {
            self.label((732, 101, 175), 16, GREEN, "Wearing", true);
            let preview = if details.title.is_empty() {
                "Item preview"
            } else {
                "Set preview"
            };
            self.label((907, 101, 175), 16, GOLD, preview, true);
            self.sprite(&current, 747, 150, 3);
            self.sprite(
                &dressed_hen(g.coop.look, details.layers, clock),
                923,
                150,
                3,
            );
            self.garment_details(g, &details, 730, 316);
        } else {
            self.label((732, 101, 350), 16, GREEN, "Wearing", true);
            self.sprite(&current, 811, 117, 4);
            self.label((730, 360, 354), 19, TEXT, "Your current outfit", true);
            for (i, name) in SLOTS.iter().enumerate() {
                let y = 410 + i as i32 * 46;
                self.text(748, y, 16, FADE, name);
                let item = items.iter().find(|v| g.worn[i] == v.id);
                self.label(
                    (846, y, 230),
                    16,
                    TEXT,
                    item.map_or("Empty", |v| v.name.as_str()),
                    false,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shop_purchase_removal_and_wardrobe_share_the_saved_outfit() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        ui.input(&mut g, &p, &items, 840, 40);
        let select = |ui: &mut Ui, g: &mut Game, id: &str| {
            let i = items.iter().position(|v| v.id == id).unwrap();
            ui.page = i / 6;
            let y = 160 + (i % 6) as i32 * 85;
            ui.pointer = (990, y);
            ui.input(g, &p, &items, 990, y);
            ui.draw(g, &p, &items, 0., 0.);
        };
        select(&mut ui, &mut g, "bow");
        assert!(ui.notice.contains("20 more eggs"));
        g.eggs = 1e9;
        select(&mut ui, &mut g, "crown");
        assert!(ui.notice.contains("Reach T"));
        assert!(g.owned.is_empty());
        g.eggs = 20.;
        select(&mut ui, &mut g, "bow");
        assert_eq!(g.worn[1], "bow");
        assert_eq!(g.eggs, 0.);
        let preview = |ui: &Ui| crop_imm(&ui.img, 43, 322, 240, 220).to_image();
        let dressed = preview(&ui);
        select(&mut ui, &mut g, "bow");
        assert!(g.worn[1].is_empty());
        assert!(dressed != preview(&ui));
        let row = ui.pointer;
        ui.pointer = (690, 160);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.pointer = row;
        ui.draw(&g, &p, &items, 0., 0.);
        assert!(dressed == preview(&ui));
        assert!(g.worn[1].is_empty());
        ui.input(&mut g, &p, &items, 70, 258);
        ui.input(&mut g, &p, &items, 45, 154);
        assert!(!ui.escape(1.));
        let saved = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(saved.worn[1], "bow");
        assert!(saved.owned.contains("bow"));
        assert_eq!((saved.eggs, saved.taps), (0., 0));
    }

    #[test]
    fn matching_looks_and_collection_honors_are_distinct() {
        let items = clothes();
        let honors = crate::honors::catalog(&items);
        let find = |id: &str| items.iter().find(|v| v.id == id).unwrap();
        for &(name, ids) in MATCHING_LOOKS {
            let details = Details::new(find(ids[0]), &items, &honors);
            assert_eq!(details.title, format!("{name} look"));
            assert!(ids.iter().all(|id| details.matches(find(id))));
            assert_eq!(details.honors[0], None);
        }
        let picnic = Details::new(find("picnicberet"), &items, &honors);
        assert_eq!(picnic.title, "Picnic ensemble");
        assert!(picnic.matches(find("picnictunic")));
        assert!(!picnic.matches(find("sproutsash")));
        let honor = &honors[picnic.honors[0].unwrap()];
        let mut g = Game::default();
        for piece in picnic.layers.iter().flatten() {
            g.owned.insert(piece.id.clone());
        }
        assert!(honor.earned(&g));
        g.collect(&honors);
        let bonus = g.bonus();
        for piece in picnic.layers.iter().flatten() {
            g.wear(piece);
        }
        assert_eq!(g.bonus(), bonus);
        let single = Details::new(find("bow"), &items, &honors);
        assert!(single.title.is_empty());
        assert_eq!(single.layers.iter().flatten().count(), 1);
        assert_eq!(honors[single.honors[1].unwrap()].title, "Barley finery");
    }

    #[test]
    fn wardrobe_filters_owned_items_and_hover_only_previews() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(1, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            tier: 1,
            eggs: 1e8,
            ..Default::default()
        };
        ui.input(&mut g, &p, &items, 70, 258);
        assert!(ui.wardrobe_open());
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/wardrobe-empty.png").unwrap();
        ui.input(&mut g, &p, &items, 48, 150);
        assert!(g.owned.is_empty());
        assert_eq!(g.taps, 0);
        g.owned = items
            .iter()
            .filter(|v| v.tier <= 1 && v.id != "picnictunic")
            .map(|v| v.id.clone())
            .collect();
        g.worn = ["overalls", "scarf", "shades", "cap"].map(String::from);
        let before = (g.owned.clone(), g.worn.clone(), g.eggs);
        let grid = ui.wardrobe.as_ref().unwrap().grid(&g, &items);
        assert_eq!(grid.ids.len(), g.owned.len());
        let j = grid
            .ids
            .iter()
            .position(|&i| items[i].id == "picnicberet")
            .unwrap();
        let (x, y, _, _) = grid.cell(j);
        ui.pointer = (x + 5, y + 5);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/wardrobe.png").unwrap();
        assert_eq!((g.owned.clone(), g.worn.clone(), g.eggs), before);
        for slot in 0..4 {
            ui.input(&mut g, &p, &items, 180 + slot as i32 * 140, 92);
            let grid = ui.wardrobe.as_ref().unwrap().grid(&g, &items);
            let expected: Vec<_> = items
                .iter()
                .enumerate()
                .filter(|(_, v)| v.slot == slot && g.owned.contains(&v.id))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(grid.ids, expected);
        }
        // A higher-tier hat is still wearable for free after a reset.
        g.tier = 0;
        let grid = ui.wardrobe.as_ref().unwrap().grid(&g, &items);
        let crown = grid
            .ids
            .iter()
            .position(|&i| items[i].id == "crown")
            .unwrap();
        let (x, y, _, _) = grid.cell(crown);
        ui.input(&mut g, &p, &items, x + 5, y + 5);
        assert_eq!(g.worn[3], "crown");
        ui.input(&mut g, &p, &items, x + 5, y + 5);
        assert!(g.worn[3].is_empty());
        assert_eq!(g.eggs, before.2);
        assert_eq!(g.owned, before.0);
        ui.input(&mut g, &p, &items, 815, 40);
        assert!(!ui.wardrobe_open());
        assert_eq!(ui.tab, 1);
        ui.pointer = (830, 482);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/shop-hover.png").unwrap();
        let card = ui.img.clone();
        ui.pointer = (695, 482);
        ui.draw(&g, &p, &items, 0., 0.);
        assert!(ui.img != card);
        assert_eq!(g.owned, before.0);
        assert_eq!(g.eggs, before.2);
    }

    #[test]
    fn full_wardrobe_and_extra_pages_are_reachable() {
        let p = producers();
        let mut items = clothes();
        let mut g = Game {
            n: vec![0; p.len()],
            owned: items.iter().take(160).map(|v| v.id.clone()).collect(),
            ..Default::default()
        };
        let mut ui = Ui::new(0, &items);
        ui.input(&mut g, &p, &items, 70, 258);
        let grid = ui.wardrobe.as_ref().unwrap().grid(&g, &items);
        assert_eq!(grid.pages, 1);
        assert_eq!(grid.ids.len(), 160);
        for j in 0..160 {
            let (x, y, w, h) = grid.cell(j);
            assert!(x + w <= 718 && y + h <= 652);
            assert_eq!(grid.at((x + w / 2, y + h / 2)), Some(j));
            assert_eq!(grid.at((x + w, y)), None);
        }
        ui.pointer = (90, 142);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/wardrobe-full.png").unwrap();
        for i in 0..10 {
            let piece = item("1-hat-Custom-t0", &format!("extra{i} 0 0\nffffff\n0")).unwrap();
            g.owned.insert(piece.id.clone());
            items.push(piece);
        }
        ui.input(&mut g, &p, &items, 670, 675);
        let grid = ui.wardrobe.as_ref().unwrap().grid(&g, &items);
        assert_eq!(grid.ids.len(), 2);
        ui.input(&mut g, &p, &items, 85, 140);
        assert_eq!(g.worn[3], "extra9");
        ui.input(&mut g, &p, &items, 495, 676);
        assert_eq!(ui.wardrobe.as_ref().unwrap().page, 0);
        ui.input(&mut g, &p, &items, 995, 35);
        assert!(!ui.wardrobe_open());
        assert!(!ui.close_wardrobe());
    }
}
