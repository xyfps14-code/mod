// Blood Falcon: Rebuffed-style speed modifiers, jab 1/2 -> tilt cancels,
// shorter tilt/dthrow endlag, faster uair, and a higher Falcon Dive.
// Smashline 2 plugin. UNTESTED (could not be built here). If the build fails,
// check constant names against your skyline-smash version.
//
// Rates follow the Rebuffed changelog where it gave numbers. "Speed modifier
// on frame N" with no end is treated as "from frame N onward". Later entries
// in STEPS win over earlier ones when ranges overlap.

use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smash::phx::{Hash40, Vector3f};
use smashline::*;
use std::sync::atomic::{AtomicU32, Ordering};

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
    // Ftilt startup (all angles)
    Step { motion: "attack_s3_s",  from: 1.0, to: 8.0, rate: 2.0 },
    Step { motion: "attack_s3_hi", from: 1.0, to: 8.0, rate: 2.0 },
    Step { motion: "attack_s3_lw", from: 1.0, to: 8.0, rate: 2.0 },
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
    // Tilt ending lag. GUESSED start frames: set each "from" to the frame right
    // after the tilt's last hitbox (check a hitbox viewer), or the hitbox
    // timing will speed up too. Raise the rate for less endlag.
    Step { motion: "attack_s3_s",  from: 24.0, to: END, rate: 1.5 },
    Step { motion: "attack_s3_hi", from: 24.0, to: END, rate: 1.5 },
    Step { motion: "attack_s3_lw", from: 24.0, to: END, rate: 1.5 },
    Step { motion: "attack_hi3",    from: 22.0, to: END, rate: 1.5 },
    Step { motion: "attack_lw3",    from: 15.0, to: END, rate: 1.5 },
    // Dthrow ending lag (not interruptible, just shorter so uair can follow).
    // GUESSED start frame: set it to just after the opponent is released.
    Step { motion: "throw_lw", from: 28.0, to: END, rate: 1.5 },
    // Uair: faster startup (Rebuffed has the hit on frame 6), then late rate
    Step { motion: "attack_air_hi", from: 1.0,  to: 5.0, rate: 1.7 },
    // Ending: a faster ending lets you act sooner after the hit, which is
    // what lets you chase with another uair or follow-up. If the hitbox gets
    // cut short, move this "from" later.
    Step { motion: "attack_air_hi", from: 16.0, to: END, rate: 1.6 },
    // Dair
    Step { motion: "attack_air_lw", from: 1.0,  to: 15.0, rate: 1.5 },
    Step { motion: "attack_air_lw", from: 16.0, to: 19.0, rate: 0.2 },
    Step { motion: "attack_air_lw", from: 18.0, to: END,  rate: 1.6 },
];

// Power multipliers for bair and Falcon Punch (1.0 = unchanged). Raise for
// more knockback; this also raises damage, and it is not a true knockback edit.
const BAIR_POWER_MUL: f32 = 1.4;
const FSMASH_POWER_MUL: f32 = 1.4;
const FPUNCH_POWER_MUL: f32 = 2.0;
const DSMASH_POWER_MUL: f32 = 1.4;
const USMASH_POWER_MUL: f32 = 1.4;
// Throws may ignore this multiplier; if bthrow doesn't change, that's why.
const BTHROW_POWER_MUL: f32 = 1.3;

// Frame dthrow becomes interruptible. Rebuffed uses 28. Lower = act sooner,
// but if it is before the opponent is released the throw may get cut off.
const DTHROW_CANCEL_FRAME: f32 = 28.0;

// Earliest frame jab 1/2 can cancel into a tilt
const JAB_CANCEL_START: f32 = 5.0;
// Set to false while testing so you can rule out the hit check; switch to
// true once the cancel works.
const JAB_CANCEL_ON_HIT_ONLY: bool = false;

// --- Falcon Dive height multiplier ---
// The real height multiplier is a PARAM set by Blood Falcon's own plugin
// (Rebuffed uses 1.2; vanilla is 1.0), which this plugin cannot change. This
// emulates it instead: each frame of the rise it measures how far Falcon
// actually moved up and adds (MULT - 1.0) times that extra. So 1.0 = no
// change, 1.5 = rises 50% higher. Applies for the whole up special.
const UP_B_HEIGHT_MULT: f32 = 1.5;
// Used instead when you are out of jumps (set higher for a stronger last-chance recovery)
const UP_B_HEIGHT_MULT_NO_JUMPS: f32 = 1.5;

// Previous-frame height per player slot (NaN = not in up special)
static PREV_Y: [AtomicU32; 8] = [
    AtomicU32::new(0x7fc00000), AtomicU32::new(0x7fc00000),
    AtomicU32::new(0x7fc00000), AtomicU32::new(0x7fc00000),
    AtomicU32::new(0x7fc00000), AtomicU32::new(0x7fc00000),
    AtomicU32::new(0x7fc00000), AtomicU32::new(0x7fc00000),
];
const NAN_BITS: u32 = 0x7fc00000;

