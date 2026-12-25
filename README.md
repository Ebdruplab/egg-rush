# Egg Rush • Knights of the Coop

**Source author** — kris9854@gmail.com

A desktop clicker game written in Rust with Macroquad. Tap the hen, build a working farm, send chicks on adventures and collect medieval outfits across 24 realms.

![A growing farm in Barley Hollow with roaming chicks, a bakery and a windmill](docs/living-farm.png)

## Quick start

**Windows x64** — Open `EggRush-windows-x64.msi` and start **Egg Rush** from the Start menu. The installer is unsigned and installs for the current user in `%LOCALAPPDATA%\Egg Rush`. It leaves player saves and extra outfits in place during upgrades and removal.

**Moving from the portable game** — Close the game and keep a backup of your old folder. After installation, before you first play, press **Win + R**, open `%LOCALAPPDATA%\Egg Rush` and copy your old `save.txt` there. Back up any existing save in that folder first. Copy your custom outfits into `clothes`.

**Portable game** — Extract the entire ZIP or Linux archive to a writable folder. Open `egg-rush.exe` on Windows or run `./egg-rush` on Linux. Keep the game files together.

**From source** — Open the repository in Bash. With Rust and the [platform prerequisites](#build-and-play) installed, run `bash build.sh --test --run`.

## Watch your farm grow

Hover over a producer in **Farm** to see what it adds to the scene. The first Chick Clicker brings a hopping chick. A Henhouse fills the left plot, a Feed Mill turns its sails on the right, and the Rocket Coop launches a chicken pilot. Cluck Castle sends a chicken knight to patrol the yard.

All 30 built-in producers add scenery or activity. The first four shop entries gain extra details at level 10. Buildings take their colors from your realm. Existing saves show everything you already own. Prestige clears the farm scenery along with your producer levels.

## Chicken personalities

Nugget can sleep through just about anything. Pickle keeps trying to catch a butterfly. Sir Peep challenges the knight in the mirror, and Yolkzilla practices breathing fire.

![All twelve chicks showing their favorite tricks](docs/personalities.png)

Win your first **Egg hunt** to hatch Nugget. Your companion performs occasionally on the farm. Tap the chick to see its trick again and earn eggs as usual. In **Flock**, select a hatched chick and choose **Watch** to preview its trick without changing your active companion. A traveling chick needs to come home first.

Six quick taps make the hen shake and glare. Win a hunt, trial or boss fight, or collect adventure treasure, and the flock celebrates with confetti. These reactions leave your earnings, training and abilities unchanged.

## Flock Adventures

Win an **Egg hunt** to hatch Nugget. Open **Adventures** on the farm or in **Flock**. If your only chick is beside the hen, choose **Rest** first. Use the arrows to pick a resting chick, then choose **Send** on a route. You can have three trips running at once, with a different chick on each route.

![Nugget has found a chest, Bubbles is exploring Crystal Caverns and Sir Peep can set off for Dragon Peak](docs/adventures.png)

| Route | Time | Treats | Base eggs |
| --- | ---: | ---: | --- |
| Clover Trail | 1 min | 1 | 15 seconds of production, at least 50 |
| Crystal Caverns | 5 min | 3 | 90 seconds of production, at least 300 |
| Dragon Peak | 15 min | 7 | 5 minutes of production, at least 1,000 |

Trips continue through battles, hunts, prestige and time offline. The farm button shows the next return time and changes to a chest when treasure is ready. Choose **Collect** to take the eggs and treats and return the chick to your flock. To end a trip early, click **Recall** and confirm. The chick comes home empty-handed.

The egg preview follows your farm's normal production at collection, excluding Golden Rush. Each level above 1 adds 5% to that chick's egg reward and each evolution adds 15%, up to 75%. The permanent 5% production bonus from each hatch stays active while the chick is away. Collect or recall the chick before training it or bringing it along.

## Feather salon and egg hunts

Open **Colors** to try eight free feather colors with any outfit. Select **Egg hunt** and click five moving golden eggs in ten seconds. Win at least 75 eggs or 30 seconds of farm production, whichever is greater. Try again immediately after a timeout or wait 30 seconds after a win. Finish any battle, trial or rush before hunting.

| Hunts won | New feathers | New chick |
| --- | --- | --- |
| 1 | Cow Print | Nugget |
| 2 | Watermelon | |
| 3 | Bumblehen | Pickle |
| 5 | Kiwi | Bubbles |
| 7 | Animated Disco | |
| 8 | | Pudding |
| 10 | Galaxy | |
| 12 | | Sir Peep |
| 15 | Lava | |
| 20 | Animated Rainbow | Yolkzilla |

## Training your flock

Select **Flock** and click a portrait to see its ability, next upgrade and cost. **Bring along** activates that chick. **Rest** puts it away. Only one ability works at a time. Each hatch also adds 5% production even while resting, up to 60%. Nugget joins you automatically on your first hunt victory. Later hatches leave your selection alone. Finish ongoing events before switching or training.

![Frosty is ready to evolve](docs/flock.png)

Every 50 taps earns one treat. Each trial win gives one, a hunt gives two and a boss win gives three. Old records count automatically. Spend treats on any hatched chick. Levels 2 through 5 cost 1, 2, 3 and 4 treats. At level 5, use **Evolve** to become a Knight for 6 treats. Levels 6 through 10 cost 5 through 9 treats. Evolve again at level 10 for 12 treats to reach Royal form. Each evolution adds visible gear and three extra levels of ability strength. A full upgrade costs 63 treats. Your flock, training, treats, colors and selections survive prestige.

| Hunts won | Companion | Ability at level 1 | Royal at level 10 |
| --- | --- | --- | --- |
| 1 | Nugget | +5% tap income | +80% |
| 3 | Pickle | +3% producer output | +48% |
| 5 | Bubbles | +0.5s hunt time | +8s |
| 8 | Pudding | +0.2s between streak taps | +3.2s |
| 12 | Sir Peep | +4% boss damage | +64% |
| 20 | Yolkzilla | +10% boss loot | +160% |
| 23 | Cinder | +0.15s Fury duration | +2.4s |
| 26 | Luna | +2s golden rush | +32s |
| 30 | Truffle | +10% hunt prize | +160% |
| 35 | Ticktock | +0.5s trial time | +8s |
| 40 | Frosty | −0.15s Fury cooldown | −2.4s |
| 45 | Clover | −1% producer prices before rounding | −16% |

## Bosses, rewards and prestige

- Select **Fight boss**. Tap the monster or press Space for 20 seconds. Your farm keeps earning eggs. Boss health uses your unmodified streak-free tap damage at the start of battle, plus difficulty from your tier and victories. Upgrading your farm during a fight increases damage without increasing the boss's remaining life. Streaks still increase egg income.
- **Fury** triples hit damage for two seconds. Its six-second cooldown starts immediately, so you can use it up to four times. Each win grants one minute of production (at least 100 eggs) and adds two percentage points to the permanent boss bonus. Timeouts are free to retry. The 12 opponents cycle, and you keep your place through prestige. Trials, golden rushes and boss battles are mutually exclusive.
- Each achievement adds one percentage point to the permanent honor bonus, automatically. Existing saves qualify from recorded statistics. **Stats** tracks egg production, tap records, session time accumulated since this update, boss results and bonuses.
- **Prestige** becomes available at one billion eggs earned during this run, including eggs you spent. The button beside the egg counter opens a review. You can also use **Stats** then **Prestige**. Only **Confirm prestige and reset farm** spends the run. You can go back without losing anything. Wait for active battles, trials and rushes to end before confirming.
- One billion earns one golden feather. Each tenfold milestone adds one more. Each feather adds 25 percentage points to the permanent feather bonus. The trial, boss, honor, tier and feather multipliers multiply together. The egg balance, run earnings, streak, tier and producer levels reset. All permanent bonuses, records, clothes and honors remain. Partial producer goals use the current run.
- For an older save, copy `save.txt` into the new folder while the game is closed. Keep your original folder as a backup. Saves from before prestige was introduced count lifetime eggs toward the first prestige. Keep using the updated executable and catalogs after migrating.

## Spending golden feathers

Open **Skills**. Choose a node, then press the Learn button at the bottom. Each branch starts at the top. The four rows cost 1, 2, 3 and 5 feathers, for 11 per branch and 33 for the full tree. Purchases are permanent and survive subsequent prestiges. Previously earned feathers are available when you upgrade from the Prestige edition. Spending feathers never lowers your lifetime production bonus or achievement progress. Keep your older save backed up and use this version to load new saves.

![Permanent skills](docs/tree.png)

| Cost | Tapping | Farming | Combat |
| --- | --- | --- | --- |
| 1 | Sharp Beak gives 50% more eggs per tap | Rich Feed gives producers 25% more output | Talons gives 25% more hit damage |
| 2 | Patience permits a 2.5s streak gap | Night Shift pays up to 16 hours offline | Quick Fury cuts the cooldown to 5s |
| 3 | Flurry raises the streak cap to 8x | Golden Hour extends future rushes to 60s | Rage extends future Fury uses to 3s |
| 5 | Champion allows 18s for future trials | Bounty doubles producer output | Spoils doubles boss loot |

Combat upgrades do not raise starting boss health. Tapping skills increase egg income. Farming skills also raise the portion of tap power that comes from producers.

## Boss field guide

Watch the cue under the boss. The displayed damage is what the next hit would deal at that instant. Fury can be used repeatedly while the fight lasts.

| Boss | Tactic |
| --- | --- |
| Moss King | Attack at least once every 0.9s to prevent regeneration of 3.5% max HP per second. |
| Night Fang | Save Fury to hit through the final second of each four-second cycle. |
| Cinder Drake | Hot scales halve damage for 1.5s. Attack during the final 1.5s of each five-second cycle for double damage. |
| Iron Warden | The first three hits of each ten deal quarter damage unless Fury is active. |
| Bog Witch | Land ten hits in each of the first three five-second intervals to stop an 8% heal. |
| Frost Wolf | Cooldown recovers at 60% speed. Each tap shaves another 0.1s off it. |
| Shell Mimic | Pause 0.8s to open the shell for four double hits. Closed shells take 60% damage. |
| Thorn Stag | Wait 0.24s between taps, or use Fury to ignore the rapid-hit penalty. |
| Ruby Cyclops | Every sixth hit deals triple damage. Time Fury for the eye. |
| Storm Roc | Attack when grounded for 1.8x damage. Flying halves incoming damage. |
| Void Knight | Below half health, normal attacks deal half damage. Fury deals an extra 1.5x. |
| Dread Rooster | Reduce health to half by the ten-second mark to prevent a 15% heal. Damage doubles for the final five seconds. |

## Build and play

Use Bash, a stable Rust toolchain with Cargo, and a native linker. The build was tested with Rust 1.88. Install Rust from [rustup.rs](https://rustup.rs/) if needed. The first build downloads dependencies pinned by Cargo.lock.

- **Linux** — On Debian or Ubuntu, install the build tools with `sudo apt-get install build-essential pkg-config libasound2-dev`. Use a desktop with X11 or XWayland and OpenGL to play.
- **Windows** — Use Git Bash, Rust and the Visual Studio C++ Build Tools for a native MSVC build.
- **macOS** — Install the Xcode command line tools with `xcode-select --install`. This platform has not been tested.

From the repository root, run

```bash
./build.sh --test --run
```

If your archive tool dropped the executable permission, use `bash build.sh --test --run`. To compile without launching, run `./build.sh`. The script stages a playable folder under `dist/<platform>/`. Copy the whole platform folder to take the game elsewhere. Saves are local to the directory you play from. The `--run` option launches in the repository root so edits to game data take effect on restart.

| Command | Result |
| --- | --- |
| `./build.sh` | Native release with sound |
| `./build.sh --silent` | Native release without the audio dependency |
| `./build.sh --test` | Run native tests, then build |
| `./build.sh --run` | Compile and launch |
| `./build.sh --windows` | Build Windows x64 from a configured cross-compilation host |
| `./build.sh --test --msi` | Run native tests and create the Windows x64 installer from Windows or WSL |

### Windows installer

Run `bash build.sh --msi` from Git Bash on Windows x64 or from WSL with the cross-build tools below. The first build uses Windows PowerShell or PowerShell 7 to download and verify the pinned WiX 5.0.2 SDK and UI extension. The script keeps the playable folder and writes `dist/EggRush-windows-x64.msi`.

Local installers use the version in `Cargo.toml`. To build for a specific tag, run `EGG_RUSH_VERSION=v1.2.3 bash build.sh --msi`. Windows Installer uses the three numeric fields, so a prerelease and its final version share the same installer version. Rebuilding the same version is supported.

For a Windows cross-build from Debian or Ubuntu, install `gcc-mingw-w64-x86-64`, run `rustup target add x86_64-pc-windows-gnu`, then use `./build.sh --windows`. The executable is `dist/x86_64-pc-windows-gnu/egg-rush.exe`.

The Windows x64 game and installer were tested from WSL with Rust 1.88.0. To reproduce that build, run `rustup toolchain install 1.88.0 --profile minimal --target x86_64-pc-windows-gnu` and then `RUSTUP_TOOLCHAIN=1.88.0 bash build.sh --msi`.

## Publishing a GitHub Release

Push the workflow commit to GitHub first. Make sure Actions is enabled, the repository allows the workflow to request contents write access, and your push credentials can update workflows. The workflow uses the built-in GitHub token. No personal token needs to be stored as a secret.

From the commit you want to ship, choose a **new** version. For example, with your GitHub remote named `origin` and your branch named `main`, run

```bash
git push origin main
git tag -a v1.0.0 -m "Egg Rush 1.0.0"
git push origin v1.0.0
```

The tag is the release version. If you also want Cargo package metadata to match, update Cargo.toml and Cargo.lock before tagging.

- Tags like `v1.0.0` publish a regular release. A suffix such as `v1.1.0-beta.1` marks the release as a prerelease. Branch pushes do not publish.
- The **Release Egg Rush** workflow runs tests and compiles with sound on Windows x64 and Linux x64. Both builds must succeed before the publishing job starts.
- The Windows job extracts the MSI and checks the game files against the release build. The release includes `EggRush-windows-x64.msi`, `EggRush-windows-x64.zip`, `EggRush-linux-x64.tar.gz` and `SHA256SUMS.txt`. On Linux, keep the executable permission and use X11 or XWayland with OpenGL and ALSA.
- Follow the run in Actions. If a build fails, fix the problem and tag the corrected commit with a new version. The workflow does not overwrite existing releases.

## Development checks

```bash
cargo fmt --check
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo test --locked --release --features sound
```

The renderer tests write sample screens to `target/`. The Git repository excludes builds, saves and temporary files. Font licenses are included in `fonts/`.

## First five minutes

Tap the hen or press Space. Buy a Clicker for 10 eggs. Every 10 taps without a gap over 1.3 seconds adds a multiplier step up to 5x. Each producer doubles its own output every 10 levels. Tap power includes 5% of automatic output. Use Max to buy as many of one type as you can afford.

Start Knight's trial, then tap 20 times in 12 seconds. Losing costs nothing. Winning triples earnings for 30 seconds and adds 10 percentage points to the permanent trial bonus. Each victory adds one tap to the next goal up to 40. Trials and temporary boosts end on exit.

Bank one billion eggs and click Upgrade realm twice. The next realm costs ten times more and doubles both kinds of production again. Producers, garments and unspent eggs carry over. The 24 lands repeat with changing colors after T23. Honors tracks 320 achievements. Combine the Farm, Style, Taps, Trials and Lands categories with any progress filter. Closest shows unfinished goals ordered by percentage completed. Earned shows completed goals.

The game writes save.txt here. Copy it while the game is closed to back up progress. Offline production is limited to eight hours, or sixteen hours with Night Shift. This is a new game with a separate save from the browser edition.

## Wardrobe and matching sets

Open **Wardrobe** below **Flock** to see everything you own. The full collection of 160 built-in pieces fits on one screen. You can also filter by slot. A green check marks what you're wearing. Click an owned item to wear or remove it for free, even after prestige. **Back** or **Esc** returns to the previous screen.

![The Wardrobe shows three owned Picnic pieces, the missing tunic and the complete outfit beside the current hen](docs/wardrobe.png)

Hover over a piece to highlight its matches and preview the outfit beside your hen. The list shows what you own, what you're wearing and the price or unlock tier of missing pieces. In the **Clothes** shop, hover to try a piece with your current outfit before buying it.

Wearing clothes is purely cosmetic. Collecting pieces can earn **Honors** even if you never wear them. Each earned honor permanently adds one percentage point to the production bonus. The details panel shows your progress toward relevant set and realm honors. Some matching looks have no dedicated set honor.

## Make your own clothes

Start with the [clothing kit](clothing-kit/README.md). It includes four blank templates, a working Star Wizard hat and a numbered pixel guide. Drag a .pix file onto egg-rush.exe or run `./egg-rush clothing-kit/25-hat-StarWizard-t0.pix` on Linux. Press R to reload after editing. The fitting room never opens your save.

![Pixel placement guide](clothing-kit/guide.png)

No rebuild needed. Close the game, duplicate a .pix file inside clothes and open it with a plain text editor. For example, copy 2m-hat-BlueCap-t0.pix to 35k-hat-ForestCap-t1.pix. Change the first word inside from cap to forestcap and replace 2956ba and 499fff with 236542 and 55bf74. Restart to see Forest Cap for 35,000 eggs from tier 1.

- The filename is cost-slot-PascalCaseName-tN.pix. Use plain numbers or lowercase k, m, b, t, qa, qi, sx, sp, oc, no, dc (thousand through decillion). Slots in drawing order are body, neck, eyes and hat. Keep names short and use no extra hyphens.
- First line holds a unique permanent ID and the top left x and y on the 48 by 44 hen sprite. The origin is top left. Keep the ID unchanged when renaming or repricing an existing garment to preserve ownership.
- Second line contains up to 16 space-separated RGB hex colors without #. Remaining lines form the pixel grid. A dot is transparent. Digits 0 through 9 and letters A through F select colors in order, starting at zero. Shop thumbnails automatically center and scale to fit.
- The shop discovers items on launch and sorts them by tier then price. One item per slot can be worn. Buying automatically equips it. Select it again to remove. Cosmetics do not change production.

## Change progression

Edit producers.txt in name|starting cost|eggs per second format. Append new rows at the end. The shop sorts by base cost automatically. Saves track producers by row so keep the order stable. Use positive numbers. The price grows by 15% with each purchase.

Each row in backgrounds/realms.txt defines a tier starting at zero. Fields are name|sky|horizon|mountain|grass|roof|stone with six-digit RGB colors. Keep 24 rows for the included layouts. Change the scene geometry in src/art.rs. The art is drawn from pixels and shapes in Rust.

## Code map

- src/preview.rs runs the standalone fitting room.
- src/main.rs opens the window, handles audio and saves, and contains tests.
- src/honors.rs reads achievement goals from honors.txt.
- src/flock.rs defines training costs, evolution stages and ability strengths.
- src/coop.rs defines feather patterns, chicks and egg hunts.
- src/adventures.rs handles expeditions, rewards and saved trip progress.
- src/ui/adventures.rs draws the route selection and handles sending, recalling and collecting.
- src/art/farm.rs draws producer activity and src/art/trail.rs draws the route landscapes and chests.
- src/art/personality.rs draws the twelve tricks. src/ui/reactions.rs handles previews, expressions and celebrations.
- installer/ contains the WiX package, installer artwork generator and PowerShell build script.
- src/skills.rs defines permanent upgrades and feather costs.
- src/abilities.rs defines boss mechanics and timing cues.
- src/progression.rs implements combat, achievement rewards and prestige.
- src/game.rs manages data files, purchases, trials, progression and saves.
- src/art.rs draws the chicken, clothing layers and scenery.
- src/ui.rs controls layout, input and shop paging.
- fonts contains Eczar and DM Sans with their licenses.

After changing Rust code, rerun `./build.sh`. For changes to the data files, restart the game in the repository or restage the files by rebuilding.

## Moving a previous save

Use a writable directory. With both games closed, copy save.txt from your older Rust game into the new folder beside producers.txt. Keep your original folder as a backup. Levels follow the same row numbers even when producer names change. Keep the new honors.txt, producers.txt and backgrounds files. Saved statistics unlock matching honors automatically. Older releases did not record the longest streak, so that record starts at zero. Copy custom .pix items separately with unique IDs.

This release contains 30 producers on five pages, 24 named realms (T0 to T23) and 160 garments on 27 pages. Use the Clothes filters for Outfits, Neck, Eyes or Hats. Select All to browse the full collection. Each of the six newest realms unlocks a coordinated four-piece set. Select an owned piece to equip it or select it again to remove it. Prices in the Farm and Clothes tabs are in eggs.

The wardrobe tests allow additional items. Update the producer expectations in src/main.rs when expanding the producer list. The game discovers new content independently of the tests.

## Achievement expansion

Twelve new goals track boss wins, resets and feathers with the codes `boss`, `resets` and `feathers`. The first 150 goals are unchanged. The next 150 track clothing sets, tier collections, slot totals, producer mastery, paired buildings, tap streaks and trials. Your saved statistics count immediately. Clothing goals check ownership, so you can switch outfits freely. For paired goals, the progress bar shows the lower of the two producer levels.

Keep the new executable and honors.txt together. Earlier builds cannot evaluate the new goal types. To update a previous installation, copy only your save.txt and any personal clothing files into the new game folder.

## Editing achievement goals

Close the game and edit honors.txt. Each line contains title|stat|target|label. Use a short title, a positive number and a short label. For instance, Shell sprinter|best|150|Best tap streak adds a 150-tap streak goal. Use taps, eggs, best, wins, tier, clothes, count (total producer levels), types (distinct producers owned), or p0 through p29 (producer row in producers.txt, counting from zero). Earned honors are saved by title. Keep titles unique and stable when adjusting targets. Restart to load edits.

## Save recovery and diagnostics

When a valid save loads, the game copies it to save.bak before starting play. To recover, close the game, move the damaged save.txt aside and copy save.bak to save.txt. Keep a separate backup before editing content. If the producer file is shorter than the saved list, restore the missing rows in their original order. The game refuses to discard existing levels. The save format still uses row positions, so reordering or replacing rows can reassign levels.

Run the optional local software rendering benchmark with `cargo test --release --locked --features sound bench_frames -- --ignored --nocapture`. It times the game tick and software drawing after warming up each tab. Display, GPU upload and audio are excluded.

### Additional achievement rules

Use these codes in the second field of honors.txt. The third field is the target.

| Code | What counts | Example target |
| --- | --- | --- |
| `hunts` | Egg hunts won across all runs | 5 wins |
| `set:picnic` | Owned clothing IDs beginning with picnic | 4 pieces |
| `realm:3` | Owned garments unlocked at T3 | 7 pieces |
| `slot:hat` | Owned items in the hat slot (also body, neck, eyes) | 3 hats |
| `pair:1,10` | Lower level of Chicken Farm and Feed Mill | 20 each |
| `level:10` | Number of distinct producer types at level 10 or higher | 3 types |


## Performance notes

The software renderer clips rectangles once and fills runs of equal color. Production totals share the same multiplier across owned producers. Clothing bounds are computed when the catalog loads. The optional benchmark above measures game updates and software rendering on a warmed cache. It excludes the display, texture upload and audio.

| Tab | Royal Flock | This build |
| --- | ---: | ---: |
| Farm | 0.915 ms | 0.667 ms |
| Clothes | 0.873 ms | 0.653 ms |
| Honors | 0.968 ms | 0.706 ms |

These are local medians of five release runs of 200 frames per tab. Timings vary with hardware and system load.
