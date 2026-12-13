// Blood Falcon: Rebuffed-style speed modifiers + jab 1/2 -> tilt cancels
// Smashline 2 plugin. UNTESTED (could not be built here). If the build fails,
// check constant names against your skyline-smash version.
//
// Rates come from the Rebuffed changelog. Where it says "speed modifier on
// frame N" with no end, this treats it as "from frame N onward".
// Later entries in STEPS win over earlier ones when ranges overlap.

use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smash::phx::Hash40;
use smashline::*;

struct Step {
    motion: &'static str,
    from: f32, // first animation frame this rate applies to
    to: f32,   // last animation frame (END = rest of the move)
    rate: f32,
}

const END: f32 = 999.0;

const STEPS: &[Step] = &[
    // Jab 3
    Step { motion: "attack_13", from: 9.0, to: END, rate: 1.15 },
    // Dash attack
    Step { motion: "attack_dash", from: 18.0, to: END, rate: 1.4 },
    // Ftilt (all angles)
    Step { motion: "attack_s3_s",  from: 1.0, to: 8.0, rate: 2.0 },
    Step { motion: "attack_s3_hi", from: 1.0, to: 8.0, rate: 2.0 },
    Step { motion: "attack_s3_lw", from: 1.0, to: 8.0, rate: 2.0 },
    // Dtilt: changelog only says "speed modified" with no number. Add yours:
    // Step { motion: "attack_lw3", from: 1.0, to: END, rate: 1.0 },
    // Fsmash (all angles)
    Step { motion: "attack_s4_s",  from: 1.0, to: 12.0, rate: 1.8 },
    Step { motion: "attack_s4_hi", from: 1.0, to: 12.0, rate: 1.8 },
    Step { motion: "attack_s4_lw", from: 1.0, to: 12.0, rate: 1.8 },
    // Dsmash
    Step { motion: "attack_lw4", from: 1.0, to: 12.0, rate: 3.0 },
    // Nair
    Step { motion: "attack_air_n", from: 13.0, to: 16.0, rate: 0.6 },
    Step { motion: "attack_air_n", from: 17.0, to: END,  rate: 1.5 },
    // Fair
    Step { motion: "attack_air_f", from: 1.0,  to: 9.0, rate: 1.5 },
    Step { motion: "attack_air_f", from: 29.0, to: END, rate: 1.6 },
    // Bair
    Step { motion: "attack_air_b", from: 1.0, to: 8.0, rate: 2.0 },
    // Tilt ending lag. GUESSED starting frames: set each "from" to the frame
    // right after the tilt's last hitbox (check in a hitbox viewer), or the
    // hitbox timing will speed up too. Raise the rate for less endlag.
    Step { motion: "attack_s3_s",  from: 24.0, to: END, rate: 1.5 },
    Step { motion: "attack_s3_hi", from: 24.0, to: END, rate: 1.5 },
    Step { motion: "attack_s3_lw", from: 24.0, to: END, rate: 1.5 },
    Step { motion: "attack_hi3",    from: 22.0, to: END, rate: 1.5 },
    Step { motion: "attack_lw3",    from: 15.0, to: END, rate: 1.5 },
    // Uair: faster startup (Rebuffed has the hit on frame 6), then the 1.25x late rate
    Step { motion: "attack_air_hi", from: 1.0,  to: 5.0, rate: 1.4 },
    Step { motion: "attack_air_hi", from: 16.0, to: END, rate: 1.25 },
    // Dair
    Step { motion: "attack_air_lw", from: 1.0,  to: 15.0, rate: 1.5 },
    Step { motion: "attack_air_lw", from: 16.0, to: 19.0, rate: 0.2 },
    Step { motion: "attack_air_lw", from: 18.0, to: END,  rate: 1.6 },
];

// Frame dthrow becomes interruptible (Rebuffed: 28)
const DTHROW_CANCEL_FRAME: f32 = 28.0;

// Earliest frame jab 1/2 can cancel into a tilt
const JAB_CANCEL_START: f32 = 5.0;
// true = cancel only on hit, false = also on whiff
const JAB_CANCEL_ON_HIT_ONLY: bool = true;

unsafe extern "C" fn captain_main(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let motion = MotionModule::motion_kind(boma);
    let frame = MotionModule::frame(boma);

    // --- Speed modifiers ---
    // Only touch motions in the table, and reset to 1.0 when no step matches,
    // otherwise the last rate would stick.
    let mut in_table = false;
    let mut rate = 1.0_f32;
    for s in STEPS {
        if motion == Hash40::new(s.motion).hash {
            in_table = true;
            if frame >= s.from && frame <= s.to {
                rate = s.rate;
            }
        }
    }
    if in_table {
        MotionModule::set_rate(boma, rate);
    }

    // --- Dthrow interruptible on frame 28 (Rebuffed), so uair can follow ---
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_THROW
        && motion == Hash40::new("throw_lw").hash
        && frame >= DTHROW_CANCEL_FRAME
    {
        CancelModule::enable_cancel(boma);
    }

    // --- Jab 1 / 2 tilt cancel ---
    let is_jab12 = motion == Hash40::new("attack_11").hash
        || motion == Hash40::new("attack_12").hash;

    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_ATTACK
        && is_jab12
        && frame >= JAB_CANCEL_START
        && (!JAB_CANCEL_ON_HIT_ONLY
            || AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT))
    {
        let cat1 = ControlModule::get_command_flag_cat(boma, 0);

        let next = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
            Some(*FIGHTER_STATUS_KIND_ATTACK_S3)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
            Some(*FIGHTER_STATUS_KIND_ATTACK_HI3)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
            Some(*FIGHTER_STATUS_KIND_ATTACK_LW3)
        } else {
            None
        };

        if let Some(status) = next {
            StatusModule::change_status_request_from_script(boma, status, true);
        }
    }
}

pub fn install() {
    // Costumes 24-31 are the Blood Falcon slots, so vanilla Falcon is untouched.
    Agent::new("captain")
        .set_costume((24..=31).collect())
        .on_line(Main, captain_main)
        .install();
}

// Entry point. Without this, Skyline never runs install() and the plugin
// does nothing.
#[skyline::main(name = "z_custom_overrides")]
pub fn main() {
    install();
}
