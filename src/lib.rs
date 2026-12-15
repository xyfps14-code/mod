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
// Tap  = normal forward air (TR4SH Rebuffed Luigi values: 7%, angle 55,
//        BKB 40, KBG 64, hitboxes on frames 7-11).
// Hold = Luigi pulls his arm back in slow motion. Keep holding the input until
//        the pull-back finishes and he finishes the move as an outward chop spike
//        with the down taunt (kick) hit sound. Let go early and he finishes as a
//        normal forward air instead, so a normal press never spikes by accident.
//
// Everything happens inside the forward air hitbox script (no frame callback):
// the pull-back slows the animation with FT_MOTION_RATE, which slows the script
// along with it, so the hitbox waits for the hold.
// ==========================================

// ---- HOLD ----
// Script frame where the pull-back starts. Must be before HIT_START_FRAME.
const HOLD_START_FRAME: f32 = 6.0;
// Animation speed while holding (0.25 = quarter speed, so the arm visibly pulls back)
const CHARGE_RATE: f32 = 0.25;
// How many script frames you must keep holding. Real time = CHARGE_STEPS / CHARGE_RATE
// frames, so 4 steps at 0.25 speed = 16 frames of holding.
const CHARGE_STEPS: u32 = 4;

// ---- NORMAL (TAP) FORWARD AIR VALUES: TR4SH Rebuffed Luigi ----
// Damage 8% > 7%, angle Sakurai > 55, KBG 80 > 64, BKB 30 > 40, hitbox duration
// +1 frame, autocancel and cancellable on frame 20. (The "+1 hitstun frame" is
// not included; it isn't a hitbox number I can set here.)
const TAP_DAMAGE: f32 = 7.0;
const TAP_ANGLE: u64 = 55;
const TAP_KBG: i32 = 64;
const TAP_BKB: i32 = 40;
const TAP_SIZE_ARM: f32 = 5.6;       // hitbox on the arm
const TAP_SIZE_SHOULDER: f32 = 3.84; // hitbox on the shoulder
const HIT_START_FRAME: f32 = 7.0;    // first hitbox frame
const HIT_END_FRAME: i32 = 12;       // hitboxes cleared on this frame (vanilla 11, +1 in Rebuffed)
const AUTOCANCEL_ON_FRAME: f32 = 2.0;   // landing lag starts (initial autocancel ends)
const AUTOCANCEL_OFF_FRAME: f32 = 20.0; // autocancel returns and the move becomes cancellable

// ---- CHOP (HELD) HITBOX ----
// Angle is relative to the way Luigi faces: 270 = straight down, 360 = straight
// forward. 315 = halfway, an outward spike. Raise toward 330-340 for more outward,
// lower toward 290 for more down.
const CHOP_DAMAGE: f32 = 12.0;
const CHOP_ANGLE: u64 = 315;
const CHOP_KBG: i32 = 70;
const CHOP_BKB: i32 = 35;

// The chop hitboxes use the same hit sound as Luigi's down taunt (small kick).
// Optional extra sound played once when the chop lands. Leave "" for none. Luigi's
// voice files are vc_luigi_appeal01 / 02 / 03 (I could not confirm which one is
// the down taunt sigh).
const HIT_SOUND: &str = "";

// true = every forward air does the chop with no hold (testing only).
const ALWAYS_SPIKE: bool = false;

// Per-player flags shared across the script
const ZERO: AtomicU32 = AtomicU32::new(0);
static CHOP_ACTIVE: [AtomicU32; 8] = [ZERO; 8];
static HIT_SFX_DONE: [AtomicU32; 8] = [ZERO; 8];

unsafe fn slot_of(boma: *mut BattleObjectModuleAccessor) -> usize {
    (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize) & 7
}

// True if the C-stick is pushed out past about half
unsafe fn cstick_pushed(boma: *mut BattleObjectModuleAccessor) -> bool {
    let cx = ControlModule::get_sub_stick_x(boma);
    let cy = ControlModule::get_sub_stick_y(boma);
    (cx * cx + cy * cy) > 0.25
}

// Attack button down, or the C-stick still pushed out (for C-stick aerials)
unsafe fn input_held(boma: *mut BattleObjectModuleAccessor) -> bool {
    ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_ATTACK) || cstick_pushed(boma)
}

// Optional extra sound, played once when the chop connects
unsafe fn try_chop_sound(agent: &mut L2CAgentBase) {
    if HIT_SOUND.is_empty() {
        return;
    }
    let slot = slot_of(agent.module_accessor);
    if CHOP_ACTIVE[slot].load(Ordering::Relaxed) != 0
        && HIT_SFX_DONE[slot].load(Ordering::Relaxed) == 0
        && AttackModule::is_infliction_status(agent.module_accessor, *COLLISION_KIND_MASK_HIT)
    {
        HIT_SFX_DONE[slot].store(1, Ordering::Relaxed);
        macros::PLAY_SE(agent, Hash40::new(HIT_SOUND));
    }
}

unsafe extern "C" fn luigi_game_attackairf(agent: &mut L2CAgentBase) {
    // Autocancel: initial 1 frame
    frame(agent.lua_state_agent, AUTOCANCEL_ON_FRAME);
    if macros::is_excute(agent) {
        let slot = slot_of(agent.module_accessor);
        CHOP_ACTIVE[slot].store(0, Ordering::Relaxed);
        HIT_SFX_DONE[slot].store(0, Ordering::Relaxed);
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }

    // ---- Hold check: pull the arm back in slow motion while the input is held ----
    frame(agent.lua_state_agent, HOLD_START_FRAME);
    let mut charging = false;
    if macros::is_excute(agent) {
        charging = input_held(agent.module_accessor);
        if charging {
            macros::FT_MOTION_RATE(agent, CHARGE_RATE);
        }
    }
    if charging {
        let mut completed = true;
        for _ in 0..CHARGE_STEPS {
            wait(agent.lua_state_agent, 1.0);
            if macros::is_excute(agent) {
                if !input_held(agent.module_accessor) {
                    completed = false; // let go early: normal forward air
                }
            }
            if !completed {
                break;
            }
        }
        if macros::is_excute(agent) {
            if completed {
                let slot = slot_of(agent.module_accessor);
                CHOP_ACTIVE[slot].store(1, Ordering::Relaxed);
            }
            macros::FT_MOTION_RATE(agent, 1.0);
        }
    }

    // ---- Hitboxes ----
    frame(agent.lua_state_agent, HIT_START_FRAME);
    if macros::is_excute(agent) {
        let slot = slot_of(agent.module_accessor);
        if ALWAYS_SPIKE {
            CHOP_ACTIVE[slot].store(1, Ordering::Relaxed);
        }
        if CHOP_ACTIVE[slot].load(Ordering::Relaxed) != 0 {
            // Held: outward chop spike, with the down taunt (small kick) hit sound
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, TAP_SIZE_ARM, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, TAP_SIZE_SHOULDER, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_PUNCH);
        } else {
            // Tapped or released early: Rebuffed Luigi forward air
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), TAP_DAMAGE, TAP_ANGLE, TAP_KBG, 0, TAP_BKB, TAP_SIZE_ARM, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), TAP_DAMAGE, TAP_ANGLE, TAP_KBG, 0, TAP_BKB, TAP_SIZE_SHOULDER, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        }
    }

    // After the hitboxes start: end them on HIT_END_FRAME and check the optional sound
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

    // Autocancel returns and the move becomes cancellable (Rebuffed: frame 20)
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
        .install();
}
