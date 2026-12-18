#![feature(proc_macro_hygiene)]
#![allow(unused_imports, unused_variables)]
// Jab 1 and jab 2 cancel into ftilt / utilt / dtilt, on hit only, for EVERY fighter (Smash Bros EXO).
// "fighter" is the common agent that covers the whole roster. Use e.g. "luigi" to limit it to one character.

use {
    smash::{
        app::lua_bind::*,
        lib::lua_const::*,
        lua2cpp::L2CFighterCommon,
        phx::Hash40,
    },
    smashline::*,
};

// "fighter" = all fighters
const AGENT: &str = "fighter";

// Earliest frame the cancel can happen (after the hitbox is out)
const CANCEL_START_FRAME: f32 = 5.0;
// Latest frame it can happen (jab 1/2 end; the normal jab follow-up window is before this)
const CANCEL_END_FRAME: f32 = 40.0;
// true = only after the jab connects, false = also on whiff
const HIT_ONLY: bool = true;
// How far the stick must be pushed to count as a direction
const STICK_THRESHOLD: f32 = 0.5;

unsafe extern "C" fn jab_tilt_cancel(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_ATTACK {
        return;
    }

    let motion = MotionModule::motion_kind(boma);
    let is_jab1 = motion == Hash40::new("attack_11").hash;
    let is_jab2 = motion == Hash40::new("attack_12").hash;
    if !(is_jab1 || is_jab2) {
        return;
    }

    let frame = MotionModule::frame(boma);
    if frame < CANCEL_START_FRAME || frame > CANCEL_END_FRAME {
        return;
    }

    if HIT_ONLY && !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        return;
    }

    // Tilt input: the game's tilt commands first, then the raw attack button + stick as a fallback
    let cat1 = ControlModule::get_command_flag_cat(boma, 0);
    let mut next: Option<i32> = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_S3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_HI3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_LW3)
    } else {
        None
    };

    let stick_x = ControlModule::get_stick_x(boma);
    let stick_y = ControlModule::get_stick_y(boma);

    if next.is_none() && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK) {
        if stick_y >= STICK_THRESHOLD && stick_y.abs() > stick_x.abs() {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK_HI3);
        } else if stick_y <= -STICK_THRESHOLD && stick_y.abs() > stick_x.abs() {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK_LW3);
        } else if stick_x.abs() >= STICK_THRESHOLD {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK_S3);
        }
    }

    if let Some(status) = next {
        // Side tilt toward the stick, even if it points behind the fighter
        if status == *FIGHTER_STATUS_KIND_ATTACK_S3 && stick_x != 0.0 {
            let lr = PostureModule::lr(boma);
            if stick_x * lr < 0.0 {
                PostureModule::set_lr(boma, -lr);
                PostureModule::update_rot_y_lr(boma);
            }
        }
        StatusModule::change_status_request_from_script(boma, status, true);
    }
}

#[skyline::main(name = "z_exo_jab_cancel")]
pub fn main() {
    Agent::new(AGENT)
        .on_line(Main, jab_tilt_cancel)
        .install();
}
