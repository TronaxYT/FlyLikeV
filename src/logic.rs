//! Pure state machine for FlyLikeV.
//!
//! Kept free of host FFI calls so every input transition, aircraft-entry/exit edge,
//! plane ground-vs-air steering transition, menu transition, opposing-key cancellation,
//! and live setting toggle can be exhaustively unit-tested without running the game.

use pengvin_mod::input::{
    VK_A, VK_C, VK_D, VK_LCONTROL, VK_LSHIFT, VK_NUMPAD2, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6,
    VK_NUMPAD8, VK_Z,
};

/// All Numpad virtual keys that PengVIn's RICO hardcodes to the right stick (camera).
pub const NUMPAD_CAMERA_KEYS: [u8; 5] =
    [VK_NUMPAD8, VK_NUMPAD5, VK_NUMPAD4, VK_NUMPAD6, VK_NUMPAD2];

/// PengVIn RICO virtual keys that drive aircraft flight axes/buttons:
/// - `VK_LCONTROL` (`Ctrl`):  `INPUT_VEH_PLANE_PITCH_DOWN_ONLY` / `INPUT_VEH_FLY_PITCH_DOWN_ONLY`
/// - `VK_LSHIFT`   (`Shift`): `INPUT_VEH_PLANE_PITCH_UP_ONLY` / `INPUT_VEH_FLY_PITCH_UP_ONLY`
/// - `VK_A`        (`A`):     `INPUT_VEH_PLANE_ROLL_LEFT_ONLY` / `INPUT_VEH_FLY_ROLL_LEFT_ONLY` (also plane nosewheel steer left)
/// - `VK_D`        (`D`):     `INPUT_VEH_PLANE_ROLL_RIGHT_ONLY` / `INPUT_VEH_FLY_ROLL_RIGHT_ONLY` (also plane nosewheel steer right)
/// - `VK_Z`        (`Z@`):    `INPUT_VEH_PLANE_YAW_LEFT` / `INPUT_VEH_FLY_YAW_LEFT` (pad LB)
/// - `VK_C`        (`C@`):    `INPUT_VEH_PLANE_YAW_RIGHT` / `INPUT_VEH_FLY_YAW_RIGHT` (pad RB)
///
/// Note: PengVIn's `gameinput` strips generic `VK_SHIFT` (0x10) and `VK_CONTROL` (0x11), so
/// `VK_LSHIFT` (0xA0) and `VK_LCONTROL` (0xA2) must be used.
pub const OUT_PITCH_DOWN: u8 = VK_LCONTROL;
pub const OUT_PITCH_UP: u8 = VK_LSHIFT;
pub const OUT_ROLL_LEFT: u8 = VK_A;
pub const OUT_ROLL_RIGHT: u8 = VK_D;
pub const OUT_YAW_LEFT: u8 = VK_Z;
pub const OUT_YAW_RIGHT: u8 = VK_C;

pub const OUTPUT_VKS: [u8; 6] = [
    OUT_PITCH_DOWN,
    OUT_PITCH_UP,
    OUT_ROLL_LEFT,
    OUT_ROLL_RIGHT,
    OUT_YAW_LEFT,
    OUT_YAW_RIGHT,
];

/// Debounce duration before switching a plane from ground steering to airborne rudder yaw
/// so tiny runway bumps while taxiing never cause a yaw flicker. Switching back to ground
/// steering on touchdown is immediate (0 ms).
pub const TAKEOFF_DEBOUNCE_SECS: f64 = 0.10;

/// Kind of aircraft the player is currently piloting (driver seat `-1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AircraftKind {
    #[default]
    None,
    /// Helicopter: A/D always drives tail-rotor yaw (Z/C), Numpad 4/6 drives roll (A/D).
    Heli,
    /// Plane: on ground/water A/D steers the nosewheel/water rudder (A/D);
    /// in the air A/D controls rudder yaw (Z/C) and Numpad 4/6 controls roll (A/D).
    Plane,
}

