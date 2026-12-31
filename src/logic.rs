//! Pure state machine for FlyLikeV.
//!
//! Kept free of host FFI calls so every input transition, aircraft-entry/exit edge,
//! menu transition, opposing-key cancellation, and live setting toggle can be exhaustively
//! unit-tested without running the game.

use pengvin_mod::input::{
    VK_A, VK_C, VK_D, VK_LCONTROL, VK_LSHIFT, VK_NUMPAD2, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6,
    VK_NUMPAD8, VK_Z,
};

/// All Numpad virtual keys that PengVIn's RICO hardcodes to the right stick (camera).
pub const NUMPAD_CAMERA_KEYS: [u8; 5] = [
    VK_NUMPAD8, VK_NUMPAD5, VK_NUMPAD4, VK_NUMPAD6, VK_NUMPAD2,
];

/// PengVIn RICO virtual keys that drive aircraft flight axes/buttons:
/// - `VK_LCONTROL` (`Ctrl`):  `INPUT_VEH_PLANE_PITCH_DOWN_ONLY` / `INPUT_VEH_FLY_PITCH_DOWN_ONLY`
/// - `VK_LSHIFT`   (`Shift`): `INPUT_VEH_PLANE_PITCH_UP_ONLY` / `INPUT_VEH_FLY_PITCH_UP_ONLY`
/// - `VK_A`        (`A`):     `INPUT_VEH_PLANE_ROLL_LEFT_ONLY` / `INPUT_VEH_FLY_ROLL_LEFT_ONLY`
/// - `VK_D`        (`D`):     `INPUT_VEH_PLANE_ROLL_RIGHT_ONLY` / `INPUT_VEH_FLY_ROLL_RIGHT_ONLY`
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
    pub piloting_aircraft: bool,
    pub paused: bool,
    pub in_cutscene: bool,
    pub window_focused: bool,
    pub mod_focus_held: bool,
}