unsafe extern "C" fn captain_main(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let motion = MotionModule::motion_kind(boma);
    let frame = MotionModule::frame(boma);
    let status = StatusModule::status_kind(boma);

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

    // --- Extra knockback on bair and Falcon Punch (approximation) ---
    // Scales the move's power while it is active. Knockback grows with damage,
    // so it launches farther but also hits harder. 1.0 = unchanged.
    let is_bair = motion == Hash40::new("attack_air_b").hash;
    let is_fpunch = motion == Hash40::new("special_n").hash
        || motion == Hash40::new("special_air_n").hash;
    let is_fsmash = motion == Hash40::new("attack_s4_s").hash
        || motion == Hash40::new("attack_s4_hi").hash
        || motion == Hash40::new("attack_s4_lw").hash;
    let is_dsmash = motion == Hash40::new("attack_lw4").hash;
    let is_usmash = motion == Hash40::new("attack_hi4").hash;
    let is_bthrow = motion == Hash40::new("throw_b").hash;
    if is_bair {
        AttackModule::set_power_mul(boma, BAIR_POWER_MUL);
    } else if is_fpunch {
        AttackModule::set_power_mul(boma, FPUNCH_POWER_MUL);
    } else if is_fsmash {
        AttackModule::set_power_mul(boma, FSMASH_POWER_MUL);
    } else if is_dsmash {
        AttackModule::set_power_mul(boma, DSMASH_POWER_MUL);
    } else if is_usmash {
        AttackModule::set_power_mul(boma, USMASH_POWER_MUL);
    } else if is_bthrow {
        AttackModule::set_power_mul(boma, BTHROW_POWER_MUL);
    } else {
        // The multiplier sticks until it is changed, so always put it back to
        // normal when not in one of the boosted moves. Without this, every
        // move after a boosted one (like Falcon Punch) kept the boost.
        AttackModule::set_power_mul(boma, 1.0);
    }

    // --- Dthrow: no "can't move" ending ---
    // From DTHROW_CANCEL_FRAME on, you can act (jump, aerial, etc.), so you
    // can jump and chase with uair.
    if status == *FIGHTER_STATUS_KIND_THROW
        && motion == Hash40::new("throw_lw").hash
        && frame >= DTHROW_CANCEL_FRAME
    {
        CancelModule::enable_cancel(boma);
    }

    // --- Falcon Dive height multiplier (emulated, see note above) ---
    let slot = (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize) & 7;
    if status == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        let y_now = PostureModule::pos_y(boma);
        let prev = f32::from_bits(PREV_Y[slot].load(Ordering::Relaxed));
        if !prev.is_nan() {
            let dy = y_now - prev;
            if dy > 0.0 {
                let jumps_used = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
                let jumps_max = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX);
                let mult = if jumps_used >= jumps_max {
                    UP_B_HEIGHT_MULT_NO_JUMPS
                } else {
                    UP_B_HEIGHT_MULT
                };
                let up = Vector3f { x: 0.0, y: dy * (mult - 1.0), z: 0.0 };
                PostureModule::add_pos(boma, &up);
            }
        }
        // Store height after our boost so it isn't counted as natural movement
        PREV_Y[slot].store(PostureModule::pos_y(boma).to_bits(), Ordering::Relaxed);
    } else {
        PREV_Y[slot].store(NAN_BITS, Ordering::Relaxed);
    }

    // --- Jab 1 / 2 tilt cancel ---
    let is_jab12 = motion == Hash40::new("attack_11").hash
        || motion == Hash40::new("attack_12").hash;

    if status == *FIGHTER_STATUS_KIND_ATTACK
        && is_jab12
        && frame >= JAB_CANCEL_START
        && (!JAB_CANCEL_ON_HIT_ONLY
            || AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT))
    {
        let cat1 = ControlModule::get_command_flag_cat(boma, 0);

        // Raw input fallback: the command flags are often not set during jab,
        // so also read the attack button and stick directly.
        let attack_pressed =
            ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK);
        let sx = ControlModule::get_stick_x(boma).abs();
        let sy = ControlModule::get_stick_y(boma);
        let raw_s3 = attack_pressed && sx > 0.5 && sx >= sy.abs();
        let raw_hi3 = attack_pressed && sy > 0.5 && sy > sx;
        let raw_lw3 = attack_pressed && sy < -0.5 && sy.abs() > sx;

        let next = if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 || raw_s3 {
            Some(*FIGHTER_STATUS_KIND_ATTACK_S3)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 || raw_hi3 {
            Some(*FIGHTER_STATUS_KIND_ATTACK_HI3)
        } else if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 || raw_lw3 {
            Some(*FIGHTER_STATUS_KIND_ATTACK_LW3)
        } else {
            None
        };

        if let Some(s) = next {
            StatusModule::change_status_request_from_script(boma, s, true);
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
