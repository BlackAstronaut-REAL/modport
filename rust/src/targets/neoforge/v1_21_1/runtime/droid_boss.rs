//! NeoForge runtime for Lost Infinity's multi-form Droid Boss encounter.
use std::fs;
use std::path::Path;

use crate::mods::lost_infinity::droid_boss::NativeDroidBossPlan;

fn entity_field(registry_name: &str) -> String {
    let id = registry_name.rsplit(':').next().unwrap_or(registry_name);
    let mut field = String::from("ENTITY_");
    let mut word_start = true;
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && field.len() > "ENTITY_".len() {
                field.push('_');
            }
            field.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    field
}

fn java_double(value: f64) -> String {
    format!("{value:.1}D")
}

pub fn generate_droid_boss_events_java(
    package: &str,
    plan: &NativeDroidBossPlan,
) -> String {
    let entity = entity_field(&plan.entity_registry_name);
    let positions = plan.clone_positions.iter().map(|position| {
        format!(
            "        {{{}, {}, {}}}",
            java_double(position[0]),
            java_double(position[1]),
            java_double(position[2]),
        )
    }).collect::<Vec<_>>().join(",\n");
    let [min_x, min_y, min_z] = plan.arena_min;
    let [max_x, max_y, max_z] = plan.arena_max;

    let final_form_code = if let Some(urogo_registry_name) = plan.urogo_registry_name.as_deref() {
        let urogo = entity_field(urogo_registry_name);
        let [urogo_x, urogo_y, urogo_z] = plan.urogo_position;
        format!(r#"
        if (form == 1) {{
            long remainingDroids = 0L;
            for (Entity candidate : level.getAllEntities()) {{
                if (candidate.getType() == ModEntities.{entity}.get()) remainingDroids++;
            }}
            if (remainingDroids <= 1) {{
                Entity urogo = ModEntities.{urogo}.get().create(level);
                if (urogo != null) {{
                    urogo.moveTo({urogo_x:.1}D, {urogo_y:.1}D, {urogo_z:.1}D, boss.getYRot(), boss.getXRot());
                    urogo.getPersistentData().putByte(FORM_KEY, (byte) 1);
                    level.addFreshEntity(urogo);
                    broadcastArenaMessage(level, "{final_message}", ChatFormatting.GOLD);
                }}
            }}
        }}
"#,
            entity = entity,
            urogo = urogo,
            urogo_x = urogo_x,
            urogo_y = urogo_y,
            urogo_z = urogo_z,
            final_message = plan.final_form_message,
        )
    } else {
        String::new()
    };

    let template = r#"package @PACKAGE@.combat;

import @PACKAGE@.NeoForgeMod;
import @PACKAGE@.registry.ModEntities;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.phys.AABB;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class DroidBossEvents {
    private static final String FORM_KEY = "@FORM_KEY@";
    private static final AABB ARENA = new AABB(@MIN_X@D, @MIN_Y@D, @MIN_Z@D, @MAX_X@D, @MAX_Y@D, @MAX_Z@D);
    private static final double[][] CLONE_POSITIONS = new double[][] {
@POSITIONS@
    };

    private DroidBossEvents() {}

    @SubscribeEvent
    public static void onLivingDeath(LivingDeathEvent event) {
        LivingEntity dead = event.getEntity();
        if (dead.level().isClientSide || dead.getType() != ModEntities.@ENTITY@.get()) return;
        if (!(dead instanceof Mob boss) || !(dead.level() instanceof ServerLevel level)) return;

        int form = dead.getPersistentData().getByte(FORM_KEY);
        if (form == 0) {
            LivingEntity target = boss.getTarget();
            for (double[] position : CLONE_POSITIONS) {
                Entity replacement = ModEntities.@ENTITY@.get().create(level);
                if (!(replacement instanceof Mob clone)) continue;
                clone.moveTo(position[0], position[1], position[2], boss.getYRot(), boss.getXRot());
                clone.getPersistentData().putByte(FORM_KEY, (byte) @CLONE_FORM@);
                level.addFreshEntity(clone);
                if (target != null && target.isAlive()) clone.setTarget(target);
            }
            broadcastArenaMessage(level, "@FIRST_MESSAGE@", ChatFormatting.RED);
            return;
        }
@FINAL_FORM_CODE@
    }

    private static void broadcastArenaMessage(ServerLevel level, String message, ChatFormatting color) {
        for (Player player : level.getEntitiesOfClass(Player.class, ARENA)) {
            player.sendSystemMessage(Component.literal(message).withStyle(color));
        }
    }
}
"#;
    [
        ("@PACKAGE@", package.to_owned()),
        ("@ENTITY@", entity),
        ("@FORM_KEY@", plan.form_nbt_key.clone()),
        ("@MIN_X@", min_x.to_string()),
        ("@MIN_Y@", min_y.to_string()),
        ("@MIN_Z@", min_z.to_string()),
        ("@MAX_X@", max_x.to_string()),
        ("@MAX_Y@", max_y.to_string()),
        ("@MAX_Z@", max_z.to_string()),
        ("@POSITIONS@", positions),
        ("@CLONE_FORM@", plan.clone_form.to_string()),
        ("@FIRST_MESSAGE@", plan.first_form_message.clone()),
        ("@FINAL_FORM_CODE@", final_form_code),
    ].into_iter().fold(template.to_owned(), |source, (key, value)| {
        source.replace(key, &value)
    })
}

