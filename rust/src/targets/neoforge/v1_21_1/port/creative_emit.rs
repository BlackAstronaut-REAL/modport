//! NeoForge 1.21.1 creative-tab Java emitters.
//!
//! Tab membership and normalized catalog discovery are prepared by the parent
//! port pipeline; this module only emits the target creative-tab registration.

use super::*;

pub(super) fn generate_creative_tabs_java(
    package: &str,
    mod_id: &str,
    assignments: &BTreeMap<String, BTreeSet<String>>,
    fluids: &[NativeFluidSource],
    custom_tabs: &BTreeMap<String, CustomCreativeTab>,
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.ItemStack;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.event.BuildCreativeModeTabContentsEvent;
import net.neoforged.neoforge.registries.DeferredRegister;
import java.util.function.Supplier;

public final class ModCreativeTabs {{
    private static final DeferredRegister<CreativeModeTab> CREATIVE_TABS =
        DeferredRegister.create(Registries.CREATIVE_MODE_TAB, NeoForgeMod.MOD_ID);

    private ModCreativeTabs() {{}}

    public static void register(IEventBus modEventBus) {{
        CREATIVE_TABS.register(modEventBus);
        modEventBus.addListener(ModCreativeTabs::addConvertedItems);
    }}

"#);
    for (id, _tab) in custom_tabs {
        let assignment_key = format!("CUSTOM::{id}");
        let fields = assignments.get(&assignment_key);
        let Some(icon_field) = fields.and_then(|fields| fields.iter().next())
            .or_else(|| assignments.values().flat_map(|fields| fields.iter()).next())
        else { continue };
        let registry_id = serde_json::to_string(id).unwrap_or_else(|_| "\"custom_tab\"".to_owned());
                let field_name = java_field_name(id, "TAB");
        body.push_str(&format!(
            "    public static final Supplier<CreativeModeTab> {field_name} = CREATIVE_TABS.register({registry_id}, () -> CreativeModeTab.builder()\n    .title(Component.translatable(\"itemGroup.{mod_id}.{id}\"))\n    .icon(() -> new ItemStack(ModItems.{icon_field}.get()))\n    .displayItems((parameters, output) -> {{\n"
        ));
        if let Some(fields) = fields {
            for field in fields {
                body.push_str(&format!("        output.accept(ModItems.{field}.get());\n"));
            }
        }
        body.push_str("    }).build());\n\n");
    }

    body.push_str(r#"    public static void addConvertedItems(BuildCreativeModeTabContentsEvent event) {
"#);
    for (tab, fields) in assignments {
        if tab.starts_with("CUSTOM::") { continue; }
        body.push_str(&format!(
            "        if (event.getTabKey().equals(CreativeModeTabs.{tab})) {{\n"
        ));
        for field in fields {
            body.push_str(&format!("            event.accept(ModItems.{field}.get());\n"));
        }
        body.push_str("        }\n");
    }
    if !fluids.is_empty() {
        body.push_str("        if (event.getTabKey().equals(CreativeModeTabs.INGREDIENTS)) {\n");
        for fluid in fluids {
            let bucket_field = java_field_name(&fluid.registry_name, "FLUID_BUCKET");
            body.push_str(&format!("            event.accept(ModFluids.{bucket_field}.get());\n"));
        }
        body.push_str("        }\n");
    }
    body.push_str("    }\n}\n");
    body
}
