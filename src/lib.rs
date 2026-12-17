#![feature(proc_macro_hygiene)]
#![allow(unused_macros, unused_imports, unused_variables)]

// ==========================================================================
// EXO LUIGI - NORMAL MOVES, as one file.   UNTESTED (not built here).
//
// These are the hitbox scripts from Smash Bros EXO 0.9.4's Luigi crate
// (fighters/luigi/src/acmd), copied unchanged except:
//   - they register at High priority, so they win over vanilla Luigi and over
//     Rebuffed's Luigi scripts
//   - no costume filter (applies to every Luigi slot)
//   - the float ("scuttle jump") scripts are left out, because they need EXO's
//     custom float status
//
// INCLUDED: dash attack, utilt, dtilt, smashes, aerials, throws.
// NOT INCLUDED (they need EXO's custom statuses, engine patches and files):
//   neutral/side/up/down special, Poltergust and plunger moves, float, win poses.
// Credit: Smash Bros EXO (phazoganon and contributors).
// ==========================================================================

use {
    smash::{
        app::{
            ArticleOperationTarget,
            AttackHeight,
            HitStatus,
            lua_bind::*,
            sv_animcmd::{
                frame,
                wait
            }
        },
        lib::lua_const::*,
        lua2cpp::*,
        phx::{Hash40, Vector3f},
    },
    smash_script::{
        macros::{
            ATTACK_ABS,
            *
        },
        *
    },
    smashline::{
        *,
        Priority::High
    },
};

// The one EXO-defined constant the normal moves use (from exo-var/consts.rs)
pub const FIGHTER_INSTANCE_WORK_ID_FLAG_CAN_GATLING: LuaConst = LuaConst::new(0x2000011E);

mod grounded {
    use super::*;

    //Dash Attack ACMD
    unsafe extern "C" fn ssbexo_luigi_dash_attack_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 4.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 0, 10, 0, 38, 3.6, 0.0, 8.2, 8.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 0, 10, 0, 60, 4.0, 0.0, 8.2, 2.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            WorkModule::off_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_CAN_GATLING);
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 8.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 0, 10, 0, 38, 3.6, 0.0, 8.2, 8.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 0, 10, 0, 60, 4.0, 0.0, 8.2, 2.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 0, 10, 0, 38, 3.6, 0.0, 8.2, 8.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 0, 10, 0, 60, 4.0, 0.0, 8.2, 2.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 16.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 15, 10, 0, 24, 3.6, 0.0, 8.2, 8.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 10, 10, 0, 48, 4.0, 0.0, 8.2, 2.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 25.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 361, 128, 0, 60, 5.0, 0.0, 8.0, 12.0, None, None, None, 2.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("top"), 4.0, 361, 128, 0, 60, 4.0, 0.0, 8.0, 5.0, None, None, None, 2.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_LUIGI_ATTACKDASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    pub fn install() {
        Agent::new("luigi")
        .acmd("game_attackdash", ssbexo_luigi_dash_attack_acmd, High)
        .install()
        ;
    }
}

mod tilts {
    use super::*;

    //Up Tilt ACMD
    unsafe extern "C" fn ssbexo_luigi_up_tilt_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 5.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("neck"), 5.0, 80, 120, 0, 38, 3.3, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_coin"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_COIN, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("arml"), 5.0, 80, 120, 0, 38, 4.3, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_coin"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_COIN, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 2, 0, Hash40::new("handl"), 5.0, 80, 120, 0, 38, 4.8, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_coin"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_COIN, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 6.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    //Down Tilt ACMD
    unsafe extern "C" fn ssbexo_luigi_down_tilt_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 5.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("kneer"), 5.0, 361, 72, 0, 32, 4.8, 3.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_KAMEHIT, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("legr"), 5.0, 361, 72, 0, 32, 3.8, 2.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_KAMEHIT, *ATTACK_REGION_KICK);
            AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_LOW), false);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    pub fn install() {
        Agent::new("luigi")
        .acmd("game_attackhi3", ssbexo_luigi_up_tilt_acmd, High)
        .acmd("game_attacklw3", ssbexo_luigi_down_tilt_acmd, High)
        .install()
        ;
    }
}