pub fn write_droid_boss_events_java(
    output_root: &Path,
    package: &str,
    plan: &NativeDroidBossPlan,
) -> anyhow::Result<Vec<String>> {
    let relative = format!(
        "src/main/java/{}/combat/DroidBossEvents.java",
        package.replace('.', "/")
    );
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, generate_droid_boss_events_java(package, plan))?;
    Ok(vec![relative])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> NativeDroidBossPlan {
        NativeDroidBossPlan {
            entity_registry_name: "lostinfinity:droid_boss".to_owned(),
            form_nbt_key: "BossForm".to_owned(),
            clone_form: 1,
            clone_positions: vec![
                [10.0, 61.2, -79.0],
                [10.0, 61.2, -87.0],
                [10.0, 61.2, -94.0],
                [10.0, 61.2, -102.0],
                [41.0, 61.2, -79.0],
                [41.0, 61.2, -87.0],
                [41.0, 61.2, -94.0],
                [41.0, 61.2, -102.0],
                [34.0, 61.2, -79.0],
                [34.0, 61.2, -102.0],
                [17.0, 61.2, -79.0],
                [17.0, 61.2, -102.0],
            ],
            arena_min: [-3, 60, -145],
            arena_max: [52, 85, -40],
            first_form_message: "Familiar Voice: You didn't really think this would be that easy?".to_owned(),
            final_form_message: "Urogo: Enough of this! Just surrender.".to_owned(),
            urogo_registry_name: Some("lostinfinity:urogo".to_owned()),
            urogo_position: [25.5, 62.2, -90.0],
        }
    }

    #[test]
    fn emits_both_droid_boss_death_forms_and_arena_transitions() {
        let java = generate_droid_boss_events_java("com.example", &sample());
        assert!(java.contains("ModEntities.ENTITY_DROID_BOSS.get()"));
        assert!(java.contains("new AABB(-3D, 60D, -145D, 52D, 85D, -40D)"));
        assert!(java.contains("getPersistentData().getByte(FORM_KEY)"));
        assert!(java.contains("putByte(FORM_KEY, (byte) 1)"));
        assert!(java.contains("if (form == 0)"));
        assert!(java.contains("if (form == 1)"));
        assert!(java.contains("CLONE_POSITIONS"));
        assert!(java.contains("{10.0D, 61.2D, -79.0D}"));
        assert!(java.contains("{17.0D, 61.2D, -102.0D}"));
        assert!(java.contains("level.getAllEntities()"));
        assert!(java.contains("remainingDroids <= 1"));
        assert!(java.contains("ModEntities.ENTITY_UROGO.get().create(level)"));
        assert!(java.contains("Familiar Voice: You didn't really think this would be that easy?"));
        assert!(java.contains("Urogo: Enough of this! Just surrender."));
        assert!(java.contains("ChatFormatting.RED"));
        assert!(java.contains("ChatFormatting.GOLD"));
    }

    #[test]
    fn omits_final_stage_spawn_when_urogo_registry_is_not_available() {
        let mut plan = sample();
        plan.urogo_registry_name = None;
        let java = generate_droid_boss_events_java("com.example", &plan);
        assert!(java.contains("if (form == 0)"));
        assert!(!java.contains("remainingDroids"));
        assert!(!java.contains("ENTITY_UROGO"));
    }
}
