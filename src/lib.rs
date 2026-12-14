#![allow(unused_imports)]
#![allow(non_snake_case)]

use smash::app::lua_bind::*;
use smash::app::ArticleOperationTarget;
use smash::app::sv_animcmd::{frame, wait};
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CAgentBase;
use smash::phx::Hash40;
use smash_script::macros;
use smashline::*;

// Thunderhand data
const DAMAGE: f32 = 9.0;
const ANGLE: u64 = 68;
const KB_GROWTH: i32 = 55;
const BASE_KB: i32 = 65;
const START_FRAME: f32 = 17.0;
const END_FRAME: f32 = 21.0;

// Hold window: B must be held on any frame from HOLD_START to HOLD_END.
const HOLD_START: i32 = 10;
const HOLD_END: i32 = 14;

unsafe extern "C" fn luigi_thunderhand_game(fighter: &mut L2CAgentBase) {
    let lua_state = fighter.lua_state_agent;
    let boma = fighter.module_accessor;

    // Check the hold window frame by frame.
    let mut held = false;
    for f in HOLD_START..=HOLD_END {
        frame(lua_state, f as f32);
        if macros::is_excute(fighter) {
            if ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL) {
                held = true;
            }
        }
    }

    if held {
        // Thunderhand
        frame(lua_state, START_FRAME);
        if macros::is_excute(fighter) {
            macros::ATTACK(
                fighter, 0, 0, Hash40::new("top"),
                DAMAGE, ANGLE, KB_GROWTH, 0, BASE_KB,
                4.5, 0.0, 9.0, 8.0, None, None, None,
                1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0,
                false, false, false, false, true,
                *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false,
                Hash40::new("collision_attr_paralyze"),
                *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_PUNCH,
            );
            macros::ATTACK(
                fighter, 1, 0, Hash40::new("top"),
                DAMAGE, ANGLE, KB_GROWTH, 0, BASE_KB,
                4.0, 0.0, 9.0, 14.0, None, None, None,
                1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0,
                false, false, false, false, true,
                *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false,
                Hash40::new("collision_attr_paralyze"),
                *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_PUNCH,
            );
        }
        wait(lua_state, END_FRAME - START_FRAME);
        if macros::is_excute(fighter) {
            AttackModule::clear_all(boma);
        }
    } else {
        // Tap: vanilla-style fireball (UNVERIFIED, see notes)
        frame(lua_state, 16.0);
        if macros::is_excute(fighter) {
            ArticleModule::generate_article(boma, *FIGHTER_LUIGI_GENERATE_ARTICLE_FIREBALL, false, -1);
            ArticleModule::shoot_exist(
                boma,
                *FIGHTER_LUIGI_GENERATE_ARTICLE_FIREBALL,
                ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST),
                false,
            );
        }
    }
}

#[skyline::main(name = "z_custom_overrides")]
pub fn main() {
    Agent::new("luigi")
        .acmd("game_specialn", luigi_thunderhand_game, Priority::Low)
        .acmd("game_specialairn", luigi_thunderhand_game, Priority::Low)
        .install();
}
