//! NeoForge 1.21.1 registration of source-recovered biome damage policies.

use crate::conversion::combat::plan::NativeBiomeDamageClassPlan;

pub fn generate_damage_policy_bootstrap_java(
    package: &str,
    mod_id: &str,
    plans: &[NativeBiomeDamageClassPlan],
) -> String {
    let mut java = format!(r#"package {package}.combat;

import java.util.Set;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.biome.Biome;

/** Registers source-recovered damage-class restrictions for target biomes. */
public final class DamagePolicyBootstrap {{
    private DamagePolicyBootstrap() {{}}

    public static void register() {{
"#);
    for plan in plans {
        let values = plan.allowed_classes.iter()
            .map(|value| format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")))
            .collect::<Vec<_>>().join(", ");
        java.push_str(&format!(r#"        DamagePolicyRegistry.registerBiomeDamageClasses(
            ResourceKey.create(Registries.BIOME, ResourceLocation.fromNamespaceAndPath("{mod_id}", "{biome}")),
            Set.of({values})
        );
"#, biome=plan.biome_slug, values=values));
    }
    java.push_str("    }\n}\n");
    java
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_biome_damage_policy_bootstrap_from_recovered_allowlists() {
        let plans = vec![NativeBiomeDamageClassPlan {
            biome_slug: "coastal_wastes".to_owned(),
            source_class: "AquaticBiome".to_owned(),
            allowed_classes: vec!["Aquatic".to_owned(), "Water".to_owned()],
        }];
        let java = generate_damage_policy_bootstrap_java("com.example.ported", "ported", &plans);
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"coastal_wastes\")"));
        assert!(java.contains("Set.of(\"Aquatic\", \"Water\")"));
    }
}
