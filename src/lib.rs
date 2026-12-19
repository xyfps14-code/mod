--- fighters/common/src/status/damage/damage.rs	2026-09-30 17:56:21.000000000 +0000
+++ /home/claude/exo/ssbexo-b.0.9.4/fighters/common/src/status/damage/damage.rs	2026-12-19 02:40:49.250495456 +0000
@@ -2,6 +2,9 @@
 
 static mut IS_CALCULATING: Option<(u32, u32)> = None;
 
+// Hitstun multiplier: 1.0 = normal, 1.3 = 30% more hitstun on every hit
+const HITSTUN_MULT: f32 = 1.3;
+
 //Credited to HDR, used for calculating Finishing Zoom
 
 //Related to the updated finishing zoom function
@@ -19,6 +22,11 @@
     if let Some((defender, attacker)) = IS_CALCULATING {
         let boma = ctx.registers[20].x() as *mut smash::app::BattleObjectModuleAccessor;
         if (*boma).battle_object_id == defender {
+            // More hitstun: scale the hitstun value stored at +0x48 of the knockback info
+            let hitstun_ptr = (ctx.registers[19].x() as *mut f32).add(0x48 / 4);
+            if *hitstun_ptr > 0.0 {
+                *hitstun_ptr *= HITSTUN_MULT;
+            }
             calculate_finishing_hit(defender, attacker, ctx.registers[19].x() as *const f32);
         }
     }
--- fighters/common/src/status/attack/attack.rs	2026-09-30 17:56:21.000000000 +0000
+++ /home/claude/exo/ssbexo-b.0.9.4/fighters/common/src/status/attack/attack.rs	2026-12-19 02:18:51.432259745 +0000
@@ -129,6 +129,42 @@
     }
 }
 
+
+// Jab 1 and 2 cancel into tilts once they hit.
+unsafe fn jab_tilt_cancel(fighter: &mut L2CFighterCommon) -> bool {
+    let boma = fighter.module_accessor;
+    let motion = MotionModule::motion_kind(boma);
+    if motion != hash40("attack_11") && motion != hash40("attack_12") {
+        return false;
+    }
+    if MotionModule::frame(boma) < 4.0 || !AttackModule::is_infliction_status(boma, 0x7f) {
+        return false;
+    }
+    let cmd_cat1 = fighter.global_table[CMD_CAT1].get_i32();
+    let next = if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_S3
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_HI3
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_LW3
+    }
+    else {
+        return false;
+    };
+    if next == *FIGHTER_STATUS_KIND_ATTACK_S3 {
+        let stick_x = ControlModule::get_stick_x(boma);
+        let lr = PostureModule::lr(boma);
+        if stick_x != 0.0 && stick_x * lr < 0.0 {
+            PostureModule::set_lr(boma, -lr);
+            PostureModule::update_rot_y_lr(boma);
+        }
+    }
+    fighter.change_status(next.into(), true.into());
+    true
+}
+
 #[skyline::hook(replace = L2CFighterCommon_status_Attack_Main_button)]
 unsafe extern "C" fn status_attack_main_button(fighter: &mut L2CFighterCommon, param_1: L2CValue, param_2: L2CValue) -> L2CValue {
     let boma = fighter.module_accessor;
@@ -138,6 +174,9 @@
             return 1.into();
         }
     }
+    if jab_tilt_cancel(fighter) {
+        return 1.into();
+    }
     let attack100_type = WorkModule::get_param_int(boma, hash40("attack100_type"), 0);
     if attack100_type != *FIGHTER_ATTACK100_TYPE_NONE {
         if AttackModule::is_infliction_status(boma, 0x7f)
--- fighters/common/src/status/landing/mod.rs	2026-09-30 17:56:21.000000000 +0000
+++ /home/claude/exo/ssbexo-b.0.9.4/fighters/common/src/status/landing/mod.rs	2026-12-19 02:18:51.431846002 +0000
@@ -22,6 +22,50 @@
     }
 };
 
+// Landing cancel: while in any landing lag you can attack (jab, tilts, smashes).
+pub unsafe fn landing_attack_cancel(fighter: &mut L2CFighterCommon) -> bool {
+    let boma = fighter.module_accessor;
+    if fighter.global_table[SITUATION_KIND].get_i32() != *SITUATION_KIND_GROUND {
+        return false;
+    }
+    let cmd_cat1 = fighter.global_table[CMD_CAT1].get_i32();
+    let next = if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S4 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_S4_START
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI4 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_HI4_START
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW4 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_LW4_START
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_S3
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_HI3
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK_LW3
+    }
+    else if cmd_cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_N != 0 {
+        *FIGHTER_STATUS_KIND_ATTACK
+    }
+    else {
+        return false;
+    };
+    // Side attacks face the stick
+    if next == *FIGHTER_STATUS_KIND_ATTACK_S3 || next == *FIGHTER_STATUS_KIND_ATTACK_S4_START {
+        let stick_x = ControlModule::get_stick_x(boma);
+        let lr = PostureModule::lr(boma);
+        if stick_x != 0.0 && stick_x * lr < 0.0 {
+            PostureModule::set_lr(boma, -lr);
+            PostureModule::update_rot_y_lr(boma);
+        }
+    }
+    fighter.change_status(next.into(), true.into());
+    true
+}
+
 mod landing_attack_air;
 mod landing_fall_special;
 mod landing;
--- fighters/common/src/status/landing/landing.rs	2026-09-30 17:56:21.000000000 +0000
+++ /home/claude/exo/ssbexo-b.0.9.4/fighters/common/src/status/landing/landing.rs	2026-12-19 02:18:51.431974378 +0000
@@ -74,6 +74,9 @@
         }
         return 0.into();
     }
+    if landing_attack_cancel(fighter) {
+        return 1.into();
+    }
     if fighter.sub_landing_uniq_check_strans().get_bool() {
         return 1.into();
     }
--- fighters/common/src/status/landing/landinglight.rs	2026-09-30 17:56:21.000000000 +0000
+++ /home/claude/exo/ssbexo-b.0.9.4/fighters/common/src/status/landing/landinglight.rs	2026-12-19 02:18:51.432145159 +0000
@@ -48,6 +48,9 @@
         }
         return 0.into();
     }
+    if landing_attack_cancel(fighter) {
+        return 1.into();
+    }
     if fighter.sub_landing_uniq_check_strans().get_bool() {
         return 1.into();
     }
