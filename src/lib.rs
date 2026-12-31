//! FlyLikeV — native Linux PengVIn mod (ABI v1.2+) for GTA VI.
//!
//! 1. Disables PengVIn's built-in Numpad 8/5/4/6/2 right-stick camera movement.
//! 2. When piloting a plane or helicopter, remaps aircraft controls to the classic
//!    GTA V PC layout:
//!    - `W` / `S`:        Throttle up / down (pass-through)
//!    - `A` / `D`: Yaw left / right in the air and in helicopters; nosewheel / water steering on plane runways
//!    - `Numpad 8` / `5`: Pitch forward (nose down) / Pitch back (nose up)
//!    - `Numpad 4` / `6`: Roll left / Roll right

pub mod logic;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use logic::{AirborneTracker, AircraftKind, Context, Controller, Settings};
use pengvin_mod::actions::{ActionId, KeyChord};
use pengvin_mod::config::ConfigId;
use pengvin_mod::{Host, LogLevel, NativeMod, declare_mod};

/// Corroborated GTA VI 1.0.2.1 script native hashes (matching PengVIn's native catalog).
mod natives {
    pub const PLAYER_PED_ID: u64 = 0x6471_F11F_F69D_8A77;
    pub const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
    pub const GET_PED_IN_VEHICLE_SEAT: u64 = 0x8F49_AC99_44BF_22DD;
    pub const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
    pub const IS_THIS_MODEL_A_HELI: u64 = 0x6241_EB3F_464A_92E9;
    pub const IS_THIS_MODEL_A_PLANE: u64 = 0x5350_7852_9427_C5E3;
    pub const IS_ENTITY_IN_AIR: u64 = 0xB68D_FF49_7791_C813;
    pub const IS_ENTITY_IN_WATER: u64 = 0x53BB_98DC_221A_3EDA;
    pub const GET_PAUSE_STATE_FLAGS: u64 = 0x720E_1FEE_B8C2_F549;
    pub const IS_CUTSCENE_PLAYING: u64 = 0x5729_0336_25ED_A6F2;

    pub const DRIVER_SEAT: u64 = (-1i32) as u32 as u64;
}

/// Re-query the player's vehicle/seat every N frames (matches PengVIn's own `vehicle_seat`).
/// Airborne state for planes is queried every frame for instant touchdown/takeoff response.
const VEHICLE_POLL_EVERY: u32 = 4;

#[derive(Default)]
struct CachedAircraft {
    last_frame: u32,
    has_sample: bool,
    kind: AircraftKind,
    vehicle: [u64; 2],
    airborne: AirborneTracker,
}

#[derive(Default)]
struct ConfigIds {
    enabled: AtomicU32,
}

struct FlyLikeV {
    host: Host,
    controller: Mutex<Controller>,
    vehicle_cache: Mutex<CachedAircraft>,
    cfg_ids: ConfigIds,
    natives_checked: AtomicBool,
    natives_ok: AtomicBool,
    has_in_air_native: AtomicBool,
    has_in_water_native: AtomicBool,
    was_flying: AtomicBool,
}

impl FlyLikeV {
    fn lock_ctrl(&self) -> std::sync::MutexGuard<'_, Controller> {
        self.controller
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn emit_key(&self, vk: u8, down: bool) -> bool {
        self.host.input_ext().inject_key(vk, down)
    }

    fn check_natives_once(&self) -> bool {
        if self.natives_checked.load(Ordering::Acquire) {
            return self.natives_ok.load(Ordering::Acquire);
        }
        let n = self.host.natives();
        let required = [
            ("PLAYER_PED_ID", natives::PLAYER_PED_ID),
            ("GET_VEHICLE_PED_IS_USING", natives::GET_VEHICLE_PED_IS_USING),
            ("GET_PED_IN_VEHICLE_SEAT", natives::GET_PED_IN_VEHICLE_SEAT),
            ("GET_ENTITY_MODEL", natives::GET_ENTITY_MODEL),
            ("IS_THIS_MODEL_A_HELI", natives::IS_THIS_MODEL_A_HELI),
            ("IS_THIS_MODEL_A_PLANE", natives::IS_THIS_MODEL_A_PLANE),
        ];
        let mut all_ok = true;
        for (name, hash) in required {
            if !n.exists(hash) {
                self.host.log(
                    LogLevel::Warn,
                    &format!("native {name} ({hash:#018x}) not found; aircraft detection disabled"),
                );
                all_ok = false;
            }
        }
        let has_in_air = n.exists(natives::IS_ENTITY_IN_AIR);
        if !has_in_air {
            self.host.log(
                LogLevel::Warn,
                "native IS_ENTITY_IN_AIR not found; plane ground-steering detection disabled",
            );
        }
        self.has_in_air_native.store(has_in_air, Ordering::Release);
        self.has_in_water_native
            .store(n.exists(natives::IS_ENTITY_IN_WATER), Ordering::Release);
        self.natives_ok.store(all_ok, Ordering::Release);
        self.natives_checked.store(true, Ordering::Release);
        all_ok
    }

