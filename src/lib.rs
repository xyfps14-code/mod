#![feature(proc_macro_hygiene)]
#![allow(unused_imports, unused_variables)]
// Smash Bros EXO: (1) jab 1/2 cancel into tilts on hit, (2) attack out of landing lag.
// One plugin, every fighter registered by name (same style EXO uses), 8 costume slots each.

use {
    smash::{
        app::lua_bind::*,
        lib::lua_const::*,
        lua2cpp::L2CFighterCommon,
        phx::Hash40,
    },
    smashline::*,
};

// ---- Switches: turn a feature off here to find out which one causes a problem ----
const ENABLE_JAB_CANCEL: bool = true;
const ENABLE_LANDING_CANCEL: bool = true;

// ---- Jab cancel ----
const JAB_CANCEL_START_FRAME: f32 = 5.0;
const JAB_CANCEL_END_FRAME: f32 = 40.0;
const JAB_HIT_ONLY: bool = true;

// ---- Landing cancel ----
const LANDING_CANCEL_START_FRAME: f32 = 0.0;
const LANDING_ALLOW_SPECIALS: bool = false;
const LANDING_ALLOW_GRAB: bool = false;

const STICK_THRESHOLD: f32 = 0.5;

unsafe fn face_stick(boma: *mut smash::app::BattleObjectModuleAccessor, stick_x: f32) {
    if stick_x != 0.0 {
        let lr = PostureModule::lr(boma);
        if stick_x * lr < 0.0 {
            PostureModule::set_lr(boma, -lr);
            PostureModule::update_rot_y_lr(boma);
        }
    }
}

unsafe fn jab_tilt_cancel(boma: *mut smash::app::BattleObjectModuleAccessor) {
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_ATTACK {
        return;
    }
    let motion = MotionModule::motion_kind(boma);
    if !(motion == Hash40::new("attack_11").hash || motion == Hash40::new("attack_12").hash) {
        return;
    }
    let frame = MotionModule::frame(boma);
    if frame < JAB_CANCEL_START_FRAME || frame > JAB_CANCEL_END_FRAME {
        return;
    }
    if JAB_HIT_ONLY && !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        return;
    }

    let cat1 = ControlModule::get_command_flag_cat(boma, 0);
    let stick_x = ControlModule::get_stick_x(boma);
    let stick_y = ControlModule::get_stick_y(boma);

    let mut next: Option<i32> = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_S3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_HI3)
    } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_LW3)
    } else {
        None
    };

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
        if status == *FIGHTER_STATUS_KIND_ATTACK_S3 {
            face_stick(boma, stick_x);
        }
        StatusModule::change_status_request_from_script(boma, status, true);
    }
}

unsafe fn is_landing(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_LANDING
        || status == *FIGHTER_STATUS_KIND_LANDING_LIGHT
        || status == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR
        || status == *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL
}

unsafe fn landing_attack_cancel(boma: *mut smash::app::BattleObjectModuleAccessor) {
    if !is_landing(StatusModule::status_kind(boma)) {
        return;
    }
    if StatusModule::situation_kind(boma) != *SITUATION_KIND_GROUND {
        return;
    }
    if MotionModule::frame(boma) < LANDING_CANCEL_START_FRAME {
        return;
    }

    let cat1 = ControlModule::get_command_flag_cat(boma, 0);
    let stick_x = ControlModule::get_stick_x(boma);
    let stick_y = ControlModule::get_stick_y(boma);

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

    if next.is_none() && LANDING_ALLOW_SPECIALS {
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

    if next.is_none() && LANDING_ALLOW_GRAB && cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_CATCH != 0 {
        next = Some(*FIGHTER_STATUS_KIND_CATCH);
    }

    if let Some(status) = next {
        if status == *FIGHTER_STATUS_KIND_ATTACK_S3 || status == *FIGHTER_STATUS_KIND_ATTACK_S4_START {
            face_stick(boma, stick_x);
        }
        StatusModule::change_status_request_from_script(boma, status, true);
    }
}

unsafe extern "C" fn exo_cancels_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if boma.is_null() {
        return;
    }
    if ENABLE_JAB_CANCEL {
        jab_tilt_cancel(boma);
    }
    if ENABLE_LANDING_CANCEL {
        landing_attack_cancel(boma);
    }
}

// Internal fighter names (unknown names are simply ignored)
const FIGHTERS: &[&str] = &[
    "mario",
    "donkey",
    "link",
    "samus",
    "samusd",
    "yoshi",
    "kirby",
    "fox",
    "pikachu",
    "luigi",
    "ness",
    "captain",
    "purin",
    "peach",
    "daisy",
    "koopa",
    "sheik",
    "zelda",
    "mariod",
    "pichu",
    "falco",
    "marth",
    "lucina",
    "younglink",
    "ganon",
    "mewtwo",
    "roy",
    "chrom",
    "gamewatch",
    "metaknight",
    "pit",
    "pitb",
    "szerosuit",
    "wario",
    "snake",
    "ike",
    "pzenigame",
    "pfushigisou",
    "plizardon",
    "diddy",
    "lucas",
    "sonic",
    "dedede",
    "pikmin",
    "lucario",
    "robot",
    "toonlink",
    "wolf",
    "murabito",
    "rockman",
    "wiifit",
    "rosetta",
    "littlemac",
    "gekkouga",
    "miifighter",
    "miiswordsman",
    "miigunner",
    "palutena",
    "pacman",
    "reflet",
    "shulk",
    "koopajr",
    "duckhunt",
    "ryu",
    "ken",
    "cloud",
    "kamui",
    "bayonetta",
    "inkling",
    "ridley",
    "simon",
    "richter",
    "krool",
    "shizue",
    "gaogaen",
    "packun",
    "jack",
    "brave",
    "buddy",
    "dolly",
    "master",
    "tantan",
    "pickel",
    "edge",
    "eflame",
    "elight",
    "demon",
    "trail",
    "popo",
    "nana",
];

#[skyline::main(name = "z_exo_cancels")]
pub fn main() {
    for name in FIGHTERS {
        Agent::new(*name)
            .set_costume([0, 1, 2, 3, 4, 5, 6, 7].to_vec())
            .on_line(Main, exo_cancels_frame)
            .install();
    }
}
