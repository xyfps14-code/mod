#![feature(core_intrinsics, repr_simd, simd_ffi, proc_macro_hygiene)]
#![allow(internal_features, improper_ctypes, improper_ctypes_definitions, unused_mut, unused_parens, unused_variables, static_mut_refs)]

//KO FREEZE (vanilla port of EXO's finishing hit system)
//Predicts, at the moment of the hit, whether an attack is going to KO, then freezes the screen on that hit.
//Every kill gets the freeze, its character specific background and the final kill sound, on any stock. Only the last stock also zooms in.
//Kill prediction credited to the HDR Dev Team, finishing hit effects from EXO.
//All game addresses below are for the same game version EXO targets. On another version they must be updated or the game can crash.

use {
    skyline::hooks::InlineCtx,
    smash::{
        app::{
            lua_bind::*,
            *
        },
        hash40,
        lib::{
            L2CValue,
            lua_const::*,
        },
        lua2cpp::*,
        phx::*
    },
    smash_script::{
        *,
        macros::*
    }
};

/*SETTINGS*/

//How many DI angles are checked, and how many of them may survive for it to still count as a kill
const NUM_ANGLES_CHECKED: i32 = 12;
const NUM_ANGLES_CHECKED_FINAL: i32 = 12;
const SURVIVABLE_ANGLES_ALLOWED: i32 = 0;
const SURVIVABLE_ANGLES_ALLOWED_FINAL: i32 = 1;
//How far into the blastzone a fighter has to get to count as dead
const DEAD_AREA_LENIENCY: f32 = 7.5;
const DEAD_AREA_LENIENCY_FINAL: f32 = 2.5;

/*GAME FUNCTIONS*/

#[skyline::from_offset(0x3ac560)]
fn get_battle_object_from_id(id: u32) -> *mut BattleObject;

//Disables stage visibility
#[skyline::from_offset(0x159fb20)]
fn set_stage_visibility(module_accessor: *mut BattleObjectModuleAccessor, param_2: u32);

unsafe extern "C" {
    #[link_name = "_ZN3app6camera13get_dead_areaEv"]
    fn get_dead_area() -> Rect;

    #[link_name = "_ZN3app8lua_bind38FighterManager__get_fighter_entry_implEPNS_14FighterManagerENS_14FighterEntryIDE"]
    fn get_fighter_entry(manager: *mut smash::app::FighterManager, entry_id: u32) -> *mut u8;

    #[link_name = "_ZN3app16kiiladarzmanager15set_visible_hudEb"]
    fn set_vis_hud(param_1: bool);
}

fn get_fighter_common_from_accessor<'a>(boma: &'a mut BattleObjectModuleAccessor) -> &'a mut L2CFighterCommon {
    unsafe {
        let lua_module = *(boma as *mut BattleObjectModuleAccessor as *mut u64).add(0x190 / 8);
        std::mem::transmute(*((lua_module + 0x1D8) as *mut *mut L2CFighterCommon))
    }
}

pub trait Vec2Ext {
    fn new(x: f32, y: f32) -> Self where Self: Sized;
    fn zero() -> Self where Self: Sized;
}
pub trait Vec3Ext {
    fn new(x: f32, y: f32, z: f32) -> Self where Self: Sized;
    fn zero() -> Self where Self: Sized;
}
impl Vec2Ext for smash::phx::Vector2f {
    fn new(x: f32, y: f32) -> Self { Self { x, y } }
    fn zero() -> Self { Self::new(0.0, 0.0) }
}
impl Vec3Ext for Vector3f {
    fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    fn zero() -> Self { Self::new(0.0, 0.0, 0.0) }
}

/*PER PLAYER KO STATE*/
//EXO keeps these in the fighter's work module. Vanilla has no spare slots, so they live here instead.
//One slot per player, two per player for Ice Climbers (Popo and Nana are tracked separately).

static mut ZOOM_COUNTER: [i32; 16] = [0; 16];
static mut ZOOM_HANDLE: [i32; 16] = [-1; 16];
static mut SCREEN_HIDDEN: [bool; 16] = [false; 16];

unsafe fn slot(boma: *mut BattleObjectModuleAccessor) -> usize {
    let entry_id = (WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize).min(7);
    let is_nana = utility::get_kind(&mut *boma) == *FIGHTER_KIND_NANA;
    entry_id*2 + is_nana as usize
}
unsafe fn zoom_counter(boma: *mut BattleObjectModuleAccessor) -> i32 { ZOOM_COUNTER[slot(boma)] }
unsafe fn set_zoom_counter(boma: *mut BattleObjectModuleAccessor, value: i32) { ZOOM_COUNTER[slot(boma)] = value; }
unsafe fn zoom_handle(boma: *mut BattleObjectModuleAccessor) -> i32 { ZOOM_HANDLE[slot(boma)] }
unsafe fn set_zoom_handle(boma: *mut BattleObjectModuleAccessor, value: i32) { ZOOM_HANDLE[slot(boma)] = value; }
unsafe fn set_ko_screen_hidden(boma: *mut BattleObjectModuleAccessor, value: bool) { SCREEN_HIDDEN[slot(boma)] = value; }
unsafe fn is_ko_screen_hidden(boma: *mut BattleObjectModuleAccessor) -> bool { SCREEN_HIDDEN[slot(boma)] }

//Brings back the stage, the HUD and the camera after a KO screen
unsafe fn restore_ko_screen(boma: *mut BattleObjectModuleAccessor) {
    if is_ko_screen_hidden(boma) {
        set_stage_visibility(boma, 1);
        set_vis_hud(true);
        set_ko_screen_hidden(boma, false);
    }
}

/*RECT*/
#[repr(simd)]
#[derive(Clone, Copy)]
pub struct Rect {
    _vec: [f32;4]
}

impl Rect {
    pub fn x(self) -> f32 {
        unsafe { 
            core::intrinsics::simd::simd_extract(self, 0) 
        }
    }
    pub fn set_x(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 0, value);
        }
    }
    pub fn y(self) -> f32 {
        unsafe { 
            core::intrinsics::simd::simd_extract(self, 1) 
        }
    }
    pub fn set_y(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 1, value);
        }
    }
    pub fn z(self) -> f32 {
        unsafe { 
            core::intrinsics::simd::simd_extract(self, 2)
        }
    }
    pub fn set_z(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 2, value);
        }
    }
    pub fn w(self) -> f32 {
        unsafe { 
            core::intrinsics::simd::simd_extract(self, 3) 
        }
    }
    pub fn set_w(&mut self, value: f32) {
        unsafe {
            *self = core::intrinsics::simd::simd_insert(*self, 3, value);
        }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        (self.x() <= x && x <= self.y()) && (self.w() <= y && y <= self.z())
    }
    pub fn grow(&mut self, x: f32, y: f32) {
        self.set_x(self.x() - x);
        self.set_y(self.y() + x);
        self.set_z(self.z() + y);
        self.set_w(self.w() - y);
    }
}

