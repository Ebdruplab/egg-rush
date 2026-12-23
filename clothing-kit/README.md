# Make a garment

![Hen coordinates and finished wizard hat](guide.png)

## Try the example

On Windows, drag `25-hat-StarWizard-t0.pix` onto `egg-rush.exe` in the extracted folder. On Linux, run this from the game folder.

```bash
./egg-rush clothing-kit/25-hat-StarWizard-t0.pix
```

The fitting room runs separately from your farm. Edit the file in a plain text editor, save it and press **R** in the preview to reload. Press **Esc** to exit. To add the hat to the shop, **copy** the file into `clothes/` and restart the game. Open Clothes and choose hats. It costs 25 eggs at tier 0. Keep the originals in this folder for the source tests.

## Start a design

1. Duplicate one of the four blank `MyDesign` files. Choose body, neck, eyes or hat. The blank files have a starting position and palette. Paint at least one pixel before previewing.
2. Rename your copy, for example `2m-hat-MoonCap-t0.pix`. This means two million eggs, hat slot, Moon Cap, available from tier zero. Use no extra hyphens. Check that your editor has not added .txt.
3. Give it a unique ID on line one, for example `mooncap 4 0`. Keep that ID stable after release. The other numbers are the left column and top row. Larger values move the design right and down.
4. Edit line two to pick up to 16 space-separated six-digit RGB colors. Leave out the #. On the other lines, replace dots with digits or A through F. Each character paints one pixel. Use a monospaced font with wrapping off. Never put spaces or comments in the grid.
5. Preview, adjust, then copy your finished file into `clothes/`. No rebuild is needed.

## A small example you can type

Save the following as `10-neck-RubyPin-t0.pix`. The top row starts at column 12, row 28. The first 0 paints the outline at column 14. The 1 is ruby red and the 2 adds a highlight.

```text
rubypin 12 28
342136 d83359 fff1a6
..000..
.02110.
0111110
.01110.
..010..
...0...
```

## Placement

Use `hen-48x44.png` as a reference layer in a pixel editor. The game reads the text grid in .pix files. The top-left pixel is (0, 0) and the bottom-right is (47, 43). Pixels beyond the canvas are clipped. Garments draw in body, neck, eyes, hat order. A hat hides the red comb. Dots show whatever was drawn underneath.

If a garment previews but is missing in the shop, check the folder, slot filter, tier, filename extension and ID. Duplicate IDs conflict. A blank design, missing color or completely off-screen garment is skipped.
