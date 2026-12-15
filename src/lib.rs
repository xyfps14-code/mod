#![feature(
    proc_macro_hygiene
)]
#![allow(
    unused_macros,
    unused_imports
)]

use {
    smash::{
        lua2cpp::*,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::lua_const::*
    },
    smash_script::*,
    smashline::{*, Priority::*}
};
use std::sync::atomic::{AtomicU32, Ordering};

// ==========================================
// LUIGI - HOLD FORWARD AIR (separate plugin from the fireball one)
//
// Tap Attack  = normal forward air (TR4SH Rebuffed Luigi values: 7%, angle 55,
//               BKB 40, KBG 64, hitboxes on frames 7-11).
// Hold Attack = Luigi pulls his arm back (the swing freezes just before the
//               hitbox). Keep holding for HOLD_FRAMES and he finishes the move
//               as a downward chop that sends diagonally down-forward, and the
//               down taunt sound plays when it lands.
//               Let go before HOLD_FRAMES and he finishes as a normal forward air.
// ==========================================

// Frame the arm is pulled back and the swing pauses (vanilla hitbox starts on 7)
const HOLD_START_FRAME: f32 = 6.0;
// How many frames you must hold, after the pause, for the chop to come out
const HOLD_FRAMES: u32 = 12;

// ---- NORMAL (TAP) FORWARD AIR VALUES: TR4SH Rebuffed Luigi ----
// From the Rebuffed changelog: damage 8% > 7%, angle Sakurai > 55, KBG 80 > 64,
// BKB 30 > 40, hitbox duration +1 frame, autocancel and cancellable on frame 20.
// (The "+1 hitstun frame" is not included; it isn't a hitbox number I can set here.)
// This plugin replaces the whole forward air hitbox script, so these numbers
// ARE the tap forward air.
const TAP_DAMAGE: f32 = 7.0;
const TAP_ANGLE: u64 = 55;
const TAP_KBG: i32 = 64;
const TAP_BKB: i32 = 40;
const TAP_SIZE_ARM: f32 = 5.6;      // hitbox on the arm
const TAP_SIZE_SHOULDER: f32 = 3.84; // hitbox on the shoulder
const HIT_START_FRAME: f32 = 7.0;    // first hitbox frame
const HIT_END_FRAME: i32 = 12;       // hitboxes cleared on this frame (vanilla 11, +1 frame in Rebuffed)
const AUTOCANCEL_ON_FRAME: f32 = 2.0;  // landing lag starts (initial autocancel ends)
const AUTOCANCEL_OFF_FRAME: f32 = 20.0; // autocancel returns and the move becomes cancellable (Rebuffed: 20)

// false = only a HELD forward air spikes (280 angle + landing sound). Hold the input
//         past HOLD_START_FRAME of the swing, then keep holding for HOLD_FRAMES. A
//         tap is the normal forward air (the TAP_* values below).
// true  = every forward air spikes, tap or hold (useful for testing the spike).
const ALWAYS_SPIKE: bool = false;

// Chop hitbox. Angle is relative to the way Luigi faces:
// 270 = straight down, 360 = straight forward. 280 = spike, same as the Dr. Mario forward air.
const CHOP_DAMAGE: f32 = 12.0;
const CHOP_ANGLE: u64 = 280;
const CHOP_KBG: i32 = 70;
const CHOP_BKB: i32 = 35;

// Sound that plays when the chop lands. Luigi's voice files are
// vc_luigi_appeal01 / 02 / 03; I could not confirm which one is the down taunt
// sigh. If it is the wrong one, change this to appeal01 or appeal02.
const HIT_SOUND: &str = "vc_luigi_appeal03";

// Per-player state shared by the frame callback and the hitbox script.
// HOLD_STATE: 0 = not decided, 1 = holding (arm back), 2 = decided
const ZERO: AtomicU32 = AtomicU32::new(0);
static HOLD_STATE: [AtomicU32; 8] = [ZERO; 8];
static HOLD_COUNT: [AtomicU32; 8] = [ZERO; 8];
static HOLD_CHOP: [AtomicU32; 8] = [ZERO; 8];
static HIT_SFX_DONE: [AtomicU32; 8] = [ZERO; 8];

// True if the C-stick is pushed out past about half
unsafe fn cstick_pushed(boma: *mut BattleObjectModuleAccessor) -> bool {
    let cx = ControlModule::get_sub_stick_x(boma);
    let cy = ControlModule::get_sub_stick_y(boma);
    (cx * cx + cy * cy) > 0.25
}

unsafe fn slot_of(boma: *mut BattleObjectModuleAccessor) -> usize {
    (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize) & 7
}