/*KNOCKBACK PREDICTION*/

//Credit to HDR Dev Team
#[derive(Debug, Copy, Clone)]
pub struct KnockbackCalcContext {
    pub defender_boma: *mut BattleObjectModuleAccessor,
    pub fly_top_angle_lw: f32,
    pub fly_top_angle_hi: f32,
    pub ecb_bottom: Vector4f,
    pub ecb_left: Vector4f,
    pub ecb_right: Vector4f,
    pub knockback: f32,
    pub hitstun: f32,
    pub damage: f32,
    pub sdi_mul: f32,
    pub base_asdi: f32,
    pub sdi_distance: f32,
    pub launch_radians: f32,
    pub launch_speed: Vector2f,
    pub y_chara_speed: f32,
    pub is_tumble: bool,
    pub gravity: f32,
    pub fall_speed: f32,
    pub pos: Vector2f,
    pub pos_prev: Vector2f,
    pub damage_air_brake: f32,
    pub speed_up_mul: f32,
    pub is_tech_possible: bool,
}

impl KnockbackCalcContext {
    pub unsafe fn new(
        defender_boma: *mut BattleObjectModuleAccessor,
        knockback: f32,
        hitstun: f32,
        damage: f32,
        sdi_mul: f32,
        launch_radians: f32,
        launch_speed: Vector2f,
        is_tumble: bool,
    ) -> Self {
        let fly_top_angle_lw= WorkModule::get_param_float(defender_boma, hash40("battle_object"), hash40("fly_top_angle_lw"));
        let fly_top_angle_hi= WorkModule::get_param_float(defender_boma, hash40("battle_object"), hash40("fly_top_angle_hi"));
        let ecb_bottom = *GroundModule::get_rhombus(defender_boma, true).add(1);
        let ecb_left =   *GroundModule::get_rhombus(defender_boma, true).add(2);
        let ecb_right =  *GroundModule::get_rhombus(defender_boma, true).add(3);
        let y_chara_speed = 0.0;
        let gravity = WorkModule::get_param_float(defender_boma, hash40("air_accel_y"), 0);
        let fall_speed = WorkModule::get_param_float(defender_boma, hash40("air_speed_y_stable"), 0);
        let pos = Vector2f::new(ecb_bottom.x, ecb_bottom.y);
        let pos_prev = Vector2f::new(pos.x, pos.y);
        let damage_air_brake = WorkModule::get_param_float(defender_boma, hash40("common"), hash40("damage_air_brake"));
        let speed_up_mul = if WorkModule::is_flag(defender_boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_SPEED_UP) {
            WorkModule::get_float(defender_boma, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_SPEED_UP_MAX_MAG)
        } 
        else {
            1.0
        };
        let sdi_frame = WorkModule::get_param_int(defender_boma, hash40("common"), hash40("hit_stop_delay_flick_frame"));
        let sdi_max_count = WorkModule::get_param_int(defender_boma, hash40("common"), hash40("hit_stop_delay_flick_max_count"));
        let base_sdi = WorkModule::get_param_float(defender_boma, hash40("common"), hash40("hit_stop_delay_flick_mul"));
        let base_asdi = WorkModule::get_param_float(defender_boma, hash40("common"), hash40("hit_stop_delay_auto_mul"));
        let hitlag_max = WorkModule::get_param_float(defender_boma, hash40("battle_object"), hash40("hitstop_frame_max"));
        let hitlag_add = WorkModule::get_param_float(defender_boma, hash40("battle_object"), hash40("hitstop_frame_add"));
        let hitlag_mul = WorkModule::get_param_float(defender_boma, hash40("battle_object"), hash40("hitstop_frame_mul"));
        let hitlag = (2.0*(damage*hitlag_mul+hitlag_add)).clamp(0.0, hitlag_max).floor();
        let sdi_count = ((hitlag-1.0)/(sdi_frame as f32)).clamp(0.0, sdi_max_count as f32).floor();
        let sdi_distance = (sdi_count*base_sdi+base_asdi)*sdi_mul;
        let is_tech_possible = false;
        let mut context = Self {
            defender_boma,
            fly_top_angle_lw,
            fly_top_angle_hi,
            ecb_bottom,
            ecb_left,
            ecb_right,
            knockback,
            hitstun,
            damage,
            sdi_mul,
            base_asdi,
            sdi_distance,
            launch_radians,
            launch_speed,
            y_chara_speed,
            is_tumble,
            gravity,
            fall_speed,
            pos,
            pos_prev,
            damage_air_brake,
            speed_up_mul,
            is_tech_possible,
        };
        return context;
    }
    pub unsafe fn reset_angle(&mut self, launch_radians: f32) {
        // calculate values that depend on the new angle
        let mag = (self.launch_speed.y.powi(2) + self.launch_speed.x.powi(2)).sqrt();
        let launch_speed = Vector2f::new(
            launch_radians.cos() * mag,
            launch_radians.sin() * mag,
        );
        // update the context
        self.launch_radians = launch_radians;
        self.launch_speed = launch_speed;
    }
    pub unsafe fn initial_launch_collision_check(&mut self) {
        let defender_boma = self.defender_boma;
        // check left wall tech
        let ecb_offset = self.ecb_left.x - self.ecb_bottom.x;
        if GroundModule::ray_check(defender_boma, &self.pos, &Vector2f{ x: -1.0 * self.sdi_distance + ecb_offset, y: 0.0}, true) == 1 {
            self.is_tech_possible = true;
            return;
        }
        // check right wall tech
        let ecb_offset = self.ecb_right.x - self.ecb_bottom.x;
        if GroundModule::ray_check(defender_boma, &self.pos, &Vector2f{ x: self.sdi_distance + ecb_offset, y: 0.0}, true) == 1 {
            self.is_tech_possible = true;
            return;
        }
        // check floor tech
        if self.pos.y - self.pos_prev.y < self.base_asdi * self.sdi_mul && GroundModule::ray_check(defender_boma, &self.pos, &Vector2f{ x: 0.0, y: self.sdi_distance}, true) == 1 {
            self.is_tech_possible = true;
            return;
        }
    }
    pub unsafe fn collision_check(&mut self) {
        let defender_boma = self.defender_boma;
        let diff = Vector2f::new(self.pos.x - self.pos_prev.x, self.pos.y - self.pos_prev.y);
        if GroundModule::ray_check(defender_boma, &self.pos_prev, &diff, diff.y <= 0.0 /*only check for platforms if going downwards*/) == 1 {
            self.is_tech_possible = true;
            return;
        }
    }
    pub unsafe fn step(&mut self) {
        let kb_angle = self.launch_speed.y.atan2(self.launch_speed.x);
        let decay = Vector2f::new(self.damage_air_brake * kb_angle.cos().abs(), self.damage_air_brake * kb_angle.sin().abs());
        self.pos_prev.x = self.pos.x;
        self.pos_prev.y = self.pos.y;
        self.pos.x += self.launch_speed.x;
        self.pos.y += self.launch_speed.y + self.y_chara_speed;
        if (self.launch_speed.x != 0.0) {
            let dir = f32::signum(self.launch_speed.x);
            self.launch_speed.x = f32::abs(self.launch_speed.x) - decay.x;
            if (self.launch_speed.x < 0.0) {
                self.launch_speed.x = 0.0;
            } 
            else {
              self.launch_speed.x *= dir;
            }
        }
        if (self.launch_speed.y != 0.0) {
            let dir = f32::signum(self.launch_speed.y);
            self.launch_speed.y = f32::abs(self.launch_speed.y) - decay.y;
            if (self.launch_speed.y < 0.0) {
                self.launch_speed.y = 0.0;
            } 
            else {
                self.launch_speed.y *= dir;
            }
        }
        self.y_chara_speed = f32::max(self.y_chara_speed - self.gravity, -self.fall_speed);
    }
    pub unsafe fn get_trajectory(&mut self) -> Vec<Vector2f> {
        let mut trajectory = Vec::new();
        for i in 0..self.hitstun.floor() as i32 {
            trajectory.push(Vector2f::new(self.pos.x, self.pos.y));
            self.step();
            if i == 0 {
                self.initial_launch_collision_check();
            }
            self.collision_check();
            if self.is_tech_possible {
                break;
            }
        }
        return trajectory;
    }
    pub unsafe fn is_finishing_hit(&mut self, is_final: bool) -> bool {
        let defender_boma = self.defender_boma;
        let (num_angles_checked, survivable_angles_allowed, dead_area_leniency_x, dead_area_leniency_y) = if is_final {
            (NUM_ANGLES_CHECKED_FINAL, SURVIVABLE_ANGLES_ALLOWED_FINAL, DEAD_AREA_LENIENCY_FINAL, DEAD_AREA_LENIENCY_FINAL)
        }
        else {
            let x = DEAD_AREA_LENIENCY.max(self.sdi_distance);
            let y = if StatusModule::situation_kind(defender_boma) != *SITUATION_KIND_GROUND {DEAD_AREA_LENIENCY.max(self.sdi_distance)} else {DEAD_AREA_LENIENCY};
            (NUM_ANGLES_CHECKED, SURVIVABLE_ANGLES_ALLOWED, x, y)
        };
        let mut blastzones = get_dead_area();
        blastzones.grow(dead_area_leniency_x, dead_area_leniency_y);
        let kb_angle = self.launch_speed.y.atan2(self.launch_speed.x).to_degrees();
        let di_angle = WorkModule::get_param_float(defender_boma, hash40("common"), hash40("damage_fly_correction_max"));
        let min_di = kb_angle-di_angle;
        let max_di = kb_angle+di_angle;
        let step = (di_angle*2.0)/(num_angles_checked as f32);
        let mut survivable_angles = 0;
        let original_context = self.clone();
        for idx in 0..num_angles_checked + 1 {
            let new_radians = (min_di+(idx as f32*step)).to_radians(); //calc and update the DI angle
            *self = original_context.clone(); //reset everything to scratch
            self.reset_angle(new_radians);
            let trajectory = self.get_trajectory(); //check if it kills at this angle
            let mut trajectory_kills = false;
            for (frame, pos) in trajectory.iter().enumerate() {
                if !blastzones.contains(pos.x, pos.y) {
                    trajectory_kills = true; //break early so we don't waste effort
                    break;
                }
            }
            if !trajectory_kills {
                survivable_angles += 1;
            }
            if survivable_angles > survivable_angles_allowed {
                return false; //return early so we don't waste effort
            }
        }
        return true;
    }
}

