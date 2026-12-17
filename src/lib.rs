// SHADOW (Wolf slots c120-c127) - tweaks plugin. Smashline 2. UNTESTED (not built here).
//
// Shadow's own scripts are compiled into his plugin and can't be read, so this plugin
// does NOT replace his moves. It adjusts them from the outside:
//   RATES   - speeds up animations (faster startup, less ending lag)
//   POWERS  - scales a move's damage/knockback (more kill power, or less push for combos)
//   CANCELS - lets a move be cancelled into anything (on hit, or any time)
// plus: jab -> tilt cancels, a higher/faster up special, and jump-outs for the air
// side special and air down special.
//
// Every move and number is in a table near the top so you can tune it in training mode.
// ALL frame numbers below are GUESSES (I can't read his hitbox timing). If a move's
// hitboxes get cut short, raise the "from" frame; if a cancel feels too late, lower it.
//
// Motion names were checked against Shadow's own motion_list.bin, except the two
// air special_start names marked (guess).

use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smash::phx::{Hash40, Vector3f};
use smashline::*;
use std::sync::atomic::{AtomicU32, Ordering};

const END: f32 = 999.0;

// ------------------------------------------------------------------------------
// SWITCHES: turn a feature off (false) to find out which one is causing a problem.
// ------------------------------------------------------------------------------
const ENABLE_RATES: bool = true;      // speed changes (less endlag, faster startup, up special speed)
const ENABLE_POWERS: bool = true;     // kill power / juggle multipliers
const ENABLE_CANCELS: bool = true;    // cancel windows
const ENABLE_JAB_CANCEL: bool = true; // jab -> tilt
const ENABLE_AIR_LW_JUMP: bool = true; // jump out of air down special
const ENABLE_AIR_S_JUMP: bool = true;  // jump out of air side special (any time, not only on hit)
const ENABLE_UP_B: bool = true;       // up special height
const ENABLE_LANDING: bool = true;    // less landing lag after aerials
const ENABLE_UTILT_JUMP: bool = true; // jump out of utilt late in the move
const ENABLE_AIR_S_DAIR: bool = true; // interrupt air side special with down air
// Only apply to Shadow's costume slots. Set false to apply to every Wolf (including vanilla).
const ONLY_SHADOW_SLOTS: bool = true;
const SHADOW_FIRST_SLOT: i32 = 120;
const SHADOW_LAST_SLOT: i32 = 127;

// ------------------------------------------------------------------------------
// RATES: motion, from frame, to frame, animation speed (1.0 = normal)
// Later entries win over earlier ones when ranges overlap.
// A move with no entry here is never touched. Utilt and dtilt have no entries on purpose.
// ------------------------------------------------------------------------------
struct Rate {
    motion: &'static str,
    from: f32,
    to: f32,
    rate: f32,
}