impl AircraftKind {
    pub const fn is_aircraft(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// Frame-rate-independent hysteresis tracker for plane ground vs. airborne state.
#[derive(Clone, Copy, Debug, Default)]
pub struct AirborneTracker {
    was_plane: bool,
    airborne: bool,
    air_elapsed_s: f64,
}

impl AirborneTracker {
    pub const fn new() -> Self {
        Self {
            was_plane: false,
            airborne: false,
            air_elapsed_s: 0.0,
        }
    }

    pub const fn is_airborne(&self) -> bool {
        self.airborne
    }

    /// Updates airborne state for the current tick.
    ///
    /// - Non-plane aircraft reset the tracker and report `true` (helicopters always use yaw).
    /// - Entering a plane that is already airborne reports `true` immediately.
    /// - Touchdown (`raw_airborne == false`) switches to grounded immediately (0 ms delay).
    /// - Liftoff (`raw_airborne == true` while grounded) waits [`TAKEOFF_DEBOUNCE_SECS`] to
    ///   ignore brief runway bumps.
    pub fn update(&mut self, kind: AircraftKind, raw_airborne: bool, dt: f64) -> bool {
        if kind != AircraftKind::Plane {
            self.was_plane = false;
            self.airborne = kind == AircraftKind::Heli;
            self.air_elapsed_s = 0.0;
            return self.airborne;
        }
        if !self.was_plane {
            self.was_plane = true;
            self.airborne = raw_airborne;
            self.air_elapsed_s = 0.0;
            return self.airborne;
        }
        if !raw_airborne {
            self.airborne = false;
            self.air_elapsed_s = 0.0;
        } else if !self.airborne {
            let step = if dt.is_finite() && dt > 0.0 {
                dt.min(0.25)
            } else {
                0.0
            };
            self.air_elapsed_s += step;
            if self.air_elapsed_s >= TAKEOFF_DEBOUNCE_SECS {
                self.airborne = true;
            }
        }
        self.airborne
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// Live user settings exposed in `Pause → Settings → PengVIn → Mods → FlyLikeV`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Master switch for the entire mod.
    pub enabled: bool,
    /// Block PengVIn's built-in Numpad 8/5/4/6/2 right-stick camera movement.
    pub disable_numpad_camera: bool,
    /// Allow Numpad 8/5/4/6/2 right-stick navigation while a pause menu is open.
    pub allow_numpad_in_menus: bool,
    /// Map Numpad 8/5 (pitch) and Numpad 4/6 (roll) when piloting aircraft.
    pub numpad_flight: bool,
    /// Remap A/D from roll to rudder/tail-rotor yaw when piloting aircraft (GTA V layout).
    pub wasd_yaw: bool,
    /// Use A/D for nosewheel/water steering while a plane is on the ground or water,
    /// automatically switching A/D to rudder yaw once airborne.
    pub plane_ground_steer: bool,
    /// Invert Numpad 8 / Numpad 5 pitch direction (off = GTA V default: Num8 nose down, Num5 nose up).
    pub invert_pitch: bool,
    /// Also treat Numpad 2 as pitch back / nose up in addition to Numpad 5.
    pub numpad2_pitch_up: bool,
    /// Show a brief toast notification when entering an aircraft pilot seat.
    pub aircraft_toast: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            disable_numpad_camera: true,
            allow_numpad_in_menus: false,
            numpad_flight: true,
            wasd_yaw: true,
            plane_ground_steer: true,
            invert_pitch: false,
            numpad2_pitch_up: false,
            aircraft_toast: false,
        }
    }
}

/// Runtime gameplay & focus context refreshed from the title's script thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context {
    pub player_ready: bool,
    pub aircraft: AircraftKind,
    /// True when the aircraft is airborne (always treated as true for helicopters).
    pub airborne: bool,
    pub paused: bool,
    pub in_cutscene: bool,
    pub window_focused: bool,
    pub mod_focus_held: bool,
}

