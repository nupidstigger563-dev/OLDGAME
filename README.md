# OLDGAME â€” open-world survival sandbox

OLDGAME is a complete, single-binary open-world survival game with a 2019-era
feel: a huge procedural island, gathering, crafting, base building with
upgradeable material tiers, raiding with explosives, wildlife, monuments, loot,
day/night, hunger/thirst and **old-school pattern recoil** that has to be
compensated by hand.

Everything here is source: engine, renderer, game code, UI and the asset
pipeline. There is no engine download and no external runtime.

```
OLDGAME/
  OLDGAME.exe          the game (built from this repo)
  PLAY OLDGAME.bat     launcher (sets up the software OpenGL fallback)
  assets/              packed game data (items, icons, map, sfx)
  mesa/                portable software OpenGL for machines without GPU drivers
```

## Downloading without building (Windows)

- **Release .zip:** open the Releases page and grab `OLDGAME-win64.zip`.
- **Source .zip from GitHub:** Code -> Download ZIP.
- **CI-built .zip:** Actions -> `build` -> latest green run -> `OLDGAME-win64` artifact. (The artifact needs a GitHub login; the Release .zip does not.)

### Windows blocked it / SmartScreen

Downloaded files get a "Mark of the Web". The launcher clears it for you, but if Windows still blocks:

```powershell
Get-ChildItem -Recurse -File | Unblock-File
```

or right-click the zip -> Properties -> **Unblock** before extracting.

### Local build is blocked

1. Use `BUILD OLDGAME.bat` (it sets the cargo path and unblocks files).
2. If policy still blocks compiling, use the GitHub Actions build above.
3. Cargo output is `target\release\OLDGAME.exe`; run it from the repo root so `assets\` resolves.

## Build

Requirements: Rust (stable, `x86_64-pc-windows-gnu` or `msvc` toolchain).

```bat
cargo build --release
```

The executable is `target\release\OLDGAME.exe`. Run it from the repository root
or from a folder with `assets/` next to it.

Regenerating the data pack (optional, needs the 2019 client files on the
desktop and Python 3 with Pillow):

```bat
python tools\pack_assets.py
python tools\make_sfx.py
python tools\gen_models.py
```

## Controls

| Key | Action |
| --- | --- |
| W A S D | move |
| mouse | look |
| left click | attack / use / place / fire |
| right click | aim down sights / quick reload / switch build piece |
| space / shift / ctrl | jump / sprint / crouch |
| E | interact (loot, light, sleep, authorize, open doors) |
| R | reload |
| 1-6 / wheel | hotbar |
| Tab or Q | crafting |
| I | inventory |
| M | map |
| F1 | full controls |
| Esc | pause menu |
| F2 / F4 | save |
| F3 | load |

## Gameplay notes

- Harvest trees, rocks, hemp and berry bushes. Ore nodes need a pickaxe.
- Craft a Building Plan and a Hammer. Place twig pieces, then hit them with the
  hammer to upgrade wood -> stone -> sheet metal -> armored (each hit costs the
  listed materials).
- Doorways take any door item. Press E to open/close them.
- Campfires and furnaces burn wood; smelted output collects in their OUTPUT
  slots. Sleeping bags and tool cupboards set your respawn point.
- Blueprints: workbench recipes start locked. Craft a Workbench, bring the
  listed materials and press **Unlock Blueprint** (the recipe stays locked until
  you do this).
- Bullets, arrows and explosives all damage structures. The material tier
  matters. Rockets and satchels are the efficient way through metal.
- Wildlife reacts: boars, deer and chickens flee, wolves and bears hunt you.
- You drop a backpack on death - go and get it back.

The game saves automatically to `savegame.txt` every 45 seconds and when you
quit. `CONTINUE` on the menu loads it.

## Project layout

| Path | Contents |
| --- | --- |
| `src/main.rs` | app state, window wiring, main loop |
| `src/platform.rs` | Win32 window/input and the tiny software sound mixer |
| `src/gl.rs` | OpenGL 3.3 renderer, texture arrays, meshes, font |
| `src/render.rs` | terrain, sky/water, world pass, first-person view model |
| `src/game.rs` | movement, combat, gathering, building, AI, saving, recoil |
| `src/ui.rs` | menu, HUD, inventory, crafting, loot, map |
| `src/world.rs` | procedural island, nodes, entities, projectiles |
| `src/data.rs`, `src/inv.rs` | item database and player inventory/model |
| `src/models.rs` | procedural low-poly props, weapons, animals |
| `tools/` | asset/data/model generators |

## Data

The packed assets under `assets/` are generated from the 2019 client files
installed by the OLDGAME launcher (item definitions, 128px item icons, key
layout) plus CC0 ground photographs turned into seamless textures. The code is
original and MIT licensed.

MIT license â€” see `LICENSE`.

