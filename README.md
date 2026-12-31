<p align="center">
  <img src="logo.png" alt="FlyLikeV — GTA V Flight Controls for PengVIn" width="760" />
</p>

<p align="center">
  <strong>Disable PengVIn's hardcoded Numpad camera look and fly planes &amp; helicopters in GTA VI with classic GTA V PC controls.</strong>
</p>

<p align="center">
  <a href="https://github.com/TronaxYT/FlyLikeV">
    <img src="https://img.shields.io/badge/Version-1.1.0-38bdf8?style=for-the-badge&logo=airplane&logoColor=white" alt="Version 1.1.0" />
  </a>
  <img src="https://img.shields.io/badge/PengVIn_ABI-v1.2+-22d3ee?style=for-the-badge&logo=linux&logoColor=white" alt="PengVIn ABI v1.2+" />
  <img src="https://img.shields.io/badge/GTA_VI-1.0.2.1-ec4899?style=for-the-badge" alt="GTA VI 1.0.2.1" />
  <img src="https://img.shields.io/badge/Platform-Linux_x86__64-0f172a?style=for-the-badge&logo=linux&logoColor=38bdf8" alt="Linux x86_64" />
  <img src="https://img.shields.io/badge/Rust-Edition_2024-f97316?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 2024" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-10b981?style=for-the-badge" alt="MIT License" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/TronaxYT/FlyLikeV/stargazers">
    <img src="https://img.shields.io/github/stars/TronaxYT/FlyLikeV?style=flat-square&color=38bdf8&labelColor=0f172a" alt="GitHub Stars" />
  </a>
  <a href="https://github.com/TronaxYT/FlyLikeV/commits/main">
    <img src="https://img.shields.io/github/last-commit/TronaxYT/FlyLikeV?style=flat-square&color=22d3ee&labelColor=0f172a" alt="Last Commit" />
  </a>
  <a href="https://github.com/TronaxYT/FlyLikeV/issues">
    <img src="https://img.shields.io/github/issues/TronaxYT/FlyLikeV?style=flat-square&color=ec4899&labelColor=0f172a" alt="GitHub Issues" />
  </a>
</p>

---

## Why FlyLikeV?

By default, PengVIn's **RICO** input layer hardcodes <kbd>Num 8</kbd> <kbd>Num 5</kbd> <kbd>Num 4</kbd> <kbd>Num 6</kbd> <kbd>Num 2</kbd> to the right analog stick (camera look) and puts aircraft pitch on <kbd>Shift</kbd>/<kbd>Ctrl</kbd>, roll on <kbd>A</kbd>/<kbd>D</kbd>, and yaw on <kbd>Z</kbd>/<kbd>C</kbd>.

**FlyLikeV** is a lightweight native Linux `.so` mod for PengVIn that:
- **Blocks Numpad camera movement cleanly** at the input layer with zero frame delay — no camera twitching on foot, in cars, or in the air.
- **Restores classic GTA V PC flight controls** automatically whenever you sit in the pilot seat of a plane or helicopter.
- **Handles runway &amp; water taxiing seamlessly** — <kbd>A</kbd> and <kbd>D</kbd> steer planes on the ground/water and switch automatically to rudder yaw once airborne, then immediately back to nosewheel steering on touchdown.
- **Never gets keys stuck** — exiting an aircraft, opening the Pause Menu or Map, entering a cutscene, Alt-Tabbing, or opening another mod menu releases all synthetic flight inputs immediately.
- **Zero HUD overhead** — no overlay compositor pass (`HAS_OVERLAY = false`), self-contained build with zero external crate dependencies.

---

## Controls

### Everywhere (On Foot, Cars, Boats, Bikes, Aircraft)
- <kbd>Num 8</kbd> <kbd>Num 5</kbd> <kbd>Num 4</kbd> <kbd>Num 6</kbd> <kbd>Num 2</kbd> — No longer moves the camera.

### Piloting Planes &amp; Helicopters (Driver Seat)

