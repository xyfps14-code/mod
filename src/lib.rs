//! Luigi Thunderhand for vanilla Ultimate - port of HDR's neutral special.
//! Needs: the two d00special*nthunder.nuanmb files in Luigi's motion folder AND the two
//! motion entries (motion_patch_thunderhand.yaml) merged into Luigi's motion_list.bin.
//! UNTESTED. Based on HDR scripts (AGPL-3.0: keep that license if you share this).

use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::lib::L2CValue;
use smash::lua2cpp::{L2CAgentBase, L2CFighterCommon};
use smash::phx::Hash40;
use smash_script::macros::*;
use smash_script::*;
use smashline::*;

// ---------------- status: hold Special early in neutral B -> Thunderhand ----------------

unsafe fn is_thunder_motion(fighter: &mut L2CFighterCommon) -> bool {
    let kind = MotionModule::motion_kind(fighter.module_accessor);
    kind == Hash40::new("special_n_thunder").hash || kind == Hash40::new("special_air_n_thunder").hash
}

unsafe fn on_ground(fighter: &mut L2CFighterCommon) -> bool {
    StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_GROUND
}

unsafe extern "C" fn special_n_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if on_ground(fighter) {
        GroundModule::correct(fighter.module_accessor, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        MotionModule::change_motion(fighter.module_accessor, Hash40::new("special_n"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        GroundModule::correct(fighter.module_accessor, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_FALL);
        MotionModule::change_motion(fighter.module_accessor, Hash40::new("special_air_n"), 0.0, 1.0, false, 0.0, false, false);
    }
    fighter.main_shift(special_n_main_loop)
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

    // Simplified hold check: Special still held between frames 10 and 14 of the fireball motion.
    let frame = MotionModule::frame(boma);
    if !is_thunder_motion(fighter)
        && frame >= 10.0
        && frame < 14.0
        && ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL)
    {
        let motion = if on_ground(fighter) { Hash40::new("special_n_thunder") } else { Hash40::new("special_air_n_thunder") };
        MotionModule::change_motion_inherit_frame(boma, motion, -1.0, 1.0, 0.0, false, false);
    }

    if !StatusModule::is_changing(boma) && StatusModule::is_situation_changed(boma) {
        let thunder = is_thunder_motion(fighter);
        if on_ground(fighter) {
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
            let motion = if thunder { Hash40::new("special_n_thunder") } else { Hash40::new("special_n") };
            MotionModule::change_motion_inherit_frame(boma, motion, -1.0, 1.0, 0.0, false, false);
        } else {
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
            let motion = if thunder { Hash40::new("special_air_n_thunder") } else { Hash40::new("special_air_n") };
            MotionModule::change_motion_inherit_frame(boma, motion, -1.0, 1.0, 0.0, false, false);
        }
    }

    if MotionModule::is_end(boma) {
        if on_ground(fighter) {
            StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_WAIT, false);
        } else {
            StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_FALL, false);
        }
    }
    0.into()
}

// ---------------- Thunderhand scripts (from HDR) ----------------

unsafe extern "C" fn game_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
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

unsafe extern "C" fn effect_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 5, 15, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let rx = smash::app::sv_math::rand(Hash40::new("fighter").hash, 50) as f32;
        let ry = smash::app::sv_math::rand(Hash40::new("stage").hash, 50) as f32;
        let rz = smash::app::sv_math::rand(Hash40::new("luigi").hash, 50) as f32;
        let fx = if smash::app::sv_math::rand(Hash40::new("fighter").hash, 1) == 0 { -1.0 } else { 1.0 };
        let fy = if smash::app::sv_math::rand(Hash40::new("stage").hash, 1) == 0 { -1.0 } else { 1.0 };
        let fz = if smash::app::sv_math::rand(Hash40::new("luigi").hash, 1) == 0 { -1.0 } else { 1.0 };
        EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 0.0 + (rx * fx), 0, 0, 0.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 120.0 + (ry * fy), 0, 0, 0.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 240.0 + (rz * fz), 0, 0, 0.5, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        FLASH(agent, 0, 0.25, 1.0, 0.7);
        EFFECT_FOLLOW(agent, Hash40::new("sys_hit_elec_s"), Hash40::new("top"), 0.0, 9.0, 8.0, 0, 90, 90, 0.4, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_sp_flash"), Hash40::new("top"), 0.0, 9.0, 8.0, 0, 90, 90, 0.5, true);
        if agent.is_situation(*SITUATION_KIND_GROUND) {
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
    frame(lua_state, 17.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_luigi_attack07"));
        PLAY_SE(agent, Hash40::new("se_common_electric_hit_l"));
    }
}

unsafe extern "C" fn expression_specialnthunder(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_55_smash"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
    }
}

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