impl Context {
    /// True when the player is actively piloting an aircraft in live gameplay.
    pub const fn flight_active(self) -> bool {
        self.player_ready
            && self.piloting_aircraft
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
                piloting_aircraft: false,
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

    /// True if physical A/D should be remapped from roll to yaw right now.
    pub const fn should_remap_wasd_yaw(&self) -> bool {
        self.settings.enabled && self.settings.wasd_yaw && self.context.flight_active()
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

        let (pitch_down, pitch_up, roll_left, roll_right) = if self.settings.numpad_flight {
            let raw_down = self.physical.num8;
            let raw_up = self.physical.num5
                || (self.settings.numpad2_pitch_up && self.physical.num2);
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

        let (yaw_left, yaw_right) = if self.settings.wasd_yaw {
            (
                self.physical.a && !self.physical.d,
                self.physical.d && !self.physical.a,
            )
        } else {
            (false, false)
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
    pub fn handle_key(
        &mut self,
        vk: u8,
        down: bool,
        emit: impl FnMut(u8, bool) -> bool,
    ) -> bool {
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
            return self.should_remap_wasd_yaw();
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
        if self.should_remap_wasd_yaw() {
            block[len] = VK_A;
            len += 1;
            block[len] = VK_D;
            len += 1;
        }
        (block, len)
    }

    /// Applies updated settings and immediately synchronizes injected keys.
    pub fn update_settings(
        &mut self,
        settings: Settings,
        emit: impl FnMut(u8, bool) -> bool,
    ) {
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

    fn flying_ctx() -> Context {
        Context {
            player_ready: true,
            piloting_aircraft: true,
            paused: false,
            in_cutscene: false,
            window_focused: true,
            mod_focus_held: false,
        }
    }

    fn on_foot_ctx() -> Context {
        Context {
            player_ready: true,
            piloting_aircraft: false,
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
        assert!(emitted.is_empty(), "on-foot numpad must not inject flight keys");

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
    fn maps_gtav_aircraft_controls_on_numpad_and_ad() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });
        assert!(emitted.is_empty());

        let cases = [
            (VK_NUMPAD8, OUT_PITCH_DOWN), // Nose down / helicopter forward
            (VK_NUMPAD5, OUT_PITCH_UP),   // Nose up / helicopter back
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
    fn supports_simultaneous_yaw_roll_and_pitch_without_conflict() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_ctx(), |k, d| {
            emitted.push((k, d));
            true
        });

        // Hold A (yaw left -> Z), Numpad4 (roll left -> A), and Numpad8 (pitch down -> LCtrl).
        assert!(ctrl.handle_key(VK_A, true, |k, d| { emitted.push((k, d)); true }));
        assert!(ctrl.handle_key(VK_NUMPAD4, true, |k, d| { emitted.push((k, d)); true }));
        assert!(ctrl.handle_key(VK_NUMPAD8, true, |k, d| { emitted.push((k, d)); true }));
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
        ctrl.handle_key(VK_NUMPAD4, false, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_ROLL_LEFT, false)]);
        assert!(ctrl.injected().yaw_left);
        assert!(ctrl.injected().pitch_down);
        assert!(!ctrl.injected().roll_left);
    }

    #[test]
    fn cancels_opposing_keys_and_recovers_on_release() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_ctx(), |k, d| { emitted.push((k, d)); true });

        // Hold Num8 (pitch down), then press Num5 (pitch up): cancels to neutral.
        ctrl.handle_key(VK_NUMPAD8, true, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_PITCH_DOWN, true)]);

        emitted.clear();
        ctrl.handle_key(VK_NUMPAD5, true, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_PITCH_DOWN, false)]);
        assert!(!ctrl.injected().any());

        // Release Num8 while Num5 stays held: immediately pitches up.
        emitted.clear();
        ctrl.handle_key(VK_NUMPAD8, false, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_PITCH_UP, true)]);
    }

    #[test]
    fn releases_all_injected_keys_on_pause_exit_or_focus_loss() {
        let mut ctrl = Controller::new(Settings::default());
        let mut emitted = Vec::new();
        ctrl.update_context(flying_ctx(), |k, d| { emitted.push((k, d)); true });

        ctrl.handle_key(VK_A, true, |k, d| { emitted.push((k, d)); true });
        ctrl.handle_key(VK_NUMPAD5, true, |k, d| { emitted.push((k, d)); true });
        assert!(ctrl.injected().yaw_left && ctrl.injected().pitch_up);

        // Open pause menu: all injected keys must release immediately.
        emitted.clear();
        let paused = Context { paused: true, ..flying_ctx() };
        let (blocked, len) = ctrl.update_context(paused, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_PITCH_UP, false), (OUT_YAW_LEFT, false)]);
        assert!(!ctrl.injected().any());
        // A/D are NOT blocked while paused, so menu navigation works normally.
        assert!(!blocked[..len].contains(&VK_A));
        assert!(!blocked[..len].contains(&VK_D));

        // Focus loss also clears tracked physical state so returning doesn't get stuck.
        let unfocused = Context { window_focused: false, ..flying_ctx() };
        ctrl.update_context(unfocused, |_, _| true);
        emitted.clear();
        ctrl.update_context(flying_ctx(), |k, d| { emitted.push((k, d)); true });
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
        ctrl.update_context(flying_ctx(), |k, d| { emitted.push((k, d)); true });

        // Inverted: Num8 -> pitch UP, Num2 -> pitch DOWN (since Num2 acts as extra Num5).
        ctrl.handle_key(VK_NUMPAD8, true, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_PITCH_UP, true)]);
        ctrl.handle_key(VK_NUMPAD8, false, |_, _| true);

        emitted.clear();
        ctrl.handle_key(VK_NUMPAD2, true, |k, d| { emitted.push((k, d)); true });
        assert_eq!(emitted, vec![(OUT_PITCH_DOWN, true)]);
        ctrl.handle_key(VK_NUMPAD2, false, |_, _| true);

        // With allow_numpad_in_menus = true, Numpad passes through while paused.
        let paused = Context { paused: true, ..flying_ctx() };
        ctrl.update_context(paused, |_, _| true);
        assert!(!ctrl.handle_key(VK_NUMPAD8, true, |_, _| true));
    }

    #[test]
    fn retries_release_if_host_queue_was_full() {
        let mut ctrl = Controller::new(Settings::default());
        ctrl.update_context(flying_ctx(), |_, _| true);
        ctrl.handle_key(VK_NUMPAD8, true, |_, _| true);
        assert!(ctrl.injected().pitch_down);

        // Simulate host queue rejecting the release edge.
        ctrl.handle_key(VK_NUMPAD8, false, |_, _| false);
        assert!(ctrl.injected().pitch_down, "state must stay marked held until host accepts release");

        // Next tick retries and succeeds.
        let mut retried = Vec::new();
        ctrl.update_context(flying_ctx(), |k, d| {
            retried.push((k, d));
            true
        });
        assert_eq!(retried, vec![(OUT_PITCH_DOWN, false)]);
        assert!(!ctrl.injected().pitch_down);
    }

    #[test]
    fn disabling_mod_or_shutdown_releases_everything_and_passes_keys_through() {
        let mut ctrl = Controller::new(Settings::default());
        ctrl.update_context(flying_ctx(), |_, _| true);
        ctrl.handle_key(VK_NUMPAD6, true, |_, _| true);
        ctrl.handle_key(VK_D, true, |_, _| true);

        let mut emitted = Vec::new();
        ctrl.update_settings(Settings { enabled: false, ..Settings::default() }, |k, d| {
            emitted.push((k, d));
            true
        });
        assert_eq!(emitted, vec![(OUT_ROLL_RIGHT, false), (OUT_YAW_RIGHT, false)]);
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
        ctrl.update_context(flying_ctx(), |_, _| true);

        let mut emitted = Vec::new();
        // A/D stay untouched when wasd_yaw is off.
        assert!(!ctrl.handle_key(VK_A, true, |k, d| { emitted.push((k, d)); true }));
        assert!(emitted.is_empty());
        // Numpad roll still works.
        assert!(ctrl.handle_key(VK_NUMPAD4, true, |k, d| { emitted.push((k, d)); true }));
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
        assert!(ctrl.handle_key(VK_NUMPAD8, true, |k, d| { emitted.push((k, d)); true }));
        assert!(emitted.is_empty());
        // A still remaps to yaw left.
        ctrl.handle_key(VK_A, false, |_, _| true);
        assert!(ctrl.handle_key(VK_A, true, |k, d| { emitted.push((k, d)); true }));
        assert_eq!(emitted, vec![(OUT_YAW_LEFT, true)]);
    }
}
