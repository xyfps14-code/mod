// Luigi Thunderhand, VANILLA-ANIMATION version (UNTESTED, NOT COMPILED).
//
// No new motion, no .nuanmb files, no motion_list.bin needed.
// Luigi plays his normal neutral special animation. If Special is still held
// at the moment the fireball would be thrown (frame 16/17), he fires the
// Thunderhand electric hitboxes instead of the fireball.
//
// Hitbox values, effects and sounds adapted from HDR (AGPL-3.0). If you share
// anything built from this, it falls under that license.
//
// Cargo.toml must provide: skyline, skyline_smash (as `smash`), smash_script, smashline.
//
// This only overrides Luigi's neutral special ACMD scripts (game/effect/sound).
// It does NOT replace the status script, so vanilla movement/landing/cancel
// behavior is untouched.

#![allow(unused_variables, unused_mut)]

use smash::app::sv_animcmd::frame;
use smash::app::{self, lua_bind::*, BattleObjectModuleAccessor};
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CAgentBase;
use smash::phx::Hash40;
use smash_script::macros::*;
use smash_script::*;
use smashline::*;

unsafe fn on_ground(boma: *mut BattleObjectModuleAccessor) -> bool {
    StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
}

// Thunderhand triggers if Special is still held when the fireball would leave.
unsafe fn thunder_held(boma: *mut BattleObjectModuleAccessor) -> bool {
    ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL)
}

unsafe fn rand_signed_axis(tag: &str) -> f32 {
    if app::sv_math::rand(smash::hash40(tag), 1) == 0 { -1.0 } else { 1.0 }
}

// ---------------------------------------------------------------------------
// game_specialn: fireball OR Thunderhand hitboxes
// ---------------------------------------------------------------------------

unsafe extern "C" fn game_specialn(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        if thunder_held(boma) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 68, 55, 0, 65, 5.0, 0.0, 9.0, 8.0, None, None, None, 0.45, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 11, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("top"), 9.0, 68, 55, 0, 65, 3.0, 0.0, 9.0, 2.0, None, None, None, 0.45, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 11, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_PUNCH);
        } else {
            ArticleModule::generate_article(boma, *FIGHTER_LUIGI_GENERATE_ARTICLE_FIREBALL, false, 0);
        }
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        // Safe even when no hitboxes exist (fireball case).
        AttackModule::clear_all(boma);
    }
}

// ---------------------------------------------------------------------------
// effect_specialn: fireball effects OR Thunderhand effects
// ---------------------------------------------------------------------------

unsafe extern "C" fn effect_specialn(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    if is_excute(agent) {
        if on_ground(boma) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        if thunder_held(boma) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 5, 15, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if thunder_held(boma) {
            let rx = app::sv_math::rand(smash::hash40("fighter"), 50) as f32;
            let ry = app::sv_math::rand(smash::hash40("stage"), 50) as f32;
            let rz = app::sv_math::rand(smash::hash40("luigi"), 50) as f32;
            let fx = rand_signed_axis("fighter");
            let fy = rand_signed_axis("stage");
            let fz = rand_signed_axis("luigi");
            EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 0.0 + (rx * fx), 0, 0, 0.5, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 120.0 + (ry * fy), 0, 0, 0.5, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_mball_beam"), Hash40::new("top"), 0.0, 9.0, 8.0, 240.0 + (rz * fz), 0, 0, 0.5, true);
        } else {
            EFFECT_FOLLOW(agent, Hash40::new("luigi_fb_shoot"), Hash40::new("havel"), 0, 0, 0, -30, 0, 0, 1, true);
            FLASH(agent, 0, 1, 0, 0.353);
        }
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        if thunder_held(boma) {
            FLASH(agent, 0, 0.25, 1.0, 0.7);
            EFFECT_FOLLOW(agent, Hash40::new("sys_hit_elec_s"), Hash40::new("top"), 0.0, 9.0, 8.0, 0, 90, 90, 0.4, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_sp_flash"), Hash40::new("top"), 0.0, 9.0, 8.0, 0, 90, 90, 0.5, true);
            if on_ground(boma) {
                EFFECT_FOLLOW(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, true);
                LAST_EFFECT_SET_COLOR(agent, 0.2, 0.2, 0.2);
                LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
            }
        }
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("luigi_fb_shoot"), false, false);
    }
}

// ---------------------------------------------------------------------------
// sound_specialn
// ---------------------------------------------------------------------------

unsafe extern "C" fn sound_specialn(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = smash::app::sv_system::battle_object_module_accessor(lua_state);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        if thunder_held(boma) {
            PLAY_SE(agent, Hash40::new("vc_luigi_attack07"));
            PLAY_SE(agent, Hash40::new("se_common_electric_hit_l"));
        } else {
            PLAY_SE(agent, Hash40::new("se_luigi_special_n01"));
        }
    }
}

// ---------------------------------------------------------------------------
// Install
// ---------------------------------------------------------------------------

#[skyline::main(name = "luigi_thunderhand")]
pub fn main() {
    Agent::new("luigi")
        .acmd("game_specialn", game_specialn, Priority::Low)
        .acmd("game_specialairn", game_specialn, Priority::Low)
        .acmd("effect_specialn", effect_specialn, Priority::Low)
        .acmd("effect_specialairn", effect_specialn, Priority::Low)
        .acmd("sound_specialn", sound_specialn, Priority::Low)
        .acmd("sound_specialairn", sound_specialn, Priority::Low)
        .install();
}