impl Context {
    /// True when the player is actively piloting an aircraft in live gameplay.
    pub const fn flight_active(self) -> bool {
        self.player_ready
            && self.aircraft.is_aircraft()
            && !self.paused
            && !self.in_cutscene
            && self.window_focused
            && !self.mod_focus_held
    }
}

/// Currently held physical keys relevant to FlyLikeV.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhysicalKeys {
    pub num8: bool,
    pub num5: bool,
    pub num4: bool,
    pub num6: bool,
    pub num2: bool,
    pub a: bool,
    pub d: bool,
}

impl PhysicalKeys {
    fn set(&mut self, vk: u8, down: bool) -> bool {
        match vk {
            VK_NUMPAD8 => self.num8 = down,
            VK_NUMPAD5 => self.num5 = down,
            VK_NUMPAD4 => self.num4 = down,
            VK_NUMPAD6 => self.num6 = down,
            VK_NUMPAD2 => self.num2 = down,
            VK_A => self.a = down,
            VK_D => self.d = down,
            _ => return false,
        }
        true
    }
}

/// Currently injected synthetic keys held inside PengVIn's `gameinput` queue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InjectedKeys {
    pub pitch_down: bool,
    pub pitch_up: bool,
    pub roll_left: bool,
    pub roll_right: bool,
    pub yaw_left: bool,
    pub yaw_right: bool,
}

impl InjectedKeys {
    pub const fn get(self, index: usize) -> bool {
        match index {
            0 => self.pitch_down,
            1 => self.pitch_up,
            2 => self.roll_left,
            3 => self.roll_right,
            4 => self.yaw_left,
            5 => self.yaw_right,
            _ => false,
        }
    }

    fn set(&mut self, index: usize, value: bool) {
        match index {
            0 => self.pitch_down = value,
            1 => self.pitch_up = value,
            2 => self.roll_left = value,
            3 => self.roll_right = value,
            4 => self.yaw_left = value,
            5 => self.yaw_right = value,
            _ => {}
        }
    }

    pub const fn any(self) -> bool {
        self.pitch_down
            || self.pitch_up
            || self.roll_left
            || self.roll_right
            || self.yaw_left
            || self.yaw_right
    }
}

/// Core FlyLikeV input controller.
#[derive(Clone, Copy, Debug, Default)]
pub struct Controller {
    settings: Settings,
    context: Context,
    physical: PhysicalKeys,
    injected: InjectedKeys,
}

impl Controller {
    pub const fn new(settings: Settings) -> Self {
        Self {
            settings,
            context: Context {
                player_ready: false,
                aircraft: AircraftKind::None,
                airborne: false,
                paused: false,
                in_cutscene: false,
                window_focused: true,
                mod_focus_held: false,
            },
            physical: PhysicalKeys {
                num8: false,
                num5: false,
                num4: false,
                num6: false,
                num2: false,
                a: false,
                d: false,
            },
            injected: InjectedKeys {
                pitch_down: false,
                pitch_up: false,
                roll_left: false,
                roll_right: false,
                yaw_left: false,
                yaw_right: false,
            },
        }
    }

    pub const fn settings(&self) -> Settings {
        self.settings
    }

    pub const fn context(&self) -> Context {
        self.context
    }

    pub const fn injected(&self) -> InjectedKeys {
        self.injected
    }

    /// True if PengVIn's built-in Numpad right-stick (camera) keys must be suppressed right now.
    pub const fn should_block_numpad_camera(&self) -> bool {
        if !self.settings.enabled || !self.context.window_focused || self.context.mod_focus_held {
            return false;
        }
        if self.context.flight_active() && self.settings.numpad_flight {
            return true;
        }
        if !self.settings.disable_numpad_camera {
            return false;
        }
        !(self.context.paused && self.settings.allow_numpad_in_menus)
    }

