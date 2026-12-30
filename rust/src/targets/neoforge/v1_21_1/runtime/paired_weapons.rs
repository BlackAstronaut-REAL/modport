//! NeoForge 1.21.1 runtime for paired-mode weapon hit behavior.
use crate::conversion::combat::plan::NativePairedWeaponRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal,java_string_literal};
pub fn generate_paired_weapon_hooks_java(package:&str,mod_id:&str,rules:&[NativePairedWeaponRule])->String{
 let entries=rules.iter().map(|r|format!(
  "        new Rule(ResourceLocation.fromNamespaceAndPath({},{}),ResourceLocation.fromNamespaceAndPath({},{}),{},{},{},{},{}F,{}F,{}F)",
  java_string_literal(mod_id),java_string_literal(&r.registry_name),java_string_literal(mod_id),java_string_literal(&r.paired_item_registry_name),
  java_string_literal(&r.mode_tag),r.grounded_mode,r.restoring_mode,r.grounded_target_divisor,
  java_float_literal(r.grounded_target_multiplier),java_float_literal(r.airborne_target_multiplier),java_float_literal(r.restoring_target_multiplier)
 )).collect::<Vec<_>>().join(",\n");
 format!(r#"package {package}.combat;
import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;
import {package}.NeoForgeMod;
@EventBusSubscriber(modid=NeoForgeMod.MOD_ID)
public final class PairedWeaponHooks {{
 private static final List<Rule> RULES=List.of(
{entries}
 );
 private static boolean processing;
 private record Rule(ResourceLocation item,ResourceLocation pairedItem,String modeTag,int groundedMode,int restoringMode,int divisor,float groundedMultiplier,float airborneMultiplier,float restoreMultiplier) {{}}
 private PairedWeaponHooks() {{}}
 @SubscribeEvent
 public static void onLivingDamage(LivingDamageEvent.Post event) {{
  if(processing||event.getNewDamage()<=0.0F)return;
  LivingEntity target=event.getEntity();if(target.level().isClientSide)return;
  Entity source=event.getSource().getEntity();
  if(!(source instanceof Player player)||event.getSource().getDirectEntity()!=player)return;
  ItemStack main=player.getMainHandItem(),off=player.getOffhandItem();if(main.isEmpty()||off.isEmpty())return;
  ResourceLocation mainId=BuiltInRegistries.ITEM.getKey(main.getItem()),offId=BuiltInRegistries.ITEM.getKey(off.getItem());
  if(mainId==null||offId==null)return;
  for(Rule rule:RULES){{
   if(!rule.item().equals(mainId)||!rule.pairedItem().equals(offId))continue;
   CompoundTag data=main.getOrDefault(DataComponents.CUSTOM_DATA,CustomData.EMPTY).copyTag();
   int mode=data.getInt(rule.modeTag());processing=true;
   try{{
    if(mode==rule.groundedMode()){{
     if(target.onGround())CombatDamage.dealMaxHealthDamage(player,target,rule.divisor(),rule.groundedMultiplier());
     else CombatDamage.dealTrueDamage(player,target,target.getMaxHealth()*rule.airborneMultiplier());
    }}else if(mode==rule.restoringMode()){{
     CombatDamage.dealTrueDamage(player,target,target.getMaxHealth()*rule.restoreMultiplier());
     player.setHealth(player.getMaxHealth());
    }}
    ItemStack oldMain=player.getMainHandItem(),oldOff=player.getOffhandItem();
    player.setItemInHand(InteractionHand.MAIN_HAND,oldOff);player.setItemInHand(InteractionHand.OFF_HAND,oldMain);
   }}finally{{processing=false;}}
   return;
  }}
 }}
}}
"#,entries=if entries.is_empty(){"        // No paired-mode weapons were recovered.".to_owned()}else{entries})
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn emits_paired_damage_modes_and_hand_swap(){
  let rule=NativePairedWeaponRule{registry_name:"dawn_of_eternity".into(),paired_item_registry_name:"dusk_of_eternity".into(),mode_tag:"mode_data".into(),grounded_mode:0,restoring_mode:1,grounded_target_divisor:2,grounded_target_multiplier:3.0,airborne_target_multiplier:1.5,restoring_target_multiplier:0.5,normal_guard_mode:1,normal_guard_chance:0.5,normal_guard_heals_full:true,true_guard_mode:0,true_guard_chance:0.5,true_guard_requires_airborne_attacker:true};
  let java=generate_paired_weapon_hooks_java("example","lostinfinity",&[rule]);
  assert!(java.contains("LivingDamageEvent.Post"));assert!(java.contains("CombatDamage.dealMaxHealthDamage"));assert!(java.contains("CombatDamage.dealTrueDamage"));assert!(java.contains("InteractionHand.MAIN_HAND,oldOff"));
 }
}