const RATES: &[Rate] = &[
    // --- Jabs: less ending lag ---
    Rate { motion: "attack_11", from: 25.0, to: END, rate: 1.5 },
    Rate { motion: "attack_12", from: 24.0, to: END, rate: 1.5 },
    Rate { motion: "attack_13", from: 30.0, to: END, rate: 1.6 },
    // --- Dash attack ---
    Rate { motion: "attack_dash", from: 30.0, to: END, rate: 1.5 },
    // --- Ftilt (all angles + follow-up) ---
    Rate { motion: "attack_s3_s",  from: 26.0, to: END, rate: 1.5 },
    Rate { motion: "attack_s3_hi", from: 18.0, to: END, rate: 1.5 },
    Rate { motion: "attack_s3_lw", from: 30.0, to: END, rate: 1.5 },
    Rate { motion: "attack_s3_s2", from: 24.0, to: END, rate: 1.5 },
    // --- Smashes ---
    Rate { motion: "attack_s4_s",  from: 34.0, to: END, rate: 1.6 },
    Rate { motion: "attack_s4_hi", from: 34.0, to: END, rate: 1.6 },
    Rate { motion: "attack_s4_lw", from: 34.0, to: END, rate: 1.6 },
    // Usmash / dsmash: ending lag basically removed (also cancellable below)
    Rate { motion: "attack_hi4", from: 40.0, to: END, rate: 3.0 },
    Rate { motion: "attack_lw4", from: 36.0, to: END, rate: 3.0 },
    // --- Aerials ---
    // Nair comes out faster (frames 1-14), then a quicker ending
    Rate { motion: "attack_air_n",  from: 1.0,  to: 14.0, rate: 1.5 },
    Rate { motion: "attack_air_n",  from: 15.0, to: END,  rate: 1.4 },
    // Fair: a bit faster startup, quicker ending
    Rate { motion: "attack_air_f",  from: 1.0,  to: 12.0, rate: 1.6 },
    Rate { motion: "attack_air_f",  from: 20.0, to: END,  rate: 1.4 },
    Rate { motion: "attack_air_b",  from: 28.0, to: END,  rate: 1.4 },
    // Uair: a bit faster startup, quicker ending
    Rate { motion: "attack_air_hi", from: 1.0,  to: 10.0, rate: 1.5 },
    Rate { motion: "attack_air_hi", from: 26.0, to: END,  rate: 1.4 },
    Rate { motion: "attack_air_lw", from: 1.0,  to: 18.0, rate: 1.7 }, // dair comes out much faster
    Rate { motion: "attack_air_lw", from: 32.0, to: END,  rate: 1.4 },
    // --- Throws: shorter endings ---
    Rate { motion: "throw_f", from: 20.0, to: END, rate: 1.3 },
    Rate { motion: "throw_b", from: 20.0, to: END, rate: 1.3 },
    // Dthrow (61 frames): no ending lag. GUESSED frame: set "from" to just after release.
    // Uthrow has no speed change now (it's kill power only, see POWERS).
    Rate { motion: "throw_lw", from: 24.0, to: END, rate: 5.0 },
    // --- Neutral special: thrown a bit more often, but not spammy (modest speed-up) ---
    Rate { motion: "special_n",           from: 20.0, to: END, rate: 1.3 },
    Rate { motion: "special_air_n",       from: 20.0, to: END, rate: 1.3 },
    Rate { motion: "special_n_start",     from: 1.0,  to: END, rate: 1.25 },
    Rate { motion: "special_air_n_start", from: 1.0,  to: END, rate: 1.25 },
    // --- Side special ---
    Rate { motion: "special_s_end",         from: 1.0,  to: END, rate: 2.0 },
    Rate { motion: "special_air_s",         from: 20.0, to: END, rate: 1.6 }, // air: less lag
    Rate { motion: "special_air_s_end",     from: 1.0,  to: END, rate: 3.0 },
    Rate { motion: "special_air_s_end_loop", from: 1.0, to: END, rate: 2.0 },
    // --- Down special, grounded: way less ending lag ---
    Rate { motion: "special_lw_end",   from: 1.0, to: END, rate: 2.5 },
    Rate { motion: "special_lw_end_l", from: 1.0, to: END, rate: 2.5 },
    // --- Down special, air: way less startup delay ---
    Rate { motion: "special_air_lw_start",   from: 1.0, to: END, rate: 3.0 },
    Rate { motion: "special_air_lw_start_l", from: 1.0, to: END, rate: 3.0 },
    // --- Up special: faster ---
    Rate { motion: "special_hi_hold",     from: 1.0, to: END, rate: 1.3 },
    Rate { motion: "special_hi_hold_air", from: 1.0, to: END, rate: 1.3 },
];