    /// True if physical A/D should be owned by FlyLikeV right now (either mapped to yaw in the
    /// air / in helicopters, or managed as nosewheel steering while a plane is on the ground so
    /// takeoff and touchdown transitions stay completely seamless).
    pub const fn should_capture_ad(&self) -> bool {
        self.settings.enabled && self.settings.wasd_yaw && self.context.flight_active()
    }

    /// True when A/D should steer a grounded plane on the runway/water (Left Stick X)
    /// instead of driving the air rudder (LB/RB).
    pub const fn is_plane_ground_steering(&self) -> bool {
        self.settings.plane_ground_steer
            && matches!(self.context.aircraft, AircraftKind::Plane)
            && !self.context.airborne
    }

    /// Computes the synthetic keys that should currently be held down in PengVIn.
    pub const fn desired_injected(&self) -> InjectedKeys {
        if !self.settings.enabled || !self.context.flight_active() {
            return InjectedKeys {
                pitch_down: false,
                pitch_up: false,
                roll_left: false,
                roll_right: false,
                yaw_left: false,
                yaw_right: false,
            };
        }

        let (pitch_down, pitch_up, numpad_roll_left, numpad_roll_right) =
            if self.settings.numpad_flight {
                let raw_down = self.physical.num8;
                let raw_up =
                    self.physical.num5 || (self.settings.numpad2_pitch_up && self.physical.num2);
                let (down, up) = if self.settings.invert_pitch {
                    (raw_up, raw_down)
                } else {
                    (raw_down, raw_up)
                };
                (
                    down && !up,
                    up && !down,
                    self.physical.num4 && !self.physical.num6,
                    self.physical.num6 && !self.physical.num4,
                )
            } else {
                (false, false, false, false)
            };

        let ad_left = self.physical.a && !self.physical.d;
        let ad_right = self.physical.d && !self.physical.a;

        let (roll_left, roll_right, yaw_left, yaw_right) = if self.settings.wasd_yaw {
            if self.is_plane_ground_steering() {
                // Plane on ground/water: A/D steers nosewheel/water rudder via Left Stick X,
                // seamlessly switching to Z/C rudder yaw as soon as the plane lifts off.
                let left = numpad_roll_left || ad_left;
                let right = numpad_roll_right || ad_right;
                (left && !right, right && !left, false, false)
            } else {
                // Plane in air or helicopter: Numpad 4/6 rolls (A/D), A/D yaws (Z/C).
                (numpad_roll_left, numpad_roll_right, ad_left, ad_right)
            }
        } else {
            (numpad_roll_left, numpad_roll_right, false, false)
        };

        InjectedKeys {
            pitch_down,
            pitch_up,
            roll_left,
            roll_right,
            yaw_left,
            yaw_right,
        }
    }

    /// Emits `inject_key(vk, down)` for any difference between `self.injected` and `desired`.
    /// Only updates `self.injected` when `emit` succeeds so a momentarily full host queue can
    /// never leave a key stuck.
    pub fn sync_outputs(&mut self, mut emit: impl FnMut(u8, bool) -> bool) {
        let desired = self.desired_injected();
        // Release keys first so opposing transitions never overlap in the same poll.
        for (i, &vk) in OUTPUT_VKS.iter().enumerate() {
            if self.injected.get(i) && !desired.get(i) && emit(vk, false) {
                self.injected.set(i, false);
            }
        }
        for (i, &vk) in OUTPUT_VKS.iter().enumerate() {
            if !self.injected.get(i) && desired.get(i) && emit(vk, true) {
                self.injected.set(i, true);
            }
        }
    }

    /// Handles a raw key edge from PengVIn's `on_key` callback.
    ///
    /// Returns `true` if PengVIn should consume this key from RICO and the title.
    pub fn handle_key(&mut self, vk: u8, down: bool, emit: impl FnMut(u8, bool) -> bool) -> bool {
        let tracked = self.physical.set(vk, down);
        if tracked {
            self.sync_outputs(emit);
        }
        if !down {
            return false;
        }
        if is_numpad_camera_key(vk) {
            return self.should_block_numpad_camera();
        }
        if matches!(vk, VK_A | VK_D) {
            return self.should_capture_ad();
        }
        false
    }