/*FINISHING HIT*/

pub unsafe extern "C" fn calculate_finishing_hit(defender: u32, attacker: u32, knockback_info: *const f32) {
    *(knockback_info.add(0x4C/4) as *mut u32) = 60; //Hitstop Frames forcibly set to 60
    let defender_battle_object = *get_battle_object_from_id(defender);
    let defender_boma = defender_battle_object.module_accessor;
    let defender_category = utility::get_category(&mut *defender_boma);
    let defender_agent = get_fighter_common_from_accessor(&mut *defender_boma);
    let attacker_battle_object = *get_battle_object_from_id(attacker);
    let attacker_boma = attacker_battle_object.module_accessor;
    if !is_potential_finishing_hit(defender_boma, attacker_boma) { 
        return;
    }
    if !is_valid_finishing_hit(knockback_info, &mut *defender_boma) { 
        return;
    }
    if defender_category == *BATTLE_OBJECT_CATEGORY_FIGHTER {
    }
    call_finishing_hit_effects(&mut *defender_boma, defender_agent, &mut *attacker_boma);
}

unsafe extern "C" fn is_potential_finishing_hit(defender_boma: *mut BattleObjectModuleAccessor, attacker_boma: *mut BattleObjectModuleAccessor) -> bool {
    let defender_category = utility::get_category(&mut *defender_boma);
    let attacker_category = utility::get_category(&mut *attacker_boma);
    if defender_category != *BATTLE_OBJECT_CATEGORY_FIGHTER { 
        return false;
    }
    if ![*BATTLE_OBJECT_CATEGORY_FIGHTER, *BATTLE_OBJECT_CATEGORY_WEAPON].contains(&attacker_category) { 
        return false; 
    }
    if zoom_counter(defender_boma) > 0 {
        return false; 
    }
    if attacker_category == *BATTLE_OBJECT_CATEGORY_FIGHTER && is_no_finishing_hit(attacker_boma) { 
        return false; 
    }
    return true;
}

unsafe extern "C" fn is_no_finishing_hit(attacker_boma: *mut BattleObjectModuleAccessor) -> bool {
    //for some reason this function always returns true for weapons
    for is_abs in [false, true] {
        for id in 0..8 {
            let attack_data = smash::app::lua_bind::AttackModule::attack_data(attacker_boma, id, is_abs);
            let off = if is_abs { 0xd9 } else { 0xc9 };
            if smash::app::lua_bind::AttackModule::is_attack(attacker_boma, id, is_abs) 
            && *attack_data.cast::<bool>().add(off) {
                return true;
            }
        }
    }
    return false;
}

