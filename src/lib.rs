#![feature(proc_macro_hygiene)]

use {
    skyline::nro,
    smash::{
        app::lua_bind::*,
        lib::{
            L2CValue,
            lua_const::*
        },
        lua2cpp::*
    }
};

//Aerial landing lag multiplier. 1.0 is unchanged, 0.75 is 25% less lag, 0.5 is half. Change this one number to tune every aerial at once
const AERIAL_LANDING_LAG_MUL: f32 = 0.75;
//Aerial landing lag never goes below this many frames
const AERIAL_LANDING_LAG_MIN: f32 = 1.0;

//Every aerial landing asks this function for its animation speed, so scaling the landing lag here shortens all of them
#[skyline::hook(replace = L2CFighterCommon_sub_get_landing_motion_rate)]
unsafe extern "C" fn sub_get_landing_motion_rate(fighter: &mut L2CFighterCommon, landing_mot: L2CValue, landing_lag: L2CValue) -> L2CValue {
    let boma = fighter.module_accessor;
    let mut lag = landing_lag.get_f32();
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR && lag > 0.0 {
        lag = (lag*AERIAL_LANDING_LAG_MUL).max(AERIAL_LANDING_LAG_MIN);
    }
    original!()(fighter, landing_mot, lag.into())
}

fn nro_hook(info: &nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(sub_get_landing_motion_rate);
    }
}

#[skyline::main(name = "landing_lag_tweak")]
pub fn main() {
    nro::add_hook(nro_hook).unwrap();
}
