#![feature(proc_macro_hygiene)]
#![allow(unused_imports)]

use smash::phx::Hash40;
use smash::lib::{lua_const::*, L2CValue};
use smash::app::*;
use smash::app::lua_bind::*;
use smash::app::sv_animcmd::{frame, wait};
use smash::lua2cpp::L2CAgentBase;
use smash_script::*;
use smashline::*;

// Holding B at this frame of the move gives the fire instead of the fireball.
const HOLD_CHECK_FRAME: f32 = 10.0;

unsafe fn holding_b(agent: &mut L2CAgentBase) -> bool {
    ControlModule::check_button_on(agent.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL)
}

unsafe fn on_ground(agent: &mut L2CAgentBase) -> bool {
    StatusModule::situation_kind(agent.module_accessor) == *SITUATION_KIND_GROUND
}

unsafe extern "C" fn game_specialn(agent: &mut L2CAgentBase) {
    let boma = agent.module_accessor;
    frame(agent.lua_state_agent, HOLD_CHECK_FRAME);
    if !holding_b(agent) {
        // Normal fireball
        MotionModule::set_rate(boma, 4.0 / 8.0);
        frame(agent.lua_state_agent, 14.0);
        MotionModule::set_rate(boma, 1.0);
        if macros::is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_MARIO_GENERATE_ARTICLE_FIREBALL, false, 0);
        }
        frame(agent.lua_state_agent, 21.0);
        MotionModule::set_rate(boma, 28.0 / 23.0);
        frame(agent.lua_state_agent, 49.0);
        MotionModule::set_rate(boma, 1.0);
        return;
    }

    // Fire burst
    MotionModule::set_rate(boma, 1.0 / 7.0);
    frame(agent.lua_state_agent, 11.0);
    MotionModule::set_rate(boma, 1.0);
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        if !on_ground(agent) {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        }
        let speed = -0.75 * PostureModule::lr(boma);
        agent.clear_lua_stack();
        agent.push_lua_stack(&mut L2CValue::new_int(*FIGHTER_KINETIC_ENERGY_ID_STOP as u64));
        agent.push_lua_stack(&mut L2CValue::new_num(speed));
        sv_kinetic_energy::set_speed(agent.lua_state_agent);
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 50, 101, 0, 52, 3.0, 0.0, 6.5, 4.5, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PUNCH);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 14.0, 50, 101, 0, 52, 5.0, 0.0, 7.5, 10.5, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PUNCH);
    }
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 40, 100, 0, 50, 3.0, 0.0, 6.5, 4.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PUNCH);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 9.0, 40, 100, 0, 50, 5.0, 0.0, 7.5, 10.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PUNCH);
    }
    frame(agent.lua_state_agent, 21.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialn(agent: &mut L2CAgentBase) {
    let boma = agent.module_accessor;
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        if on_ground(agent) {
            macros::LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(agent.lua_state_agent, HOLD_CHECK_FRAME);
    let fire = holding_b(agent);
    let turn = if PostureModule::lr(boma) > 0.0 { 45.0 } else { -45.0 };

    if !fire {
        frame(agent.lua_state_agent, 13.0);
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("mario_fb_shoot"), Hash40::new("havel"), 0, 0, 0, 0, turn, 0, 1, true);
        }
        frame(agent.lua_state_agent, 15.0);
        if macros::is_excute(agent) {
            macros::FLASH(agent, 1, 0, 0, 0.353);
        }
        frame(agent.lua_state_agent, 17.0);
        if macros::is_excute(agent) {
            macros::COL_NORMAL(agent);
        }
        frame(agent.lua_state_agent, 40.0);
        if macros::is_excute(agent) {
            macros::EFFECT_OFF_KIND(agent, Hash40::new("mario_fb_shoot"), false, false);
        }
        return;
    }

    frame(agent.lua_state_agent, 10.5);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 6, 11, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("mario_fb_shoot"), Hash40::new("havel"), 0, 0, 0, 0, turn, 0, 0.55, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("mario_fb_shoot"), Hash40::new("haver"), 0, 0, 0, 0, turn, 0, 0.55, true);
        if on_ground(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, true);
            macros::LAST_EFFECT_SET_COLOR(agent, 0.2, 0.2, 0.2);
        }
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::FLASH(agent, 1, 0, 0, 0.35);
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 7.5, 10.5, 0, 0, 0, 0.26, true);
        macros::LAST_EFFECT_SET_COLOR(agent, 0.65, 0.2, 0.08);
        macros::LAST_EFFECT_SET_RATE(agent, 0.75);
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 6.0, 10.5, 0, 0, 0, 0.9, true);
        macros::LAST_EFFECT_SET_RATE(agent, 0.55);
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5.0, 10.5, 0, 0, 0, 0.9, true);
        macros::LAST_EFFECT_SET_RATE(agent, 0.55);
        EffectModule::enable_sync_init_pos_last(boma);
        if on_ground(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, true);
            macros::LAST_EFFECT_SET_COLOR(agent, 0.2, 0.2, 0.2);
            macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(agent.lua_state_agent, 17.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::FLASH(agent, 1, 0, 0, 0.75);
        macros::EFFECT_OFF_KIND(agent, Hash40::new("sys_bomb_a"), false, false);
    }
    frame(agent.lua_state_agent, 21.0);
    if macros::is_excute(agent) {
        macros::FLASH(agent, 1, 0, 0, 0.35);
    }
    frame(agent.lua_state_agent, 24.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
    }
    frame(agent.lua_state_agent, 30.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("mario_fb_shoot"), false, false);
    }
}

unsafe extern "C" fn sound_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, HOLD_CHECK_FRAME);
    let fire = holding_b(agent);
    frame(agent.lua_state_agent, if fire { 14.0 } else { 13.0 });
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_mario_special_n01"));
        if fire {
            macros::PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
            macros::PLAY_SE(agent, Hash40::new("vc_mario_attack07"));
        }
    }
}

unsafe extern "C" fn expression_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_explosion"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
    }
}

#[skyline::main(name = "mario_neutralspecial")]
pub fn main() {
    Agent::new("mario")
        .game_acmd("game_specialn", game_specialn, Priority::Default)
        .game_acmd("game_specialairn", game_specialn, Priority::Default)
        .effect_acmd("effect_specialn", effect_specialn, Priority::Default)
        .effect_acmd("effect_specialairn", effect_specialn, Priority::Default)
        .sound_acmd("sound_specialn", sound_specialn, Priority::Default)
        .sound_acmd("sound_specialairn", sound_specialn, Priority::Default)
        .expression_acmd("expression_specialn", expression_specialn, Priority::Default)
        .expression_acmd("expression_specialairn", expression_specialn, Priority::Default)
        .install();
}