// ------------------------------------------------------------------------------
// POWERS: motion, power multiplier (1.0 = unchanged).
// Knockback grows with damage, so higher = more damage AND more knockback. Under 1.0
// = less push (for combos/juggles) but also less damage. This is NOT a true knockback
// edit: I can't set base knockback / growth / angle separately without his source.
// ------------------------------------------------------------------------------
const POWERS: &[(&str, f32)] = &[
    // Kill power
    ("attack_s3_s", 1.30), ("attack_s3_hi", 1.30), ("attack_s3_lw", 1.30), ("attack_s3_s2", 1.30), // ftilt
    ("attack_dash", 1.30),                                       // dash attack
    ("attack_hi4", 1.35), ("attack_lw4", 1.35),                  // usmash, dsmash
    ("attack_s4_s", 1.35), ("attack_s4_hi", 1.35), ("attack_s4_lw", 1.35), // fsmash
    ("throw_f", 1.40),                                           // fthrow (may be ignored by throws)
    ("throw_b", 1.50),                                           // bthrow (may be ignored by throws)
    ("throw_hi", 1.50),                                          // uthrow: kills better at high percents
    ("attack_air_lw", 1.80),                                     // dair: hits harder
    // Ground side special: hold chain kills harder (target ~90%)
    ("special_s_start", 1.45), ("special_s_hold", 1.45), ("special_s_spin", 1.45),
    // Air side special: better kill power
    ("special_air_s", 1.30),
    // Ground down special: kills better at high percents (target ~98%)
    ("special_lw_start", 1.35), ("special_lw_loop", 1.35), ("special_lw_hit", 1.35), ("special_lw_end", 1.35),
    ("special_lw_start_l", 1.35), ("special_lw_loop_l", 1.35), ("special_lw_hit_l", 1.35), ("special_lw_end_l", 1.35),
    // Combo / juggle moves: LESS push so they link into each other
    ("attack_air_n", 0.75),   // nair combos cleaner with itself and into dair
    ("attack_air_f", 0.80),   // fair into fair / nair / dair
    ("attack_air_b", 0.85),   // two backairs in a row
    ("attack_air_hi", 0.95),  // uair juggles better
    ("throw_lw", 0.85),       // dthrow: less push so dair/nair follow (throws may ignore this)
];

// ------------------------------------------------------------------------------
// CANCELS: motion, first frame the move can be cancelled into anything,
// whether it needs to have hit first. Utilt and dtilt have no entries on purpose.
// ------------------------------------------------------------------------------
struct Cancel {
    motion: &'static str,
    from: f32,
    on_hit_only: bool,
}

const CANCELS: &[Cancel] = &[
    // Aerials: combo into each other on hit (nair -> nair/dair, fair -> fair/nair/dair, bair x2)
    Cancel { motion: "attack_air_n",  from: 10.0, on_hit_only: true },
    Cancel { motion: "attack_air_f",  from: 14.0, on_hit_only: true },
    Cancel { motion: "attack_air_b",  from: 16.0, on_hit_only: true },
    Cancel { motion: "attack_air_hi", from: 14.0, on_hit_only: true }, // uair juggles
    // Usmash / dsmash: no ending lag
    Cancel { motion: "attack_hi4", from: 40.0, on_hit_only: false },
    Cancel { motion: "attack_lw4", from: 36.0, on_hit_only: false },
    // Ground side special tap: cancellable on hit
    Cancel { motion: "special_s", from: 8.0, on_hit_only: true },
    // Dash attack: cancel into any move on hit
    Cancel { motion: "attack_dash", from: 1.0, on_hit_only: true },
    // Ground side special HOLD chain: cancellable on hit
    Cancel { motion: "special_s_start", from: 1.0, on_hit_only: true },
    Cancel { motion: "special_s_hold",  from: 1.0, on_hit_only: true },
    Cancel { motion: "special_s_spin",  from: 1.0, on_hit_only: true },
];

// ------------------------------------------------------------------------------
// Jab 1/2/3 -> tilt cancels (whiff or hit)
// ------------------------------------------------------------------------------
const JAB_CANCEL_START: f32 = 4.0;
const JAB_CANCEL_ON_HIT_ONLY: bool = false; // true = only after the jab connects