| Key | Plane (On Ground / Water) | Plane (In Air) | Helicopter (Everywhere) |
| :--- | :--- | :--- | :--- |
| <kbd>W</kbd> | Throttle Up | Throttle Up | Ascend (Collective Up) |
| <kbd>S</kbd> | Brake / Reverse | Throttle Down | Descend (Collective Down) |
| <kbd>A</kbd> | Steer Left (Nosewheel / Water) | **Yaw Left** (Rudder) | **Yaw Left** (Tail Rotor) |
| <kbd>D</kbd> | Steer Right (Nosewheel / Water) | **Yaw Right** (Rudder) | **Yaw Right** (Tail Rotor) |
| <kbd>Num 8</kbd> | Pitch Forward / Nose Down | **Pitch Forward / Nose Down** | **Pitch Forward** (Fly Forward) |
| <kbd>Num 5</kbd> | Pitch Back / Nose Up (Takeoff) | **Pitch Back / Nose Up** | **Pitch Back** (Brake / Reverse) |
| <kbd>Num 4</kbd> | Roll Left | **Roll Left** (Bank Left) | **Roll Left** (Strafe Left) |
| <kbd>Num 6</kbd> | Roll Right | **Roll Right** (Bank Right) | **Roll Right** (Strafe Right) |

> **Note:** On foot, in ground/sea vehicles, as an aircraft passenger, in cutscenes, or inside the Pause Menu / Map, <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> remain 100% untouched.

---

## Live Settings &amp; Hotkey

All options can be changed live in-game under **`Pause → Settings → PengVIn → Mods → FlyLikeV`**:

| Setting | Default | Description |
| :--- | :---: | :--- |
| **Enable FlyLikeV** | `On` | Master switch for the entire mod (also bindable via the **Toggle FlyLikeV** hotkey). |
| **Disable Numpad camera** | `On` | Blocks PengVIn's built-in Numpad 8/5/4/6/2 right-stick camera movement. |
| **Allow Numpad in menus** | `Off` | Lets Numpad 8/5/4/6/2 act as right stick while a pause menu is open. |
| **Numpad pitch &amp; roll** | `On` | Maps Numpad 8/5 to pitch and Numpad 4/6 to roll when piloting aircraft. |
| **A/D rudder yaw in aircraft** | `On` | Remaps <kbd>A</kbd>/<kbd>D</kbd> from roll to rudder/tail-rotor yaw while flying. |
| **Steer planes on ground with A/D** | `On` | Uses <kbd>A</kbd>/<kbd>D</kbd> for nosewheel/water steering on plane runways, switching automatically to rudder yaw once airborne. |
| **Invert pitch (Num8 up / Num5 down)** | `Off` | Swaps Numpad 8 and Numpad 5 pitch direction (`Off` = GTA V standard). |
| **Numpad 2 also pitches up** | `Off` | Also maps <kbd>Num 2</kbd> to pitch back / nose up alongside <kbd>Num 5</kbd>. |
| **Toast on aircraft entry** | `Off` | Shows a brief toast reminder with your active flight bindings when entering an aircraft. |

---

## Installation

### Option 1: PengVIn Launcher — Sources *(Recommended)*
1. Open **PengVIn Launcher → Mods → Sources**.
2. Add the repository link:
   ```text
   https://github.com/TronaxYT/FlyLikeV
   ```
3. Install &amp; enable **FlyLikeV** — the launcher automatically builds `libfly_like_v.so` from source (requires Rust / `cargo`).

### Option 2: Build &amp; Package Locally
```sh
git clone https://github.com/TronaxYT/FlyLikeV.git
cd FlyLikeV
./scripts/package.sh
```
This compiles `target/release/libfly_like_v.so` and assembles a ready-to-install folder at `dist/fly-like-v/`.

Copy `dist/fly-like-v/` into your PengVIn mods directory (configured in **PengVIn Launcher → Mods** or `[title] mods = "..."` in `~/.config/PengVIn/config.toml`) and enable **FlyLikeV** in the Launcher.

### Requirements
- **PengVIn** with **RICO keyboard &amp; mouse** enabled (default in `pengvin run`) and standard RICO aircraft bindings (`Shift`/`Ctrl` pitch, `Z`/`C` yaw, `A`/`D` roll).
- **Linux x86-64** with Rust (`cargo` 1.98+) when building from source.

---

## Development &amp; Testing

The pure input/aircraft state machine lives in [`src/logic.rs`](src/logic.rs) separately from the PengVIn ABI glue in [`src/lib.rs`](src/lib.rs), so every transition can be verified offline:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

The MIT-licensed PengVIn ABI crate is vendored in [`vendor/pengvin-mod/`](vendor/pengvin-mod/), so builds work completely offline with zero external crate downloads.

---

## License

- **FlyLikeV**: [MIT License](LICENSE)
- **Vendored `pengvin-mod` ABI crate**: [MIT License](vendor/pengvin-mod/LICENSE)
