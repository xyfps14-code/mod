use smash::app::lua_bind::*;
use smash::hash40;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smashline::*;

// Set to false to let jabs cancel into tilts even when they miss.
const ONLY_ON_HIT_OR_SHIELD: bool = true;
// How much faster a move finishes after it hits. 1.0 is unchanged.
const ON_HIT_SPEED: f32 = 1.3;

unsafe extern "C" fn mario_jab_cancel(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_ATTACK {
        return;
    }
    let motion = MotionModule::motion_kind(boma);
    if motion != hash40("attack_11") && motion != hash40("attack_12") {
        return;
    }
    if ONLY_ON_HIT_OR_SHIELD
        && !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT)
        && !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_SHIELD)
    {
        return;
    }

    let cat1 = ControlModule::get_command_flag_cat(boma, 0);
    let next = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
        *FIGHTER_STATUS_KIND_ATTACK_S3
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
        *FIGHTER_STATUS_KIND_ATTACK_HI3
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
        *FIGHTER_STATUS_KIND_ATTACK_LW3
    } else {
        return;
    };

    // Turn around first if side tilt is aimed behind Mario.
    if next == *FIGHTER_STATUS_KIND_ATTACK_S3
        && ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < 0.0
    {
        PostureModule::reverse_lr(boma);
        PostureModule::update_rot_y_lr(boma);
    }

    StatusModule::change_status_request_from_script(boma, next, false);
}

// Tilts, dash attack and aerials recover faster once they hit.
unsafe extern "C" fn mario_combo_speed(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let status = StatusModule::status_kind(boma);
    let is_combo_move = status == *FIGHTER_STATUS_KIND_ATTACK_S3
        || status == *FIGHTER_STATUS_KIND_ATTACK_HI3
        || status == *FIGHTER_STATUS_KIND_ATTACK_LW3
        || status == *FIGHTER_STATUS_KIND_ATTACK_DASH
        || status == *FIGHTER_STATUS_KIND_ATTACK_AIR;

    if is_combo_move && AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        MotionModule::set_rate(boma, ON_HIT_SPEED);
    }
}

// Skips the landing delay after any aerial.
unsafe extern "C" fn mario_no_landing_lag(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let status = StatusModule::status_kind(boma);
    let aerial_landing = status == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR
        || (status == *FIGHTER_STATUS_KIND_LANDING
            && StatusModule::prev_status_kind(boma, 0) == *FIGHTER_STATUS_KIND_ATTACK_AIR);

    if aerial_landing {
        StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_WAIT, false);
    }
}

unsafe extern "C" fn mario_frame(fighter: &mut L2CFighterCommon) {
    mario_jab_cancel(fighter);
    mario_combo_speed(fighter);
    mario_no_landing_lag(fighter);
}

#[skyline::main(name = "mario_jab_cancel")]
pub fn main() {
    Agent::new("mario")
        .on_line(Main, mario_frame)
        .install();
}
