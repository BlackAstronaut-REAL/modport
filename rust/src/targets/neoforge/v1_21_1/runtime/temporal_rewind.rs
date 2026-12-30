//! NeoForge 1.21.1 history capture and temporal rewind runtime.
use crate::conversion::combat::plan::NativeTemporalRewindRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;
pub fn generate_temporal_rewind_java(package:&str,mod_id:&str,rules:&[NativeTemporalRewindRule])->String{
 let entries=rules.iter().map(|r|format!(
  "        new Rule(ResourceLocation.fromNamespaceAndPath({},{}),{}L,{}L,{})",
  java_string_literal(mod_id),java_string_literal(&r.registry_name),r.rewind_millis,r.cooldown_millis,java_string_literal(&r.cooldown_tag)
 )).collect::<Vec<_>>().join(",\n");
 format!(r#"package {package}.combat;
import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.Tag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;
@EventBusSubscriber(modid=NeoForgeMod.MOD_ID)
public final class TemporalRewindHooks {{
 private static final String HISTORY_TAG="modport_temporal_rewind_history";
 private static final List<Rule> RULES=List.of(
{entries}
 );
 private record Rule(ResourceLocation item,long rewindMillis,long cooldownMillis,String cooldownTag) {{}}
 private TemporalRewindHooks() {{}}
 @SubscribeEvent
 public static void recordPlayerHistory(PlayerTickEvent.Post event) {{
  Player player=event.getEntity();if(player.level().isClientSide||player.isSpectator()||!player.isAlive())return;
  long now=System.currentTimeMillis();CompoundTag data=player.getPersistentData();ListTag history=data.getList(HISTORY_TAG,Tag.TAG_COMPOUND);
  CompoundTag sample=new CompoundTag();sample.putLong("time",now);
  sample.putString("dimension",player.level().dimension().location().toString());
  sample.putDouble("x",player.getX());sample.putDouble("y",player.getY());sample.putDouble("z",player.getZ());
  sample.putFloat("yaw",player.getYRot());sample.putFloat("pitch",player.getXRot());sample.putFloat("health",player.getHealth());
  Vec3 motion=player.getDeltaMovement();sample.putDouble("motion_x",motion.x);sample.putDouble("motion_y",motion.y);sample.putDouble("motion_z",motion.z);
  history.add(sample);long cutoff=now-15_000L;
  while(!history.isEmpty()&&history.getCompound(0).getLong("time")<cutoff)history.remove(0);
  while(history.size()>180)history.remove(0);data.put(HISTORY_TAG,history);
 }}
 @SubscribeEvent
 public static void onUse(PlayerInteractEvent.RightClickItem event) {{
  Player player=event.getEntity();if(player.level().isClientSide)return;
  ItemStack stack=event.getItemStack();if(stack.isEmpty())return;
  ResourceLocation id=BuiltInRegistries.ITEM.getKey(stack.getItem());if(id==null)return;
  for(Rule rule:RULES){{
   if(!rule.item().equals(id))continue;event.setCanceled(true);
   long now=System.currentTimeMillis();CompoundTag custom=stack.getOrDefault(DataComponents.CUSTOM_DATA,CustomData.EMPTY).copyTag();
   long lastUse=custom.getLong(rule.cooldownTag());if(lastUse>0L&&now-lastUse<=rule.cooldownMillis())return;
   custom.putLong(rule.cooldownTag(),now);stack.set(DataComponents.CUSTOM_DATA,CustomData.of(custom));
   long targetTime=now-rule.rewindMillis();String dimension=player.level().dimension().location().toString();
   ListTag history=player.getPersistentData().getList(HISTORY_TAG,Tag.TAG_COMPOUND);CompoundTag selected=null;
   for(int i=history.size()-1;i>=0;i--){{
    CompoundTag candidate=history.getCompound(i);
    if(candidate.getLong("time")<=targetTime&&dimension.equals(candidate.getString("dimension"))){{selected=candidate;break;}}
   }}
   if(selected==null)return;
   player.teleportTo(selected.getDouble("x"),selected.getDouble("y"),selected.getDouble("z"));
   player.setYRot(selected.getFloat("yaw"));player.setXRot(selected.getFloat("pitch"));
   player.setDeltaMovement(selected.getDouble("motion_x"),selected.getDouble("motion_y"),selected.getDouble("motion_z"));
   player.fallDistance=0.0F;player.setHealth(Math.max(1.0F,Math.min(player.getMaxHealth(),selected.getFloat("health"))));player.hasImpulse=true;
   return;
  }}
 }}
}}
"#,entries=if entries.is_empty(){"        // No temporal rewind items were recovered.".to_owned()}else{entries})
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn emits_history_and_health_restore(){
  let java=generate_temporal_rewind_java("example","lostinfinity",&[NativeTemporalRewindRule{registry_name:"spaceslinger".into(),rewind_millis:5000,cooldown_millis:7000,cooldown_tag:"lastUse".into()}]);
  assert!(java.contains("PlayerTickEvent.Post"));assert!(java.contains("player.teleportTo("));assert!(java.contains("player.setHealth("));assert!(java.contains("rule.cooldownMillis()"));
 }
}
