//! Generic source-driven recovery for paired two-mode weapons.

use regex::Regex;
use crate::conversion::combat::java_source::source_method_bodies;
use crate::conversion::combat::plan::{NativeEquipmentReductionPlan,NativeHeldItemReductionInput,NativePairedWeaponRule};

fn simple_class_name(value:&str)->&str{value.rsplit(['.','/','$']).next().unwrap_or(value)}
fn method<'a>(methods:&'a[(String,String)],name:&str)->Option<&'a str>{methods.iter().find(|(n,_)|n==name).map(|(_,b)|b.as_str())}
pub fn is_paired_mode_weapon_source(source:&str)->bool{
 let source=crate::source::java::strip_java_comments(source);
 source.contains("IMaxAttack")&&source.contains("IMaxNullable")&&source.contains("IModeSelect")&&source.contains("isPaired")&&source.contains("mode_data")
}
fn mode_tag(body:&str)->Option<String>{crate::parsing::regex_cache::cached_regex(r#"(?is)(?:getInteger|func_74762_e|getInt)\s*\(\s*"([^"]+)"\s*\)"#).ok()?.captures(body)?.get(1).map(|v|v.as_str().to_owned())}
fn mode_value(body:&str)->Option<i32>{crate::parsing::regex_cache::cached_regex(r"(?is)\bgetMode\s*\(\s*stack\s*\)\s*==\s*(-?\d+)").ok()?.captures(body)?.get(1)?.as_str().parse().ok()}
fn paired_id<'a>(class_name:&str,items:&'a[NativeHeldItemReductionInput])->Option<&'a str>{
 items.iter().find(|i|simple_class_name(&i.class_name)==class_name).map(|i|i.registry_name.rsplit(':').next().unwrap_or(&i.registry_name))
}
fn max_health_call(body:&str)->Option<(u32,f32)>{
 let calls=crate::parsing::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(").ok()?;
 for call in calls.find_iter(body){
  let open=call.end().checked_sub(1)?;
  let(args,_)=crate::source::java::extract_balanced(body,open,'(',')').ok()?;
  let args=crate::source::java::split_top_level(&args,',');
  let divisor=args.get(2)?.trim().parse::<u32>().ok()?;
  let multiplier=args.get(3)?.trim().trim_end_matches(['f','F','d','D']).parse::<f32>().ok()?;
  if divisor>0&&multiplier.is_finite()&&multiplier>0.0{return Some((divisor,multiplier));}
 }
 None
}
fn true_damage_multipliers(body:&str)->Vec<f32>{
 let regex=crate::parsing::regex_cache::cached_regex(r"(?is)(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*(?:\(\s*(?:float|double)\s*\)\s*)?([0-9]+(?:\.[0-9]+)?)\s*[fFdD]?").unwrap();
 regex.captures_iter(body).filter_map(|c|c.get(1)?.as_str().parse::<f32>().ok()).filter(|v|v.is_finite()&&*v>0.0&&*v<=16.0).collect()
}
fn guard_chance(body:&str)->Option<f32>{
 let threshold=crate::parsing::regex_cache::cached_regex(r"(?is)nextFloat\s*\(\s*\)\s*>\s*([0-9]+(?:\.[0-9]+)?)").ok()?.captures(body)?.get(1)?.as_str().parse::<f32>().ok()?;
 let chance=1.0-threshold;(chance>0.0&&chance<=1.0).then_some(chance)
}
fn discover_dusk_behavior(source: &str) -> Option<crate::conversion::combat::plan::NativePairedDuskBehavior> {
    use crate::conversion::combat::plan::NativePairedDuskBehavior;
    let source = crate::source::java::strip_java_comments(source);
    if !source.contains("IMaxAttack") || !source.contains("IModeSelect") || !source.contains("isPaired") {
        return None;
    }
    let methods = source_method_bodies(&source);
    let hit = ["func_77644_a", "hitEntity", "hurtEnemy"].iter()
        .find_map(|name| method(&methods, name))?;
    if !hit.contains("isPaired") || !hit.contains("OFF_HAND") || !hit.contains("switch") {
        return None;
    }
    let multipliers = true_damage_multipliers(hit);
    if multipliers.len() < 3 { return None; }
    let sweep_box = crate::parsing::regex_cache::cached_regex(
        r"(?is)func_72314_b\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)F?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)F?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)F?"
    ).ok()?.captures(hit)?;
    let range = sweep_box.get(1)?.as_str().parse::<f32>().ok()?;
    let vertical = sweep_box.get(2)?.as_str().parse::<f32>().ok()?;
    let range_z = sweep_box.get(3)?.as_str().parse::<f32>().ok()?;
    if (range - range_z).abs() > f32::EPSILON || range <= 0.0 || vertical <= 0.0 {
        return None;
    }
    let half_angle = crate::parsing::regex_cache::cached_regex(r"(?is)\bdif\s*>\s*([0-9]+(?:\.[0-9]+)?)")
        .ok()?.captures(hit)?.get(1)?.as_str().parse::<f32>().ok()?;
    let knockback = crate::parsing::regex_cache::cached_regex(r"(?is)func_186678_a\s*\(\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)F?")
        .ok()?.captures(hit)?.get(1)?.as_str().parse::<f32>().ok()?;
    let hit_reaction = method(&methods, "hitReaction").unwrap_or("");
    let reads_dusk_offhand = hit_reaction.contains("OFF_HAND")
        || hit_reaction.contains("getHeldItemOffhand")
        || hit_reaction.contains("func_184591_c");
    let removes_projectiles = hit_reaction.contains("func_70106_y")
        || hit_reaction.contains("setDead");
    let destroys_projectiles_mode = if hit_reaction.contains("isProjectile")
        && removes_projectiles
        && reads_dusk_offhand
        && hit_reaction.contains("MAIN_HAND")
    {
        mode_value(hit_reaction)
    } else {
        None
    };
    let copies_negative_effects = method(&methods, "isBadPotion").is_some()
        && hit.contains("func_70651_bq")
        && hit.contains("func_70690_d");
    let swaps_hands_after_hit = hit.contains("func_184611_a")
        && hit.contains("func_184592_cb")
        && hit.contains("EnumHand.MAIN_HAND")
        && hit.contains("EnumHand.OFF_HAND");
    let particle_field = |body: &str| {
        crate::parsing::regex_cache::cached_regex(r"(?is)setParticle\s*\(\s*ParticleInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)")
            .ok()?.captures(body)?.get(1).map(|value| value.as_str().to_ascii_lowercase())
    };
    let particle_spread = |body: &str| {
        let pattern = crate::parsing::regex_cache::cached_regex(
            r"(?is)setSpread\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?"
        ).ok()?;
        let capture = pattern.captures(body)?;
        Some([
            capture.get(1)?.as_str().parse::<f64>().ok()?,
            capture.get(2)?.as_str().parse::<f64>().ok()?,
            capture.get(3)?.as_str().parse::<f64>().ok()?,
        ])
    };
    let ignores_particle_range = |body: &str| {
        crate::parsing::regex_cache::cached_regex(r"(?is)setIgnoreRange\s*\(\s*true\s*\)")
            .is_ok_and(|pattern| pattern.is_match(body))
    };
    Some(NativePairedDuskBehavior {
        hex_mode: 0,
        sentinum_mode: 1,
        hex_damage_multiplier: multipliers[0],
        sentinum_damage_multiplier: multipliers[1],
        sweep_damage_multiplier: multipliers[2],
        sweep_range: range,
        sweep_vertical_range: vertical,
        sweep_half_angle_degrees: half_angle,
        sweep_knockback: knockback,
        copies_negative_effects,
        destroys_projectiles_mode,
        swaps_hands_after_hit: swaps_hands_after_hit,
        sweep_particle_registry_name: particle_field(hit),
        sweep_particle_spread: particle_spread(hit).unwrap_or([0.0, 0.0, 0.0]),
        sweep_particle_ignore_range: ignores_particle_range(hit),
        ward_particle_registry_name: particle_field(hit_reaction),
        ward_particle_ignore_range: ignores_particle_range(hit_reaction),
    })
}

pub fn discover_paired_weapon_rules(items:&[NativeHeldItemReductionInput])->Vec<NativePairedWeaponRule>{
 let implements=crate::parsing::regex_cache::cached_regex(r"(?is)\bimplements\b[^;{]*\bIMaxAttack\b[^;{]*\bIMaxNullable\b[^;{]*\bIModeSelect\b").unwrap();
 let instance=crate::parsing::regex_cache::cached_regex(r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").unwrap();
 let mut rules=Vec::new();
 for item in items{
  let source=crate::source::java::strip_java_comments(&crate::conversion::items::lore::filter_legacy_registry_variant(&item.source_text,&item.registry_name).unwrap_or_else(||item.source_text.clone()));
  if source.is_empty()||!implements.is_match(&source){continue;}
  let methods=source_method_bodies(&source);
  let Some(hit)=["func_77644_a","hitEntity","hurtEnemy"].iter().find_map(|n|method(&methods,n))else{continue;};
  if !hit.contains("isPaired")||!hit.contains("OFF_HAND"){continue;}
  let Some(pair_body)=method(&methods,"isPaired")else{continue;};
  let Some(pair_class)=instance.captures(pair_body).and_then(|c|c.get(1)).map(|v|simple_class_name(v.as_str()).to_owned())else{continue;};
  let Some(paired_item_registry_name)=paired_id(&pair_class,items).map(str::to_ascii_lowercase)else{continue;};
  let dusk_behavior = items.iter()
   .find(|candidate| simple_class_name(&candidate.class_name) == pair_class)
   .and_then(|candidate| discover_dusk_behavior(&candidate.source_text));
  let Some(tag)=method(&methods,"getMode").and_then(mode_tag)else{continue;};
  let modulo_two=crate::parsing::regex_cache::cached_regex(r"(?is)%\s*2\b").unwrap();
  if !["toggleMode","modeUpdate"].iter().filter_map(|n|method(&methods,n)).any(|b|b.contains(&tag)&&modulo_two.is_match(b)){continue;}
  if !hit.contains("onGround")&&!hit.contains("field_70122_E"){continue;}
  let Some((divisor,multiplier))=max_health_call(hit)else{continue;};
  let damage_modes=true_damage_multipliers(hit);if damage_modes.len()<2{continue;}
  let Some(normal)=method(&methods,"nullableReaction")else{continue;};
  let Some(true_guard)=method(&methods,"trueNullableReaction")else{continue;};
  if !normal.contains("!isMainHand")||!normal.contains("isPaired")||!true_guard.contains("!isMainHand")||!true_guard.contains("isPaired")||!true_guard.contains("setHitMissed"){continue;}
  let Some(normal_mode)=mode_value(normal)else{continue;};let Some(true_mode)=mode_value(true_guard)else{continue;};
  let Some(normal_chance)=guard_chance(normal)else{continue;};
  let true_chance=if true_guard.contains("nextBoolean"){0.5}else if let Some(c)=guard_chance(true_guard){c}else{continue;};
  let normal_heals=crate::parsing::regex_cache::cached_regex(r"(?is)(?:heal|func_70691_i)\s*\([^;]*(?:getMaxHealth|func_110138_aP)\s*\(").unwrap().is_match(normal);
  let true_airborne=crate::parsing::regex_cache::cached_regex(r"(?is)!\s*result\s*\.\s*getAttacker\s*\(\s*\)\s*\.\s*(?:onGround|field_70122_E)").unwrap().is_match(true_guard);
  if !normal_heals||!true_airborne{continue;}
  rules.push(NativePairedWeaponRule{
   registry_name:item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name).trim().to_ascii_lowercase(),
   paired_item_registry_name,mode_tag:tag,grounded_mode:0,restoring_mode:1,grounded_target_divisor:divisor,
   grounded_target_multiplier:multiplier,airborne_target_multiplier:damage_modes[0],restoring_target_multiplier:damage_modes[1],
   normal_guard_mode:normal_mode,normal_guard_chance:normal_chance,normal_guard_heals_full:normal_heals,
   true_guard_mode:true_mode,true_guard_chance:true_chance,true_guard_requires_airborne_attacker:true_airborne,
   dusk_behavior
  });
 }
 rules.sort_by(|a,b|a.registry_name.cmp(&b.registry_name));rules.dedup_by(|a,b|a.registry_name==b.registry_name);rules
}
pub fn merge_paired_weapon_reactions(plan:Option<NativeEquipmentReductionPlan>,mut rules:Vec<NativePairedWeaponRule>)->Option<NativeEquipmentReductionPlan>{
 if rules.is_empty(){return plan;}let mut plan=plan.unwrap_or_default();plan.paired_weapon_reactions.append(&mut rules);
 plan.paired_weapon_reactions.sort_by(|a,b|a.registry_name.cmp(&b.registry_name));plan.paired_weapon_reactions.dedup_by(|a,b|a.registry_name==b.registry_name);Some(plan)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn recovers_dawn_modes_and_dusk_offhand_guards(){
  let dawn=r#"
  class ItemDawnOfEternity extends ItemSword implements IMaxAttack, IMaxNullable, ISwitchModels, IModeSelect {
   public boolean func_77644_a(ItemStack stack,EntityLivingBase target,EntityLivingBase attacker){
    if(!this.isPaired(attacker,EnumHand.OFF_HAND))return true;
    switch(this.getMode(stack)){
     case 0: if(target.field_70122_E)IMaxAttack.dealMaxHealth(attacker,target,2,3.0F);
      else IMaxAttack.dealTrueDamage(attacker,target,target.func_110138_aP()*(double)1.5F);break;
     case 1: IMaxAttack.dealTrueDamage(attacker,target,target.func_110138_aP()*0.5F);attacker.func_70691_i(attacker.func_110138_aP());
    }return true;
   }
   public float nullableReaction(Player player,boolean isMainHand,float old,float next,ItemStack stack){
    if(!isMainHand&&this.isPaired(player,EnumHand.MAIN_HAND)&&this.getMode(stack)==1&&player.world.rand.nextFloat()>0.5F){player.func_70691_i(player.func_110138_aP());return 0.0F;}return next;
   }
   public float trueNullableReaction(Player player,boolean isMainHand,float old,float next,ItemStack stack,CustomDamageResult result){
    if(!isMainHand&&this.isPaired(player,EnumHand.MAIN_HAND)&&this.getMode(stack)==0&&!result.getAttacker().field_70122_E&&player.world.rand.nextBoolean()){result.setHitMissed();return 0.0F;}return next;
   }
   private boolean isPaired(EntityLivingBase player,EnumHand hand){return player.getHeldItem(hand).getItem() instanceof ItemDuskOfEternity;}
   private int getMode(ItemStack stack){return stack.getTagCompound().getInteger("mode_data");}
   private void toggleMode(ItemStack stack){stack.getTagCompound().setInteger("mode_data",(getMode(stack)+1)%2);}
   public void modeUpdate(ItemStack stack,Player player){toggleMode(stack);}
  }"#;
  let inputs=vec![
   NativeHeldItemReductionInput{registry_name:"lostinfinity:dawn_of_eternity".into(),class_name:"ItemDawnOfEternity".into(),source_text:dawn.into()},
   NativeHeldItemReductionInput{registry_name:"lostinfinity:dusk_of_eternity".into(),class_name:"ItemDuskOfEternity".into(),source_text:r#"
    class ItemDuskOfEternity extends ItemSword implements IMaxAttack, IHitReactive, IPotionReactive, ISwitchModels, IModeSelect {
      public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
        if (!this.isPaired(attacker, EnumHand.OFF_HAND)) return true;
        switch (this.getMode(stack)) {
          case 0:
            IMaxAttack.dealTrueDamage(attacker, target, target.func_110138_aP() * 0.5F);
            for (PotionEffect effect : attacker.func_70651_bq()) {
              Potion potion = effect.func_188419_a();
              if (this.isBadPotion(potion)) target.func_70690_d(new PotionEffect(potion, effect.func_76459_b(), effect.func_76458_c()));
            }
            break;
          case 1:
            IMaxAttack.dealTrueDamage(attacker, target, target.func_110138_aP() * 0.75F);
            for (Entity entity : attacker.world.getEntities(attacker.func_174813_aQ().func_72314_b((double)10.0F, (double)5.0F, (double)10.0F))) {
              if (entity != attacker && entity != target && entity instanceof EntityLivingBase && !(entity instanceof EntityImmaterial)) {
                Vec3d dir = entity.getPositionVector().subtract(attacker.getPositionVector());
                if (!(dir.lengthSquared() > 100.0D)) {
                  float angle = (float)(MathHelper.atan2(-dir.x, dir.z) * 57.29578F);
                  float dif = MathHelper.abs(LMath.degreeDifference(attacker.rotationYaw, angle));
                  if (!(dif > 60.0F)) {
                    CustomParticleConfig config = new CustomParticleConfig();
                    config.createInstance().setParticle(ParticleInit.GRAVITY_RING)
                        .setSpread((double)1.5F, (double)1.5F, (double)1.5F).setIgnoreRange(true);
                    IParticleSpawner.spawnParticle(entity.world, config, entity.getPositionVector());
                    IMaxAttack.dealTrueDamage(attacker, (EntityLivingBase)entity, ((EntityLivingBase)entity).func_110138_aP() * 0.33F);
                    dir = LMath.fastNormalize(dir).func_186678_a((double)5.0F);
                    entity.func_70024_g(dir.x, dir.y, dir.z);
                  }
                }
              }
            }
        }
        ItemStack other = attacker.func_184592_cb();
        attacker.func_184611_a(EnumHand.MAIN_HAND, other);
        attacker.func_184611_a(EnumHand.OFF_HAND, stack);
        return true;
      }
      public void hitReaction(EntityPlayer player, Entity attacker, float damage, ItemStack stack) {
        if (!player.world.isRemote && player.getHeldItemOffhand() == stack && this.getMode(stack) == 1 && this.isPaired(player, EnumHand.MAIN_HAND)) {
          for (Entity entity : player.world.getEntities(player.func_174813_aQ().func_72314_b((double)10.0F, (double)5.0F, (double)10.0F))) {
            if (this.isProjectile(entity) && entity != attacker) {
              entity.setDead();
              CustomParticleConfig config = new CustomParticleConfig();
              config.createInstance().setParticle(ParticleInit.GRAVITY_RING).setIgnoreRange(true);
              IParticleSpawner.spawnParticle(entity.world, config, entity.getPositionVector());
            }
          }
        }
      }
      private boolean isBadPotion(Potion potion) { return potion.isBadEffect() || potion instanceof PotionBasic && ((PotionBasic)potion).negativeLostEffect(); }
      private boolean isProjectile(Entity entity) { return entity instanceof EntityThrowable || entity instanceof EntityArrow || entity instanceof EntityFireball || entity instanceof EntityShulkerBullet; }
      private boolean isPaired(EntityLivingBase player, EnumHand hand) { return player.getHeldItem(hand).getItem() instanceof ItemDawnOfEternity; }
      private int getMode(ItemStack stack) { return stack.getTagCompound().getInteger("mode_data"); }
    }
"#.into()}
  ];
  let dusk_methods = source_method_bodies(&inputs[1].source_text);
  let dusk_hit = method(&dusk_methods, "func_77644_a").expect("Dusk hit source method should be found");
  assert!(dusk_hit.contains("switch") && dusk_hit.contains("OFF_HAND") && dusk_hit.contains("isPaired"));
  assert!(true_damage_multipliers(dusk_hit).len() >= 3, "Dusk's 0.5, 0.75 and 0.33 damage branches should be parsed");
  assert!(crate::parsing::regex_cache::cached_regex(r"(?is)func_72314_b\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)F?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)F?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)F?").unwrap().is_match(dusk_hit), "Dusk sweep bounds should be recoverable");
  assert!(crate::parsing::regex_cache::cached_regex(r"(?is)\bdif\s*>\s*([0-9]+(?:\.[0-9]+)?)").unwrap().is_match(dusk_hit), "Dusk half-angle should be recoverable");
  assert!(crate::parsing::regex_cache::cached_regex(r"(?is)func_186678_a\s*\(\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)F?").unwrap().is_match(dusk_hit), "Dusk knockback should be recoverable");
  let rules=discover_paired_weapon_rules(&inputs);assert_eq!(rules.len(),1);assert_eq!(rules[0].paired_item_registry_name,"dusk_of_eternity");
  assert_eq!(rules[0].grounded_target_divisor,2);assert_eq!(rules[0].grounded_target_multiplier,3.0);
  assert_eq!(rules[0].airborne_target_multiplier,1.5);assert_eq!(rules[0].restoring_target_multiplier,0.5);
  assert_eq!(rules[0].normal_guard_mode,1);assert_eq!(rules[0].true_guard_mode,0);
  let dusk = rules[0].dusk_behavior.as_ref().expect("Dusk source behaviors should be recovered");
  assert_eq!(dusk.hex_damage_multiplier,0.5);
  assert_eq!(dusk.sentinum_damage_multiplier,0.75);
  assert_eq!(dusk.sweep_damage_multiplier,0.33);
  assert_eq!(dusk.sweep_range,10.0);
  assert_eq!(dusk.sweep_vertical_range,5.0);
  assert_eq!(dusk.sweep_half_angle_degrees,60.0);
  assert_eq!(dusk.sweep_knockback,5.0);
  assert!(dusk.copies_negative_effects);
  assert_eq!(dusk.destroys_projectiles_mode,Some(1));
  assert!(dusk.swaps_hands_after_hit);
  assert_eq!(dusk.sweep_particle_registry_name.as_deref(), Some("gravity_ring"));
  assert_eq!(dusk.sweep_particle_spread, [1.5, 1.5, 1.5]);
  assert!(dusk.sweep_particle_ignore_range);
  assert_eq!(dusk.ward_particle_registry_name.as_deref(), Some("gravity_ring"));
  assert!(dusk.ward_particle_ignore_range);
 }
}
