#![feature(proc_macro_hygiene)]
#![allow(unused_imports, unused_variables)]
// While in landing lag (after any landing), you can attack: jab, tilts and smashes.
// Covers every fighter through the common "fighter" agent. Use e.g. "luigi" to limit it.

use {
    smash::{
        app::lua_bind::*,
        lib::lua_const::*,
        lua2cpp::L2CFighterCommon,
        phx::Hash40,
    },
    smashline::*,
};

const AGENT: &str = "fighter";

// Frames into the landing before you can act (0 = right away)
const CANCEL_START_FRAME: f32 = 0.0;
// Also allow special moves (B) out of landing lag
const ALLOW_SPECIALS: bool = false;
// Also allow grab out of landing lag
const ALLOW_GRAB: bool = false;
// Stick push needed to count as a direction for tilts
const STICK_THRESHOLD: f32 = 0.5;

unsafe fn is_landing(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_LANDING
        || status == *FIGHTER_STATUS_KIND_LANDING_LIGHT
        || status == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR
        || status == *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL
}

unsafe extern "C" fn landing_attack_cancel(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    if !is_landing(StatusModule::status_kind(boma)) {
        return;
    }
    if StatusModule::situation_kind(boma) != *SITUATION_KIND_GROUND {
        return;
    }
    if MotionModule::frame(boma) < CANCEL_START_FRAME {
        return;
    }

    let cat1 = ControlModule::get_command_flag_cat(boma, 0);
    let stick_x = ControlModule::get_stick_x(boma);
    let stick_y = ControlModule::get_stick_y(boma);

    // Smashes first (C-stick or smash input), then tilts, then jab
    let mut next: Option<i32> = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S4 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_S4_START)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI4 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_HI4_START)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW4 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_LW4_START)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_S3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_HI3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_LW3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_N != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK)
    } else {
        None
    };

    // Fallback: raw attack button + stick, in case the game's commands aren't filled during landing
    if next.is_none() && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK) {
        if stick_y >= STICK_THRESHOLD && stick_y.abs() > stick_x.abs() {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK_HI3);
        } else if stick_y <= -STICK_THRESHOLD && stick_y.abs() > stick_x.abs() {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK_LW3);
        } else if stick_x.abs() >= STICK_THRESHOLD {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK_S3);
        } else {
            next = Some(*FIGHTER_STATUS_KIND_ATTACK);
        }
    }

    if next.is_none() && ALLOW_SPECIALS {
        next = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_N != 0 {
            Some(*FIGHTER_STATUS_KIND_SPECIAL_N)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_S != 0 {
            Some(*FIGHTER_STATUS_KIND_SPECIAL_S)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_HI != 0 {
            Some(*FIGHTER_STATUS_KIND_SPECIAL_HI)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_LW != 0 {
            Some(*FIGHTER_STATUS_KIND_SPECIAL_LW)
        } else {
            None
        };
    }

    if next.is_none() && ALLOW_GRAB && cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_CATCH != 0 {
        next = Some(*FIGHTER_STATUS_KIND_CATCH);
    }

    if let Some(status) = next {
        // Face the stick for side attacks
        if (status == *FIGHTER_STATUS_KIND_ATTACK_S3 || status == *FIGHTER_STATUS_KIND_ATTACK_S4_START)
            && stick_x != 0.0
        {
            let lr = PostureModule::lr(boma);
            if stick_x * lr < 0.0 {
                PostureModule::set_lr(boma, -lr);
                PostureModule::update_rot_y_lr(boma);
            }
        }
        StatusModule::change_status_request_from_script(boma, status, true);
    }
}

#[skyline::main(name = "z_exo_landing_cancel")]
pub fn main() {
    Agent::new(AGENT)
        .on_line(Main, landing_attack_cancel)
        .install();
}
