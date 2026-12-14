// Luigi Thunderhand for vanilla Smash Ultimate (UNTESTED, NOT COMPILED).
//
// Adapted from the HDR (HewDraw Remix) Luigi neutral special scripts you pasted.
// HDR is AGPL-3.0: if you share anything built from this, it falls under that license.
//
// Needs in YOUR Cargo.toml: skyline, skyline_smash (as `smash`), smash_script, smashline.
// Needs in your mod folder (fighter/luigi/motion/body/c00/):
//   - d00specialnthunder.nuanmb
//   - d00specialairnthunder.nuanmb
//   - a motion_list.bin that registers special_n_thunder and special_air_n_thunder
//     (see the motion patch: game_script/scripts/cancel_frame 55 entries)
//
// Without those, the game will not find the special_n_thunder motion.

#![allow(unused_variables, unused_mut)]

use smash::app::sv_animcmd::{frame, wait};
use smash::app::{self, lua_bind::*, BattleObjectModuleAccessor};
use smash::lib::lua_const::*;
use smash::lua2cpp::{L2CAgentBase, L2CFighterCommon};
use smash::lib::L2CValue;
use smash::phx::{Hash40, Vector3f};
use smash_script::macros::*;
use smash_script::*;
use smashline::*;

// ---------------------------------------------------------------------------
// Helpers (replace HDR's own helper library)
// ---------------------------------------------------------------------------

unsafe fn on_ground(boma: *mut BattleObjectModuleAccessor) -> bool {
    StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
}

unsafe fn is_thunder_motion(boma: *mut BattleObjectModuleAccessor) -> bool {
    let kind = MotionModule::motion_kind(boma);
    kind == smash::hash40("special_n_thunder") || kind == smash::hash40("special_air_n_thunder")
}

// Hold window: Special must be held while neutral B is between these motion
// frames. HDR's own check_hold_input is not available in vanilla, so this is
// an approximation and may feel slightly different.
const HOLD_WINDOW_START: f32 = 10.0;
const HOLD_WINDOW_END: f32 = 14.0;

// ---------------------------------------------------------------------------
// Status script: neutral special (trigger logic)
// ---------------------------------------------------------------------------

unsafe extern "C" fn special_n_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if on_ground(boma) {
        GroundModule::correct(boma, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        MotionModule::change_motion(boma, Hash40::new("special_n"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        GroundModule::correct(boma, app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        MotionModule::change_motion(boma, Hash40::new("special_air_n"), 0.0, 1.0, false, 0.0, false, false);
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(special_n_main_loop as *const () as _))
}

unsafe extern "C" fn special_n_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    if CancelModule::is_enable_cancel(boma) {
        if fighter.sub_wait_ground_check_common(false.into()).get_bool()
            || fighter.sub_air_check_fall_common().get_bool()
        {
            return 1.into();
        }
    }

    // Hold Special early in the move to switch to Thunderhand
    if !is_thunder_motion(boma) {
        let f = MotionModule::frame(boma);
        if f >= HOLD_WINDOW_START
            && f <= HOLD_WINDOW_END
            && ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL)
        {
            let motion = if on_ground(boma) {
                Hash40::new("special_n_thunder")
            } else {
                Hash40::new("special_air_n_thunder")
            };
            MotionModule::change_motion_inherit_frame(boma, motion, -1.0, 1.0, 0.0, false, false);
        }
    }

    // Ground <-> air transitions mid-move
    if !StatusModule::is_changing(boma) && StatusModule::is_situation_changed(boma) {
        let thunder = is_thunder_motion(boma);
        if on_ground(boma) {
            GroundModule::correct(boma, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
            let motion = if thunder { Hash40::new("special_n_thunder") } else { Hash40::new("special_n") };
            MotionModule::change_motion_inherit_frame(boma, motion, -1.0, 1.0, 0.0, false, false);
        } else {
            GroundModule::correct(boma, app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
            let motion = if thunder { Hash40::new("special_air_n_thunder") } else { Hash40::new("special_air_n") };
            MotionModule::change_motion_inherit_frame(boma, motion, -1.0, 1.0, 0.0, false, false);
        }
    }

    if MotionModule::is_end(boma) {
        if on_ground(boma) {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
    }

    0.into()
}

// ---------------------------------------------------------------------------
// Thunderhand ACMD scripts (from HDR)
// ---------------------------------------------------------------------------

unsafe extern "C" fn game_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 68, 55, 0, 65, 5.0, 0.0, 9.0, 8.0, None, None, None, 0.45, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 11, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_PUNCH);
        ATTACK(agent, 1, 0, Hash40::new("top"), 9.0, 68, 55, 0, 65, 3.0, 0.0, 9.0, 2.0, None, None, None, 0.45, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 11, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_PUNCH);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe fn rand_signed_axis(tag: &str) -> f32 {
    if app::sv_math::rand(smash::hash40(tag), 1) == 0 { -1.0 } else { 1.0 }
}

unsafe extern "C" fn effect_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 5, 15, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let rx = app::sv_math::rand(smash::hash40("fighter"), 50) as f32;
        let ry = app::sv_math::rand(smash::hash40("stage"), 50) as f32;
        let rz = app::sv_math::rand(smash::hash40("luigi"), 50) as f32;
        let fx = rand_signed_axis("fighter");
        let fy = rand_signed_axis("stage");
        let fz = rand_signed_axis("luigi");
        EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 0.0 + (rx * fx), 0, 0, 0.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 120.0 + (ry * fy), 0, 0, 0.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 240.0 + (rz * fz), 0, 0, 0.5, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        FLASH(agent, 0, 0.25, 1.0, 0.7);
        EFFECT_FOLLOW(agent, Hash40::new("sys_hit_elec_s"), Hash40::new("top"), 0.0, 9.0, 8.0, 0, 90, 90, 0.4, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_sp_flash"), Hash40::new("top"), 0.0, 9.0, 8.0, 0, 90, 90, 0.5, true);
        if on_ground(boma) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, true);
            LAST_EFFECT_SET_COLOR(agent, 0.2, 0.2, 0.2);
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_luigi_attack07"));
        PLAY_SE(agent, Hash40::new("se_common_electric_hit_l"));
    }
}

unsafe extern "C" fn expression_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    if is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_55_smash"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
    }
}

// ---------------------------------------------------------------------------
// Install
// ---------------------------------------------------------------------------

#[skyline::main(name = "luigi_thunderhand")]
pub fn main() {
    Agent::new("luigi")
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, special_n_main)
        .acmd("game_specialnthunder", game_specialnthunder, Priority::Low)
        .acmd("game_specialairnthunder", game_specialnthunder, Priority::Low)
        .acmd("effect_specialnthunder", effect_specialnthunder, Priority::Low)
        .acmd("effect_specialairnthunder", effect_specialnthunder, Priority::Low)
        .acmd("sound_specialnthunder", sound_specialnthunder, Priority::Low)
        .acmd("sound_specialairnthunder", sound_specialnthunder, Priority::Low)
        .acmd("expression_specialnthunder", expression_specialnthunder, Priority::Low)
        .acmd("expression_specialairnthunder", expression_specialnthunder, Priority::Low)
        .install();
}