    /// Updates runtime gameplay/focus context from `tick()`, syncing injected keys and returning
    /// the physical keys that should be frame-blocked as belt-and-suspenders protection.
    pub fn update_context(
        &mut self,
        ctx: Context,
        emit: impl FnMut(u8, bool) -> bool,
    ) -> ([u8; 7], usize) {
        if !ctx.window_focused || ctx.mod_focus_held {
            self.physical = PhysicalKeys::default();
        }
        self.context = ctx;
        self.sync_outputs(emit);

        let mut block = [0u8; 7];
        let mut len = 0usize;
        if self.should_block_numpad_camera() {
            for vk in NUMPAD_CAMERA_KEYS {
                block[len] = vk;
                len += 1;
            }
        }
        if self.should_capture_ad() {
            block[len] = VK_A;
            len += 1;
            block[len] = VK_D;
            len += 1;
        }
        (block, len)
    }

    /// Applies updated settings and immediately synchronizes injected keys.
    pub fn update_settings(&mut self, settings: Settings, emit: impl FnMut(u8, bool) -> bool) {
        self.settings = settings;
        self.sync_outputs(emit);
    }

    /// Releases every currently-injected key cleanly (called on mod shutdown).
    pub fn release_all(&mut self, mut emit: impl FnMut(u8, bool) -> bool) {
        self.physical = PhysicalKeys::default();
        for (i, &vk) in OUTPUT_VKS.iter().enumerate() {
            if self.injected.get(i) && emit(vk, false) {
                self.injected.set(i, false);
            }
        }
    }
}