// ------------------------------------------------------------------------------
// Landing lag after aerials. Landing lag is really a param in his plugin, so this
// speeds up the landing animation instead (same effect on how long you're stuck).
// Nair and fair land much faster; every other aerial gets a smaller cut.
// Motion names landing_air_n / landing_air_f are (guesses).
// ------------------------------------------------------------------------------
const LANDING_NF_RATE: f32 = 2.2;
const LANDING_OTHER_RATE: f32 = 1.3;
// Nair/fair landing can be cancelled into anything from this frame of the landing
const LANDING_NF_CANCEL_FROM: f32 = 8.0;

// Utilt: first frame you can jump out of it (utilt is ~33 frames long). GUESSED.
const UTILT_JUMP_FROM: f32 = 20.0;

// ------------------------------------------------------------------------------
// Up special: higher. Emulates a height multiplier by measuring how far he
// actually rises each frame and adding (MULT - 1.0) times that. 1.0 = unchanged.
// ------------------------------------------------------------------------------
const UP_B_HEIGHT_MULT: f32 = 1.6;

const NAN_BITS: u32 = 0x7fc00000;
const NAN_INIT: AtomicU32 = AtomicU32::new(NAN_BITS);
const ZERO: AtomicU32 = AtomicU32::new(0);
static PREV_Y: [AtomicU32; 8] = [NAN_INIT; 8];
static BOOSTED: [AtomicU32; 8] = [ZERO; 8]; // 1 if we changed the power mul last frame
static RATED: [AtomicU32; 8] = [ZERO; 8];   // 1 if we changed the animation speed last frame