    /// Queries what kind of aircraft the player is currently piloting (`-1` seat) and whether a
    /// plane is currently airborne (vs. taxiing on the ground or water).
    fn poll_aircraft(&self, frame: u32, dt: f64, player_ready: bool) -> (AircraftKind, bool) {
        if !player_ready || !self.check_natives_once() {
            return (AircraftKind::None, false);
        }
        let mut cache = self
            .vehicle_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let n = self.host.natives();

        if !cache.has_sample || frame.wrapping_sub(cache.last_frame) >= VEHICLE_POLL_EVERY {
            cache.last_frame = frame;
            cache.has_sample = true;

            // SAFETY: `tick` runs on the title's script thread and every native hash is verified above.
            let (kind, veh) = unsafe {
                let Some(ped) = n.call::<2>(natives::PLAYER_PED_ID, &[]) else {
                    cache.kind = AircraftKind::None;
                    cache.vehicle = [0, 0];
                    cache.airborne.reset();
                    return (AircraftKind::None, false);
                };
                if ped[0] == 0 {
                    (AircraftKind::None, [0, 0])
                } else if let Some(veh) =
                    n.call::<2>(natives::GET_VEHICLE_PED_IS_USING, &[ped[0], ped[1], 0])
                    && veh[0] != 0
                {
                    let is_driver = n
                        .call::<2>(
                            natives::GET_PED_IN_VEHICLE_SEAT,
                            &[veh[0], veh[1], natives::DRIVER_SEAT],
                        )
                        .is_some_and(|driver| driver == ped);
                    if is_driver
                        && let Some([model]) =
                            n.call::<1>(natives::GET_ENTITY_MODEL, &[veh[0], veh[1]])
                        && model != 0
                    {
                        let is_heli = n
                            .call::<1>(natives::IS_THIS_MODEL_A_HELI, &[model])
                            .is_some_and(|[v]| v as u32 != 0);
                        if is_heli {
                            (AircraftKind::Heli, veh)
                        } else {
                            let is_plane = n
                                .call::<1>(natives::IS_THIS_MODEL_A_PLANE, &[model])
                                .is_some_and(|[v]| v as u32 != 0);
                            if is_plane {
                                (AircraftKind::Plane, veh)
                            } else {
                                (AircraftKind::None, [0, 0])
                            }
                        }
                    } else {
                        (AircraftKind::None, [0, 0])
                    }
                } else {
                    (AircraftKind::None, [0, 0])
                }
            };

            if veh != cache.vehicle || kind != cache.kind {
                cache.airborne.reset();
            }
            cache.kind = kind;
            cache.vehicle = veh;
        }

        let raw_airborne = match cache.kind {
            AircraftKind::None => false,
            AircraftKind::Heli => true,
            AircraftKind::Plane => {
                if cache.vehicle[0] != 0 && self.has_in_air_native.load(Ordering::Acquire) {
                    // SAFETY: script thread; `cache.vehicle` is the current plane handle.
                    unsafe {
                        let in_air = n
                            .call::<1>(natives::IS_ENTITY_IN_AIR, &cache.vehicle)
                            .is_some_and(|[v]| (v & 1) == 1);
                        let in_water = in_air
                            && self.has_in_water_native.load(Ordering::Acquire)
                            && n.call::<1>(natives::IS_ENTITY_IN_WATER, &cache.vehicle)
                                .is_some_and(|[v]| (v & 1) == 1);
                        in_air && !in_water
                    }
                } else {
                    // Fallback if IS_ENTITY_IN_AIR is unavailable: keep yaw active.
                    true
                }
            }
        };

        let kind = cache.kind;
        let airborne = cache.airborne.update(kind, raw_airborne, dt);
        (kind, airborne)
    }

