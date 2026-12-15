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
// Tap  = normal forward air (TR4SH Rebuffed Luigi values).
// Hold = Luigi freezes almost completely with the arm back (and flashes so you
//        can see the hold registered). Keep holding until the freeze ends and he
//        finishes the move as an outward chop spike. Let go early and he
//        finishes as a normal forward air.
//
// NOTE: vanilla forward air has no separate wind-up animation. The "pull-back" is
// the move's own arm-back pose held in near-freeze. A true new pull-back
// animation would need a custom .nuanmb.
// ==========================================

// ---- HOLD ----
const HOLD_START_FRAME: f32 = 6.0;
// Animation speed while holding. Near-freeze so the pose is clearly visible.
const CHARGE_RATE: f32 = 0.1;
// Script frames you must keep holding. Real time = CHARGE_STEPS / CHARGE_RATE
// frames, so 2 steps at 0.1 = 20 frames of holding.
const CHARGE_STEPS: u32 = 2;
// Tint while holding so you can see the hold registered (turn off if it fails to build)
const SHOW_HOLD_FLASH: bool = true;

// ---- NORMAL (TAP) FORWARD AIR VALUES: TR4SH Rebuffed Luigi ----
const TAP_DAMAGE: f32 = 7.0;
const TAP_ANGLE: u64 = 55;
const TAP_KBG: i32 = 64;
const TAP_BKB: i32 = 40;
const TAP_SIZE_ARM: f32 = 5.6;
const TAP_SIZE_SHOULDER: f32 = 3.84;
const HIT_START_FRAME: f32 = 7.0;
const HIT_END_FRAME: i32 = 12;
const AUTOCANCEL_ON_FRAME: f32 = 2.0;
const AUTOCANCEL_OFF_FRAME: f32 = 20.0;

// ---- CHOP (HELD) HITBOX ----
// 270 = straight down, 360 = straight forward. 315 = outward spike.
const CHOP_DAMAGE: f32 = 12.0;
const CHOP_ANGLE: u64 = 315;
const CHOP_KBG: i32 = 70;
const CHOP_BKB: i32 = 35;

// Extra sound played once when the chop lands, on top of the hitbox's own sound.
// I could not confirm the exact name of Luigi's down taunt hit sound, so this is a
// guess. A wrong name just plays nothing. Replace it with the real name if you
// find it (a sound viewer will show it).
const HIT_SOUND: &str = "";

// true = every forward air does the chop with no hold (testing only).
const ALWAYS_SPIKE: bool = false;

const ZERO: AtomicU32 = AtomicU32::new(0);
static CHOP_ACTIVE: [AtomicU32; 8] = [ZERO; 8];
static HIT_SFX_DONE: [AtomicU32; 8] = [ZERO; 8];

unsafe fn slot_of(boma: *mut BattleObjectModuleAccessor) -> usize {
    (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize) & 7
}

unsafe fn cstick_pushed(boma: *mut BattleObjectModuleAccessor) -> bool {
    let cx = ControlModule::get_sub_stick_x(boma);
    let cy = ControlModule::get_sub_stick_y(boma);
    (cx * cx + cy * cy) > 0.25
}

unsafe fn input_held(boma: *mut BattleObjectModuleAccessor) -> bool {
    ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_ATTACK) || cstick_pushed(boma)
}

// Plays the extra sound once per swing when the chop connects.
// Checks both hit and shield so the sound isn't missed.
unsafe fn try_chop_sound(agent: &mut L2CAgentBase) {
    if HIT_SOUND.is_empty() {
        return;
    }
    let slot = slot_of(agent.module_accessor);
    if CHOP_ACTIVE[slot].load(Ordering::Relaxed) != 0
        && HIT_SFX_DONE[slot].load(Ordering::Relaxed) == 0
        && AttackModule::is_infliction_status(
            agent.module_accessor,
            *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD,
        )
    {
        HIT_SFX_DONE[slot].store(1, Ordering::Relaxed);
        macros::PLAY_SE(agent, Hash40::new(HIT_SOUND));
    }
}

unsafe extern "C" fn luigi_game_attackairf(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, AUTOCANCEL_ON_FRAME);
    if macros::is_excute(agent) {
        let slot = slot_of(agent.module_accessor);
        CHOP_ACTIVE[slot].store(0, Ordering::Relaxed);
        HIT_SFX_DONE[slot].store(0, Ordering::Relaxed);
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }

    // ---- Hold check: input must be down on every frame from 3 to HOLD_START_FRAME ----
    let mut released_early = false;
    let start = AUTOCANCEL_ON_FRAME as i32 + 1;
    for f in start..(HOLD_START_FRAME as i32) {
        frame(agent.lua_state_agent, f as f32);
        if macros::is_excute(agent) {
            if !input_held(agent.module_accessor) {
                released_early = true;
            }
        }
    }

    // ---- Pull-back: near-freeze on the arm-back pose while the input is held ----
    frame(agent.lua_state_agent, HOLD_START_FRAME);
    let mut charging = false;
    if macros::is_excute(agent) {
        charging = !released_early && input_held(agent.module_accessor);
        if charging {
            macros::FT_MOTION_RATE(agent, CHARGE_RATE);
            // Set it directly as well, in case the macro alone doesn't take
            MotionModule::set_rate(agent.module_accessor, CHARGE_RATE);
            if SHOW_HOLD_FLASH {
                macros::FLASH(agent, 1.0, 0.9, 0.2, 0.35);
            }
        }
    }
    if charging {
        let mut completed = true;
        for _ in 0..CHARGE_STEPS {
            wait(agent.lua_state_agent, 1.0);
            if macros::is_excute(agent) {
                if !input_held(agent.module_accessor) {
                    completed = false;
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
            MotionModule::set_rate(agent.module_accessor, 1.0);
            if SHOW_HOLD_FLASH {
                macros::COL_NORMAL(agent);
            }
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
            // Held: outward chop spike. Loud (L) kick-type hit sound so it is audible.
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, TAP_SIZE_ARM, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, TAP_SIZE_SHOULDER, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        } else {
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), TAP_DAMAGE, TAP_ANGLE, TAP_KBG, 0, TAP_BKB, TAP_SIZE_ARM, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), TAP_DAMAGE, TAP_ANGLE, TAP_KBG, 0, TAP_BKB, TAP_SIZE_SHOULDER, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        }
    }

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

#[skyline::main(name = "z_luigi_fair")]
pub fn main() {
    Agent::new("luigi")
        .acmd("game_attackairf", luigi_game_attackairf, High)
        .install();
}
