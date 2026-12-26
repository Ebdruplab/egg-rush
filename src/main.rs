//! Egg Rush — Knights of the Coop
//! Source author: placeholder@mail.com
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod abilities;
mod adventures;
mod art;
mod coop;
mod egg_catch;
mod flock;
mod game;
mod honors;
mod mail;
mod preview;
mod progression;
mod skills;
mod ui;
use game::*;
use macroquad::prelude::*;
use std::fs;
fn save(g: &Game) -> std::io::Result<()> {
    fs::write("save.tmp", g.encode())?;
    fs::rename("save.tmp", "save.txt")
}
fn main() {
    // Resolve drag-and-drop paths before moving to the game data directory.
    let design = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .filter(|p| p.extension().is_some_and(|ext| ext == "pix"))
        .map(|p| std::path::absolute(&p).unwrap_or(p));
    if !std::path::Path::new("producers.txt").exists() {
        if let Ok(exe) = std::env::current_exe() {
            std::env::set_current_dir(exe.parent().unwrap()).unwrap()
        }
    }
    macroquad::Window::from_config(
        Conf {
            window_title: "Egg Rush • Knights of the Coop".into(),
            window_width: 1100,
            window_height: 700,
            ..Default::default()
        },
        async move {
            // Preview is isolated from gameplay, including startup saves and backups.
            if let Some(path) = design {
                preview::show(&path).await
            } else {
                run().await
            }
        },
    )
}
async fn startup_error(reason: &str) {
    loop {
        clear_background(Color::from_hex(0x171628));
        draw_text("Egg Rush could not open this game", 24., 75., 30., GOLD);
        draw_text(reason, 24., 122., 22., WHITE);
        draw_text(
            "Your save was not overwritten. Press Esc to exit.",
            24.,
            169.,
            22.,
            WHITE,
        );
        if is_key_pressed(KeyCode::Escape) {
            return;
        }
        next_frame().await;
    }
}
async fn run() {
    let Ok((p, items)) = std::panic::catch_unwind(|| (producers(), clothes())) else {
        return startup_error("Check producers.txt and the clothes directory.").await;
    };
    let mut backup_failed = false;
    let mut g = match fs::read_to_string("save.txt") {
        Ok(text) => {
            let Some(game) = Game::decode(&text, &p) else {
                return startup_error(
                    "Check save.txt and restore missing producer rows, or restore save.bak.",
                )
                .await;
            };
            // Preserve the last known readable session before autosave starts.
            backup_failed = fs::write("backup.tmp", text)
                .and_then(|_| fs::rename("backup.tmp", "save.bak"))
                .is_err();
            game
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Game {
            n: vec![0; p.len()],
            gap: 5.,
            ..Default::default()
        },
        Err(_) => {
            return startup_error("Cannot read save.txt. Check the file and folder permissions.")
                .await
        }
    };
    let Ok(mut ui) = std::panic::catch_unwind(|| ui::Ui::new(g.tier, &items)) else {
        return startup_error("Check backgrounds/realms.txt and honors.txt.").await;
    };
    if backup_failed {
        ui.notify("Backup failed. Check folder permissions.".into());
    }
    let tex = Texture2D::from_rgba8(1100, 700, ui.img.as_raw());
    tex.set_filter(FilterMode::Nearest);
    #[cfg(feature = "sound")]
    let sound = macroquad::audio::load_sound_from_bytes(include_bytes!("../tap.wav"))
        .await
        .unwrap();
    prevent_quit();
    g.collect(&ui.honors);
    let (paid, away) = g.collect_offline(&p);
    g.collect(&ui.honors);
    if away >= 1. && !backup_failed {
        let duration = if paid == g.offline_cap() {
            format!("{}h limit reached", paid / 3600)
        } else if paid >= 3600 {
            format!("{}h {}m", paid / 3600, paid / 60 % 60)
        } else {
            format!("{}m {}s", paid / 60, paid % 60)
        };
        ui.notify(format!(
            "Offline pay   /   {duration}   /   +{} eggs",
            fmt(away)
        ));
    }
    let mut elapsed = 0.;
    let mut next_egg_goal = honors::next_egg_goal(&ui.honors, g.total);
    let mut pending_purchase = false;
    let mut prior = get_time();
    let mut last_draw = f64::NEG_INFINITY;
    loop {
        let time = get_time();
        let dt = (time - prior).max(0.);
        prior = time;
        elapsed += dt;
        let scale = (screen_width() / 1100.)
            .min(screen_height() / 700.)
            .max(0.01);
        let left = (screen_width() - 1100. * scale) / 2.;
        let top = (screen_height() - 700. * scale) / 2.;
        let trial = g.timer > 0.;
        let hunt = g.coop.remaining > 0.;
        let hunts = g.coop.wins;
        let flock = g.coop.flock();
        let before = (g.boss_wins, g.boss_losses, g.resets);
        let ready = g.adventures.ready();
        g.tick(&p, dt);
        if g.adventures.ready() > ready && !g.busy() {
            ui.notify("Treasure is ready! Open Adventures to collect.".into());
        }
        let (mx, my) = mouse_position();
        ui.pointer = (((mx - left) / scale) as i32, ((my - top) / scale) as i32);
        let escape = is_key_pressed(KeyCode::Escape);
        let quit = is_quit_requested() || (escape && ui.escape(time));
        let direction = i32::from(is_key_down(KeyCode::Right) || is_key_down(KeyCode::D))
            - i32::from(is_key_down(KeyCode::Left) || is_key_down(KeyCode::A));
        #[cfg(feature = "sound")]
        let caught = ui.catch_count();
        pending_purchase |= ui.advance_catch(&mut g, &p, dt, direction);
        #[cfg(feature = "sound")]
        if !g.mute && ui.catch_count() > caught {
            macroquad::audio::play_sound_once(&sound);
        }
        let click = !escape && is_mouse_button_pressed(MouseButton::Left);
        let key = !escape
            && is_key_pressed(KeyCode::Space)
            && g.coop.remaining <= 0.
            && !ui.wardrobe_open();
        if click || key {
            let (x, y) = if key { ui.space_target() } else { ui.pointer };
            let purchases = |g: &Game| {
                (
                    g.mute,
                    g.skills,
                    g.coop.look,
                    g.coop.buddy,
                    g.coop.training,
                    g.adventures,
                    g.mail.replies,
                    g.basket.style,
                    g.worn.clone(),
                )
            };
            let eggs = g.eggs;
            let previous = purchases(&g);
            ui.input(&mut g, &p, &items, x, y);
            pending_purchase |= g.eggs < eggs || purchases(&g) != previous;
            #[cfg(feature = "sound")]
            if !g.mute {
                macroquad::audio::play_sound_once(&sound)
            }
        }
        if click || key || g.total >= next_egg_goal {
            if let Some(message) = g.collect(&ui.honors) {
                ui.notify(message)
            }
            if g.total >= next_egg_goal {
                next_egg_goal = honors::next_egg_goal(&ui.honors, g.total);
            }
        }
        if g.coop.wins != hunts {
            pending_purchase = true;
            let extra = if g.coop.flock() > flock {
                format!("{} hatched! +5%", coop::CHICKS[g.coop.flock() - 1].0)
            } else {
                "Hunt complete!".into()
            };
            ui.notify(format!("{}   +{} eggs", extra, fmt(g.coop.prize)));
        } else if hunt && g.coop.remaining <= 0. {
            ui.notify("The eggs escaped! Try again for free.".into())
        }
        if g.boss_wins != before.0 {
            ui.notify(format!("Victory! +{} eggs and +2% forever", fmt(g.loot)));
            pending_purchase = true;
        }
        if g.boss_losses != before.1 {
            ui.notify("Boss escaped! Retry for free.".into());
        }
        if g.resets != before.2 {
            pending_purchase = true;
            ui.notify("Prestige complete! Golden feathers active.".into());
        }
        if trial && g.timer <= 0. && g.rush <= 0. {
            ui.notify("Time ran out. Try again for free!".into())
        }
        if elapsed > 2. || quit || pending_purchase {
            pending_purchase = false;
            if let Err(e) = save(&g) {
                ui.notify(format!("Save failed: {e}"))
            }
            elapsed = 0.
        }
        if quit {
            break;
        }
        // Keep polling inputs every frame, but avoid redundant uploads on fast displays.
        if click || key || escape || time - last_draw >= 1. / 120. {
            let frame_dt = if last_draw.is_finite() {
                time - last_draw
            } else {
                dt
            };
            ui.draw(&g, &p, &items, frame_dt, time);
            tex.update_from_bytes(1100, 700, ui.img.as_raw());
            last_draw = time;
        }
        clear_background(BLACK);
        draw_texture_ex(
            &tex,
            left,
            top,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(1100. * scale, 700. * scale)),
                ..Default::default()
            },
        );
        next_frame().await
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_realms() {
        let p = producers();
        let items = clothes();
        assert!(items.len() >= 160);
        let mut g = Game {
            gap: 2.,
            n: vec![0; p.len()],
            ..Default::default()
        };
        let mut ui = ui::Ui::new(0, &items);
        for t in 0..24 {
            g.tier = t;
            g.eggs = 2354.;
            g.n[0] = 10;
            g.n[1] = 4;
            g.n[2] = 1;
            if t > 0 {
                ui.tab = if t % 2 == 0 { 1 } else { 0 };
                g.eggs = 1e35;
                for v in items.iter().filter(|v| v.tier == t) {
                    g.wear(v)
                }
                g.eggs = g.goal() * 0.32;
            }
            ui.draw(&g, &p, &items, 0., 0.);
            ui.img.save(format!("target/realm{t}.png")).unwrap()
        }
    }
    #[test]
    fn economy() {
        let p = producers();
        let mut g = Game {
            eggs: 10.,
            n: vec![0; p.len()],
            ..Default::default()
        };
        g.buy(&p, 0, 0);
        assert_eq!(g.eggs, 0.);
        g.tick(&p, 60.);
        assert_eq!(g.eggs, 60.);
        g.eggs = 1e10;
        g.upgrade();
        assert_eq!(g.eps(&p), 2.);
        assert_eq!(g.goal(), 1e11);
        g.n[0] = 10;
        assert_eq!(g.eps(&p), 40.);
        g.tick(&p, 1e6);
        assert_eq!(g.eggs, 28800. * 40.);
        g.buy(&p, 1, 2);
        assert!(g.eggs < g.quote(&p, 1, 0).1)
    }
    #[test]
    fn realm_upgrade_charges_the_displayed_price_only_after_confirmation() {
        let p = producers();
        let items = clothes();
        let mut ui = ui::Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        let upgrade = |g: &mut Game, ui: &mut ui::Ui| ui.input(g, &p, &items, 520, 650);
        g.earn(1e9);
        assert_eq!(g.payout(), 0);
        assert_eq!(fmt(g.goal()), "10B");
        upgrade(&mut g, &mut ui);
        upgrade(&mut g, &mut ui);
        assert_eq!((g.tier, g.eggs), (0, 1e9));
        g.earn(9e9 + 25.);
        upgrade(&mut g, &mut ui);
        assert_eq!((g.tier, g.eggs), (0, 1e10 + 25.));
        upgrade(&mut g, &mut ui);
        assert_eq!((g.tier, g.eggs), (1, 25.));
        assert_eq!(fmt(g.goal()), "100B");
    }

    #[test]
    fn realm_prices_stay_finite_and_payable_through_the_final_tier() {
        let mut g = Game::default();
        for tier in 0..MAX_TIER {
            let cost = g.goal();
            assert!(cost.is_finite());
            g.eggs = cost.next_down();
            g.upgrade();
            assert_eq!(g.tier, tier);
            g.eggs = cost;
            g.upgrade();
            assert_eq!((g.tier, g.eggs), (tier + 1, 0.));
            assert!(g.goal() > cost && g.goal().is_finite());
        }
        g.eggs = f64::MAX;
        g.upgrade();
        assert_eq!((g.tier, g.eggs), (MAX_TIER, f64::MAX));
    }

    #[test]
    fn wardrobe() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            eggs: 1e8,
            ..Default::default()
        };
        let items = clothes();
        let cap = items.iter().find(|i| i.id == "cap").unwrap();
        assert_eq!(cap.cost, 2e6);
        g.wear(items.iter().find(|i| i.id == "crown").unwrap());
        assert!(g.owned.is_empty());
        g.wear(cap);
        g.wear(cap);
        g.wear(cap);
        assert_eq!(g.eggs, 98e6);
        let h = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(h.worn, g.worn);
        assert_eq!(h.owned, g.owned)
    }
    #[test]
    fn original_save_and_shop() {
        let p = producers();
        let items = clothes();
        let old = Game {
            n: (1..=9).collect(),
            eggs: 1000.,
            ..Default::default()
        };
        let mut g = Game::decode(&old.encode(), &p).unwrap();
        assert_eq!(g.n.len(), 30);
        assert_eq!(&g.n[..9], &old.n);
        assert!(g.n[9..].iter().all(|n| *n == 0));
        let mut ui = ui::Ui::new(0, &items);
        ui.input(&mut g, &p, &items, 810, 220);
        assert_eq!(g.n[9], 1);
        g.eggs = 1e35;
        for _ in 0..23 {
            g.upgrade()
        }
        assert_eq!(g.tier, 23);
        for v in &items {
            g.wear(v);
            assert!(g.owned.contains(&v.id))
        }
        for i in 0..30 {
            g.buy(&p, i, 0);
            assert!(g.n[i] > 0)
        }
        assert_eq!(
            items.iter().find(|v| v.id == "dawnplate").unwrap().cost,
            50e21
        );
    }
    #[test]
    fn expanded_save_and_filters() {
        let p = producers();
        let items = clothes();
        let old = Game {
            n: (1..=24).collect(),
            eggs: 1e35,
            tier: 23,
            ..Default::default()
        };
        let mut g = Game::decode(&old.encode(), &p).unwrap();
        assert_eq!(&g.n[..24], &old.n);
        assert_eq!(&g.n[24..], &[0; 6]);
        let mut ui = ui::Ui::new(23, &items);
        ui.input(&mut g, &p, &items, 870, 40);
        for filter in 1..=4 {
            ui.input(&mut g, &p, &items, 710 + filter * 77, 90);
            let ids: Vec<_> = items
                .iter()
                .filter(|v| v.slot == filter as usize - 1)
                .collect();
            for (i, v) in ids.iter().enumerate() {
                if i > 0 && i % 6 == 0 {
                    ui.input(&mut g, &p, &items, 1010, 650)
                }
                ui.input(&mut g, &p, &items, 820, 145 + 85 * (i % 6) as i32);
                assert_eq!(g.worn[v.slot], v.id)
            }
        }
        assert_eq!(g.owned.len(), items.len());
        let realms: std::collections::BTreeSet<_> = (0..24).map(|t| art::scene(t).0).collect();
        assert_eq!(realms.len(), 24);
        assert_eq!(fmt(g.goal()), "1Dc");
    }
    #[test]
    fn honors_and_legacy_save() {
        let p = producers();
        let items = clothes();
        let mut ui = ui::Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            gap: 10.,
            ..Default::default()
        };
        assert_eq!(ui.honors.len(), 320);
        assert!(ui.honors.iter().all(|v| !v.earned(&g)));
        for _ in 0..40 {
            g.click(&p);
        }
        g.tick(&p, 5.);
        assert_eq!(g.streak, 0);
        let save = g.encode();
        assert_eq!(Game::decode(&save, &p).unwrap().best, 40);
        let legacy = save.replacen("false 40", "false", 1);
        let old = Game::decode(&legacy, &p).unwrap();
        assert_eq!(old.best, 0);
        assert_eq!(old.taps, 40);
        g.wins = 4;
        g.owned = items.iter().take(7).map(|v| v.id.clone()).collect();
        g.n[0] = 10;
        g.n[1] = 7;
        g.eggs = 500.;
        for v in items.iter().filter(|v| v.id.starts_with("picnic")) {
            g.wear(v)
        }
        ui.tab = 2;
        ui.honor_filter = 1;
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/Honors.png").unwrap();
        for j in 0..3 {
            ui.input(&mut g, &p, &items, 830 + 90 * j, 85);
            assert_eq!(ui.honor_filter, j as usize);
            ui.draw(&g, &p, &items, 0., 0.);
        }
        g.n.fill(100);
        g.coop.wins = 20;
        g.boss_wins = 100;
        g.feathers = 100;
        g.resets = 10;
        g.tier = 23;
        g.total = 1e34;
        g.taps = 50000;
        g.wins = 100;
        g.best = 100;
        g.owned = items.iter().map(|v| v.id.clone()).collect();
        assert!(ui.honors.iter().all(|v| v.earned(&g)));
        ui.honor_filter = 1;
        ui.draw(&g, &p, &items, 0., 0.);
    }
    #[test]
    fn trial() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        g.start();
        g.tick(&p, 13.);
        assert_eq!(g.wins, 0);
        g.start();
        for _ in 0..20 {
            g.click(&p);
        }
        assert_eq!(g.wins, 1);
        assert_eq!(g.rush, 30.);
        g.tick(&p, 31.);
        assert_eq!(g.boost(), 1.1);
        assert_eq!(g.streak, 0)
    }
}