    fn is_paused(&self) -> bool {
        let n = self.host.natives();
        if !n.exists(natives::GET_PAUSE_STATE_FLAGS) {
            return false;
        }
        // SAFETY: script thread, 0-arg query native corroborated in PengVIn.
        unsafe { n.call::<1>(natives::GET_PAUSE_STATE_FLAGS, &[]) }
            .is_some_and(|[flags]| (flags as i32) > 0)
    }

    fn is_cutscene_playing(&self) -> bool {
        let n = self.host.natives();
        if !n.exists(natives::IS_CUTSCENE_PLAYING) {
            return false;
        }
        // SAFETY: script thread, 0-arg query native corroborated in PengVIn.
        unsafe { n.call::<1>(natives::IS_CUTSCENE_PLAYING, &[]) }
            .is_some_and(|[yes]| yes as u32 != 0)
    }

    fn update_setting(&self, edit: impl FnOnce(&mut Settings)) {
        let mut ctrl = self.lock_ctrl();
        let mut next = ctrl.settings();
        edit(&mut next);
        ctrl.update_settings(next, |vk, down| self.emit_key(vk, down));
    }
}

impl NativeMod for FlyLikeV {
    const HAS_OVERLAY: bool = false;
    const HAS_KEY_LISTENER: bool = true;

