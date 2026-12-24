# Cold Freight

**A single-player isometric extraction shooter for Linux.** Choose your kit, raid one of 13 districts and find a working exit before the gates seal. Die and you lose everything you carried. Runs natively and offline with mouse and keyboard.

[Download the Omarchy installer](https://github.com/andrew-behery/cold-freight/releases/latest/download/Cold-Freight.run) · [Release notes and checksums](https://github.com/andrew-behery/cold-freight/releases/latest)

## Play on Omarchy or Arch Linux

For a current **x86_64** machine, download **Cold-Freight.run** above. Open a terminal and run this command if you saved the file in Downloads.

```bash
bash ~/Downloads/Cold-Freight.run
```

Or download and install directly from a terminal with one command.

```bash
curl -fLO https://github.com/andrew-behery/cold-freight/releases/latest/download/Cold-Freight.run && bash Cold-Freight.run
```

Open the app launcher, search for **Cold Freight** and press Enter. You can also run `~/.local/bin/cold-freight`. Type a callsign on first launch and press Enter to create your operator.

- **No compilation or GitHub account required.** Run the installer as your normal desktop user. It verifies the bundled archive and adds a launcher entry. If a runtime library is missing, it offers to install the missing packages via Omarchy or pacman.
- **Update** by closing the game and running the latest installer again. It leaves your profiles alone.
- **Uninstall** with `bash ~/Downloads/Cold-Freight.run --uninstall`, adjusting the path if needed. Your saves stay on disk.
- To check the download, place both release files in the same folder and run `sha256sum -c Cold-Freight.run.sha256` there. If the game fails to open, update your system and run `~/.local/bin/cold-freight --verify` in a terminal for diagnostics.

![The Cold Freight shelter menu](docs/images/menu.webp)

## Profiles and saves

Press **P** on the title screen or click **Profiles** just above Deploy. In a raid, press **Esc** and choose **Save and switch profile**. Switching freezes your current raid. The next time you load that operator, choose **Resume raid**.

Each operator has a separate locker, loadout, credits, trader standing, audio settings and active raid. The game remembers your last selection. Use letters A–Z, numbers, spaces, underscores and dashes in callsigns, up to 16 characters.

| On the Profiles screen | Action |
|---|---|
| N | Create a new profile |
| Arrows or mouse wheel | Select an operator |
| Enter | Load the selected operator or save a name |
| F2 | Rename a profile |
| Delete | Open the confirmation screen. Only clicking **Delete permanently** erases the selected save |
| Esc | Cancel or go back |

Saves are local to your Linux account. With the game closed, back up the entire `~/.local/share/cold-freight/` directory, or `$XDG_DATA_HOME/cold-freight/` if configured. Older single-career saves appear automatically as **Operator 01** and stay in `career.json`. New profiles have individual files under `profiles/`. The `active` file remembers your choice. Deleting a profile permanently removes its gear, progress and saved raid.

![Two separate operators, one with a raid on hold](docs/images/profiles.webp)

## First raid

Open **Cold Freight** from the application launcher. Press **Space** to deploy with your current kit. The first raid starts at the Signal box in Switchyard. Search the transit bag at your feet with **E**, press **T** to take its contents and **Tab** to close your pack. Looting leaves you vulnerable.

Hold **G** to review the two active gate names and your optional contract. There is no map or HUD route. Look for signs around the perimeter and the green light at an open gate. Stay inside for five continuous seconds before the timer expires. Leaving the area resets that countdown.

Death, timeout and confirmed forfeiture destroy the entire carried inventory, including fitted parts and anything you picked up. All locker contents, credits and trader standing survive. Quitting preserves the current raid. The game saves at deployment, at inventory changes, every 1.5 seconds in a raid and on exit.

## Controls

| Input | Action |
|---|---|
| WASD or arrows | Move relative to the screen |
| Shift / C | Sprint / creep while held |
| Mouse / left click | Aim / fire |
| Right click or F | Hold to steady your aim and see farther |
| R / V / B | Reload or clear a jam / change ammunition / toggle automatic fire |
| 1 / 2 / 3 | First gun / second gun / throw a timed grenade toward the cursor |
| 4 / 5 / 6 | Heal / stop bleeding / splint a fracture |
| E / Tab / T | Search / open or close pack / take all from an open container |
| X | Cancel a timed action or close the pack |
| G | Hold for the active gates and contract |
| M / - / + | Mute or unmute / lower or raise game volume. M retries an offline audio device. |
| Mouse wheel | Scroll the inventory or district list under the pointer |
| Esc / P | Pause or resume |
| ? / F11 | Field manual from the menu or pause screen / fullscreen |
| Q | Quit from the main menu or pause screen |

The menu opens with a click and wind. In a raid, listen for footsteps, reloads and shots in stereo. Creeping softens your footsteps. Patrols hear running, gunfire and searches even when you mute the game. The game remembers your volume setting. The executable includes all sound effects and ambience. A white arc indicates the approximate direction of nearby footsteps behind cover. A suppressor reduces the distance at which gunfire alerts enemies. Hover over any compatible Gunsmith part to preview the changed weapon and stat differences. Green marks an improvement. Red marks a tradeoff. Lower report, kick, focus and reload values are better. Only clicking a fit or remove button changes the kit.

## Progression

- Win a raid to keep the kit in your loadout. Trade goods and loose parts go into the locker. Use **Sell trade goods** there to convert recovered valuables into credits.
- Extractions earn one point of standing. Finishing a contract adds two and pays credits. Every three points unlock another trader tier, up to five. Twelve contracts cycle indefinitely. You can loot equipment before the trader stocks it.
- Keep one gun and its matching ammunition in reserve. **Equip reserve kit** pulls the first available weapon, matching spare ammunition, armor and medical supplies from your locker when possible. Deploy without a gun for a single-raid loan pistol and basic supplies. Loan items cannot be sold or kept.
- The best intact rig protects you automatically. A frame pack raises carrying capacity from 23 to 36 kg. Extra mass slows movement. Bleeding drains health. Fractures reduce speed or accuracy until splinted.
- The gunsmith fits parts from inventory first and offers compatible unlocked parts for sale. Replaced parts return to the locker. Weapons wear with firing and may jam below 48% condition. Repair worn equipment before deploying.
- Field record shows district clears. Its reset button starts the current operator over and leaves other profiles intact.

![Customizing a weapon at the workbench](docs/images/bench.webp)

## Routes and wounds

![Crossing the casting floor in Red Kilns](docs/images/district-3.webp)

New deployments use district-specific cover. The medical cases, arms cases and bonded safes still follow the district's manifest. You can shoot across water and casting channels, but you have to find a crossing to get past them. A raid saved with the previous build uses the original geometry until it ends.

- Switchyard has parallel sidings and a wide crossover. Pine Hollow has diagonal thickets and stacks of cut timber. Relay Nine opens onto exposed radar cuts.
- Salt Quay has a customs causeway with two long approaches. Floodplain has timber walks. Nine Locks staggers the crossings between its lock gates.
- Red Kilns has firing lanes over casting trenches. Pale Basin has limestone benches and a belt conveyor. Tank Farm uses valve racks to break lines of sight.
- Crown Estate has inward-facing courts around the bus lane. South Arcade alternates shelf directions around checkout counters. White Vault links airlocks and treatment rooms. Breakpoint forces turns through sandbagged emplacements.

![The boardwalk in Floodplain](docs/images/district-5.webp)

A hit flashes red. Bleeding leaves a pulsing red rim, including while you search a pack. The pulse accelerates as health falls. Press **5** with a field dressing to stop blood loss. Restoring health alone leaves the bleed active. The heartbeat follows game volume and mute, and only you hear it.

![A wounded operator extracting in Switchyard](docs/images/wounded.webp)

Fallen operators retain the kit they wore when shot. A small marker below them indicates remaining loot. Bodies from old games use the recorded role and any equipment still in the inventory.

## Build and verify

The game uses Rust for simulation and UI, C++ for SDL3 integration and Cairo for drawing the texture atlas. Only serde and serde_json are direct Cargo dependencies. The Linux binary embeds its maps, art, fonts and audio. The runtime uses system SDL3, Cairo, FreeType, libwebp and GCC runtime libraries.

On Omarchy, install the build tools with `omarchy pkg add base-devel sdl3 cairo freetype2 libwebp desktop-file-utils`. With mise installed, run these commands in the repository. Only the initial Rust toolchain setup and dependency fetch need a connection.

```sh
mise x rust@stable -- cargo fetch --locked
mise x rust@stable -- cargo test --release --locked --offline
mise x rust@stable -- cargo clippy --locked --offline --all-targets -- -D warnings
./install
~/.local/bin/cold-freight --verify
```

Build a self-contained installer with `tools/package`. This writes `dist/Cold-Freight.run` and a SHA-256 file. Run `tools/test-installer` to exercise a clean install, a truncated download, an update, the packaged verifier and uninstall in a disposable home. Generate these preview images with `tools/screenshots`.

Verification runs an isolated career under SDL's dummy video driver. Set `FREIGHT_1080=1` for 1920×1080 captures. The default verification size is 1440×810. Set `FREIGHT_GPU=1` to benchmark a hidden accelerated window on the current desktop. Set `FREIGHT_SHOTS` to a dedicated existing scratch directory for test captures and the isolated save. The benchmark disables vertical sync and waits for a pixel readback on each measured frame. Its timings measure rendering throughput. Actual display refresh and input latency depend on your system.

The game uses a fixed 120 Hz simulation and an independent render loop. Frame pacing follows the display with a cap of 186 FPS in play and 60 FPS in menus. The level builder reconstructs static cover from the saved seed and layout version. Set `FREIGHT_COMPARE=1` with `--verify` to benchmark both a wounded run in the new district and the original Breakpoint layout. The renderer culls offscreen objects and caches rasterized art by district style. AI uses line-of-sight checks and a reusable grid search for movement around cover.

## Art and rendering

The original PNG masters live in `art/source`. The built-in ImageGen prompts are archived in [art/PROMPTS.md](art/PROMPTS.md). Clean Cargo builds encode those same masters to WebP locally with `cwebp` and embed the results via `src/assets.rs`. Edit the masters or source code, then run `./install`. No image service or project assets are needed at runtime.

- `src/assets.hpp` loads sheets, extracts studio-matte icons and composes typography, station plates and the title mark.
- `src/armory.hpp` draws ten profiles and the attachment combinations from the game's existing part mask.
- `src/district.hpp` composes the floor, walls, fixtures and rolling stock with the original projection and collision dimensions. Detail changes use a renderer-local seed.
- `src/layouts.rs` places functional cover. `src/landmarks.hpp` paints the corresponding structures, waterways, district edges and wound effects. Animation uses the raid clock and never draws from the simulation's random number generator.
- `audio/heart.pcm` is a trimmed, equalized double beat from an original Sound recording, stored as mono 24 kHz signed 16-bit little-endian PCM. The game schedules each pair from the same timer that drives the red edge and HUD pulse.
- `src/actor.hpp` projects an articulated rig into depth-tested sprites with two worker threads on machines with four or more hardware threads. Only CPU rasterization runs on the workers. The main thread owns SDL textures and applies the visibility and placement decisions from `src/render.rs`. The operator samples the current pose every frame. Enemy pose updates are staggered at 40 Hz with immediate refresh for large turns, firing and equipment changes. Screen positions update every frame.
- `FREIGHT_SHOTS` captures all 13 district centers, an equipment catalog, the operator and five enemy types from eight directions, actual movement, injury, aiming and reload frames, plus the shelter and raid flow. It also writes a temporary test profile, so keep the capture folder separate from the career directory.

### Font licenses

Open Sans SemiBold and Open Sans Condensed ExtraBold are distributed unmodified under the [SIL Open Font License 1.1](art/fonts/OpenSans-OFL.txt), copyright 2020 The Open Sans Project Authors. Liberation Mono Regular is distributed unmodified under the [SIL Open Font License 1.1](art/fonts/LiberationMono-LICENSE.txt), copyright 2010 Google Corporation and 2012 Red Hat, Inc. The installer copies both notices to `$XDG_DATA_HOME/licenses/cold-freight`, defaulting to `~/.local/share/licenses/cold-freight`. SDL3, Cairo, FreeType and libwebp are dynamically linked system libraries. The bundled font notices and [third-party notices](THIRD-PARTY.txt) accompany the installer. Artwork and audio were created for Cold Freight.