#[test]
#[ignore = "manual software rendering benchmark"]
fn bench_frames() {
    let p = producers();
    let items = clothes();
    let mut ui = ui::Ui::new(0, &items);
    let mut g = Game {
        gap: 2.,
        n: vec![4; p.len()],
        eggs: 1200.,
        ..Default::default()
    };
    for tab in 0..3 {
        ui.tab = tab;
        ui.honor_filter = 1;
        for i in 0..10 {
            ui.draw(&g, &p, &items, 0.016, i as f64);
        }
        let start = std::time::Instant::now();
        for i in 0..200 {
            g.tick(&p, 0.016);
            ui.draw(&g, &p, &items, 0.016, i as f64 * 0.016);
            std::hint::black_box(&ui.img);
        }
        println!("Tab {tab}: {:?} per frame", start.elapsed() / 200);
    }
}
#[cfg(test)]
mod regressions {
    use super::*;
    #[test]
    fn max_uses_whole_budget() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        for (i, v) in p.iter().enumerate() {
            assert_eq!(g.quote(&p, i, 0).1, v.cost);
            for n in [0, 5, 50, 175] {
                g.n[i] = n;
                g.eggs = g.quote(&p, i, 1).1;
                assert_eq!(g.quote(&p, i, 2).0, 10, "{} level {n}", v.name);
                g.eggs = g.eggs.next_down();
                assert_eq!(g.quote(&p, i, 2).0, 9);
            }
        }
    }
    #[test]
    fn invalid_balances_rejected() {
        let p = producers();
        for eggs in [f64::NAN, f64::INFINITY, -10.] {
            let g = Game {
                eggs,
                n: vec![0; p.len()],
                ..Default::default()
            };
            assert!(Game::decode(&g.encode(), &p).is_none());
        }
    }
    #[test]
    fn old_save_keeps_levels_or_refuses_shorter_catalog() {
        let p = producers();
        let g = Game {
            n: vec![7; p.len()],
            ..Default::default()
        };
        assert!(Game::decode(&g.encode(), &p[..20]).is_none());
    }
    #[test]
    fn partial_rush_tick() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            rush: 2.,
            ..Default::default()
        };
        g.n[0] = 1;
        g.tick(&p, 5.);
        assert_eq!(g.eggs, 9.);
    }
}