    fn init(host: Host) -> Result<Self, String> {
        host.log(
            LogLevel::Info,
            "FlyLikeV loaded: Numpad camera disabled; GTA V aircraft controls active on Numpad 8/5/4/6 + WASD",
        );
        Ok(Self {
            host,
            controller: Mutex::new(Controller::new(Settings::default())),
            vehicle_cache: Mutex::new(CachedAircraft::default()),
            cfg_ids: ConfigIds::default(),
            natives_checked: AtomicBool::new(false),
            natives_ok: AtomicBool::new(false),
            has_in_air_native: AtomicBool::new(false),
            has_in_water_native: AtomicBool::new(false),
            was_flying: AtomicBool::new(false),
        })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        let user = std::ptr::from_ref(self) as usize;
        let cfg = host.config();
        let mut settings = Settings::default();

        let enabled_id = cfg
            .register_bool(
                "enabled",
                "Enable FlyLikeV",
                "Disables Numpad camera movement and enables GTA V aircraft controls (Numpad 8/5/4/6 + WASD).",
                settings.enabled,
                Some(on_enabled_change),
                user,
            )
            .ok_or_else(|| "failed to register 'enabled' setting".to_owned())?;
        self.cfg_ids.enabled.store(enabled_id, Ordering::Release);
        settings.enabled = cfg.get_bool(enabled_id);

        let disable_cam_id = cfg
            .register_bool(
                "disable_numpad_camera",
                "Disable Numpad camera",
                "Blocks PengVIn's built-in Numpad 8/5/4/6/2 right-stick camera movement.",
                settings.disable_numpad_camera,
                Some(on_disable_numpad_camera_change),
                user,
            )
            .ok_or_else(|| "failed to register 'disable_numpad_camera' setting".to_owned())?;
        settings.disable_numpad_camera = cfg.get_bool(disable_cam_id);

        let allow_menus_id = cfg
            .register_bool(
                "allow_numpad_in_menus",
                "Allow Numpad in menus",
                "Lets Numpad 8/5/4/6/2 still act as the right stick while the pause menu is open.",
                settings.allow_numpad_in_menus,
                Some(on_allow_numpad_in_menus_change),
                user,
            )
            .ok_or_else(|| "failed to register 'allow_numpad_in_menus' setting".to_owned())?;
        settings.allow_numpad_in_menus = cfg.get_bool(allow_menus_id);

        let numpad_flight_id = cfg
            .register_bool(
                "numpad_flight",
                "Numpad pitch & roll",
                "Maps Numpad 8/5 to pitch and Numpad 4/6 to roll when piloting planes and helicopters.",
                settings.numpad_flight,
                Some(on_numpad_flight_change),
                user,
            )
            .ok_or_else(|| "failed to register 'numpad_flight' setting".to_owned())?;
        settings.numpad_flight = cfg.get_bool(numpad_flight_id);

        let wasd_yaw_id = cfg
            .register_bool(
                "wasd_yaw",
                "A/D rudder yaw in aircraft",
                "Remaps A and D from roll to yaw (rudder / tail rotor) while piloting aircraft, matching GTA V.",
                settings.wasd_yaw,
                Some(on_wasd_yaw_change),
                user,
            )
            .ok_or_else(|| "failed to register 'wasd_yaw' setting".to_owned())?;
        settings.wasd_yaw = cfg.get_bool(wasd_yaw_id);

        let ground_steer_id = cfg
            .register_bool(
                "plane_ground_steer",
                "Steer planes on ground with A/D",
                "Uses A and D to steer planes on the runway/water, then automatically switches A/D to rudder yaw once airborne.",
                settings.plane_ground_steer,
                Some(on_plane_ground_steer_change),
                user,
            )
            .ok_or_else(|| "failed to register 'plane_ground_steer' setting".to_owned())?;
        settings.plane_ground_steer = cfg.get_bool(ground_steer_id);

        let invert_pitch_id = cfg
            .register_bool(
                "invert_pitch",
                "Invert pitch (Num8 up / Num5 down)",
                "Swaps Numpad 8 and Numpad 5 pitch direction. Off matches GTA V (Num8 nose down, Num5 nose up).",
                settings.invert_pitch,
                Some(on_invert_pitch_change),
                user,
            )
            .ok_or_else(|| "failed to register 'invert_pitch' setting".to_owned())?;
        settings.invert_pitch = cfg.get_bool(invert_pitch_id);

        let num2_pitch_id = cfg
            .register_bool(
                "numpad2_pitch_up",
                "Numpad 2 also pitches up",
                "Maps Numpad 2 to pitch back / nose up in addition to Numpad 5.",
                settings.numpad2_pitch_up,
                Some(on_numpad2_pitch_up_change),
                user,
            )
            .ok_or_else(|| "failed to register 'numpad2_pitch_up' setting".to_owned())?;
        settings.numpad2_pitch_up = cfg.get_bool(num2_pitch_id);

        let toast_id = cfg
            .register_bool(
                "aircraft_toast",
                "Toast on aircraft entry",
                "Shows a short reminder of the active GTA V flight keys when entering an aircraft.",
                settings.aircraft_toast,
                Some(on_aircraft_toast_change),
                user,
            )
            .ok_or_else(|| "failed to register 'aircraft_toast' setting".to_owned())?;
        settings.aircraft_toast = cfg.get_bool(toast_id);

        self.lock_ctrl().update_settings(settings, |_, _| true);

        host.actions()
            .action("toggle_fly_like_v", "Toggle FlyLikeV")
            .description("Enables or disables Numpad camera blocking and GTA V flight controls.")
            .default_key(KeyChord::UNBOUND)
            .on_trigger(on_toggle_action, user)
            .ok_or_else(|| "failed to register 'toggle_fly_like_v' action".to_owned())?;

        Ok(())
    }

    fn tick(&self, frame: u32, dt: f64, player_ready: bool) {
        let paused = self.is_paused();
        let in_cutscene = self.is_cutscene_playing();
        let window_focused = self.host.input().window_focused();
        let mod_focus_held = self.host.input_ext().focus_held();
        let (aircraft, airborne) = if !paused && !in_cutscene && window_focused && !mod_focus_held {
            self.poll_aircraft(frame, dt, player_ready)
        } else {
            (AircraftKind::None, false)
        };

        let ctx = Context {
            player_ready,
            aircraft,
            airborne,
            paused,
            in_cutscene,
            window_focused,
            mod_focus_held,
        };

        let (block, block_len, show_toast, settings) = {
            let mut ctrl = self.lock_ctrl();
            let (block, block_len) = ctrl.update_context(ctx, |vk, down| self.emit_key(vk, down));
            let s = ctrl.settings();
            let entered = if !paused && !in_cutscene && window_focused && !mod_focus_held {
                let piloting = aircraft.is_aircraft();
                let prev = self.was_flying.swap(piloting, Ordering::AcqRel);
                s.enabled && piloting && !prev
            } else {
                false
            };
            (block, block_len, entered && s.aircraft_toast, s)
        };

        let input_ext = self.host.input_ext();
        for &vk in &block[..block_len] {
            input_ext.block_key(vk);
        }

        if show_toast {
            let pitch = if settings.invert_pitch {
                "Num8/5: Pitch Up/Down"
            } else {
                "Num8/5: Pitch Down/Up"
            };
            let yaw = if settings.wasd_yaw {
                "A/D: Yaw"
            } else {
                "Z/C: Yaw"
            };
            self.host.toast(
                &format!("FlyLikeV: W/S Throttle | {yaw} | {pitch} | Num4/6 Roll"),
                3_000,
            );
        }
    }

