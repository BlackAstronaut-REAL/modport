//! NeoForge 1.21.1 runtime for the Ozor encounter.
use std::{fs,path::Path};
use crate::mods::lost_infinity::ozor_boss::NativeOzorBossPlan;

fn entity_field(id:&str)->String{
    let id=id.rsplit(':').next().unwrap_or(id);let mut s=String::from("ENTITY_");let mut start=true;
    for c in id.chars(){if c.is_ascii_alphanumeric(){if start&&s.len()>7{s.push('_')}s.push(c.to_ascii_uppercase());start=false}else{start=true}}s
}
fn location(id:Option<&str>)->String{
    id.map(|v|{let p=v.rsplit_once(':').map(|(_,p)|p).unwrap_or(v);format!("ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, {:?})",p)})
        .unwrap_or_else(||"null".into())
}

pub fn generate_ozor_boss_events_java(package:&str,p:&NativeOzorBossPlan)->String{
    let [min_x,min_y,min_z]=p.arena_min;let [max_x,max_y,max_z]=p.arena_max;
    let replacements=[
        ("@PACKAGE@",package.to_owned()),("@ENTITY@",entity_field(&p.entity_registry_name)),
        ("@MINX@",min_x.to_string()),("@MINY@",min_y.to_string()),("@MINZ@",min_z.to_string()),
        ("@MAXX@",max_x.to_string()),("@MAXY@",max_y.to_string()),("@MAXZ@",max_z.to_string()),
        ("@FLY@",p.max_fly_height.to_string()),("@MOVE@",p.movement_retarget_ticks.to_string()),("@MARGIN@",p.movement_margin.to_string()),
        ("@H@",p.horizontal_acceleration.to_string()),("@V@",p.vertical_acceleration.to_string()),("@INITIAL@",p.initial_fire_timer_ticks.to_string()),
        ("@L0@",p.laser_intervals[0].to_string()),("@L1@",p.laser_intervals[1].to_string()),("@L2@",p.laser_intervals[2].to_string()),
        ("@D0@",p.fire_mode_durations[0].to_string()),("@D1@",p.fire_mode_durations[1].to_string()),("@D2@",p.fire_mode_durations[2].to_string()),
        ("@ANN@",p.mode_announcement_lead_ticks.to_string()),("@START@",p.illusion_start_cooldown_ticks.to_string()),
        ("@PHASE@",p.illusion_phase_ticks.to_string()),("@RESET@",p.illusion_reset_cooldown_ticks.to_string()),
        ("@PROT@",p.protected_effect_ticks.to_string()),("@COUNT@",p.illusion_decoy_count.to_string()),("@IMARGIN@",p.illusion_margin.to_string()),
        ("@LASER@",location(p.laser_projectile_registry_name.as_deref())),
        ("@DECOY@",location(p.decoy_registry_name.as_deref())),("@EFFECT@",location(p.protected_effect_registry_name.as_deref()))
    ];
    let template=r#"package @PACKAGE@.combat;
import java.util.ArrayList;import java.util.List;
import @PACKAGE@.NeoForgeMod;import @PACKAGE@.registry.ModEntities;
import net.minecraft.ChatFormatting;import net.minecraft.core.BlockPos;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;import net.minecraft.network.chat.Component;import net.minecraft.resources.ResourceKey;import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;import net.minecraft.sounds.SoundSource;import net.minecraft.world.effect.MobEffect;import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;import net.minecraft.world.entity.EntityType;import net.minecraft.world.entity.Mob;import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;import net.minecraft.world.phys.AABB;import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.SubscribeEvent;import net.neoforged.fml.common.EventBusSubscriber;import net.neoforged.neoforge.event.tick.EntityTickEvent;
@EventBusSubscriber(modid=NeoForgeMod.MOD_ID)
public final class OzorBossEvents{
 private static final String X="ozor_hover_x",Y="ozor_hover_y",Z="ozor_hover_z",MODE="ozor_fire_mode",TIMER="ozor_fire_timer";
 private static final String PHASE="ozor_illusion_phase",IT="ozor_illusion_timer",FADE="ozor_decoy_fade",ALPHA="ozor_alpha";
 private static final int MIN_X=@MINX@,MIN_Y=@MINY@,MIN_Z=@MINZ@,MAX_X=@MAXX@,MAX_Y=@MAXY@,MAX_Z=@MAXZ@;
 private static final int FLY=@FLY@,MOVE=@MOVE@,MARGIN=@MARGIN@;private static final double H=@H@D,V=@V@D;
 private static final int[] LASERS={@L0@,@L1@,@L2@},DURATIONS={@D0@,@D1@,@D2@};
 private static final int ANN=@ANN@,START=@START@,PHASE_TICKS=@PHASE@,RESET=@RESET@,PROT=@PROT@,COUNT=@COUNT@,IMARGIN=@IMARGIN@,INITIAL_TIMER=@INITIAL@;
 private static final ResourceLocation LASER_ID=@LASER@,DECOY_ID=@DECOY@,EFFECT_ID=@EFFECT@;
 private OzorBossEvents(){}
 @SubscribeEvent public static void onEntityTick(EntityTickEvent.Post event){
  Entity e=event.getEntity();if(e.level().isClientSide)return;
  if(e.getType()==ModEntities.@ENTITY@.get()&&e instanceof Mob boss)tickBoss(boss);
  if(isDecoy(e))tickDecoy(e);
 }
 private static void tickBoss(Mob b){if(b.getPersistentData().getInt(PHASE)==0){tickMovement(b);tickFireModes(b);}tickIllusion(b);}
 private static AABB arena(Entity e){return new AABB(MIN_X,MIN_Y,MIN_Z,MAX_X+1.0D,MAX_Y+1.0D,MAX_Z+1.0D);}
 private static void tickMovement(Mob b){
  CompoundTag d=b.getPersistentData();if(!d.contains(X)||b.tickCount%MOVE==0)chooseNewMove(b);
  double x=d.getInt(X)+0.5D,y=d.getInt(Y),z=d.getInt(Z)+0.5D;Vec3 m=b.getDeltaMovement();
  if(b.distanceToSqr(x,y,z)<1.0D||Math.abs(m.x)>0.7D||Math.abs(m.z)>0.7D){chooseNewMove(b);return;}
  b.setDeltaMovement(m.add((x-b.getX())*H,(y-b.getY())*V,(z-b.getZ())*H));b.hasImpulse=true;
 }
 private static void chooseNewMove(Mob b){
  int xr=Math.max(1,MAX_X-MIN_X-MARGIN),zr=Math.max(1,MAX_Z-MIN_Z-MARGIN);CompoundTag d=b.getPersistentData();
  d.putInt(X,MIN_X+MARGIN/2+b.getRandom().nextInt(xr));d.putInt(Y,MIN_Y+b.getRandom().nextInt(FLY));d.putInt(Z,MIN_Z+MARGIN/2+b.getRandom().nextInt(zr));
 }
 private static void tickFireModes(Mob b){
  CompoundTag d=b.getPersistentData();int mode=Math.floorMod(d.getInt(MODE),3),timer;if(!d.contains(TIMER)){mode=0;timer=INITIAL_TIMER;}else timer=Math.max(0,d.getInt(TIMER));
  if(b.tickCount%LASERS[mode]==0)fireLaser(b,mode);
  if(timer>0)timer--;if(timer==0){mode=(mode+1)%3;timer=DURATIONS[(mode+2)%3];}else if(timer==ANN)announceMode(b,(mode+1)%3);
  d.putInt(MODE,mode);d.putInt(TIMER,timer);
 }
 private static void announceMode(Mob b,int mode){
  String msg=switch(mode){case 1->"Ozor: High Powdered Lasers!";case 2->"Ozor: Rapid Fire!";default->"Ozor: Standard Fire!";};
  broadcastArenaMessage(b,msg,ChatFormatting.RED);playArenaSound(b,"ozor_message",1.0F);
 }
 private static void fireLaser(Mob b,int form){
  if(!(b.level() instanceof ServerLevel level))return;int fired=0;
  if(LASER_ID!=null){EntityType<?> type=BuiltInRegistries.ENTITY_TYPE.getOptional(LASER_ID).orElse(null);
   if(type!=null)for(Player target:level.getEntitiesOfClass(Player.class,arena(b))){
    if(target.isSpectator()||target.isCreative())continue;Entity shot=type.create(level);if(!(shot instanceof Projectile projectile))continue;
    Vec3 start=b.getEyePosition(),dir=target.getBoundingBox().getCenter().subtract(start);shot.moveTo(start.x,start.y,start.z,b.getYRot(),b.getXRot());
    projectile.setOwner(b);float speed=form==1?3.0F:form==2?2.5F:1.0F;projectile.shoot(dir.x,dir.y,dir.z,speed,form==2?8.0F:0.0F);
    shot.getPersistentData().putInt("ozor_laser_form",form);level.addFreshEntity(shot);
    level.sendParticles(net.minecraft.core.particles.ParticleTypes.LAVA,shot.getX(),shot.getY(),shot.getZ(),1,0,0,0,0);fired++;
   }}
  if(fired>0)playArenaSound(b,form==1?"laser_weapon_4":form==2?"laser_weapon_3":"laser_weapon_5",form==2?0.25F:0.75F);
 }
 private static void tickIllusion(Mob b){
  CompoundTag d=b.getPersistentData();if(!d.contains(IT))d.putInt(IT,START);int phase=d.getInt(PHASE),timer=Math.max(0,d.getInt(IT));
  if(phase==0){if(timer>0)timer--;if(timer==0)beginIllusion(b);else d.putInt(IT,timer);d.putFloat(ALPHA,0.0F);}
  else if(phase==1){if(timer>0)timer--;d.putInt(IT,timer);if(timer==0){d.putInt(PHASE,2);performIllusion(b);}applyProtected(b);
   float alpha=Math.max(0.0F,d.getFloat(ALPHA)-0.1F);d.putFloat(ALPHA,alpha);if(alpha<=0.01F)b.setInvisible(true);
  }else{float alpha=Math.min(1.0F,d.getFloat(ALPHA)+0.1F);d.putFloat(ALPHA,alpha);if(alpha>=0.99F)b.setInvisible(false);}
 }
 private static void beginIllusion(Mob b){
  CompoundTag d=b.getPersistentData();d.putInt(PHASE,1);d.putInt(IT,PHASE_TICKS);d.putFloat(ALPHA,1.0F);b.setNoAi(true);removeProtected(b);
  broadcastArenaMessage(b,"Ozor: Embrace Illusion...",ChatFormatting.AQUA);playArenaSound(b,"ozor_vanish",1.5F);
 }
 private static void performIllusion(Mob b){
  removeProtected(b);List<BlockPos> ps=new ArrayList<>();for(int i=0;i<COUNT;i++)ps.add(randomArenaPosition(b));
  if(!ps.isEmpty()){BlockPos p=ps.get(0);b.moveTo(p.getX()+0.5D,p.getY(),p.getZ()+0.5D,b.getYRot(),b.getXRot());}
  spawnDecoys(b,ps);playArenaSound(b,"ozor_reappear",1.5F);
 }
 private static BlockPos randomArenaPosition(Mob b){
  int xr=Math.max(1,MAX_X-MIN_X-IMARGIN),zr=Math.max(1,MAX_Z-MIN_Z-IMARGIN);
  return new BlockPos(MIN_X+IMARGIN/2+b.getRandom().nextInt(xr),MIN_Y+2,MIN_Z+IMARGIN/2+b.getRandom().nextInt(zr));
 }
 private static void spawnDecoys(Mob b,List<BlockPos> ps){
  if(DECOY_ID==null||!(b.level() instanceof ServerLevel level))return;EntityType<?> type=BuiltInRegistries.ENTITY_TYPE.getOptional(DECOY_ID).orElse(null);if(type==null)return;
  for(BlockPos p:ps){Entity e=type.create(level);if(e==null)continue;e.moveTo(p.getX()+0.5D,p.getY(),p.getZ()+0.5D,b.getYRot(),b.getXRot());
   e.setNoGravity(true);e.getPersistentData().putBoolean("ozor_decoy",true);if(e instanceof Mob m)m.setNoAi(true);level.addFreshEntity(e);}
 }
 private static void clearDecoys(Mob b){
  for(Entity e:b.level().getEntitiesOfClass(Entity.class,arena(b),OzorBossEvents::isDecoy)){e.getPersistentData().putInt(FADE,20);if(e instanceof Mob m)m.setNoAi(true);}
 }
 private static boolean isDecoy(Entity e){return DECOY_ID!=null&&BuiltInRegistries.ENTITY_TYPE.getKey(e.getType())!=null&&BuiltInRegistries.ENTITY_TYPE.getKey(e.getType()).equals(DECOY_ID);}
 private static void tickDecoy(Entity e){CompoundTag d=e.getPersistentData();if(!d.contains(FADE))return;int n=d.getInt(FADE)-1;d.putInt(FADE,n);if(n<=10)e.setInvisible(true);if(n<=0)e.discard();}
 private static void applyProtected(Mob b){
  if(EFFECT_ID==null)return;var r=b.level().registryAccess().registryOrThrow(Registries.MOB_EFFECT);ResourceKey<MobEffect> k=ResourceKey.create(Registries.MOB_EFFECT,EFFECT_ID);
  r.getHolder(k).ifPresent(h->b.addEffect(new MobEffectInstance(h,PROT,0)));
 }
 private static void removeProtected(Mob b){
  if(EFFECT_ID==null)return;var r=b.level().registryAccess().registryOrThrow(Registries.MOB_EFFECT);ResourceKey<MobEffect> k=ResourceKey.create(Registries.MOB_EFFECT,EFFECT_ID);
  r.getHolder(k).ifPresent(h->b.removeEffect(h));
 }
 public static void onLifeConsumed(Entity e,int used,int max){
  if(e.getType()!=ModEntities.@ENTITY@.get()||used>=max||max<=0)return;int pct=Math.round((max-used)*100.0F/max);
  broadcastArenaMessage(e,"Ozor is at "+pct+"% health.",ChatFormatting.GOLD);
  if(e.getPersistentData().getInt(PHASE)==2&&e instanceof Mob b){e.getPersistentData().putInt(PHASE,0);clearDecoys(b);b.setNoAi(false);b.setInvisible(false);e.getPersistentData().putInt(IT,RESET);}
 }
 private static void broadcastArenaMessage(Entity e,String msg,ChatFormatting color){for(Player p:e.level().getEntitiesOfClass(Player.class,arena(e)))p.sendSystemMessage(Component.literal(msg).withStyle(color));}
 private static void playArenaSound(Entity e,String path,float volume){
  ResourceLocation id=ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID,path);
  BuiltInRegistries.SOUND_EVENT.getOptional(id).ifPresent(s->{for(Player p:e.level().getEntitiesOfClass(Player.class,arena(e)))p.level().playSound(null,p.blockPosition(),s,SoundSource.PLAYERS,volume,1.0F);});
 }
}
"#;
    replacements.into_iter().fold(template.to_owned(),|s,(k,v)|s.replace(k,&v))
}
pub fn write_ozor_boss_events_java(root:&Path,package:&str,plan:&NativeOzorBossPlan)->anyhow::Result<Vec<String>>{
 let rel=format!("src/main/java/{}/combat/OzorBossEvents.java",package.replace('.',"/"));let path=root.join(&rel);
 if let Some(parent)=path.parent(){fs::create_dir_all(parent)?;}fs::write(path,generate_ozor_boss_events_java(package,plan))?;Ok(vec![rel])
}
#[cfg(test)]
mod tests{
 use super::*;
 fn sample()->NativeOzorBossPlan{NativeOzorBossPlan{
  entity_registry_name:"lostinfinity:ozor".into(),arena_min:[-3,60,-149],arena_max:[52,85,-36],
  max_fly_height:10,movement_retarget_ticks:70,movement_margin:6,initial_fire_timer_ticks:200,horizontal_acceleration:0.03,vertical_acceleration:0.02,
  laser_intervals:[30,50,2],fire_mode_durations:[300,120,200],mode_announcement_lead_ticks:20,
  illusion_start_cooldown_ticks:100,illusion_phase_ticks:100,illusion_reset_cooldown_ticks:500,protected_effect_ticks:10,
  illusion_decoy_count:12,illusion_margin:16,laser_projectile_registry_name:Some("lostinfinity:laser_blast".into()),
  decoy_registry_name:Some("lostinfinity:ozor_decoy".into()),protected_effect_registry_name:Some("lostinfinity:protected".into())
 }}
 #[test]fn emits_ozor_encounter_functions(){
  let java=generate_ozor_boss_events_java("com.example",&sample());
  for s in ["tickMovement(Mob b)","chooseNewMove(Mob b)","tickFireModes(Mob b)","announceMode(Mob b",
   "fireLaser(Mob b","tickIllusion(Mob b)","beginIllusion(Mob b)","performIllusion(Mob b)","randomArenaPosition(Mob b)",
   "spawnDecoys(Mob b","clearDecoys(Mob b)","tickDecoy(Entity e)","applyProtected(Mob b)","removeProtected(Mob b)",
   "onLifeConsumed(Entity e","LASERS={30,50,2}","DURATIONS={300,120,200}","INITIAL_TIMER=200",
   "ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, \"laser_blast\")"]{assert!(java.contains(s),"missing {s}");}
  assert!(java.contains("projectile.shoot(dir.x,dir.y,dir.z,speed,form==2?8.0F:0.0F)"));
  assert!(java.contains("if(!d.contains(TIMER)){mode=0;timer=INITIAL_TIMER;}"));
  assert!(java.contains("form==2?0.25F:0.75F"));
  assert!(java.contains("private static final int MIN_X=-3,MIN_Y=60,MIN_Z=-149,MAX_X=52"));
  assert!(java.contains("r.getHolder(k).ifPresent(h->b.removeEffect(h));"));
  assert!(java.contains("Ozor: Embrace Illusion..."));assert!(java.contains("Ozor is at "));
 }
}