mod smashes {
    use super::*;

    //Forward Smash ACMD
    unsafe extern "C" fn ssbexo_luigi_forward_smash_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 5.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("shoulderl"), 15.0, 45, 121, 0, 20, 3.8, 8.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("shoulderl"), 15.0, 45, 121, 0, 20, 4.3, 2.5, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_LUIGI_SMASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    //Forward Smash Hi ACMD
    unsafe extern "C" fn ssbexo_luigi_forward_smash_hi_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 12.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("shoulderl"), 15.0, 65, 121, 0, 20, 3.8, 8.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("shoulderl"), 15.0, 65, 121, 0, 20, 4.3, 2.5, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_LUIGI_SMASH, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    //Forward Smash Lw ACMD
    unsafe extern "C" fn ssbexo_luigi_forward_smash_lw_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 12.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("shoulderl"), 15.0, 40, 116, 0, 20, 3.8, 8.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("shoulderl"), 15.0, 40, 116, 0, 20, 4.3, 2.5, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_LUIGI_SMASH, *ATTACK_REGION_PUNCH);
            AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_LOW), false);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    //Up Smash ACMD
    unsafe extern "C" fn ssbexo_luigi_up_smash_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 7.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
        }
        frame(lua_state, 9.0);
        if is_excute(agent) {
            HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_XLU);
            HIT_NODE(agent, Hash40::new("snout"), *HIT_STATUS_XLU);
            ATTACK(agent, 0, 0, Hash40::new("head"), 14.0, 110, 98, 0, 35, 4.8, 2.8, -1.2, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_HEAD);
            ATTACK(agent, 1, 0, Hash40::new("hip"), 12.0, 110, 98, 0, 35, 4.0, 4.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_HEAD);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            HitModule::set_status_all(boma, HitStatus(*HIT_STATUS_NORMAL), 0);
            AttackModule::clear_all(boma);
        }
    }

    //Down Smash ACMD
    unsafe extern "C" fn ssbexo_luigi_down_smash_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 3.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
        }
        frame(lua_state, 6.0);
        if is_excute(agent) {
            ATTACK(agent, 1, 0, Hash40::new("top"), 14.0, 120, 65, 0, 50, 4.5, 0.0, 3.6, 11.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 120, 65, 0, 50, 4.0, 0.0, 3.6, 6.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_add_reaction_frame_revised(boma, 1, 8.0, false);
            AttackModule::set_add_reaction_frame_revised(boma, 0, 8.0, false);
            AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_LOW), false);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 14.0);
        if is_excute(agent) {
            ATTACK(agent, 1, 0, Hash40::new("top"), 14.0, 87, 65, 0, 50, 4.5, 0.0, 3.6, -10.8, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 87, 65, 0, 50, 4.0, 0.0, 3.6, -6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_LOW), false);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    pub fn install() {
        Agent::new("luigi")
        .acmd("game_attacks4", ssbexo_luigi_forward_smash_acmd, High)
        .acmd("game_attacks4hi", ssbexo_luigi_forward_smash_hi_acmd, High)
        .acmd("game_attacks4lw", ssbexo_luigi_forward_smash_lw_acmd, High)
        .acmd("game_attackhi4", ssbexo_luigi_up_smash_acmd, High)
        .acmd("game_attacklw4", ssbexo_luigi_down_smash_acmd, High)
        .install()
        ;
    }
}

mod aerials {
    use super::*;

    //Nair ACMD
    unsafe extern "C" fn ssbexo_luigi_nair_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
        frame(lua_state, 4.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 9.0, 75, 65, 0, 40, 4.0, 1.2, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("kneel"), 9.0, 75, 65, 0, 40, 5.0, 3.2, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
        frame(lua_state, 9.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 6.0, 75, 55, 0, 30, 4.0, 1.2, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("kneel"), 6.0, 75, 55, 0, 30, 5.0, 3.2, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
        frame(lua_state, 18.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 37.0);
        if is_excute(agent) {
            WorkModule::off_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
    }

    //Nair Effect
    unsafe extern "C" fn ssbexo_luigi_nair_effect(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("sys_attack_arc_b"), Hash40::new("sys_attack_arc_b"), Hash40::new("top"), -1, 8.5, 0.5, 0, -75, 100, 0.85, true, *EF_FLIP_YZ);
        }
    }

