//! Source-driven temporal rewind discovery.
use regex::Regex;
use crate::conversion::combat::java_source::source_method_bodies;
use crate::conversion::combat::plan::{NativeHeldItemReductionInput,NativeTemporalRewindRule};
pub fn discover_temporal_rewind_items(items:&[NativeHeldItemReductionInput])->Vec<NativeTemporalRewindRule>{
 let rewind=crate::parsing::regex_cache::cached_regex(r"(?is)teleport\s+back\s+to\s+where\s+you\s+were\s+(\d+)\s+seconds?\s+ago").unwrap();
 let health=crate::parsing::regex_cache::cached_regex(r"(?is)restores?\s+you\s+to\s+your\s+health").unwrap();
 let timestamp=crate::parsing::regex_cache::cached_regex(r#"(?is)(?:putLong|func_74772_a)\s*\(\s*"([^"]+)"\s*,\s*System\.currentTimeMillis\s*\(\s*\)\s*\)"#).unwrap();
 let cooldown=crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+(\d+)\s*;").unwrap();
 let mut rules=Vec::new();
 for item in items{
  let source=crate::source::java::strip_java_comments(&item.source_text);if source.is_empty(){continue;}
  let Some(rewind_millis)=rewind.captures(&source).and_then(|c|c.get(1)).and_then(|v|v.as_str().parse::<u64>().ok()).filter(|v|*v>0&&*v<=120).map(|v|v*1000)else{continue;};
  if !health.is_match(&source){continue;}
  let methods=source_method_bodies(&source);
  let Some(use_body)=methods.iter().find(|(n,_)|matches!(n.as_str(),"func_77659_a"|"onItemRightClick"|"use"|"useItem")).map(|(_,b)|b.as_str())else{continue;};
  if !use_body.contains("showDurabilityBar")||!use_body.contains("System.currentTimeMillis"){continue;}
  let Some(tag)=timestamp.captures(use_body).and_then(|c|c.get(1)).map(|v|v.as_str().to_owned())else{continue;};
  let cooldown_millis=methods.iter().find(|(n,_)|n=="getCooldown").and_then(|(_,b)|cooldown.captures(b)).and_then(|c|c.get(1)).and_then(|v|v.as_str().parse::<u64>().ok()).filter(|v|*v>0&&*v<=86_400_000).unwrap_or(5000);
  rules.push(NativeTemporalRewindRule{registry_name:item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name).trim().to_ascii_lowercase(),rewind_millis,cooldown_millis,cooldown_tag:tag});
 }
 rules.sort_by(|a,b|a.registry_name.cmp(&b.registry_name));rules.dedup_by(|a,b|a.registry_name==b.registry_name);rules
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn recovers_space_slinger_rewind_window_and_cooldown(){
  let item=NativeHeldItemReductionInput{registry_name:"lostinfinity:spaceslinger".into(),class_name:"ItemSpaceSlinger".into(),source_text:r#"
   class ItemSpaceSlinger extends ItemCooldown {
    public ActionResult<ItemStack> func_77659_a(World world,EntityPlayer player,EnumHand hand){
     if(!this.showDurabilityBar(player.getHeldItem(hand)))player.getHeldItem(hand).getTagCompound().putLong("lastUse",System.currentTimeMillis());
     return super.func_77659_a(world,player,hand);
    }
    protected int getCooldown(){return 7000;}
    public void tooltip(){tooltip.add("Allows you to teleport back to where you were 5 seconds ago.");tooltip.add("Teleporting restores you to your health at the time.");}
   }"#.into()};
  let rules=discover_temporal_rewind_items(&[item]);assert_eq!(rules.len(),1);assert_eq!(rules[0].rewind_millis,5000);assert_eq!(rules[0].cooldown_millis,7000);assert_eq!(rules[0].cooldown_tag,"lastUse");
 }
}
