# FlyLikeV

A native Linux **PengVIn** mod (ABI v1.2+) for **GTA VI** that disables PengVIn's hardcoded Numpad right-stick camera movement and replaces it with classic **GTA V PC aircraft controls**.

## Controls

### Everywhere (on foot, in vehicles, in aircraft)
- **Numpad 8 / 5 / 4 / 6 / 2**: No longer moves the camera (PengVIn's built-in right-stick mapping is intercepted before RICO sees it).

### Piloting Planes & Helicopters (Driver Seat)
| Key | Action | GTA V Equivalent |
|---|---|---|
| **W** | Throttle Up / Ascend | Default GTA V |
| **S** | Throttle Down / Descend | Default GTA V |
| **A** | Yaw Left (Rudder / Tail Rotor in air & helis; ground/water steering on plane runways) | Default GTA V |
| **D** | Yaw Right (Rudder / Tail Rotor in air & helis; ground/water steering on plane runways) | Default GTA V |
| **Numpad 8** | Pitch Forward / Nose Down | Default GTA V |
| **Numpad 5** | Pitch Back / Nose Up | Default GTA V |
| **Numpad 4** | Roll Left (Bank Left) | Default GTA V |
| **Numpad 6** | Roll Right (Bank Right) | Default GTA V |

- **On foot, in cars/boats/bikes, as an aircraft passenger, in cutscenes, or in Pause/Map menus**: `W`/`A`/`S`/`D` stay 100% untouched.
- **No stuck keys**: Leaving an aircraft, opening the Pause Menu, Alt-Tabbing, or opening another mod's menu releases all synthetic flight inputs immediately.

## Live Settings (`Pause → Settings → PengVIn → Mods → FlyLikeV`)

- **Enable FlyLikeV** *(default: On)* — Master switch (also bindable via the **Toggle FlyLikeV** hotkey).
- **Disable Numpad camera** *(default: On)* — Blocks PengVIn's Numpad 8/5/4/6/2 camera movement.
- **Allow Numpad in menus** *(default: Off)* — Lets Numpad 8/5/4/6/2 act as right stick while a pause menu is open.
- **Numpad pitch & roll** *(default: On)* — Maps Numpad 8/5 (pitch) and Numpad 4/6 (roll) in aircraft.
- **A/D rudder yaw in aircraft** *(default: On)* — Remaps `A`/`D` from roll to rudder/tail-rotor yaw while flying.
- **Steer planes on ground with A/D** *(default: On)* — Keeps `A`/`D` as nosewheel/water steering while a plane is on the runway or water, and automatically switches `A`/`D` to rudder yaw once airborne (helicopters always use `A`/`D` for tail-rotor yaw).
- **Invert pitch (Num8 up / Num5 down)** *(default: Off)* — Flips pitch direction if you prefer Numpad 8 = nose up.
- **Numpad 2 also pitches up** *(default: Off)* — Optionally binds Numpad 2 to pitch back / nose up alongside Numpad 5.
- **Toast on aircraft entry** *(default: Off)* — Shows a brief control reminder toast when entering an aircraft.

## Requirements

- PengVIn with **RICO keyboard & mouse** enabled (default in `pengvin run`) and standard RICO aircraft bindings (`Shift`/`Ctrl` pitch, `Z`/`C` yaw, `A`/`D` roll).
- Linux x86-64 with Rust (`cargo`) to build from source.

## Build & Install

### Option 1: Package Script (recommended)
```sh
./scripts/package.sh
```
This builds `target/release/libfly_like_v.so` and assembles a ready-to-install mod folder at `dist/fly-like-v/`.

Copy `dist/fly-like-v/` into your PengVIn mods folder (configured in **PengVIn Launcher → Mods** or `[title] mods = "..."` in `~/.config/PengVIn/config.toml`), then enable **FlyLikeV** in the Launcher's **Mods** tab.

### Option 2: Manual Cargo Build
```sh
cargo build --release
mkdir -p /path/to/pengvin-mods/fly-like-v
cp mod.toml icon.svg README.md target/release/libfly_like_v.so /path/to/pengvin-mods/fly-like-v/
```

### Option 3: PengVIn Launcher Sources
Because `pengvin-mod` (MIT) is vendored inside `vendor/pengvin-mod/`, this repository is completely self-contained and can also be added directly via **PengVIn Launcher → Mods → Sources**.

## License

- FlyLikeV: **MIT** (see [LICENSE](LICENSE))
- Vendored `vendor/pengvin-mod`: **MIT** (see [vendor/pengvin-mod/LICENSE](vendor/pengvin-mod/LICENSE))
