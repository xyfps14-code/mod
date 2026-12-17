use super::*;

#[skyline::hook(replace = L2CFighterCommon_status_pre_LandingAttackAir)]
unsafe extern "C" fn status_pre_landing_attack_air(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    StatusModule::init_settings(boma, SituationKind(*SITUATION_KIND_GROUND), *FIGHTER_KINETIC_TYPE_MOTION, *GROUND_CORRECT_KIND_GROUND as u32, GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE), true, *FIGHTER_STATUS_WORK_KEEP_FLAG_LANDING_ATTACK_AIR_FLAG, *FIGHTER_STATUS_WORK_KEEP_FLAG_LANDING_ATTACK_AIR_INT, *FIGHTER_STATUS_WORK_KEEP_FLAG_LANDING_ATTACK_AIR_FLOAT, 0);
    FighterStatusModuleImpl::set_fighter_status_data(boma, true, *FIGHTER_TREADED_KIND_ENABLE, false, false, false, *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_KEEP as u64, *FIGHTER_STATUS_ATTR_INTO_DOOR as u32, *FIGHTER_POWER_UP_ATTACK_BIT_ATTACK_AIR as u32, 0);
    0.into()
}

//Aerial landing lag multiplier. 1.0 is vanilla/current, 0.75 is 25% less lag, 0.5 is half. Change this one number to tune every aerial at once
const AERIAL_LANDING_LAG_MUL: f32 = 0.75;
//Aerial landing lag never goes below this many frames
const AERIAL_LANDING_LAG_MIN: f32 = 1.0;

//Every aerial landing (including Edge and Demon's custom ones) asks this function for its animation speed, so scaling the landing lag here shortens all of them
#[skyline::hook(replace = L2CFighterCommon_sub_get_landing_motion_rate)]
unsafe extern "C" fn sub_get_landing_motion_rate(fighter: &mut L2CFighterCommon, landing_mot: L2CValue, landing_lag: L2CValue) -> L2CValue {
    let boma = fighter.module_accessor;
    let mut lag = landing_lag.get_f32();
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR && lag > 0.0 {
        lag = (lag*AERIAL_LANDING_LAG_MUL).max(AERIAL_LANDING_LAG_MIN);
    }
    original!()(fighter, landing_mot, lag.into())
}

fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_pre_landing_attack_air,
            sub_get_landing_motion_rate
        );
    }
}

pub fn install() {
    let _ = skyline::nro::add_hook(nro_hook);
}