    fn on_key(&self, vk: u8, down: bool, _repeats: u16, _modifiers: u8) -> bool {
        let mut ctrl = self.lock_ctrl();
        ctrl.handle_key(vk, down, |out_vk, out_down| self.emit_key(out_vk, out_down))
    }

    fn shutdown(&self) {
        self.lock_ctrl()
            .release_all(|vk, down| self.emit_key(vk, down));
        self.host.log(LogLevel::Info, "FlyLikeV shut down cleanly");
    }
}

unsafe fn with_mod(user: usize, f: impl FnOnce(&FlyLikeV)) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user == 0 {
            return;
        }
        // SAFETY: `user` is the pinned `FlyLikeV` pointer registered in `NativeMod::register`.
        let m = unsafe { &*(user as *const FlyLikeV) };
        f(m);
    }));
}

unsafe extern "C" fn on_toggle_action(user: usize, _id: ActionId) {
    unsafe {
        with_mod(user, |m| {
            let next_enabled = {
                let mut ctrl = m.lock_ctrl();
                let mut s = ctrl.settings();
                s.enabled = !s.enabled;
                ctrl.update_settings(s, |vk, down| m.emit_key(vk, down));
                s.enabled
            };
            let cfg_id = m.cfg_ids.enabled.load(Ordering::Acquire);
            if cfg_id != 0 {
                let _ = m.host.config().set_bool(cfg_id, next_enabled);
            }
            let msg = if next_enabled {
                "FlyLikeV enabled (GTA V flight controls)"
            } else {
                "FlyLikeV disabled (PengVIn default controls)"
            };
            m.host.toast(msg, 2_500);
        });
    }
}

unsafe extern "C" fn on_enabled_change(user: usize, _id: ConfigId, value: bool) {
    unsafe { with_mod(user, |m| m.update_setting(|s| s.enabled = value)) };
}

unsafe extern "C" fn on_disable_numpad_camera_change(user: usize, _id: ConfigId, value: bool) {
    unsafe {
        with_mod(user, |m| {
            m.update_setting(|s| s.disable_numpad_camera = value)
        })
    };
}

unsafe extern "C" fn on_allow_numpad_in_menus_change(user: usize, _id: ConfigId, value: bool) {
    unsafe {
        with_mod(user, |m| {
            m.update_setting(|s| s.allow_numpad_in_menus = value)
        })
    };
}

unsafe extern "C" fn on_numpad_flight_change(user: usize, _id: ConfigId, value: bool) {
    unsafe { with_mod(user, |m| m.update_setting(|s| s.numpad_flight = value)) };
}

unsafe extern "C" fn on_wasd_yaw_change(user: usize, _id: ConfigId, value: bool) {
    unsafe { with_mod(user, |m| m.update_setting(|s| s.wasd_yaw = value)) };
}

unsafe extern "C" fn on_plane_ground_steer_change(user: usize, _id: ConfigId, value: bool) {
    unsafe {
        with_mod(user, |m| {
            m.update_setting(|s| s.plane_ground_steer = value)
        })
    };
}

unsafe extern "C" fn on_invert_pitch_change(user: usize, _id: ConfigId, value: bool) {
    unsafe { with_mod(user, |m| m.update_setting(|s| s.invert_pitch = value)) };
}

unsafe extern "C" fn on_numpad2_pitch_up_change(user: usize, _id: ConfigId, value: bool) {
    unsafe {
        with_mod(user, |m| {
            m.update_setting(|s| s.numpad2_pitch_up = value)
        })
    };
}

unsafe extern "C" fn on_aircraft_toast_change(user: usize, _id: ConfigId, value: bool) {
    unsafe { with_mod(user, |m| m.update_setting(|s| s.aircraft_toast = value)) };
}

declare_mod!(FlyLikeV);