    //Nair Sound
    unsafe extern "C" fn ssbexo_luigi_nair_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 5.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_punch_kick_swing_l"));
            PLAY_SEQUENCE(agent, Hash40::new("seq_luigi_rnd_attack"));
        }
    }

    //Nair Expression
    unsafe extern "C" fn ssbexo_luigi_nair_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            ItemModule::set_have_item_visibility(boma, false, 0);
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_nohits"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
        frame(lua_state, 5.0);
        if is_excute(agent) {
            RUMBLE_HIT(agent, Hash40::new("rbkind_attacks"), 0);
        }
    }

    //Fair ACMD
    unsafe extern "C" fn ssbexo_luigi_fair_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 2.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("arml"), 8.0, 361, 75, 0, 30, 5.6, 3.4, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
            ATTACK(agent, 1, 0, Hash40::new("shoulderl"), 8.0, 361, 75, 0, 30, 3.84, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 21.0);
        if is_excute(agent) {
            WorkModule::off_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
    }

    //Uair ACMD
    unsafe extern "C" fn ssbexo_luigi_uair_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 2.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
        frame(lua_state, 5.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("legr"), 11.0, 35, 45, 0, 42, 4.0, 1.2, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("kneer"), 11.0, 35, 45, 0, 42, 4.0, 3.2, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
        frame(lua_state, 8.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("legr"), 9.0, 75, 108, 0, 20, 4.0, 1.2, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("kneer"), 9.0, 75, 108, 0, 20, 4.0, 3.2, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 19.0);
        if is_excute(agent) {
            WorkModule::off_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
    }

    //Dair ACMD
    unsafe extern "C" fn ssbexo_luigi_dair_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 6.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
        frame(lua_state, 10.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 285, 80, 0, 30, 3.0, 0.0, 1.0, 2.8, None, None, None, 1.4, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("hip"), 8.0, 361, 100, 0, 45, 3.3, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("kneer"), 8.0, 361, 100, 0, 45, 5.2, 4.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
        frame(lua_state, 24.0);
        if is_excute(agent) {
            WorkModule::off_flag(boma, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
        }
    }

    pub fn install() {
        Agent::new("luigi")
        .acmd("game_attackairn", ssbexo_luigi_nair_acmd, High)
        .acmd("effect_attackairn", ssbexo_luigi_nair_effect, High)
        .acmd("sound_attackairn", ssbexo_luigi_nair_sound, High)
        .acmd("expression_attackairn", ssbexo_luigi_nair_expression, High)
        .acmd("game_attackairf", ssbexo_luigi_fair_acmd, High)
        .acmd("game_attackairhi", ssbexo_luigi_uair_acmd, High)
        .acmd("game_attackairlw", ssbexo_luigi_dair_acmd, High)
        .install()
        ;
    }
}

mod throws {
    use super::*;

    //Standing Grab ACMD
    unsafe extern "C" fn ssbexo_luigi_grab_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            GrabModule::set_rebound(boma, true);
        }
        frame(lua_state, 6.0);
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("top"), 3.3, 0.0, 6.6, 4.0, Some(0.0), Some(6.6), Some(10.0), *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_GA);
        }
        game_CaptureCutCommon(agent);
        wait(lua_state, 2.0);
        if is_excute(agent) {
            grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
            WorkModule::on_flag(boma, *FIGHTER_STATUS_CATCH_FLAG_CATCH_WAIT);
            GrabModule::set_rebound(boma, false);
        }
    }

    //Standing Grab Effect
    unsafe extern "C" fn ssbexo_luigi_grab_effect(_agent: &mut L2CAgentBase) {}

    //Standing Grab Sound
    unsafe extern "C" fn ssbexo_luigi_grab_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 6.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_swing_05"));
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            STOP_SE(agent, Hash40::new("se_common_swing_05"));
        }
    }

    //Standing Grab Expression
    unsafe extern "C" fn ssbexo_luigi_grab_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        }
        frame(lua_state, 5.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_nohits"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
    }

    //Dash Grab ACMD
    unsafe extern "C" fn ssbexo_luigi_dash_grab_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            GrabModule::set_rebound(boma, true);
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("top"), 2.6, 0.0, 6.6, 4.0, Some(0.0), Some(6.6), Some(10.4), *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_GA);
        }
        game_CaptureCutCommon(agent);
        wait(lua_state, 2.0);
        if is_excute(agent) {
            grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
            WorkModule::on_flag(boma, *FIGHTER_STATUS_CATCH_FLAG_CATCH_WAIT);
            GrabModule::set_rebound(boma, false);
        }
    }

    //Dash Grab Sound
    unsafe extern "C" fn ssbexo_luigi_dash_grab_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 7.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_swing_05"));
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            STOP_SE(agent, Hash40::new("se_common_swing_05"));
            PLAY_SE(agent, Hash40::new("se_luigi_step_right_m"));
        }
        frame(lua_state, 18.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_luigi_step_left_m"));
        }
    }

    //Dash Grab Expression
    unsafe extern "C" fn ssbexo_luigi_dash_grab_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_nohits"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
    }

    //Pivot Grab ACMD
    unsafe extern "C" fn ssbexo_luigi_pivot_grab_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            GrabModule::set_rebound(boma, true);
        }
        frame(lua_state, 8.0);
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("top"), 3.3, 0.0, 6.6, -4.0, Some(0.0), Some(6.6), Some(-14.7), *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_GA);
        }
        game_CaptureCutCommon(agent);
        wait(lua_state, 3.0);
        if is_excute(agent) {
            grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
            WorkModule::on_flag(boma, *FIGHTER_STATUS_CATCH_FLAG_CATCH_WAIT);
            GrabModule::set_rebound(boma, false);
        }
    }

    //Pivot Grab Sound
    unsafe extern "C" fn ssbexo_luigi_pivot_grab_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 8.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_swing_05"));
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            STOP_SE(agent, Hash40::new("se_common_swing_05"));
        }
    }

    //Pivot Grab Expression
    unsafe extern "C" fn ssbexo_luigi_pivot_grab_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE_INTP, *SLOPE_STATUS_LR, 5);
        }
        frame(lua_state, 8.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_nohits"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
    }

    //Pummel ACMD
    unsafe extern "C" fn ssbexo_luigi_pummel_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        frame(lua_state, 1.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 1.2, 361, 100, 40, 0, 5.0, 0.0, 10.0, 10.0, None, None, None, 2.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
            AttackModule::set_catch_only_all(boma, true, false);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    //Pummel Effect
    unsafe extern "C" fn ssbexo_luigi_pummel_effect(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 16.0);
        if is_excute(agent) {
            EFFECT_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 8, 8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false, 0.7);
        }
    }

    //Pummel Expression
    unsafe extern "C" fn ssbexo_luigi_pummel_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 16.0);
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
            RUMBLE_HIT(agent, Hash40::new("rbkind_attacks"), 0);
        }
    }

    //Forward Throw ACMD
    unsafe extern "C" fn ssbexo_luigi_forward_throw_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 6.0, 45, 85, 0, 60, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 40, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        }
        frame(lua_state, 10.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("kneel"), 3.0, 361, 72, 0, 70, 7.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_KAMEHIT, *ATTACK_REGION_KICK);
            CHECK_FINISH_CAMERA(agent, 10, 6);
            FighterCutInManager::set_throw_finish_zoom_rate(singletons::FighterCutInManager(), 1.5);
            FighterCutInManager::set_throw_finish_offset(singletons::FighterCutInManager(), Vector3f{x: 0.0, y: 0.0, z: 0.0});
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            let target = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT);
            let target_group = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP);
            let target_no = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO);
            ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target, target_group, target_no);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }

    //Forward Throw Effect
    unsafe extern "C" fn ssbexo_luigi_forward_throw_effect(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 9.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_line"), Hash40::new("top"), 0, 5.0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        }
        frame(lua_state, 10.0);
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
            EFFECT_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 6, 10.0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true, 0.8);
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
        frame(lua_state, 34.0);
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        }
    }

    //Forward Throw Sound
    unsafe extern "C" fn ssbexo_luigi_forward_throw_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 2.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_throw_01"));
        }
        frame(lua_state, 8.0);
        if is_excute(agent) {
            PLAY_SEQUENCE(agent, Hash40::new("seq_luigi_rnd_attack"));
        }
        frame(lua_state, 10.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_punch_kick_swing_m"));
        }
    }

    //Forward Throw Expression
    unsafe extern "C" fn ssbexo_luigi_forward_throw_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        }
        frame(lua_state, 2.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_nohitm"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_R);
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_attackl"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
            QUAKE(agent, *CAMERA_QUAKE_KIND_M);
        }
        frame(lua_state, 34.0);
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        }
    }

    //Back Throw ACMD
    unsafe extern "C" fn ssbexo_luigi_back_throw_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 10.0, 135, 65, 0, 80, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 40, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        }
        frame(lua_state, 31.0);
        if is_excute(agent) {
            CHECK_FINISH_CAMERA(agent, 14, 7);
            smash::app::lua_bind::FighterCutInManager::set_throw_finish_zoom_rate(singletons::FighterCutInManager(), 1.5);
            smash::app::lua_bind::FighterCutInManager::set_throw_finish_offset(singletons::FighterCutInManager(), Vector3f{x: 7.0, y: 0.0, z: 0.0});
        }
        frame(lua_state, 32.0);
        if is_excute(agent) {
            ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO));
        }
        frame(lua_state, 33.0);
        if is_excute(agent) {
            REVERSE_LR(agent);
        }
    }

    //Back Throw Effect
    unsafe extern "C" fn ssbexo_luigi_back_throw_effect(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 31.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_attack_line"), Hash40::new("top"), 0, 11.8, 10, -165, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        }
        frame(lua_state, 32.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }

    //Back Throw Sound
    unsafe extern "C" fn ssbexo_luigi_back_throw_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 2.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_throw_01"));
        }
        frame(lua_state, 4.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("vc_luigi_006"));
        }
        frame(lua_state, 32.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_throw_02"));
        }
        frame(lua_state, 52.0);
        if is_excute(agent) {
            PLAY_LANDING_SE(agent, Hash40::new("se_luigi_landing02"));
            PLAY_SE(agent, Hash40::new("vc_luigi_damage01"));
        }
    }

    //Back Throw Expression
    unsafe extern "C" fn ssbexo_luigi_back_throw_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        let expression_common : &mut smash::lua2cpp::L2CFighterAnimcmdExpressionCommon = std::mem::transmute(&mut *agent);
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE_INTP, *SLOPE_STATUS_TOP, 4);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_R, 4);
        }
        frame(lua_state, 32.0);
        if is_excute(agent) {
            QUAKE(agent, *CAMERA_QUAKE_KIND_M);
            ControlModule::set_rumble(boma, Hash40::new("rbkind_attackm"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
        frame(lua_state, 38.0);
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_NONE, 3);
        }
        frame(lua_state, 52.0);
        if is_excute(agent) {
            expression_common.expression_LandingHeavyRumble();
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE_INTP, *SLOPE_STATUS_LR, 4);
        }
    }

    //Up Throw ACMD
    unsafe extern "C" fn ssbexo_luigi_up_throw_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 8.0, 90, 72, 0, 70, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 40, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        }
        frame(lua_state, 19.0);
        if is_excute(agent) {
            CHECK_FINISH_CAMERA(agent, 5, 7);
            smash::app::lua_bind::FighterCutInManager::set_throw_finish_zoom_rate(singletons::FighterCutInManager(), 1.5);
            smash::app::lua_bind::FighterCutInManager::set_throw_finish_offset(singletons::FighterCutInManager(), Vector3f{x: 0.0, y: 0.0, z: 0.0});
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO));
        }
    }

    //Up Throw Effect
    unsafe extern "C" fn ssbexo_luigi_up_throw_effect(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 9.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        frame(lua_state, 17.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
        frame(lua_state, 19.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }

    //Up Throw Sound
    unsafe extern "C" fn ssbexo_luigi_up_throw_sound(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        frame(lua_state, 2.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_throw_01"));
        }
        wait(lua_state, 15.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_common_throw_02"));
            PLAY_SEQUENCE(agent, Hash40::new("seq_luigi_rnd_attack"));
        }
    }

    //Up Throw Expression
    unsafe extern "C" fn ssbexo_luigi_up_throw_expression(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        }
        frame(lua_state, 5.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_nohitm"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
        }
        frame(lua_state, 18.0);
        if is_excute(agent) {
            ControlModule::set_rumble(boma, Hash40::new("rbkind_attackm"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
            QUAKE(agent, *CAMERA_QUAKE_KIND_M);
        }
    }

    //Down Throw ACMD
    unsafe extern "C" fn ssbexo_luigi_down_throw_acmd(agent: &mut L2CAgentBase) {
        let lua_state = agent.lua_state_agent;
        let boma = agent.module_accessor;
        if is_excute(agent) {
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 3.0, 80, 135, 0, 45, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
            ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 40, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        }
        frame(lua_state, 18.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 361, 100, 0, 30, 5.0, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_HIP);
            AttackModule::set_catch_only_all(boma, true, false);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            CHECK_FINISH_CAMERA(agent, 4, 0);
            smash::app::lua_bind::FighterCutInManager::set_throw_finish_zoom_rate(singletons::FighterCutInManager(), 1.7);
            smash::app::lua_bind::FighterCutInManager::set_throw_finish_offset(singletons::FighterCutInManager(), Vector3f{x: 0.0, y: 0.0, z: 0.0});
        }
        frame(lua_state, 21.0);
        if is_excute(agent) {
            ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP), WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO));
        }
    }

    pub fn install() {
        Agent::new("luigi")
        .acmd("game_catch", ssbexo_luigi_grab_acmd, High)
        .acmd("effect_catch", ssbexo_luigi_grab_effect, High)
        .acmd("sound_catch", ssbexo_luigi_grab_sound, High)
        .acmd("expression_catch", ssbexo_luigi_grab_expression, High)
        .acmd("game_catchdash", ssbexo_luigi_dash_grab_acmd, High)
        .acmd("sound_catchdash", ssbexo_luigi_dash_grab_sound, High)
        .acmd("expression_catchdash", ssbexo_luigi_dash_grab_expression, High)
        .acmd("game_catchturn", ssbexo_luigi_pivot_grab_acmd, High)
        .acmd("sound_catchturn", ssbexo_luigi_pivot_grab_sound, High)
        .acmd("expression_catchturn", ssbexo_luigi_pivot_grab_expression, High)
        .acmd("game_catchattack", ssbexo_luigi_pummel_acmd, High)
        .acmd("effect_catchattack", ssbexo_luigi_pummel_effect, High)
        .acmd("expression_catchattack", ssbexo_luigi_pummel_expression, High)
        .acmd("game_throwf", ssbexo_luigi_forward_throw_acmd, High)
        .acmd("effect_throwf", ssbexo_luigi_forward_throw_effect, High)
        .acmd("sound_throwf", ssbexo_luigi_forward_throw_sound, High)
        .acmd("expression_throwf", ssbexo_luigi_forward_throw_expression, High)
        .acmd("game_throwb", ssbexo_luigi_back_throw_acmd, High)
        .acmd("effect_throwb", ssbexo_luigi_back_throw_effect, High)
        .acmd("sound_throwb", ssbexo_luigi_back_throw_sound, High)
        .acmd("expression_throwb", ssbexo_luigi_back_throw_expression, High)
        .acmd("game_throwhi", ssbexo_luigi_up_throw_acmd, High)
        .acmd("effect_throwhi", ssbexo_luigi_up_throw_effect, High)
        .acmd("sound_throwhi", ssbexo_luigi_up_throw_sound, High)
        .acmd("expression_throwhi", ssbexo_luigi_up_throw_expression, High)
        .acmd("game_throwlw", ssbexo_luigi_down_throw_acmd, High)
        .install()
        ;
    }
}

pub fn install() {
    grounded::install();
    tilts::install();
    smashes::install();
    aerials::install();
    throws::install();
}

#[skyline::main(name = "exo_luigi")]
pub fn main() {
    install();
}