pub const fn is_numpad_camera_key(vk: u8) -> bool {
    matches!(
        vk,
        VK_NUMPAD8 | VK_NUMPAD5 | VK_NUMPAD4 | VK_NUMPAD6 | VK_NUMPAD2
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flying_plane_ctx() -> Context {
        Context {
            player_ready: true,
            aircraft: AircraftKind::Plane,
            airborne: true,
            paused: false,
            in_cutscene: false,
            window_focused: true,
            mod_focus_held: false,
        }
    }

    fn grounded_plane_ctx() -> Context {
        Context {
            airborne: false,
            ..flying_plane_ctx()
        }
    }

    fn grounded_heli_ctx() -> Context {
        Context {
            aircraft: AircraftKind::Heli,
            airborne: false,
            ..flying_plane_ctx()
        }
    }

    fn on_foot_ctx() -> Context {
        Context {
            player_ready: true,
            aircraft: AircraftKind::None,
            airborne: false,
            paused: false,
            in_cutscene: false,
            window_focused: true,
            mod_focus_held: false,
        }
    }

    #[test]
    fn disables_numpad_camera_on_foot_without_injecting_flight_keys() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        let (blocked, len) = ctrl.update_context(on_foot_ctx(), |vk, down| {
            emitted.push((vk, down));
            true
        });
        assert!(emitted.is_empty());
        assert_eq!(&blocked[..len], &NUMPAD_CAMERA_KEYS);

        for vk in NUMPAD_CAMERA_KEYS {
            let consumed = ctrl.handle_key(vk, true, |k, d| {
                emitted.push((k, d));
                true
            });
            assert!(consumed, "expected numpad key {vk:#x} to be consumed");
            let consumed_up = ctrl.handle_key(vk, false, |k, d| {
                emitted.push((k, d));
                true
            });
            assert!(!consumed_up);
        }
        assert!(
            emitted.is_empty(),
            "on-foot numpad must not inject flight keys"
        );

        // A and D must remain completely untouched on foot.
        for vk in [VK_A, VK_D] {
            let consumed = ctrl.handle_key(vk, true, |k, d| {
                emitted.push((k, d));
                true
            });
            assert!(!consumed);
            ctrl.handle_key(vk, false, |k, d| {
                emitted.push((k, d));
                true
            });
        }
        assert!(emitted.is_empty());
    }

    #[test]
    fn maps_gtav_aircraft_controls_in_airborne_plane() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });
        assert!(emitted.is_empty());

        let cases = [
            (VK_NUMPAD8, OUT_PITCH_DOWN), // Nose down
            (VK_NUMPAD5, OUT_PITCH_UP),   // Nose up
            (VK_NUMPAD4, OUT_ROLL_LEFT),  // Roll left
            (VK_NUMPAD6, OUT_ROLL_RIGHT), // Roll right
            (VK_A, OUT_YAW_LEFT),         // Yaw left (Z@)
            (VK_D, OUT_YAW_RIGHT),        // Yaw right (C@)
        ];

        for (phys, expected_out) in cases {
            emitted.clear();
            let consumed = ctrl.handle_key(phys, true, |k, d| {
                emitted.push((k, d));
                true
            });
            assert!(consumed, "key {phys:#x} must be consumed while piloting");
            assert_eq!(emitted, vec![(expected_out, true)]);

            emitted.clear();
            ctrl.handle_key(phys, false, |k, d| {
                emitted.push((k, d));
                true
            });
            assert_eq!(emitted, vec![(expected_out, false)]);
        }
    }

    #[test]
    fn plane_steers_with_ad_on_ground_and_switches_to_yaw_on_takeoff_and_back_on_landing() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(grounded_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        // On runway: A steers left via Left Stick X (VK_A), NOT Z rudder; Numpad 5 still pitches up for takeoff!
        assert!(ctrl.handle_key(VK_A, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert!(ctrl.handle_key(VK_NUMPAD5, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, true), (OUT_PITCH_UP, true)]);

        // Plane lifts off while A and Numpad 5 are still held:
        // VK_A (ground steer) releases and VK_Z (air rudder yaw) engages cleanly; pitch stays held!
        emitted.clear();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, false), (OUT_YAW_LEFT, true)]);
        assert!(ctrl.injected().pitch_up);
        assert!(ctrl.injected().yaw_left);
        assert!(!ctrl.injected().roll_left);

        // Now in the air, Numpad 4 rolls independently while A yaws!
        emitted.clear();
        ctrl.handle_key(VK_NUMPAD4, true, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, true)]);

        // Plane touches down on landing while A is held (Numpad 4 released first):
        ctrl.handle_key(VK_NUMPAD4, false, |_, _| true);
        emitted.clear();
        ctrl.update_context(grounded_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_YAW_LEFT, false), (OUT_ROLL_LEFT, true)]);
    }

    #[test]
    fn helicopter_always_uses_ad_for_tail_rotor_yaw_even_on_helipad() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(grounded_heli_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        assert!(ctrl.handle_key(VK_A, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert!(ctrl.handle_key(VK_NUMPAD4, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert_eq!(emitted, vec![(OUT_YAW_LEFT, true), (OUT_ROLL_LEFT, true)]);
    }

    #[test]
    fn airborne_tracker_debounces_runway_bumps_but_lands_immediately() {
        let mut tracker = AirborneTracker::new();

        // Start grounded on runway.
        assert!(!tracker.update(AircraftKind::Plane, false, 0.016));
        // Brief 2-frame bump (32 ms < 100 ms): stays grounded.
        assert!(!tracker.update(AircraftKind::Plane, true, 0.016));
        assert!(!tracker.update(AircraftKind::Plane, true, 0.016));
        // Back on wheels: timer resets.
        assert!(!tracker.update(AircraftKind::Plane, false, 0.016));
        // Real liftoff: crosses 100 ms -> airborne!
        assert!(!tracker.update(AircraftKind::Plane, true, 0.05));
        assert!(tracker.update(AircraftKind::Plane, true, 0.06));
        // Touchdown: immediately grounded (0 ms).
        assert!(!tracker.update(AircraftKind::Plane, false, 0.016));

        // Entering a plane already mid-air switches immediately without debounce.
        tracker.reset();
        assert!(tracker.update(AircraftKind::Plane, true, 0.016));
    }

    #[test]
    fn supports_simultaneous_yaw_roll_and_pitch_without_conflict() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        // Hold A (yaw left -> Z), Numpad4 (roll left -> A), and Numpad8 (pitch down -> LCtrl).
        assert!(ctrl.handle_key(VK_A, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert!(ctrl.handle_key(VK_NUMPAD4, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert!(ctrl.handle_key(VK_NUMPAD8, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert_eq!(
            emitted,
            vec![
                (OUT_YAW_LEFT, true),
                (OUT_ROLL_LEFT, true),
                (OUT_PITCH_DOWN, true),
            ]
        );

        // Release Numpad4 while A and Numpad8 stay held.
        emitted.clear();
        ctrl.handle_key(VK_NUMPAD4, false, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, false)]);
        assert!(ctrl.injected().yaw_left);
        assert!(ctrl.injected().pitch_down);
        assert!(!ctrl.injected().roll_left);
    }

    #[test]
    fn cancels_opposing_keys_and_recovers_on_release() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        // Hold Num8 (pitch down), then press Num5 (pitch up): cancels to neutral.
        ctrl.handle_key(VK_NUMPAD8, true, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_PITCH_DOWN, true)]);

        emitted.clear();
        ctrl.handle_key(VK_NUMPAD5, true, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_PITCH_DOWN, false)]);
        assert!(!ctrl.injected().any());

        // Release Num8 while Num5 stays held: immediately pitches up.
        emitted.clear();
        ctrl.handle_key(VK_NUMPAD8, false, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_PITCH_UP, true)]);
    }

    #[test]
    fn releases_all_injected_keys_on_pause_exit_or_focus_loss() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        ctrl.handle_key(VK_A, true, |k, d| {
            emitted.push((k, d));
            true
        });
        ctrl.handle_key(VK_NUMPAD5, true, |k, d| {
            emitted.push((k, d));
            true
        });
        assert!(ctrl.injected().yaw_left && ctrl.injected().pitch_up);

        // Open pause menu: all injected keys must release immediately.
        emitted.clear();
        let paused = Context {
            paused: true,
            ..flying_plane_ctx()
        };
        let (blocked, len) = ctrl.update_context(paused, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_PITCH_UP, false), (OUT_YAW_LEFT, false)]);
        assert!(!ctrl.injected().any());
        // A/D are NOT blocked while paused, so menu navigation works normally.
        assert!(!blocked[..len].contains(&VK_A));
        assert!(!blocked[..len].contains(&VK_D));

        // Focus loss also clears tracked physical state so returning doesn't get stuck.
        let unfocused = Context {
            window_focused: false,
            ..flying_plane_ctx()
        };
        ctrl.update_context(unfocused, |_, _| true);
        emitted.clear();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });
        assert!(emitted.is_empty());
    }

    #[test]
    fn respects_invert_pitch_numpad2_and_allow_in_menus_settings() {
        let settings = Settings {
            invert_pitch: true,
            numpad2_pitch_up: true,
            allow_numpad_in_menus: true,
            ..Settings::default()
        };
        let mut ctrl = Controller::new(settings);
        let mut emitted = Vec::new();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        // Inverted: Num8 -> pitch UP, Num2 -> pitch DOWN (since Num2 acts as extra Num5).
        ctrl.handle_key(VK_NUMPAD8, true, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_PITCH_UP, true)]);
        ctrl.handle_key(VK_NUMPAD8, false, |_, _| true);

        emitted.clear();
        ctrl.handle_key(VK_NUMPAD2, true, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_PITCH_DOWN, true)]);
        ctrl.handle_key(VK_NUMPAD2, false, |_, _| true);

        // With allow_numpad_in_menus = true, Numpad passes through while paused.
        let paused = Context {
            paused: true,
            ..flying_plane_ctx()
        };
        ctrl.update_context(paused, |_, _| true);
        assert!(!ctrl.handle_key(VK_NUMPAD8, true, |_, _| true));
    }

    #[test]
    fn retries_release_if_host_queue_was_full() {
        let mut ctrl = Controller::new(Settings::default());
        ctrl.update_context(flying_plane_ctx(), |_, _| true);
        ctrl.handle_key(VK_NUMPAD8, true, |_, _| true);
        assert!(ctrl.injected().pitch_down);

        // Simulate host queue rejecting the release edge.
        ctrl.handle_key(VK_NUMPAD8, false, |_, _| false);
        assert!(
            ctrl.injected().pitch_down,
            "state must stay marked held until host accepts release"
        );

        // Next tick retries and succeeds.
        let mut retried = Vec::new();
        ctrl.update_context(flying_plane_ctx(), |k, d| {
            retried.push((k, d));
            true
        });
        assert_eq!(retried, vec![(OUT_PITCH_DOWN, false)]);
        assert!(!ctrl.injected().pitch_down);
    }

    #[test]
    fn disabling_mod_or_shutdown_releases_everything_and_passes_keys_through() {
        let mut ctrl = Controller::new(Settings::default());
        ctrl.update_context(flying_plane_ctx(), |_, _| true);
        ctrl.handle_key(VK_NUMPAD6, true, |_, _| true);
        ctrl.handle_key(VK_D, true, |_, _| true);

        let mut emitted = Vec::new();
        ctrl.update_settings(
            Settings {
                enabled: false,
                ..Settings::default()
            },
            |k, d| {
                emitted.push((k, d));
                true
            },
        );
        assert_eq!(
            emitted,
            vec![(OUT_ROLL_RIGHT, false), (OUT_YAW_RIGHT, false)]
        );
        assert!(!ctrl.handle_key(VK_NUMPAD8, true, |_, _| true));
        assert!(!ctrl.handle_key(VK_A, true, |_, _| true));

        // Re-enable after releasing keys, hold Numpad4, then shut down cleanly.
        for vk in [VK_NUMPAD6, VK_D, VK_NUMPAD8, VK_A] {
            ctrl.handle_key(vk, false, |_, _| true);
        }
        ctrl.update_settings(Settings::default(), |_, _| true);
        ctrl.handle_key(VK_NUMPAD4, true, |_, _| true);
        emitted.clear();
        ctrl.release_all(|k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, false)]);
        assert!(!ctrl.injected().any());
    }

    #[test]
    fn allows_independent_numpad_flight_and_wasd_yaw_toggles() {
        let mut ctrl = Controller::new(Settings {
            numpad_flight: true,
            wasd_yaw: false,
            ..Settings::default()
        });
        ctrl.update_context(flying_plane_ctx(), |_, _| true);

        let mut emitted = Vec::new();
        // A/D stay untouched when wasd_yaw is off.
        assert!(!ctrl.handle_key(VK_A, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert!(emitted.is_empty());
        // Numpad roll still works.
        assert!(ctrl.handle_key(VK_NUMPAD4, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, true)]);
        ctrl.handle_key(VK_NUMPAD4, false, |_, _| true);

        // Now flip: numpad_flight off, disable_numpad_camera on, wasd_yaw on.
        ctrl.update_settings(
            Settings {
                numpad_flight: false,
                wasd_yaw: true,
                disable_numpad_camera: true,
                ..Settings::default()
            },
            |_, _| true,
        );
        emitted.clear();
        // Numpad camera is still blocked, but no pitch key is injected.
        assert!(ctrl.handle_key(VK_NUMPAD8, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert!(emitted.is_empty());
        // A still remaps to yaw left.
        ctrl.handle_key(VK_A, false, |_, _| true);
        assert!(ctrl.handle_key(VK_A, true, |k, d| {
            emitted.push((k, d));
            true
        }));
        assert_eq!(emitted, vec![(OUT_YAW_LEFT, true)]);
    }
}