unsafe extern "C" fn luigi_fair_hold(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let slot = slot_of(boma);

    let in_fair = StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_ATTACK_AIR
        && MotionModule::motion_kind(boma) == Hash40::new("attack_air_f").hash;

    // Not in forward air: reset everything
    if !in_fair {
        HOLD_STATE[slot].store(0, Ordering::Relaxed);
        HOLD_COUNT[slot].store(0, Ordering::Relaxed);
        HOLD_CHOP[slot].store(0, Ordering::Relaxed);
        HIT_SFX_DONE[slot].store(0, Ordering::Relaxed);
        return;
    }

    let frame = MotionModule::frame(boma);
    // Held = Attack button down, OR the C-stick still pushed out (if you do
    // aerials with the C-stick, the Attack button is never held).
    let cx = ControlModule::get_sub_stick_x(boma);
    let cy = ControlModule::get_sub_stick_y(boma);
    let cstick_held = (cx * cx + cy * cy) > 0.25; // stick pushed past about half
    let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_ATTACK) || cstick_held;

    match HOLD_STATE[slot].load(Ordering::Relaxed) {
        0 => {
            if frame >= HOLD_START_FRAME {
                if held {
                    // Pull the arm back: freeze the swing here
                    HOLD_STATE[slot].store(1, Ordering::Relaxed);
                    HOLD_COUNT[slot].store(0, Ordering::Relaxed);
                    MotionModule::set_rate(boma, 0.0);
                } else {
                    // Tapped: normal forward air, no delay
                    HOLD_STATE[slot].store(2, Ordering::Relaxed);
                }
            }
        }
        1 => {
            let count = HOLD_COUNT[slot].load(Ordering::Relaxed) + 1;
            HOLD_COUNT[slot].store(count, Ordering::Relaxed);
            if !held {
                // Let go early: finish as a normal forward air
                HOLD_STATE[slot].store(2, Ordering::Relaxed);
                MotionModule::set_rate(boma, 1.0);
            } else if count >= HOLD_FRAMES {
                // Held long enough: finish the move as the chop
                HOLD_CHOP[slot].store(1, Ordering::Relaxed);
                HOLD_STATE[slot].store(2, Ordering::Relaxed);
                MotionModule::set_rate(boma, 1.0);
            } else {
                MotionModule::set_rate(boma, 0.0);
            }
        }
        _ => {}
    }
}

// Plays the landing sound once, if the chop has connected
unsafe fn try_chop_sound(agent: &mut L2CAgentBase) {
    let slot = slot_of(agent.module_accessor);
    if (ALWAYS_SPIKE || HOLD_CHOP[slot].load(Ordering::Relaxed) != 0)
        && HIT_SFX_DONE[slot].load(Ordering::Relaxed) == 0
        && AttackModule::is_infliction_status(agent.module_accessor, *COLLISION_KIND_MASK_HIT)
    {
        HIT_SFX_DONE[slot].store(1, Ordering::Relaxed);
        macros::PLAY_SE(agent, Hash40::new(HIT_SOUND));
    }
}

unsafe extern "C" fn luigi_game_attackairf(agent: &mut L2CAgentBase) {
    // Autocancel: initial 1 frame, returns on frame 21 (Luigi vanilla)
    frame(agent.lua_state_agent, AUTOCANCEL_ON_FRAME);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }

    // Hitboxes frames 7-10
    frame(agent.lua_state_agent, HIT_START_FRAME);
    if macros::is_excute(agent) {
        let slot = slot_of(agent.module_accessor);
        // Decide here, in the hitbox script, by reading the input directly: if the
        // attack button (or C-stick) is still held when the hitbox is due, spike.
        // The pause in the frame callback just makes this the deliberate hold.
        let held_now = ControlModule::check_button_on(agent.module_accessor, *CONTROL_PAD_BUTTON_ATTACK)
            || cstick_pushed(agent.module_accessor);
        if ALWAYS_SPIKE || held_now {
            HOLD_CHOP[slot].store(1, Ordering::Relaxed);
        }
        if HOLD_CHOP[slot].load(Ordering::Relaxed) != 0 {
            // Spike: downward chop
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, 5.6, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, 3.84, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        } else {
            // Tapped or released early: vanilla forward air
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), TAP_DAMAGE, TAP_ANGLE, TAP_KBG, 0, TAP_BKB, TAP_SIZE_ARM, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), TAP_DAMAGE, TAP_ANGLE, TAP_KBG, 0, TAP_BKB, TAP_SIZE_SHOULDER, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        }
    }

    // After the hitboxes start: end them on HIT_END_FRAME and check for the landing sound
    let first = HIT_START_FRAME as i32 + 1;
    for f in first..=(first + 8) {
        frame(agent.lua_state_agent, f as f32);
        if macros::is_excute(agent) {
            if f == HIT_END_FRAME {
                AttackModule::clear_all(agent.module_accessor);
            }
            try_chop_sound(agent);
        }
    }

    frame(agent.lua_state_agent, AUTOCANCEL_OFF_FRAME);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        CancelModule::enable_cancel(agent.module_accessor);
    }
}

// ==========================================
// INSTALL HOOKS (HIGH PRIORITY)
// Plugin name differs from the Dr. Mario and Luigi fireball plugins so all can be installed.
// ==========================================
#[skyline::main(name = "z_luigi_fair")]
pub fn main() {
    Agent::new("luigi")
        .acmd("game_attackairf", luigi_game_attackairf, High)
        .on_line(Main, luigi_fair_hold)
        .install();
}