unsafe extern "C" fn shadow_main(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    // Only act on Shadow's costume slots. Done here instead of registering a
    // costume-filtered agent, so this plugin never overlaps his own registration.
    if ONLY_SHADOW_SLOTS {
        let color = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
        if color < SHADOW_FIRST_SLOT || color > SHADOW_LAST_SLOT {
            return;
        }
    }

    let motion = MotionModule::motion_kind(boma);
    let frame = MotionModule::frame(boma);
    let status = StatusModule::status_kind(boma);
    let slot = (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize) & 7;
    let is = |name: &str| motion == Hash40::new(name).hash;

    // --- Animation speed (faster startup / less ending lag) ---
    // Only touches the speed inside a listed range. Outside it, the speed is put back
    // to 1.0 ONCE (and only if we changed it), so his own speed changes aren't overwritten.
    let mut rate: Option<f32> = None;
    for r in RATES.iter() {
        if is(r.motion) && frame >= r.from && frame <= r.to {
            rate = Some(r.rate);
        }
    }
    // Landing after an aerial: speed the landing animation up
    let in_landing = status == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR;
    let landing_nf = is("landing_air_n") || is("landing_air_f");
    if ENABLE_LANDING && in_landing {
        rate = Some(if landing_nf { LANDING_NF_RATE } else { LANDING_OTHER_RATE });
    }
    if ENABLE_RATES {
        match rate {
            Some(v) => {
                MotionModule::set_rate(boma, v);
                RATED[slot].store(1, Ordering::Relaxed);
            }
            None => {
                if RATED[slot].load(Ordering::Relaxed) != 0 {
                    MotionModule::set_rate(boma, 1.0);
                    RATED[slot].store(0, Ordering::Relaxed);
                }
            }
        }
    }

    // --- Power multipliers (kill power / combo push) ---
    // Only reset to 1.0 if WE changed it last frame, so his own power settings are left alone.
    let mut mul: Option<f32> = None;
    for (m, v) in POWERS.iter() {
        if is(m) {
            mul = Some(*v);
        }
    }
    match if ENABLE_POWERS { mul } else { None } {
        Some(v) => {
            AttackModule::set_power_mul(boma, v);
            BOOSTED[slot].store(1, Ordering::Relaxed);
        }
        None => {
            if BOOSTED[slot].load(Ordering::Relaxed) != 0 {
                AttackModule::set_power_mul(boma, 1.0);
                BOOSTED[slot].store(0, Ordering::Relaxed);
            }
        }
    }

    // --- Cancels (act out of the move) ---
    let hit = AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT);
    for c in CANCELS.iter() {
        if ENABLE_CANCELS && is(c.motion) && frame >= c.from && (!c.on_hit_only || hit) {
            CancelModule::enable_cancel(boma);
        }
    }

    // --- Jab 1 / 2 / 3 -> tilts ---
    let is_jab = is("attack_11") || is("attack_12") || is("attack_13");
    if ENABLE_JAB_CANCEL
        && status == *FIGHTER_STATUS_KIND_ATTACK
        && is_jab
        && frame >= JAB_CANCEL_START
        && (!JAB_CANCEL_ON_HIT_ONLY || hit)
    {
        let cat1 = ControlModule::get_command_flag_cat(boma, 0);
        // Raw input fallback: command flags are often not set during jab
        let attack_pressed = ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK);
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

    // --- Air down special: jump out of it any time ---
    let is_air_lw = is("special_air_lw_start") || is("special_air_lw_loop")
        || is("special_air_lw_hit") || is("special_air_lw_end")
        || is("special_air_lw_start_l") || is("special_air_lw_loop_l")
        || is("special_air_lw_hit_l") || is("special_air_lw_end_l");
    if ENABLE_AIR_LW_JUMP && is_air_lw {
        let jumps_used = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        let jumps_max = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX);
        if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_JUMP) && jumps_used < jumps_max {
            StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_JUMP_AERIAL, true);
        }
    }

    // --- Air side special: jump out of it any time during the move (hit or not) ---
    // "special_air_s_start" is a (guess) at the name of the 14-frame air start.
    let is_air_s = is("special_air_s_start") || is("special_air_s")
        || is("special_air_s_end") || is("special_air_s_end_loop");
    if ENABLE_AIR_S_JUMP && is_air_s {
        let jumps_used = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        let jumps_max = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX);
        if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_JUMP) && jumps_used < jumps_max {
            StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_JUMP_AERIAL, true);
        }
    }

    // --- Nair/fair landing: act out of it early ---
    if ENABLE_LANDING && in_landing && landing_nf && frame >= LANDING_NF_CANCEL_FROM {
        CancelModule::enable_cancel(boma);
    }

    // --- Utilt: jump out of it late in the move ---
    if ENABLE_UTILT_JUMP
        && is("attack_hi3")
        && frame >= UTILT_JUMP_FROM
        && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_JUMP)
    {
        StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_JUMP_SQUAT, true);
    }

    // --- Air side special: interrupt with down air (down + attack, or C-stick down) ---
    if ENABLE_AIR_S_DAIR && is_air_s {
        let down = ControlModule::get_stick_y(boma) < -0.5;
        let cdown = ControlModule::get_sub_stick_y(boma) < -0.7;
        if cdown || (down && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_ATTACK)) {
            CancelModule::enable_cancel(boma);
        }
    }

    // --- Up special height multiplier (emulated) ---
    if ENABLE_UP_B && status == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        let y_now = PostureModule::pos_y(boma);
        let prev = f32::from_bits(PREV_Y[slot].load(Ordering::Relaxed));
        if !prev.is_nan() {
            let dy = y_now - prev;
            if dy > 0.0 {
                let up = Vector3f { x: 0.0, y: dy * (UP_B_HEIGHT_MULT - 1.0), z: 0.0 };
                PostureModule::add_pos(boma, &up);
            }
        }
        // Store height after our boost so it isn't counted as natural movement
        PREV_Y[slot].store(PostureModule::pos_y(boma).to_bits(), Ordering::Relaxed);
    } else {
        PREV_Y[slot].store(NAN_BITS, Ordering::Relaxed);
    }
}

pub fn install() {
    // No costume filter here: the callback checks Shadow's slots itself (see ONLY_SHADOW_SLOTS).
    Agent::new("wolf")
        .on_line(Main, shadow_main)
        .install();
}

#[skyline::main(name = "z_shadow_changes")]
pub fn main() {
    install();
}
