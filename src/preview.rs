//! Standalone clothing fitting room. Use the same parser and layer order as the shop.
use crate::{
    art::hen,
    game::{item, Game},
};
use macroquad::prelude::*;
use std::path::Path;

fn render(path: &Path) -> Result<(String, image::RgbaImage), &'static str> {
    let data = std::fs::read_to_string(path)
        .map_err(|_| "Cannot read the file. Check its location and UTF-8 encoding.")?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Check the filename.")?;
    let design = item(stem, &data)
        .ok_or("Check the filename, header and palette. Draw at least one visible pixel.")?;
    let label = format!(
        "{}    /    {} eggs    /    T{}",
        design.name,
        crate::game::fmt(design.cost),
        design.tier
    );
    let mut model = Game::default();
    model.worn[design.slot] = design.id.clone();
    Ok((label, hen(&model, &[design], 0.)))
}

pub async fn show(path: &Path) {
    loop {
        // Upload only when the artist explicitly reloads the file.
        let result = render(path).map(|(label, pixels)| {
            let tex = Texture2D::from_rgba8(48, 44, pixels.as_raw());
            tex.set_filter(FilterMode::Nearest);
            (label, tex)
        });
        loop {
            if is_key_pressed(KeyCode::Escape) {
                return;
            }
            if is_key_pressed(KeyCode::R) {
                break;
            }
            clear_background(Color::from_hex(0x171628));
            let size = (screen_width() / 48.)
                .min((screen_height() - 130.) / 44.)
                .floor()
                .max(1.);
            let x = (screen_width() - 48. * size).mul_add(0.5, 0.).floor();
            draw_text("Egg Rush   /   Fitting room", 26., 36., 30., GOLD);
            match &result {
                Ok((name, tex)) => {
                    draw_text(name, 26., 67., 23., WHITE);
                    draw_texture_ex(
                        tex,
                        x,
                        80.,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(size * 48., size * 44.)),
                            ..Default::default()
                        },
                    );
                }
                Err(message) => {
                    draw_text(message, 26., 115., 22., WHITE);
                }
            }
            draw_text(
                "R   Reload design       Esc   Close preview",
                26.,
                screen_height() - 16.,
                21.,
                GOLD,
            );
            next_frame().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn template_and_example() {
        let path = Path::new("clothing-kit/25-hat-StarWizard-t0.pix");
        let (label, im) = render(path).unwrap();
        assert!(label.contains("Star Wizard"));
        assert_eq!(im.get_pixel(18, 0).0, [48, 32, 62, 255]);
        im.save("target/wizard.png").unwrap();
        hen(&Game::default(), &[], 0.)
            .save("target/base.png")
            .unwrap();
        for (slot, name) in ["body", "neck", "eyes", "hat"].iter().enumerate() {
            let stem = format!("50-{name}-MyDesign-t0");
            let blank = std::fs::read_to_string(format!("clothing-kit/{stem}.pix")).unwrap();
            assert!(item(&stem, &blank).is_none());
            let painted = blank.replacen('.', "1", 1);
            assert_eq!(item(&stem, &painted).unwrap().slot, slot);
        }
        assert!(item("1-body-Safe-t0", "test 2147483647 0\nffffff\n.0").is_none());
        assert!(item("1-body-Safe-t0", "test 0 0\nffffff\nA").is_none());
    }
}
