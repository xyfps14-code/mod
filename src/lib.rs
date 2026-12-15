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
// Tap Attack  = normal forward air (vanilla Luigi data from SmashWiki: hitboxes
//               on frames 7-10, 8%, angle 361, BKB 30, KBG 80).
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

// Chop hitbox. Angle is relative to the way Luigi faces:
// 270 = straight down, 360 = straight forward, 315 = halfway (down-forward).
const CHOP_DAMAGE: f32 = 12.0;
const CHOP_ANGLE: u64 = 315;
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
    let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_ATTACK);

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
    if HOLD_CHOP[slot].load(Ordering::Relaxed) != 0
        && HIT_SFX_DONE[slot].load(Ordering::Relaxed) == 0
        && AttackModule::is_infliction_status(agent.module_accessor, *COLLISION_KIND_MASK_HIT)
    {
        HIT_SFX_DONE[slot].store(1, Ordering::Relaxed);
        macros::PLAY_SE(agent, Hash40::new(HIT_SOUND));
    }
}

unsafe extern "C" fn luigi_game_attackairf(agent: &mut L2CAgentBase) {
    // Autocancel: initial 1 frame, returns on frame 21 (Luigi vanilla)
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }

    // Hitboxes frames 7-10
    frame(agent.lua_state_agent, 7.0);
    if macros::is_excute(agent) {
        let slot = slot_of(agent.module_accessor);
        if HOLD_CHOP[slot].load(Ordering::Relaxed) != 0 {
            // Held: downward chop
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, 5.6, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), CHOP_DAMAGE, CHOP_ANGLE, CHOP_KBG, 0, CHOP_BKB, 3.84, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        } else {
            // Tapped or released early: vanilla forward air
            macros::ATTACK(agent, 0, 0, Hash40::new("arml"), 8.0, 361, 80, 0, 30, 5.6, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
            macros::ATTACK(agent, 1, 0, Hash40::new("shoulderl"), 8.0, 361, 80, 0, 30, 3.84, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        }
    }

    // Frames 8-16: end the hitboxes on frame 11 and check for the landing sound
    for f in 8..=16 {
        frame(agent.lua_state_agent, f as f32);
        if macros::is_excute(agent) {
            if f == 11 {
                AttackModule::clear_all(agent.module_accessor);
            }
            try_chop_sound(agent);
        }
    }

    frame(agent.lua_state_agent, 21.0);
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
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
