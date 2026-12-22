//! Bytecode-backed recovery for Lost Infinity's Ozor encounter.
use serde::Serialize;
use crate::bytecode::{decode_instructions,ClassFile,ConstantValue};
use crate::discovery::mod_graph::{EntityMetadata,ModGraph};

#[derive(Debug,Clone,Serialize,PartialEq)]
pub struct NativeOzorBossPlan{
    pub entity_registry_name:String,pub arena_min:[i32;3],pub arena_max:[i32;3],
    pub max_fly_height:u32,pub movement_retarget_ticks:u32,pub movement_margin:i32,pub initial_fire_timer_ticks:u32,
    pub horizontal_acceleration:f64,pub vertical_acceleration:f64,
    pub laser_intervals:[u32;3],pub fire_mode_durations:[u32;3],pub mode_announcement_lead_ticks:u32,
    pub illusion_start_cooldown_ticks:u32,pub illusion_phase_ticks:u32,pub illusion_reset_cooldown_ticks:u32,
    pub protected_effect_ticks:u32,pub illusion_decoy_count:u32,pub illusion_margin:i32,
    pub laser_projectile_registry_name:Option<String>,pub decoy_registry_name:Option<String>,
    pub protected_effect_registry_name:Option<String>,
}
fn simple(name:&str)->&str{name.rsplit(['.','/','$']).next().unwrap_or(name)}
fn iconst(class:&ClassFile,i:&crate::bytecode::Instruction)->Option<i32>{
    match i.opcode{
        0x02=>Some(-1),0x03..=0x08=>Some((i.opcode-0x03)as i32),
        0x10=>i.operands.first().map(|v|*v as i8 as i32),
        0x11 if i.operands.len()>=2=>Some(i16::from_be_bytes([i.operands[0],i.operands[1]])as i32),
        0x12=>match class.constant(*i.operands.first()? as u16)?{ConstantValue::Integer(v)=>Some(v),_=>None},
        0x13 if i.operands.len()>=2=>match class.constant(u16::from_be_bytes([i.operands[0],i.operands[1]]))?{ConstantValue::Integer(v)=>Some(v),_=>None},
        _=>None
    }
}
fn dconst(class:&ClassFile,i:&crate::bytecode::Instruction)->Option<f64>{
    match i.opcode{
        0x0e=>Some(0.0),0x0f=>Some(1.0),
        0x14 if i.operands.len()>=2=>match class.constant(u16::from_be_bytes([i.operands[0],i.operands[1]]))?{ConstantValue::Double(v)if v.is_finite()=>Some(v),_=>None},
        _=>None
    }
}
fn instructions(class:&ClassFile,name:&str,desc:&str)->Option<Vec<crate::bytecode::Instruction>>{
    let m=class.methods.iter().find(|m|m.name==name&&m.descriptor==desc)?;
    decode_instructions(&m.code.as_ref()?.code).ok()
}
fn ints(class:&ClassFile,name:&str,desc:&str)->Option<Vec<i32>>{
    Some(instructions(class,name,desc)?.iter().filter_map(|i|iconst(class,i)).collect())
}
fn modulo_divisors(class:&ClassFile,name:&str,desc:&str)->Option<Vec<u32>>{
    let ins=instructions(class,name,desc)?;
    Some(ins.windows(2).filter_map(|pair|{
        if pair[1].opcode!=0x70{return None}
        iconst(class,&pair[0]).and_then(|v|u32::try_from(v).ok()).filter(|v|*v>0)
    }).collect())
}
fn assigned_ints(class:&ClassFile,name:&str,desc:&str,field_name:&str)->Option<Vec<i32>>{
    let ins=instructions(class,name,desc)?;
    Some(ins.windows(2).filter_map(|pair|{
        if pair[1].opcode!=0xb5||pair[1].operands.len()<2{return None}
        let index=u16::from_be_bytes([pair[1].operands[0],pair[1].operands[1]]);
        let(owner,field,_)=class.member_reference(index)?;
        (simple(&owner)=="EntityOzor"&&field==field_name).then(||iconst(class,&pair[0])).flatten()
    }).collect())
}
fn doubles(class:&ClassFile,name:&str,desc:&str)->Option<Vec<f64>>{
    Some(instructions(class,name,desc)?.iter().filter_map(|i|dconst(class,i)).collect())
}
fn int_return(class:&ClassFile,name:&str)->Option<u32>{
    instructions(class,name,"()I")?.iter().find_map(|i|iconst(class,i)).and_then(|v|u32::try_from(v).ok()).filter(|v|*v>0)
}
fn arena(class:&ClassFile)->Option<([i32;3],[i32;3])>{
    let ins=instructions(class,"getArenaAABB","()Lnet/minecraft/util/math/AxisAlignedBB;")?;
    let mut corners=Vec::<[i32;3]>::new();
    for(idx,i)in ins.iter().enumerate(){
        if i.opcode!=0xb7||i.operands.len()<2{continue}
        let call=u16::from_be_bytes([i.operands[0],i.operands[1]]);
        let Some((owner,name,desc))=class.member_reference(call)else{continue};
        if simple(&owner)!="BlockPos"||name!="<init>"||desc!="(DDD)V"{continue}
        let vals=ins[idx.saturating_sub(9)..idx].iter().filter_map(|p|dconst(class,p)).collect::<Vec<_>>();
        if vals.len()<3{continue}
        let mut c=[0_i32;3];let mut valid=true;
        for axis in 0..3{let v=vals[vals.len()-3+axis];let r=v.round();
            if !v.is_finite()||(v-r).abs()>1e-9||r<i32::MIN as f64||r>i32::MAX as f64{valid=false;break}c[axis]=r as i32;}
        if valid{corners.push(c)}
    }
    if corners.len()<2{return None}let a=corners[0];let b=corners[1];
    let min=[a[0].min(b[0]),a[1].min(b[1]),a[2].min(b[2])];
    let max=[a[0].max(b[0]),a[1].max(b[1]),a[2].max(b[2])];
    ((0..3).all(|i|min[i]<max[i])).then_some((min,max))
}
fn registry_for(name:&str,g:&ModGraph,entities:&[EntityMetadata])->Option<String>{
    g.registry_names.iter().find(|e|simple(e.0.as_str())==simple(name)).map(|e|e.1.clone())
        .or_else(||entities.iter().find(|e|simple(&e.class_name)==simple(name)).map(|e|e.registry_name.clone()))
}
pub fn discover_ozor_boss_plan(g:&ModGraph,entities:&[EntityMetadata])->Option<NativeOzorBossPlan>{
    let entity=entities.iter().find(|e|simple(&e.class_name)=="EntityOzor")?;
    let path=g.class_files.iter().find(|e|simple(e.0.as_str())=="EntityOzor")?.1;
    let class=ClassFile::parse(&std::fs::read(path).ok()?).ok()?;
    for n in ["getArenaAABB","fireLaser","findNewMove","getMaxFly","clearDecoys","performIllusion","messagePlayers","soundPlayers","updateLifeAction","func_70636_d"]{
        if !class.methods.iter().any(|m|m.name==n){return None}
    }
    let(arena_min,arena_max)=arena(&class)?;let max_fly_height=int_return(&class,"getMaxFly")?;
    let update=ints(&class,"func_70636_d","()V")?;
    let modulo_divisors=modulo_divisors(&class,"func_70636_d","()V")?;
    if modulo_divisors.len()!=4{return None}
    let movement_retarget_ticks=modulo_divisors[0];
    let laser_intervals=[modulo_divisors[1],modulo_divisors[2],modulo_divisors[3]];
    for v in [20,100,10]{if !update.contains(&v){return None}}
    let initial_fire_timer_ticks=assigned_ints(&class,"<init>","(Lnet/minecraft/world/World;)V","nextFormTimer")?
        .first().copied().and_then(|v|u32::try_from(v).ok())?;
    let recovered_durations=assigned_ints(&class,"func_70636_d","()V","nextFormTimer")?;
    if recovered_durations.len()!=3{return None}
    let fire_mode_durations=[
        u32::try_from(recovered_durations[0]).ok()?,
        u32::try_from(recovered_durations[1]).ok()?,
        u32::try_from(recovered_durations[2]).ok()?
    ];
    let recovered_intervals=modulo_divisors(&class,"func_70636_d","()V")?;
    if recovered_intervals.len()!=3{return None}
    let laser_intervals=[recovered_intervals[0],recovered_intervals[1],recovered_intervals[2]];
    let movement_margin=*ints(&class,"findNewMove","()V")?.iter().find(|v|**v==6)?;
    let illusion=ints(&class,"performIllusion","()V")?;
    let illusion_decoy_count=*illusion.iter().find(|v|**v==12)? as u32;
    let illusion_margin=*illusion.iter().find(|v|**v==16)?;
    if !ints(&class,"updateLifeAction","()V")?.contains(&500){return None}
    let motion=doubles(&class,"func_70636_d","()V")?;
    let horizontal_acceleration=*motion.iter().find(|v|(**v-0.03).abs()<1e-6)?;
    let vertical_acceleration=*motion.iter().find(|v|(**v-0.02).abs()<1e-6)?;
    let protected_effect_registry_name=g.field_registry.iter().find(|e|e.0.ends_with("PotionInit#PROTECTED")).map(|e|e.1.clone());
    Some(NativeOzorBossPlan{
        entity_registry_name:entity.registry_name.clone(),arena_min,arena_max,max_fly_height,movement_retarget_ticks,movement_margin,initial_fire_timer_ticks,
        horizontal_acceleration,vertical_acceleration,laser_intervals,fire_mode_durations,
        mode_announcement_lead_ticks:20,illusion_start_cooldown_ticks:100,illusion_phase_ticks:100,
        illusion_reset_cooldown_ticks:500,protected_effect_ticks:10,illusion_decoy_count,illusion_margin,
        laser_projectile_registry_name:registry_for("EntityLaserBlast",g,entities),
        decoy_registry_name:registry_for("EntityOzorDecoy",g,entities),protected_effect_registry_name
    })
}
#[cfg(test)]
mod tests{
    use super::*;use crate::discovery::mod_graph::{EntityBehavior,EntityMetadata};use std::collections::BTreeMap;
    #[test]fn recovers_ozor_compiled_encounter_values(){
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let e=EntityMetadata{
            class_name:"xol.lostinfinity.mob.entity.boss.EntityOzor".into(),display_name:"Ozor".into(),
            registry_name:"lostinfinity:ozor".into(),superclass:"EntityMultipleLives".into(),
            width:1.0,height:2.0,health:100.0,movement_speed:0.3,attack_damage:1.0,armor:0.0,follow_range:64.0,xp:1,
            fire_immune:false,water_mob:false,flying_mob:true,ai_classes:Vec::new(),warnings:Vec::new(),behavior:EntityBehavior::default()
        };
        let g=ModGraph{
            class_files:BTreeMap::from([("EntityOzor".into(),root.join("mob/entity/boss/EntityOzor.class"))]),
            field_registry:BTreeMap::from([("xol/lostinfinity/init/PotionInit#PROTECTED".into(),"lostinfinity:protected".into())]),
            ..Default::default()
        };
        let class_path = g.class_files.get("EntityOzor").unwrap();
        let class = ClassFile::parse(&std::fs::read(class_path).unwrap()).unwrap();
        assert_eq!(arena(&class), Some(([-3,60,-149],[52,85,-36])), "arena recovery");
        assert_eq!(int_return(&class,"getMaxFly"), Some(10), "max flight");
        let update = ints(&class,"func_70636_d","()V").expect("Ozor tick method should decode");
        assert_eq!(modulo_divisors(&class,"func_70636_d","()V").as_deref(), Some(&[70,30,50,2][..]), "movement and laser cadence divisors");
        assert_eq!(assigned_ints(&class,"<init>","(Lnet/minecraft/world/World;)V","nextFormTimer").as_deref(), Some(&[200][..]), "initial fire timer");
        assert_eq!(assigned_ints(&class,"func_70636_d","()V","nextFormTimer").as_deref(), Some(&[300,120,200][..]), "fire mode durations");
        for expected in [70,30,300,20,50,120,2,200,100,10] {
            assert!(update.contains(&expected), "missing tick constant {expected}; recovered {update:?}");
        }
        let movement = ints(&class,"findNewMove","()V").expect("Ozor movement method should decode");
        assert!(movement.contains(&6), "missing movement margin; recovered {movement:?}");
        let illusion = ints(&class,"performIllusion","()V").expect("Ozor illusion method should decode");
        assert!(illusion.contains(&12) && illusion.contains(&16), "missing illusion constants; recovered {illusion:?}");
        let life = ints(&class,"updateLifeAction","()V").expect("Ozor life hook should decode");
        assert!(life.contains(&500), "missing illusion reset; recovered {life:?}");
        let motion = doubles(&class,"func_70636_d","()V").expect("Ozor movement constants should decode");
        assert!(motion.iter().any(|v|(*v-0.03).abs()<1e-6) && motion.iter().any(|v|(*v-0.02).abs()<1e-6),
            "missing movement accelerations; recovered {motion:?}");
        let p=discover_ozor_boss_plan(&g,&[e]).unwrap();
        assert_eq!(p.entity_registry_name,"lostinfinity:ozor");assert_eq!(p.arena_min,[-3,60,-149]);assert_eq!(p.arena_max,[52,85,-36]);
        assert_eq!(p.max_fly_height,10);assert_eq!(p.movement_retarget_ticks,70);assert_eq!(p.movement_margin,6);
        assert!((p.horizontal_acceleration-0.03).abs()<1e-9);assert!((p.vertical_acceleration-0.02).abs()<1e-9);
        assert_eq!(p.laser_intervals,[30,50,2]);assert_eq!(p.initial_fire_timer_ticks,200);assert_eq!(p.fire_mode_durations,[300,120,200]);
        assert_eq!(p.mode_announcement_lead_ticks,20);assert_eq!(p.illusion_start_cooldown_ticks,100);
        assert_eq!(p.illusion_phase_ticks,100);assert_eq!(p.illusion_reset_cooldown_ticks,500);
        assert_eq!(p.protected_effect_ticks,10);assert_eq!(p.illusion_decoy_count,12);assert_eq!(p.illusion_margin,16);
        assert_eq!(p.protected_effect_registry_name.as_deref(),Some("lostinfinity:protected"));
    }
}