unsafe extern "C" fn is_valid_finishing_hit(knockback_info: *const f32, defender_boma: &mut BattleObjectModuleAccessor) -> bool {
    let knockback = *knockback_info;
    let hitstun = *knockback_info.add(0x48 / 4);
    let damage = *knockback_info.add(22);
    let sdi_mul = *knockback_info.add(24);
    let launch_radians = *knockback_info.add(0x10);
    let launch_speed = Vector2f::new(*knockback_info.add(4), *knockback_info.add(5));
    let is_tumble = *(knockback_info.add(1) as *const u32) >= 3;
    let mut context = KnockbackCalcContext::new(
        defender_boma,
        knockback,
        hitstun,
        damage,
        sdi_mul,
        launch_radians,
        launch_speed,
        is_tumble,
    );
    let is_final = is_final_killing_hit(defender_boma);
    return if FighterUtil::is_hp_mode(defender_boma) {
        let entry_id = WorkModule::get_int(defender_boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        let fighter_info = lua_bind::FighterManager::get_fighter_information(singletons::FighterManager(), smash::app::FighterEntryID(entry_id as i32));
        let hit_point = lua_bind::FighterInformation::hit_point(fighter_info);
        hit_point <= 0.0
    }
    else {
        context.is_finishing_hit(is_final)
    };
}

pub unsafe extern "C" fn is_final_killing_hit(defender_boma: &mut BattleObjectModuleAccessor) -> bool {
    if is_teammate_alive(defender_boma) { 
        return false; 
    }
    // check if the defender is on their last stock
    let defender_entry_id = WorkModule::get_int(defender_boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    let fighter_info = smash::app::lua_bind::FighterManager::get_fighter_information(singletons::FighterManager(), smash::app::FighterEntryID(defender_entry_id));
    if smash::app::lua_bind::FighterInformation::stock_count(fighter_info) != 1 {
        return false;
    }
    return true;
}

unsafe extern "C" fn is_teammate_alive(defender_boma: &mut BattleObjectModuleAccessor) -> bool {
    for object_id in get_all_active_battle_object_ids() {
        let object = get_battle_object_from_id(object_id);
        if object.is_null() { 
            continue; //skip null
        }
        let other_boma = &mut *(*object).module_accessor;
        if utility::get_kind(other_boma) == *FIGHTER_KIND_NANA { 
            continue; //skip nana
        }
        let defender_entry_id = WorkModule::get_int(defender_boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
        let other_entry_id = WorkModule::get_int(other_boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
        if defender_entry_id == other_entry_id { 
            continue; //skip this boma if it belongs to the same player
        }
        let fighter_info = smash::app::lua_bind::FighterManager::get_fighter_information(singletons::FighterManager(), smash::app::FighterEntryID(other_entry_id));
        if FighterUtil::get_team_color(defender_boma) == FighterUtil::get_team_color(other_boma) && smash::app::lua_bind::FighterInformation::stock_count(fighter_info) > 0 { 
            return true; //check if another player on the same team has at least one stock
        }
    }
    return false;
}

unsafe extern "C" fn call_finishing_hit_effects(defender_boma: &mut BattleObjectModuleAccessor, defender_agent: &mut L2CFighterCommon, attacker_boma: &mut BattleObjectModuleAccessor) {
    let attacker_category = utility::get_category(attacker_boma);
    let attacker_kind = utility::get_kind(attacker_boma);
    let attacker_lr = PostureModule::lr(attacker_boma);
    if is_final_killing_hit(defender_boma) {
        let handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_finishhit"), false, true, true);
        EffectModule::set_billboard(defender_boma, handle as u32, true);
        EffectModule::set_disable_render_offset_last(defender_boma);
        set_zoom_handle(defender_boma, handle as i32);
        set_zoom_counter(defender_boma, 60);
        CAM_ZOOM_IN_arg5(defender_agent, 2.0, 0.0, 1.8, 0.0, 0.0);
        QUAKE(defender_agent, *CAMERA_QUAKE_KIND_XL);
        set_stage_visibility(attacker_boma, 0);
        set_vis_hud(false);
        set_ko_screen_hidden(defender_boma, true);
        SoundModule::play_se(defender_boma, Hash40::new("se_common_finishhit"), false, false, false, false, enSEType(0));
        sv_animcmd::EFFECT_GLOBAL_BACK_GROUND(defender_agent.lua_state_agent);
    }
    else {
        if attacker_category == *BATTLE_OBJECT_CATEGORY_FIGHTER {
            let handle;
            match attacker_kind {
                _ if attacker_kind == *FIGHTER_KIND_MARIO => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_mario_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DONKEY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_donkey_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_LINK => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_link_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SAMUS => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_samus_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SAMUSD => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_samusd_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_YOSHI => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_yoshi_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_KIRBY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_kirby_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_FOX => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_vortex"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *FIGHTER_KIND_PIKACHU => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pikachu_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_LUIGI => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_luigi_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_NESS => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ness_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_CAPTAIN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_captain_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PURIN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_purin_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PEACH => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_peach_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DAISY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_daisy_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_KOOPA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_koopa_final"), false, false, false);
                },
                _ if [*FIGHTER_KIND_POPO, *FIGHTER_KIND_NANA].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_popo_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SHEIK => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_sheik_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_ZELDA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_zelda_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_MARIOD => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_mariod_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PICHU => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pichu_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_FALCO => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_lightning"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0)
                },
                _ if attacker_kind == *FIGHTER_KIND_MARTH => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_marth_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_LUCINA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_lucina_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_YOUNGLINK => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_younglink_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_GANON => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ganon_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_MEWTWO => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_mewtwo_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_ROY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_roy_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_CHROM => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_chrom_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_GAMEWATCH => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_gamewatch_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_METAKNIGHT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_metaknight_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PIT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pit_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PITB => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pitb_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SZEROSUIT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_szerosuit_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_WARIO => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_wario_final2"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SNAKE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_snake_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_IKE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ike_final"), false, false, false);
                },
                _ if [*FIGHTER_KIND_PZENIGAME, *FIGHTER_KIND_PFUSHIGISOU, *FIGHTER_KIND_PLIZARDON].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ptrainer_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DIDDY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_diddy_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_LUCAS => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_lucas_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SONIC => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_sonic_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DEDEDE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_dedede_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PIKMIN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pikmin_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_LUCARIO => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_lucario_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_ROBOT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_robot_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_TOONLINK => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_toonlink_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_WOLF => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_vortex2"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *FIGHTER_KIND_MURABITO => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_murabito_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_ROCKMAN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_rockman_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_WIIFIT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_wiifit_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_ROSETTA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_rosetta_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_LITTLEMAC => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_littlemac_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_GEKKOUGA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_gekkouga_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PALUTENA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_palutena_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PACMAN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pacman_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_REFLET => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_reflet_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SHULK => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_shulk_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_KOOPAJR => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_koopajr_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DUCKHUNT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_duckhunt_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_RYU => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("critical_hit"), Hash40::new("handr"), &Vector3f{x: 30.0*attacker_lr, y: 0.0, z: 0.0}, &Vector3f::zero(), 30.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *FIGHTER_KIND_KEN => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("critical_hit"), Hash40::new("top"), &Vector3f{x: 30.0*attacker_lr, y: 0.0, z: 0.0}, &Vector3f::zero(), 30.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *FIGHTER_KIND_CLOUD => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_cloud_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_KAMUI => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_kamui_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_BAYONETTA => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_bayonetta_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_INKLING => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_inkling_final_l2"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_RIDLEY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ridley_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SIMON => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_simon_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_RICHTER => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_richter_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_KROOL => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_krool_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_SHIZUE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_shizue_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_GAOGAEN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_gaogaen_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PACKUN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_packun_final2"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_JACK => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_jack_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_BRAVE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_brave_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_BUDDY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_buddy_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DOLLY => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_dolly_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_MASTER => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_master_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_TANTAN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_tantan_final_endl"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_PICKEL => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pickel_final_end"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_EDGE => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("edge_win_fire"), Hash40::new("top"), &Vector3f{x: 500.0*attacker_lr, y: -300.0, z: 0.0}, &Vector3f::zero(), 20.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *FIGHTER_KIND_EFLAME => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_eflame_final2"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_ELIGHT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_eelight_final2"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_DEMON => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_demon_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_TRAIL => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_trail_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_MIIFIGHTER => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_miifighter_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_MIISWORDSMAN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_miiswordsman_final"), false, false, false);
                },
                _ if attacker_kind == *FIGHTER_KIND_MIIGUNNER => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_miigunner_final"), false, false, false);
                },
                _ => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_criticalhit"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                }
            };
            EffectModule::set_billboard(defender_boma, handle as u32, true);
            EffectModule::set_disable_render_offset_last(defender_boma);
            EffectModule::set_rate(defender_boma, handle as u32, 2.0);
            set_zoom_handle(defender_boma, handle as i32);
            set_zoom_counter(defender_boma, 80);
        }
        if attacker_category == *BATTLE_OBJECT_CATEGORY_WEAPON {
            let handle;
            match attacker_kind {
                _ if [*WEAPON_KIND_MARIO_FIREBALL, *WEAPON_KIND_MARIO_HUGE_FLAME].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_mario_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_LINK_SWORD_BEAM, *WEAPON_KIND_LINK_BOWARROW, *WEAPON_KIND_LINK_BOOMERANG].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_link_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SAMUS_CSHOT, *WEAPON_KIND_SAMUS_MISSILE, *WEAPON_KIND_SAMUS_SUPERMISSILE, *WEAPON_KIND_SAMUS_BOMB].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_samus_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SAMUSD_CSHOT, *WEAPON_KIND_SAMUSD_MISSILE, *WEAPON_KIND_SAMUSD_SUPERMISSILE, *WEAPON_KIND_SAMUSD_BOMB].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_samusd_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_YOSHI_TAMAGO, *WEAPON_KIND_YOSHI_STAR].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_yoshi_final"), false, false, false)
                },
                _ if [*WEAPON_KIND_KIRBY_HAMMER, *WEAPON_KIND_KIRBY_FINALCUTTERSHOT, *WEAPON_KIND_KIRBY_ROSETTATICOMISSILE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_kirby_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_FOX_BLASTER_BULLET, *WEAPON_KIND_FOX_ILLUSION].contains(&attacker_kind) => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_vortex"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if [*WEAPON_KIND_PIKACHU_DENGEKI, *WEAPON_KIND_PIKACHU_DENGEKIDAMA, *WEAPON_KIND_PIKACHU_KAMINARI].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pikachu_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_LUIGI_FIREBALL => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_luigi_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_NESS_YOYO_HEAD, *WEAPON_KIND_NESS_PK_FLASH, *WEAPON_KIND_NESS_PK_FIRE, *WEAPON_KIND_NESS_PK_THUNDER].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ness_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_PEACH_KINOPIOSPORE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_peach_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_KOOPA_BREATH => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_koopa_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_POPO_ICESHOT, *WEAPON_KIND_POPO_BLIZZARD].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_popo_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SHEIK_NEEDLE, *WEAPON_KIND_SHEIK_FUSIN].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_sheik_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_ZELDA_DEIN, *WEAPON_KIND_ZELDA_DEIN_S, *WEAPON_KIND_ZELDA_PHANTOM].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_zelda_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_MARIOD_DRCAPSULE, *WEAPON_KIND_MARIOD_HUGE_CAPSULE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_mariod_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_PICHU_DENGEKI, *WEAPON_KIND_PICHU_DENGEKIDAMA, *WEAPON_KIND_PICHU_KAMINARI].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pichu_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_FALCO_BLASTER_BULLET, *WEAPON_KIND_FALCO_ILLUSION].contains(&attacker_kind) => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_lightning"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if [*WEAPON_KIND_YOUNGLINK_BOWARROW, *WEAPON_KIND_YOUNGLINK_HOOKSHOT_HAND, *WEAPON_KIND_YOUNGLINK_BOOMERANG].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_younglink_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_MEWTWO_SHADOWBALL, *WEAPON_KIND_MEWTWO_BINDBALL, *WEAPON_KIND_MEWTWO_BINDBALL, *WEAPON_KIND_MEWTWO_PSYCHOBREAK].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_mewtwo_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_GAMEWATCH_NORMAL_WEAPON, *WEAPON_KIND_GAMEWATCH_BOMB, *WEAPON_KIND_GAMEWATCH_PARACHUTE, *WEAPON_KIND_GAMEWATCH_BREATH, *WEAPON_KIND_GAMEWATCH_FOOD, *WEAPON_KIND_GAMEWATCH_RESCUE, *WEAPON_KIND_GAMEWATCH_OIL].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_gamewatch_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_PIT_BOWARROW => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pit_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_PITB_BOWARROW => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pitb_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SZEROSUIT_PARALYZER_BULLET, *WEAPON_KIND_SZEROSUIT_WHIP, *WEAPON_KIND_SZEROSUIT_WHIP2].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_szerosuit_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SNAKE_RPG7, *WEAPON_KIND_SNAKE_TRENCHMORTAR, *WEAPON_KIND_SNAKE_TRENCHMORTAR_BULLET, *WEAPON_KIND_SNAKE_GRENADE, *WEAPON_KIND_SNAKE_NIKITA_MISSILE, *WEAPON_KIND_SNAKE_CYPHER, *WEAPON_KIND_SNAKE_C4].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_snake_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_PZENIGAME_WATER, *WEAPON_KIND_PFUSHIGISOU_LEAFCUTTER, *WEAPON_KIND_PFUSHIGISOU_VINE, *WEAPON_KIND_PLIZARDON_EXPLOSION].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ptrainer_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_DIDDY_PEANUTS, *WEAPON_KIND_DIDDY_EXPLOSION].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_diddy_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_LUCAS_PK_FREEZE, *WEAPON_KIND_LUCAS_PK_FIRE, *WEAPON_KIND_LUCAS_PK_THUNDER].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_lucas_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_SONIC_SUPERSONIC => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_sonic_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_DEDEDE_GORDO, *WEAPON_KIND_DEDEDE_STAR].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_dedede_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_PIKMIN_PIKMIN => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pikmin_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_LUCARIO_AURABALL, *WEAPON_KIND_LUCARIO_QIGONG].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_lucario_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_ROBOT_BEAM => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_robot_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_TOONLINK_HOOKSHOT, *WEAPON_KIND_TOONLINK_BOWARROW, *WEAPON_KIND_TOONLINK_BOOMERANG].contains(&attacker_kind)  => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_toonlink_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_WOLF_BLASTER_BULLET, *WEAPON_KIND_WOLF_ILLUSION].contains(&attacker_kind) => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_vortex2"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if [*WEAPON_KIND_MURABITO_WEEDS, *WEAPON_KIND_MURABITO_FLOWERPOT, *WEAPON_KIND_MURABITO_BOWLING_BALL, *WEAPON_KIND_MURABITO_FIREWORK, *WEAPON_KIND_MURABITO_BULLET, *WEAPON_KIND_MURABITO_CLAYROCKET, *WEAPON_KIND_MURABITO_TREE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_murabito_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_ROCKMAN_CHARGESHOT, *WEAPON_KIND_ROCKMAN_AIRSHOOTER, *WEAPON_KIND_ROCKMAN_HARDKNUCKLE, *WEAPON_KIND_ROCKMAN_CRASHBOMB, *WEAPON_KIND_ROCKMAN_LEAFSHIELD].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_rockman_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_WIIFIT_SUNBULLET, *WEAPON_KIND_WIIFIT_HULAHOOP].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_wiifit_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_ROSETTA_METEOR, *WEAPON_KIND_ROSETTA_STARPIECE, *WEAPON_KIND_ROSETTA_TICO].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_rosetta_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_GEKKOUGA_SHURIKEN, *WEAPON_KIND_GEKKOUGA_WATER].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_gekkouga_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_PALUTENA_AUTOAIMBULLET, *WEAPON_KIND_PALUTENA_EXPLOSIVEFLAME, *WEAPON_KIND_PALUTENA_BEAM].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_palutena_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_PACMAN_FIREHYDRANT => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pacman_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_REFLET_THUNDER, *WEAPON_KIND_REFLET_GIGAFIRE, *WEAPON_KIND_REFLET_ELWIND].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_reflet_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_KOOPAJR_CANNONBALL, *WEAPON_KIND_KOOPAJR_HAMMER].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_koopajr_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_DUCKHUNT_CAN, *WEAPON_KIND_DUCKHUNT_CLAY, *WEAPON_KIND_DUCKHUNT_GUNMANBULLET].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_duckhunt_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_RYU_HADOKEN => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("critical_hit"), Hash40::new("handr"), &Vector3f{x: 30.0*attacker_lr, y: 0.0, z: 0.0}, &Vector3f::zero(), 30.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *WEAPON_KIND_KEN_HADOKEN => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("critical_hit"), Hash40::new("top"), &Vector3f{x: 30.0*attacker_lr, y: 0.0, z: 0.0}, &Vector3f::zero(), 30.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *WEAPON_KIND_CLOUD_WAVE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_cloud_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_KAMUI_DRAGONHAND, *WEAPON_KIND_KAMUI_RYUSENSYA, *WEAPON_KIND_KAMUI_SPEARHAND, *WEAPON_KIND_KAMUI_WATERDRAGON, *WEAPON_KIND_KAMUI_WATERSTREAM].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_kamui_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_BAYONETTA_WICKEDWEAVEARM, *WEAPON_KIND_BAYONETTA_WICKEDWEAVELEG, *WEAPON_KIND_BAYONETTA_SPECIALN_BULLET].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_bayonetta_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_INKLING_BRUSH, *WEAPON_KIND_INKLING_INKBULLET, *WEAPON_KIND_INKLING_ROLLER, *WEAPON_KIND_INKLING_SPLASHBOMB].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_inkling_final_l2"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_RIDLEY_BREATH => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_ridley_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SIMON_AXE, *WEAPON_KIND_SIMON_CROSS, *WEAPON_KIND_SIMON_WHIP, *WEAPON_KIND_SIMON_WHIP2, *WEAPON_KIND_SIMON_WHIPWIRE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_simon_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_RICHTER_AXE, *WEAPON_KIND_RICHTER_CROSS, *WEAPON_KIND_RICHTER_WHIP, *WEAPON_KIND_RICHTER_WHIP2, *WEAPON_KIND_RICHTER_WHIPWIRE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_richter_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_KROOL_IRONBALL, *WEAPON_KIND_KROOL_CROWN].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_krool_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_SHIZUE_PICOPICOHAMMER, *WEAPON_KIND_SHIZUE_WEEDS, *WEAPON_KIND_SHIZUE_POT, *WEAPON_KIND_SHIZUE_TRAFFICSIGN, *WEAPON_KIND_SHIZUE_POMPON, *WEAPON_KIND_SHIZUE_BULLET, *WEAPON_KIND_SHIZUE_CLAYROCKET].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_shizue_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_PACKUN_SPIKEBALL => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_packun_final2"), false, false, false);
                },
                _ if [*WEAPON_KIND_JACK_FIRE, *WEAPON_KIND_JACK_FIRE2, *WEAPON_KIND_JACK_WIREROPE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_jack_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_BRAVE_BLUE, *WEAPON_KIND_BRAVE_CRASH, *WEAPON_KIND_BRAVE_DEATHBALL, *WEAPON_KIND_BRAVE_EXPLOSION, *WEAPON_KIND_BRAVE_FIREBALL, *WEAPON_KIND_BRAVE_FLASH, *WEAPON_KIND_BRAVE_LIGHTNING, *WEAPON_KIND_BRAVE_SLEEP, *WEAPON_KIND_BRAVE_SPARK, *WEAPON_KIND_BRAVE_TORNADO].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_brave_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_BUDDY_BULLET, *WEAPON_KIND_BUDDY_PAD].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_buddy_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_DOLLY_WAVE => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_dolly_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_MASTER_ARROW1, *WEAPON_KIND_MASTER_ARROW2, *WEAPON_KIND_MASTER_AXE, *WEAPON_KIND_MASTER_BOW, *WEAPON_KIND_MASTER_SPEAR, *WEAPON_KIND_MASTER_SWORD, *WEAPON_KIND_MASTER_SWORD2].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_master_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_TANTAN_BEAM, *WEAPON_KIND_TANTAN_PUNCH1, *WEAPON_KIND_TANTAN_PUNCH2, *WEAPON_KIND_TANTAN_PUNCH3, *WEAPON_KIND_TANTAN_RING, *WEAPON_KIND_TANTAN_SPIRALLEFT, *WEAPON_KIND_TANTAN_SPIRALLEFTLOUPE, *WEAPON_KIND_TANTAN_SPIRALRIGHT, *WEAPON_KIND_TANTAN_SPIRALRIGHTLOUPE, *WEAPON_KIND_TANTAN_SPIRALSIMPLE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_tantan_final_end"), false, false, false);
                },
                _ if [*WEAPON_KIND_PICKEL_AXE, *WEAPON_KIND_PICKEL_FIRE, *WEAPON_KIND_PICKEL_MELT, *WEAPON_KIND_PICKEL_PICK, *WEAPON_KIND_PICKEL_PUSHOBJECT, *WEAPON_KIND_PICKEL_STUFF, *WEAPON_KIND_PICKEL_SWORD, *WEAPON_KIND_PICKEL_TROLLEY].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_pickel_final_end"), false, false, false);
                },
                _ if [*WEAPON_KIND_EDGE_FIRE, *WEAPON_KIND_EDGE_FLARE2, *WEAPON_KIND_EDGE_FLASH].contains(&attacker_kind) => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("edge_win_fire"), Hash40::new("top"), &Vector3f{x: 500.0*attacker_lr, y: -300.0, z: 0.0}, &Vector3f::zero(), 20.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                },
                _ if attacker_kind == *WEAPON_KIND_EFLAME_ESWORD => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_eflame_final2"), false, false, false);
                },
                _ if [*WEAPON_KIND_ELIGHT_EXPROSIVESHOT, *WEAPON_KIND_ELIGHT_METEOR, *WEAPON_KIND_ELIGHT_SPREADBULLET].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_eelight_final2"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_DEMON_BLASTER => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_demon_final"), false, false, false);
                },
                _ if [0x25F, 0x261, 0x262].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_trail_final"), false, false, false);
                },
                _ if attacker_kind == *WEAPON_KIND_MIIFIGHTER_IRONBALL => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_miifighter_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_MIISWORDSMAN_LIGHTSHURIKEN, *WEAPON_KIND_MIISWORDSMAN_CHAKRAM].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_miiswordsman_final"), false, false, false);
                },
                _ if [*WEAPON_KIND_MIIGUNNER_ATTACKAIRF_BULLET, *WEAPON_KIND_MIIGUNNER_FLAMEPILLAR, *WEAPON_KIND_MIIGUNNER_GRENADELAUNCHER, *WEAPON_KIND_MIIGUNNER_GROUNDBOMB, *WEAPON_KIND_MIIGUNNER_LASER, *WEAPON_KIND_MIIGUNNER_GUNNERCHARGE, *WEAPON_KIND_MIIGUNNER_RAPIDSHOT_BULLET, *WEAPON_KIND_MIIGUNNER_STEALTHBOMB_S, *WEAPON_KIND_MIIGUNNER_SUPERMISSILE].contains(&attacker_kind) => {
                    handle = EffectModule::req_screen(defender_boma, Hash40::new("bg_miigunner_final"), false, false, false)
                },
                _ => {
                    handle = EffectModule::req_on_joint(defender_boma, Hash40::new("sys_bg_criticalhit"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0, &Vector3f::zero(), &Vector3f::zero(), true, 0, 0, 0);
                }
            };
            EffectModule::set_billboard(defender_boma, handle as u32, true);
            EffectModule::set_disable_render_offset_last(defender_boma);
            EffectModule::set_rate(defender_boma, handle as u32, 2.0);
            set_zoom_handle(defender_boma, handle as i32);
            set_zoom_counter(defender_boma, 80);
        }
        match attacker_kind {
            _ if attacker_kind == *FIGHTER_KIND_PZENIGAME => SoundModule::play_se(attacker_boma, Hash40::new("vc_ptrainer_win_pzenigame"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_PFUSHIGISOU => SoundModule::play_se(attacker_boma, Hash40::new("vc_ptrainer_win_pfushigisou"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_PLIZARDON => SoundModule::play_se(attacker_boma, Hash40::new("vc_ptrainer_win_plizardon"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_LITTLEMAC => SoundModule::play_se(attacker_boma, Hash40::new("vc_littlemac_win_dl06"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_REFLET => SoundModule::play_se(attacker_boma, Hash40::new("vc_reflet_final_chrom09"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_JACK => SoundModule::play_se(attacker_boma, Hash40::new("vc_jack_appeal01"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_EFLAME => SoundModule::play_se(attacker_boma, Hash40::new("vc_eflame_diver_apeal01"), true, false, false, false, enSEType(0)),
            _ if attacker_kind == *FIGHTER_KIND_ELIGHT => SoundModule::play_se(attacker_boma, Hash40::new("vc_elight_diver_apeal01"), true, false, false, false, enSEType(0)),
            _ => 0
        };
        SoundModule::play_se(defender_boma, Hash40::new("se_common_finishhit"), false, false, false, false, enSEType(0)); //final kill sound
        SoundModule::play_se(defender_boma, Hash40::new("se_common_boss_down"), false, false, false, false, enSEType(0));
    }
    SlowModule::set_whole(attacker_boma, 8, 25);
    SlowModule::set_whole(defender_boma, 8, 25);
    StopModule::set_hit_stop_frame(defender_boma, 20, true);
}

/*CLEANUP*/
pub unsafe extern "C" fn final_zoom_effect_remove(boma: *mut BattleObjectModuleAccessor, effect_handle: i32) {
    let agent = get_fighter_common_from_accessor(&mut *boma);
    if effect_handle != *EFFECT_HANDLE_NULL || EffectModule::is_exist_effect(boma, effect_handle as u32) {
        EffectModule::kill(boma, effect_handle as u32, true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_criticalhit"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_finishhit"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_black"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_vortex"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_vortex2"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_lightning"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("critical_hit"), true, true);
		EFFECT_OFF_KIND(agent, Hash40::new("edge_win_fire"), true, true);
		EffectModule::remove_screen(boma, Hash40::new("bg_mario_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_donkey_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_link_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_samus_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_samusd_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_yoshi_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_kirby_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pikachu_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_luigi_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_ness_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_captain_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_purin_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_peach_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_daisy_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_koopa_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_popo_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_sheik_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_zelda_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_mariod_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pichu_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_marth_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_lucina_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_younglink_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_ganon_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_mewtwo_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_roy_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_chrom_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_gamewatch_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_metaknight_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pit_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pitb_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_szerosuit_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_wario_final2"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_snake_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_ike_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_ptrainer_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_diddy_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_lucas_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_sonic_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_dedede_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pikmin_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_lucario_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_robot_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_toonlink_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_murabito_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_rockman_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_wiifit_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_rosetta_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_littlemac_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_gekkouga_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_palutena_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pacman_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_reflet_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_shulk_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_koopajr_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_duckhunt_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_cloud_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_kamui_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_bayonetta_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_inkling_final_l2"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_ridley_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_simon_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_richter_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_krool_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_shizue_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_gaogaen_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_packun_final2"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_jack_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_brave_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_buddy_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_dolly_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_master_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_tantan_final_end"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_pickel_final_end"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_eflame_final2"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_eelight_final2"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_demon_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_trail_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_miifighter_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_miiswordsman_final"), -1);
		EffectModule::remove_screen(boma, Hash40::new("bg_miigunner_final"), -1);
		set_zoom_handle(boma, *EFFECT_HANDLE_NULL);
    }
}

/*BATTLE OBJECT HELPERS*/
pub fn get_battle_object_from_entry_id(entry_id: u32) -> Option<*mut BattleObject> {
    unsafe {
        let entry = get_fighter_entry(singletons::FighterManager(), entry_id);
        if entry.is_null() {
            None
        } 
        else {
            Some(*(entry.add(0x4160) as *mut *mut BattleObject))
        }
    }
}

fn get_active_battle_object_id_from_entry_id(entry_id: u32) -> Option<u32> {
    let object = get_battle_object_from_entry_id(entry_id)?;
    if object.is_null() { 
        return None; 
    }
    let object = unsafe {&mut *object};
    let object_battle_object_id = object.battle_object_id;
    let kind = object.kind as i32;
    let status = unsafe {StatusModule::status_kind(object.module_accessor)};
    if ![*FIGHTER_STATUS_KIND_NONE, *FIGHTER_STATUS_KIND_STANDBY].contains(&status) {
        return Some(object_battle_object_id);
    }
    if [*FIGHTER_KIND_ELIGHT, *FIGHTER_KIND_EFLAME].contains(&kind) {
        Some(object_battle_object_id + 0x10000)
    }
    else if [*FIGHTER_KIND_PZENIGAME, *FIGHTER_KIND_PFUSHIGISOU, *FIGHTER_KIND_PLIZARDON].contains(&kind) {
        let next_id = object_battle_object_id+0x10000;
        let next_object = unsafe {get_battle_object_from_id(next_id)};
        if !next_object.is_null() {
            let next_object = unsafe {&mut *next_object};
            let next_status = unsafe {StatusModule::status_kind(next_object.module_accessor)};
            if next_status != *FIGHTER_STATUS_KIND_NONE && next_status != *FIGHTER_STATUS_KIND_STANDBY {
                Some(next_id)
            } 
            else {
                Some(next_id+0x10000)
            }
        }
        else {
            Some(object_battle_object_id)
        }
    } 
    else {
        Some(object_battle_object_id)
    }
}

/// This gets ALL active battle object IDs, including both Ice Climbers,
/// and only the ACTIVE character of Pokemon Trainer and Aegis.
pub unsafe fn get_all_active_battle_object_ids() -> Vec<u32> {
    let mut vec: Vec<u32> = Vec::new();
    for entry_id in 0..8 {
        let id = get_active_battle_object_id_from_entry_id(entry_id).unwrap_or(*BATTLE_OBJECT_ID_INVALID as u32);
        vec.push(id);
        //from here on out, we are doing this to account for both ice climbers
        //get the object back from the id
        let object = get_battle_object_from_id(id);
        if object.is_null() { 
            continue; 
        }
        let object = unsafe {&mut *object};
        let kind = object.kind as i32;
        if kind != *FIGHTER_KIND_POPO { 
            continue; //get the fighter kind - check if it is popo
        }
        //if it is popo, get nana and add her to the list too
        let boma = &mut *(*object).module_accessor;
        let nana_id = WorkModule::get_int(boma, *FIGHTER_POPO_INSTANCE_WORK_ID_INT_PARTNER_OBJECT_ID) as u32;
        let nana_object = get_battle_object_from_id(nana_id);
        if nana_object.is_null() { 
            continue; 
        }
        let nana_object = unsafe { &mut *nana_object };
        vec.push(nana_object.battle_object_id);
    }
    return vec;
}

/*HOOKS*/

static mut IS_CALCULATING: Option<(u32, u32)> = None;

//Credited to HDR, used for calculating the finishing hit
#[skyline::hook(offset = 0x402f00, inline)]
unsafe extern "C" fn calculate_knockback(ctx: &InlineCtx) {
    let damage_module = ctx.registers[19].x();
    let our_boma = *((damage_module + 0x8) as *mut *mut smash::app::BattleObjectModuleAccessor);
    let ptr = ctx.registers[20].x() as *mut u8;
    let id = *(ptr.add(0x24) as *const u32);
    IS_CALCULATING = Some(((*our_boma).battle_object_id, id));
}

#[skyline::hook(offset = 0x403950, inline)]
unsafe extern "C" fn process_knockback(ctx: &InlineCtx) {
    if let Some((defender, attacker)) = IS_CALCULATING {
        let boma = ctx.registers[20].x() as *mut smash::app::BattleObjectModuleAccessor;
        if (*boma).battle_object_id == defender {
            calculate_finishing_hit(defender, attacker, ctx.registers[19].x() as *const f32);
        }
    }
}

//Runs every frame for every fighter, handles the end of the KO screen
#[skyline::hook(offset = 0x614630)]
unsafe extern "C" fn global_once_per_fighter_frame(fighter: &mut Fighter) {
    original!()(fighter);
    let boma = fighter.battle_object.module_accessor;
    let final_zoom_counter = zoom_counter(boma);
    let effect_handle = zoom_handle(boma);
    if final_zoom_counter > 0 {
        if final_zoom_counter == 40 {
            restore_ko_screen(boma);
        }
        if final_zoom_counter <= 40 {
            EffectModule::set_alpha(boma, effect_handle as u32, 0.0+((final_zoom_counter-20) as f32/20.0));
        }
        if final_zoom_counter == 25 {
            SlowModule::clear_whole(boma);
            CameraModule::zoom_out(boma, 0);
            ControlModule::stop_rumble(boma, true);
            for quake_kind in *CAMERA_QUAKE_KIND_NONE..=*CAMERA_QUAKE_KIND_MAX {
                CameraModule::stop_quake(boma, quake_kind);
            }
        }
        if final_zoom_counter <= 20 {
            final_zoom_effect_remove(boma, effect_handle);
        }
        set_zoom_counter(boma, final_zoom_counter-1);
    }
    else if is_ko_screen_hidden(boma) {
        //safety net: never leave the stage or HUD hidden
        restore_ko_screen(boma);
        SlowModule::clear_whole(boma);
        CameraModule::zoom_out(boma, 0);
    }
}

#[skyline::main(name = "ko_freeze")]
pub fn main() {
    //Removes the vanilla kill zoom, this plugin replaces it. One handles normal hits, the other handles throws
    let _ = skyline::patching::Patch::in_text(0x633de0).nop();
    let _ = skyline::patching::Patch::in_text(0x6373a4).data(0xD503201Fu32);
    skyline::install_hooks!(
        calculate_knockback,
        process_knockback,
        global_once_per_fighter_frame
    );
}
