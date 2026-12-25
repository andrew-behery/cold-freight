# Cold Freight

**An offline, single-player extraction shooter for Windows and Linux.** Pick a loadout, enter one of 13 districts and find a working exit before the gates seal. Make it out and the loot is yours. Die and you lose what you carried.

| Download | Runs on | Start playing |
| --- | --- | --- |
| **[Windows ZIP](https://github.com/andrew-behery/cold-freight/releases/latest/download/Cold-Freight-Windows-x64.zip)** | Windows 10 or 11, Intel or AMD x64 | Choose **Extract All**, then double-click **Cold Freight.exe**. |
| **[Offline browser game](https://github.com/andrew-behery/cold-freight/releases/latest/download/Cold-Freight.html)** | Desktop Edge or Chrome | Save **Cold-Freight.html**, then open the downloaded file in your browser. |
| **[Linux installer](https://github.com/andrew-behery/cold-freight/releases/latest/download/Cold-Freight.run)** | Linux x86_64, glibc 2.35+, Wayland or X11 | Run `bash ~/Downloads/Cold-Freight.run`, then open **Cold Freight** from the app launcher. |

[Release notes](https://github.com/andrew-behery/cold-freight/releases/latest) · [SHA-256 checksums](https://github.com/andrew-behery/cold-freight/releases/latest/download/SHA256SUMS) · [First raid](#first-raid) · [Controls](#controls)

All three downloads include the game's art, sound, fonts and rendering libraries. Once downloaded, you can play offline with a mouse and keyboard. No GitHub account is needed.

![Cold Freight title screen with a winter operator overlooking the Switchyard](docs/images/menu.webp)

## Install and update

**Windows** — Save the ZIP, right-click it and select **Extract All**. Launch **Cold Freight.exe** from the extracted folder. The ZIP also includes `Play.txt` with the controls. To update, close the game and extract the new ZIP to a fresh folder. To uninstall, delete the extracted folder. Your saves live outside it.

The Windows game is unsigned. Keep Windows Security enabled. If it blocks the EXE, use the browser edition. Download from this repository's Releases page. To check your copy, open PowerShell in the download folder and compare the result of `Get-FileHash .\Cold-Freight-Windows-x64.zip -Algorithm SHA256` with the Windows line in `SHA256SUMS`.

**If the window never opens** — If you have 1.2.0, download the current version and extract it into a new folder. Version 1.2.0 could close before showing a window. You can keep your saved profiles.

If a new launch stops during startup, open the game again. It tries software graphics with audio off after an interrupted startup. You can also hold **Shift** while opening the game or launch it with `--safe`. Press **M** on the main menu to retry sound. A complete launch returns the next start to normal.

For a problem report, paste `%LOCALAPPDATA%\Cold Freight` into File Explorer. Check the dates on `startup.log` and `startup-previous.log`. These local files record which steps ran, including the first displayed frame. A failure before the game starts can leave no new log. In that case, check Event Viewer for the exception code and fault offset under **Windows Logs → Application**. Leave out personal paths and any save data.

**Browser** — This is the same single-player game in one HTML file. Open the saved file in a regular desktop browser window. If asked which app to use, choose Edge or Chrome. Click the game to focus it. Pick a callsign, press **Enter**, then press **Space** to deploy. Use **Esc → Save and quit** before you close the tab.

Browser profiles are separate from the desktop saves. Keep the same browser, browser profile and file location to resume. Private browsing, clearing browser data, moving the file or opening another copy can make earlier saves unavailable. To update, close the game and replace the HTML file at the same path. Play in one tab at a time.

**Linux** — Download `Cold-Freight.run` and run the following command as your normal desktop user. Adjust the path if you saved it elsewhere.

```bash
bash ~/Downloads/Cold-Freight.run
```

The installer checks its payload, adds the launcher entry and installs the game at `~/.local/bin/cold-freight`. It needs Bash, standard GNU utilities, tar, gzip, glibc 2.35 or newer and `libgcc_s.so.1`. It does not call a package manager or require sudo. The release targets desktop distributions such as Ubuntu 22.04+, Debian 12+, Fedora and Arch Linux.

- To check the download, save `SHA256SUMS` beside the installer and run `sha256sum -c --ignore-missing SHA256SUMS` in that folder.
- To update, close the game and run the latest installer again.
- To uninstall, run `bash ~/Downloads/Cold-Freight.run --uninstall`. Your saves stay on disk.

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

To back up your desktop operators, close the game and copy the entire save folder for your account. The browser edition stores its operators in the browser's local storage for the downloaded file.

| System | Save folder |
| --- | --- |
| Windows | Paste `%LOCALAPPDATA%\Cold Freight` into the File Explorer address bar. |
| Linux | `~/.local/share/cold-freight/` or `$XDG_DATA_HOME/cold-freight/` if configured |

Older single-career saves appear automatically as **Operator 01** and stay in `career.json`. New profiles have individual files under `profiles/`. The `active` file remembers your choice. Deleting a profile permanently removes its gear, progress and saved raid.

![Two separate operators, one with a raid on hold](docs/images/profiles.webp)

## First raid

On first launch, type a callsign and press **Enter** to create your operator. Press **Space** to deploy with your current kit. The first raid starts at the Signal box in Switchyard. Search the transit bag at your feet with **E**, press **T** to take its contents and **Tab** to close your pack. Looting leaves you vulnerable.

Hold **G** to review the two active gate names and your optional contract. There is no map or HUD route. Look for signs around the perimeter and the green light at an open gate. Stay inside for five continuous seconds before the timer expires. Leaving the area resets that countdown.

Death, timeout and confirmed forfeiture destroy the entire carried inventory, including fitted parts and anything you picked up. All locker contents, credits and trader standing survive. Quitting preserves the current raid. The game saves at deployment, at inventory changes, every 1.5 seconds in a raid and on exit.

![Two operators cross paths between the rail cars at Switchyard](docs/images/yard.webp)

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

![The player and five patrol roles from eight directions](docs/images/roster.webp)

Fallen operators retain the kit they wore when shot. A small marker below them indicates remaining loot. Bodies from old games use the recorded role and any equipment still in the inventory.

## Build and verify

### Local Linux build

The simulation and UI use Rust. A C++20 layer handles SDL3, Cairo and the character renderer. For a local development build, install a current stable Rust toolchain, a C++20 compiler, pkg-config, `cwebp` and development headers for SDL3, Cairo with FreeType, and libwebp. If using mise, run these commands in a shell with `rust@stable` active.

```sh
cargo fetch --locked
cargo test --release --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
./install
~/.local/bin/cold-freight --verify
```

### Build the release downloads

Use an x86_64 Linux host with rootless Podman, Rust via rustup, Cargo, curl, Bash and standard GNU utilities. Run these commands from the checkout.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rust-docs --target x86_64-pc-windows-gnu
tools/package
```

The builder checks the [source archive hashes](tools/portable/sources) and vendors the locked Rust dependencies. It compiles offline in separate containers. [Ubuntu 22.04](tools/portable/Containerfile) supplies the Linux glibc baseline. [Debian 13](tools/portable/Windows.Containerfile) supplies MinGW-w64 12, GCC 14 and Binutils 2.44 for Windows. The desktop build pins Rust 1.100.1 to avoid the early thread-local access that crashed 1.2.0 on Windows. Packaging checks the shipped executable, verifies imported libraries and exercises the Linux installer in an isolated home.

The default build produces `dist/Cold-Freight-Windows-x64.zip`, `dist/Cold-Freight.run` and `dist/SHA256SUMS`. For a release that also includes `Cold-Freight.html`, use the following commands after installing the desktop toolchain above. The browser build uses the active Rust compiler (tested with 1.101.0) and a [pinned Emscripten container](tools/browser/Containerfile).

```sh
rustup target add wasm32-unknown-emscripten
rustup component add rust-docs
tools/package --with-browser
```

Test an existing download with `tools/test-installer path/to/Cold-Freight.run` on Linux with desktop-file-utils installed. On Windows, open PowerShell in the extracted game folder and run the following check. Exit code zero means success.

```powershell
$test = Start-Process -FilePath '.\Cold Freight.exe' -ArgumentList '--verify' -Wait -PassThru -RedirectStandardOutput 'verification.txt' -RedirectStandardError 'renderer.txt'
$test.ExitCode
```

### Gameplay checks

Verification runs an isolated career under SDL's dummy video driver. Set `FREIGHT_1080=1` for 1920×1080 captures. The default verification size is 1440×810. Set `FREIGHT_GPU=1` to benchmark a hidden accelerated window on the current desktop. Set `FREIGHT_SHOTS` to a dedicated existing scratch directory for test captures and the isolated save. The benchmark disables vertical sync and waits for a pixel readback on each measured frame. Its timings measure rendering throughput. Actual display refresh and input latency depend on your system.

The game uses a fixed 120 Hz simulation and an independent render loop. Frame pacing follows the display with a cap of 186 FPS in play and 60 FPS in menus. The level builder reconstructs static cover from the saved seed and layout version. Set `FREIGHT_COMPARE=1` with `--verify` to benchmark both a wounded run in the new district and the original Breakpoint layout. The renderer culls offscreen objects and caches rasterized art by district style. AI uses line-of-sight checks and a reusable grid search for movement around cover.

## Art and rendering

The original PNG masters live in `art/source`. The built-in ImageGen prompts are archived in [art/PROMPTS.md](art/PROMPTS.md). Clean Cargo builds encode those same masters to WebP locally with `cwebp` and embed the results via `src/assets.rs`. Edit the masters or source code, then run `./install`. No image service or project assets are needed at runtime.

- `src/assets.hpp` loads sheets, extracts studio-matte icons and composes typography, station plates and the title mark.
- `src/stencil.hpp` contains the original vector lettering for the logo, headings and controls. Small text falls back to the bundled fonts.
- `src/controls.rs` pairs actions with icons, keycaps and interaction states. `src/controls.hpp` draws the cached iron faceplates. The same controls appear in the shelter, profile screens and field pack.
- `src/ironworks.hpp` maps the transparent props in `ironworks.png` and the four materials in `masonry.png` onto existing cover, lamps and ground. The fires and cinders in `src/render.rs` follow the raid clock. They do not affect damage or visibility.
- `src/crew_kit.hpp` builds the headgear and rigs for the player and the five patrol roles. Each pose uses its own depth buffer for contact shadows and rim lighting. The same equipment is drawn on a fallen operator.
- `src/armory.hpp` draws ten profiles and the attachment combinations from the game's existing part mask.
- `src/district.hpp` composes the floor, walls, fixtures and rolling stock with the original projection and collision dimensions. Detail changes use a renderer-local seed.
- `src/layouts.rs` places functional cover. `src/landmarks.hpp` paints the corresponding structures, waterways, district edges and wound effects. Animation uses the raid clock and never draws from the simulation's random number generator.
- `audio/heart.pcm` is a trimmed, equalized double beat from an original Sound recording, stored as mono 24 kHz signed 16-bit little-endian PCM. The game schedules each pair from the same timer that drives the red edge and HUD pulse.
- `src/actor.hpp` projects an articulated rig into depth-tested sprites with two worker threads on machines with four or more hardware threads. Only CPU rasterization runs on the workers. The main thread owns SDL textures and applies the visibility and placement decisions from `src/render.rs`. The operator samples the current pose every frame. Enemy pose updates are staggered at 40 Hz with immediate refresh for large turns, firing and equipment changes. Screen positions update every frame.
- `FREIGHT_SHOTS` captures all 13 district centers, an equipment catalog, the operator and five enemy types from eight directions, actual movement, injury, aiming and reload frames, plus the shelter and raid flow. It also writes a temporary test profile, so keep the capture folder separate from the career directory.

### Licenses and credits

Open Sans SemiBold and Open Sans Condensed ExtraBold are distributed unmodified under the [SIL Open Font License 1.1](art/fonts/OpenSans-OFL.txt), copyright 2020 The Open Sans Project Authors. Liberation Mono Regular is distributed unmodified under the [SIL Open Font License 1.1](art/fonts/LiberationMono-LICENSE.txt), copyright 2010 Google Corporation and 2012 Red Hat, Inc.

See the [third-party notices](THIRD-PARTY.txt) for rendering libraries and source availability. Windows keeps license texts in the extracted `licenses` folder. Linux installs them under `$XDG_DATA_HOME/licenses/cold-freight`, defaulting to `~/.local/share/licenses/cold-freight`. In the browser edition, choose **Software licenses** after quitting the game. Artwork and audio were created for Cold Freight.
