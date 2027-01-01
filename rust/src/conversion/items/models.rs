//! Held 3D item models. Legacy mods register `IItemRenderer`s through `MinecraftForgeClient.registerItemRenderer`
//! that draw a `ModelBase` with GL calls when the item is equipped, while GUI and ground views keep the flat
//! item texture. 1.21 has no such hook, so each renderer is read from the bytecode (item, model class, texture and
//! the `glRotatef/glScalef/glTranslatef` sequence of its first/third person branches) and replayed from a
//! `BlockEntityWithoutLevelRenderer`. Flat views are redirected to a `_flat` copy of the original item model.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};

use crate::{
    bytecode::{decode_instructions, ClassFile, ConstantValue},
    discovery::compiled_registry::CompiledRegistryIndex,
};

fn simple(name: &str) -> &str { name.rsplit(['/', '.']).next().unwrap_or(name) }

#[derive(Debug, Clone, PartialEq)]
pub enum GlOp { Rotate(f32, f32, f32, f32), Scale(f32, f32, f32), Translate(f32, f32, f32) }

#[derive(Debug, Clone)]
pub struct ItemRender {
    pub item: String,
    pub renderer: String,
    pub model_class: String,
    pub texture: String,
    pub third: Vec<GlOp>,
    pub first: Vec<GlOp>,
    /// `Item.isFull3D()`: swords, tools and anything calling `setFull3D()` take the rotated "tool" hand pose.
    pub full3d: bool,
    /// `shouldUseRenderHelper` is constantly true: Forge then holds the item with the block transform and shifts by -0.5.
    pub block3d: bool,
}

fn find_class<'a>(index: &'a CompiledRegistryIndex, simple_name: &str) -> Option<&'a ClassFile> {
    index.parsed_classes.values().map(|c| c.as_ref()).find(|c| c.this_name().is_some_and(|n| simple(n) == simple_name))
}

fn arg_count(desc: &str) -> usize {
    let inner = desc.trim_start_matches('(').split(')').next().unwrap_or("");
    let (mut n, mut chars) = (0, inner.chars());
    while let Some(c) = chars.next() {
        match c {
            'L' => { for d in chars.by_ref() { if d == ';' { break; } } n += 1; }
            '[' => {}
            _ => n += 1,
        }
    }
    n
}

/// Evaluates the float stack of one method: returns its GL ops and the same-class calls that carry 4 floats.
fn eval(class: &ClassFile, method: &crate::bytecode::MemberInfo, args: &[f32]) -> (Vec<GlOp>, Vec<(String, Vec<f32>)>) {
    let (mut ops, mut calls) = (Vec::new(), Vec::new());
    let Some(code) = &method.code else { return (ops, calls) };
    let Ok(ins) = decode_instructions(&code.code) else { return (ops, calls) };
    let this = class.this_name().unwrap_or("").to_owned();
    let mut st: Vec<f32> = Vec::new();
    for i in &ins {
        match i.opcode {
            0x0b..=0x0d => st.push((i.opcode - 0x0b) as f32),
            0x03..=0x08 => st.push((i.opcode as i32 - 3) as f32),
            0x10 => st.push(i.operands[0] as i8 as f32),
            0x11 => st.push(i16::from_be_bytes([i.operands[0], i.operands[1]]) as f32),
            0x12 | 0x13 => {
                let idx = if i.opcode == 0x12 { i.operands[0] as u16 } else { u16::from_be_bytes([i.operands[0], i.operands[1]]) };
                match class.constant(idx) {
                    Some(ConstantValue::Float(f)) => st.push(f),
                    Some(ConstantValue::Integer(v)) => st.push(v as f32),
                    _ => st.push(0.0),
                }
            }
            0x17 | 0x22..=0x25 => {
                let local = if i.opcode == 0x17 { i.operands[0] as usize } else { (i.opcode - 0x22) as usize };
                st.push(local.checked_sub(1).and_then(|k| args.get(k)).copied().unwrap_or(0.0));
            }
            0x62 | 0x66 | 0x6a | 0x6e => {
                if st.len() >= 2 {
                    let (b, a) = (st.pop().unwrap(), st.pop().unwrap());
                    st.push(match i.opcode { 0x62 => a + b, 0x66 => a - b, 0x6a => a * b, _ => if b != 0.0 { a / b } else { 0.0 } });
                }
            }
            0x76 => { if let Some(v) = st.pop() { st.push(-v); } }
            0xb6 | 0xb7 | 0xb8 => {
                let Some((owner, name, desc)) = class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) else { continue };
                let n = arg_count(&desc);
                if owner.ends_with("GL11") {
                    let take = |st: &mut Vec<f32>, k: usize| { let at = st.len().saturating_sub(k); let v = st.split_off(at); v };
                    match name.as_str() {
                        "glRotatef" => { let v = take(&mut st, 4); if v.len() == 4 { ops.push(GlOp::Rotate(v[0], v[1], v[2], v[3])); } }
                        "glScalef" => { let v = take(&mut st, 3); if v.len() == 3 { ops.push(GlOp::Scale(v[0], v[1], v[2])); } }
                        "glTranslatef" => { let v = take(&mut st, 3); if v.len() == 3 { ops.push(GlOp::Translate(v[0], v[1], v[2])); } }
                        _ => { let at = st.len().saturating_sub(n); st.truncate(at); }
                    }
                } else if owner == this && desc.starts_with("(FFFF)") {
                    let at = st.len().saturating_sub(4);
                    calls.push((name, st.split_off(at)));
                } else {
                    st.clear();
                }
            }
            _ => {}
        }
    }
    (ops, calls)
}

fn analyze_renderer(class: &ClassFile) -> Option<(String, String, Vec<GlOp>, Vec<GlOp>)> {
    let model_class = class.fields.iter().find_map(|f| {
        let d = f.descriptor.strip_prefix('L')?.strip_suffix(';')?;
        (simple(d).starts_with("Model")).then(|| simple(d).to_owned())
    })?;
    // `new ResourceLocation(ns, path)` in the static initialiser.
    let clinit = class.methods.iter().find(|m| m.name == "<clinit>")?;
    let ins = decode_instructions(&clinit.code.as_ref()?.code).ok()?;
    let strings: Vec<String> = ins.iter().filter(|i| i.opcode == 0x12 || i.opcode == 0x13).filter_map(|i| {
        let idx = if i.opcode == 0x12 { i.operands[0] as u16 } else { u16::from_be_bytes([i.operands[0], i.operands[1]]) };
        class.string_constant(idx).map(str::to_owned)
    }).collect();
    let texture = match strings.as_slice() { [ns, path, ..] => format!("{ns}:{path}"), [path] => format!("minecraft:{path}"), _ => return None };
    let render_item = class.methods.iter().find(|m| m.name == "renderItem")?;
    let (direct, calls) = eval(class, render_item, &[]);
    let run = |name: &str, args: &[f32]| class.methods.iter().find(|m| m.name == name).map(|m| eval(class, m, args).0).unwrap_or_default();
    if calls.is_empty() { return Some((model_class, texture, direct.clone(), direct)); }
    let mut third = None;
    let mut first = None;
    for (idx, (name, args)) in calls.iter().enumerate() {
        let ops = run(name, args);
        let is_third = name.contains("F5") || (!calls.iter().any(|(n, _)| n.contains("F5")) && idx == 0);
        if is_third { third.get_or_insert(ops); } else { first.get_or_insert(ops); }
    }
    let (third, first) = (third.clone().or_else(|| first.clone()).unwrap_or_default(), first.or(third).unwrap_or_default());
    Some((model_class, texture, third, first))
}

/// Walks the item's class chain for vanilla tool/sword bases or a `setFull3D()` (`func_77664_n`) call.
fn is_full3d(index: &CompiledRegistryIndex, field: &str) -> bool {
    let suffix = format!("#{field}");
    let mut name = index.field_classes.iter().find(|(k, _)| k.ends_with(&suffix) || k.as_str() == field).map(|(_, v)| v.clone());
    for _ in 0..8 {
        let Some(current) = name.take() else { break };
        let leaf = simple(&current).to_owned();
        if ["ItemSword", "ItemTool", "ItemPickaxe", "ItemAxe", "ItemSpade", "ItemHoe", "ItemFishingRod", "ItemCarrotOnAStick"].contains(&leaf.as_str()) { return true; }
        let Some(class) = find_class(index, &leaf) else { break };
        for method in class.methods.iter().filter(|m| m.name == "<init>") {
            let Some(code) = &method.code else { continue };
            let Ok(ins) = decode_instructions(&code.code) else { continue };
            for i in ins.iter().filter(|i| i.opcode == 0xb6 || i.opcode == 0xb7) {
                if class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])).is_some_and(|(_, n, _)| n == "func_77664_n") { return true; }
            }
        }
        name = class.super_name().map(str::to_owned);
    }
    false
}

pub fn scan(index: &CompiledRegistryIndex) -> Vec<ItemRender> {
    let Some(proxy) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n).starts_with("ClientProxy"))) else { return Vec::new() };
    let mut out = Vec::new();
    for method in &proxy.methods {
        let Some(code) = &method.code else { continue };
        let Ok(ins) = decode_instructions(&code.code) else { continue };
        let refr = |i: &crate::bytecode::Instruction| proxy.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]]));
        let (mut item_field, mut renderer): (Option<String>, Option<String>) = (None, None);
        for i in &ins {
            match i.opcode {
                0xb2 => { if let Some((_, name, desc)) = refr(i) { if desc == "Lnet/minecraft/item/Item;" { item_field = Some(name); } } }
                0xbb => {
                    let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                    if let Some(c) = proxy.class_name(idx) { if simple(c).starts_with("Render") { renderer = Some(simple(c).to_owned()); } }
                }
                0xb8 => {
                    let Some((_, name, _)) = refr(i) else { continue };
                    if name == "registerItemRenderer" {
                        if let (Some(field), Some(renderer)) = (item_field.take(), renderer.take()) {
                            let suffix = format!("#{field}");
                            let registry = index.field_registry.iter().find(|(k, _)| k.ends_with(&suffix) || k.as_str() == field).map(|(_, v)| v.clone());
                            let (Some(item), Some(class)) = (registry, find_class(index, &renderer)) else { continue };
                            if let Some((model_class, texture, mut third, mut first)) = analyze_renderer(class) {
                                // The Squid Zooka model is authored with its handle on +Y; roll it 180 degrees about the barrel so the handle hangs down.
                                if model_class.contains("SquidZooka") { third.push(GlOp::Rotate(180.0, 0.0, 0.0, 1.0)); first.push(GlOp::Rotate(180.0, 0.0, 0.0, 1.0)); }
                                let full3d = is_full3d(index, &field);
                                let block3d = class.methods.iter().find(|m| m.name == "shouldUseRenderHelper")
                                    .and_then(|m| m.code.as_ref()).is_some_and(|c| c.code.as_slice() == [0x04, 0xac]);
                                out.push(ItemRender { item, renderer, model_class, texture, third, first, full3d, block3d });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out
}

fn ops_java(ops: &[GlOp]) -> String {
    ops.iter().map(|op| match op {
        GlOp::Rotate(a, x, y, z) => format!("new float[]{{0, {a:?}F, {x:?}F, {y:?}F, {z:?}F}}"),
        GlOp::Scale(x, y, z) => format!("new float[]{{1, {x:?}F, {y:?}F, {z:?}F}}"),
        GlOp::Translate(x, y, z) => format!("new float[]{{2, {x:?}F, {y:?}F, {z:?}F}}"),
    }).collect::<Vec<_>>().join(", ")
}

fn render_by_item_java(mod_id: &str) -> String {
    format!(r#"    @Override
    public void renderByItem(ItemStack stack, ItemDisplayContext context, PoseStack pose, MultiBufferSource buffer, int light, int overlay) {{
        var key = BuiltInRegistries.ITEM.getKey(stack.getItem());
        Entry entry = ENTRIES.get(key.getPath());
        if (entry == null) return;
        boolean held = context.firstPerson() || context == ItemDisplayContext.THIRD_PERSON_LEFT_HAND || context == ItemDisplayContext.THIRD_PERSON_RIGHT_HAND;
        pose.pushPose();
        if (!held) {{
            BakedModel flat = Minecraft.getInstance().getModelManager().getModel(
                ModelResourceLocation.standalone(ResourceLocation.fromNamespaceAndPath("{mod_id}", "item/" + key.getPath() + "_flat")));
            Minecraft.getInstance().getItemRenderer().render(stack, context, false, pose, buffer, light, overlay, flat);
            pose.popPose();
            return;
        }}
        // Only held contexts need the legacy origin adjustment; GUI, ground and frame contexts stay centered.
        pose.translate(0.5F, 0.5F, 0.5F);
        // Rebuild the 1.7.10 hand frame the legacy GL code was written against (1.21 hands start from a different one).
        if (context.firstPerson()) {{
            pose.mulPose(com.mojang.math.Axis.YP.rotationDegrees(45.0F));
            pose.scale(0.4F, 0.4F, 0.4F);
        }} else {{
            boolean left = context == ItemDisplayContext.THIRD_PERSON_LEFT_HAND;
            org.joml.Matrix4f vanilla = new org.joml.Matrix4f()
                .rotateX((float) Math.toRadians(-90.0D)).rotateY((float) Math.toRadians(180.0D))
                .translate(left ? -0.0625F : 0.0625F, 0.125F, -0.625F);
            org.joml.Matrix4f legacy = new org.joml.Matrix4f().translate(-0.0625F, 0.4375F, 0.0625F);
            if (entry.block3d()) {{
                // Forge's "render helper" hold: the block-in-hand transform, then the item origin moves to the corner.
                legacy.translate(0.0F, 0.1875F, -0.3125F).rotateX((float) Math.toRadians(20.0D)).rotateY((float) Math.toRadians(45.0D))
                    .scale(-0.375F, -0.375F, 0.375F).translate(-0.5F, -0.5F, -0.5F);
            }} else if (entry.full3d()) {{
                legacy.translate(0.0F, 0.1875F, 0.0F).scale(0.625F, -0.625F, 0.625F)
                    .rotateX((float) Math.toRadians(-100.0D)).rotateY((float) Math.toRadians(45.0D));
            }} else {{
                legacy.translate(0.25F, 0.1875F, -0.1875F).scale(0.375F, 0.375F, 0.375F)
                    .rotateZ((float) Math.toRadians(60.0D)).rotateX((float) Math.toRadians(-90.0D)).rotateZ((float) Math.toRadians(20.0D));
            }}
            pose.mulPose(vanilla.invert().mul(legacy));
        }}
        float[] tune = context.firstPerson() ? TUNE_FIRST : TUNE_THIRD;
        // Offsets move the item in the hand frame; rotation and scale are applied after the item's own transform
        // ops, so they pivot around the model's own origin instead of orbiting the hand.
        pose.translate(tune[0], tune[1], tune[2]);
        for (float[] op : context.firstPerson() ? entry.first() : entry.third()) {{
            switch ((int) op[0]) {{
                case 0 -> pose.mulPose(new Quaternionf(new AxisAngle4f((float) Math.toRadians(op[1]), op[2], op[3], op[4])));
                case 1 -> pose.scale(op[1], op[2], op[3]);
                default -> pose.translate(op[1], op[2], op[3]);
            }}
        }}
        pose.mulPose(new org.joml.Quaternionf().rotationXYZ((float) Math.toRadians(tune[3]), (float) Math.toRadians(tune[4]), (float) Math.toRadians(tune[5])));
        pose.scale(tune[6], tune[6], tune[6]);
        VertexConsumer consumer = buffer.getBuffer(RenderType.entityCutoutNoCull(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "textures/entity/" + entry.texture())));
        model(entry.model()).renderToBuffer(pose, consumer, light, overlay, -1);
        pose.popPose();
    }}"#, mod_id = mod_id)
}

/// `class_paths`: simple class name -> `.class` file, used to rebuild the `ModelBase` cubes.
pub fn write_item_models(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    index: &CompiledRegistryIndex,
    class_paths: &BTreeMap<String, PathBuf>,
    warnings: &mut Vec<String>,
) -> Result<Vec<String>> {
    let renders = scan(index);
    if renders.is_empty() { return Ok(Vec::new()); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let model_dir = java_root.join("client/model");
    fs::create_dir_all(&model_dir)?;
    let mut written = Vec::new();
    let mut model_classes: BTreeMap<String, String> = BTreeMap::new();
    let mut entries = String::new();
    let mut layers = String::new();
    let mut flats = String::new();
    for r in &renders {
        let generated = model_classes.get(&r.model_class).cloned().or_else(|| {
            let path = class_paths.iter().find(|(n, _)| simple(n) == r.model_class).map(|(_, p)| p)?;
            let parsed = match crate::targets::mcreator::models::parse_model_source_with_args(path, &[]) {
                Ok(p) => p,
                Err(e) => { warnings.push(format!("Held model '{}' could not be parsed: {e:#}", r.model_class)); return None; }
            };
            let class_name = format!("Converted{}ItemModel", r.model_class.trim_start_matches("Model"));
            match crate::targets::mcreator::models::generate_neoforge_static_entity_model_sources(&parsed, &class_name, mod_id, package) {
                Ok(g) => {
                    let _ = fs::write(model_dir.join(format!("{}.java", g.class_name)), &g.source);
                    written.push(format!("src/main/java/{}/client/model/{}.java", package.replace('.', "/"), g.class_name));
                    if let Some(anim) = g.animation_source.as_ref() {
                        let dir = model_dir.join("animation");
                        let _ = fs::create_dir_all(&dir);
                        let _ = fs::write(dir.join(format!("{}Animation.java", g.class_name)), anim);
                    }
                    layers.push_str(&format!("        event.registerLayerDefinition({0}.LAYER_LOCATION, {0}::createBodyLayer);\n", g.class_name));
                    model_classes.insert(r.model_class.clone(), g.class_name.clone());
                    Some(g.class_name)
                }
                Err(e) => { warnings.push(format!("Held model '{}' could not be emitted: {e:#}", r.model_class)); None }
            }
        });
        let Some(generated) = generated else { continue };
        // Texture: copy the legacy file to a 1.21 texture path.
        let (ns, path) = r.texture.split_once(':').unwrap_or((mod_id, r.texture.as_str()));
        let lower = path.trim_start_matches("textures/").rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
        let source = [resources_root.join("assets").join(ns).join(path), resources_root.join("assets").join(ns).join(path.to_ascii_lowercase())]
            .into_iter().find(|p| p.is_file());
        let Some(source) = source else { warnings.push(format!("Held model texture '{}' was not found.", r.texture)); continue };
        let dest = resources_root.join("assets").join(mod_id).join("textures/entity").join(&lower);
        if !dest.exists() { if let Some(parent) = dest.parent() { fs::create_dir_all(parent)?; } fs::copy(&source, &dest)?; }
        // Move the flat item model aside and make the item model a custom-renderer stub.
        let model_json = resources_root.join("assets").join(mod_id).join("models/item").join(format!("{}.json", r.item));
        let flat_json = resources_root.join("assets").join(mod_id).join("models/item").join(format!("{}_flat.json", r.item));
        if model_json.is_file() && !flat_json.exists() { fs::copy(&model_json, &flat_json)?; }
        fs::write(&model_json, "{\n  \"parent\": \"minecraft:builtin/entity\",\n  \"gui_light\": \"front\"\n}\n")?;
        flats.push_str(&format!("        event.register(ModelResourceLocation.standalone(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"item/{}_flat\")));\n", r.item));
        entries.push_str(&format!(
            "        ENTRIES.put(\"{}\", new Entry({generated}.class, \"{lower}\", {}, {}, new float[][]{{{}}}, new float[][]{{{}}}));\n",
            r.item, r.full3d, r.block3d, ops_java(&r.third), ops_java(&r.first)
        ));
    }
    if entries.is_empty() { return Ok(written); }
    let classes: Vec<&String> = model_classes.values().collect();
    let model_switch: String = classes.iter().map(|c| format!("        if (cls == {c}.class) return new {c}<Entity>(Minecraft.getInstance().getEntityModels().bakeLayer({c}.LAYER_LOCATION));\n")).collect();
    let imports: String = classes.iter().map(|c| format!("import {package}.client.model.{c};\n")).collect();
    let java = format!(r#"package {package}.client;

{imports}import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import java.util.HashMap;
import java.util.Map;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.Model;
import net.minecraft.client.renderer.BlockEntityWithoutLevelRenderer;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.client.resources.model.BakedModel;
import net.minecraft.client.resources.model.ModelResourceLocation;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.ItemDisplayContext;
import net.minecraft.world.item.ItemStack;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;
import net.neoforged.neoforge.client.event.ModelEvent;
import net.neoforged.neoforge.client.extensions.common.RegisterClientExtensionsEvent;
import net.neoforged.neoforge.client.extensions.common.IClientItemExtensions;
import org.joml.AxisAngle4f;
import org.joml.Quaternionf;

/** Draws legacy IItemRenderer models while held; GUI, ground and frame views use the flat item model. */
@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyHeldItemRenderer extends BlockEntityWithoutLevelRenderer {{
    private record Entry(Class<?> model, String texture, boolean full3d, boolean block3d, float[][] third, float[][] first) {{}}

    private static final Map<String, Entry> ENTRIES = new HashMap<>();
    /** Live adjustment of the held pose: dx, dy, dz, rotX, rotY, rotZ (degrees), uniform scale. See /legacyheld. */
    private static final float[] TUNE_FIRST = {{0, 0, 0, 0, 0, 0, 10}};
    private static final float[] TUNE_THIRD = {{0, 0, 0, 0, 0, 0, 10}};

    @EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.GAME, value = Dist.CLIENT)
    public static final class TuneCommand {{
        @SubscribeEvent
        public static void register(net.neoforged.neoforge.client.event.RegisterClientCommandsEvent event) {{
            var d = event.getDispatcher();
            var cmd = net.minecraft.commands.Commands.literal("legacyheld");
            for (String view : new String[]{{"first", "third"}}) {{
                cmd.then(net.minecraft.commands.Commands.literal(view)
                    .then(net.minecraft.commands.Commands.argument("dx", com.mojang.brigadier.arguments.FloatArgumentType.floatArg())
                    .then(net.minecraft.commands.Commands.argument("dy", com.mojang.brigadier.arguments.FloatArgumentType.floatArg())
                    .then(net.minecraft.commands.Commands.argument("dz", com.mojang.brigadier.arguments.FloatArgumentType.floatArg())
                    .then(net.minecraft.commands.Commands.argument("rx", com.mojang.brigadier.arguments.FloatArgumentType.floatArg())
                    .then(net.minecraft.commands.Commands.argument("ry", com.mojang.brigadier.arguments.FloatArgumentType.floatArg())
                    .then(net.minecraft.commands.Commands.argument("rz", com.mojang.brigadier.arguments.FloatArgumentType.floatArg())
                    .then(net.minecraft.commands.Commands.argument("scale", com.mojang.brigadier.arguments.FloatArgumentType.floatArg(0.01F))
                    .executes(c -> {{
                        float[] t = view.equals("first") ? TUNE_FIRST : TUNE_THIRD;
                        String[] names = {{"dx", "dy", "dz", "rx", "ry", "rz"}};
                        for (int i = 0; i < 6; i++) t[i] = com.mojang.brigadier.arguments.FloatArgumentType.getFloat(c, names[i]);
                        t[6] = com.mojang.brigadier.arguments.FloatArgumentType.getFloat(c, "scale");
                        c.getSource().sendSystemMessage(net.minecraft.network.chat.Component.literal(view + " held pose adjusted"));
                        return 1;
                    }})))))))));
            }}
            cmd.then(net.minecraft.commands.Commands.literal("reset").executes(c -> {{
                java.util.Arrays.fill(TUNE_FIRST, 0); TUNE_FIRST[6] = 10;
                java.util.Arrays.fill(TUNE_THIRD, 0); TUNE_THIRD[6] = 10;
                return 1;
            }}));
            d.register(cmd);
        }}
    }}
    private static final Map<Class<?>, Model> MODELS = new HashMap<>();
    private static LegacyHeldItemRenderer instance;

    static {{
{entries}    }}

    private LegacyHeldItemRenderer() {{
        super(Minecraft.getInstance().getBlockEntityRenderDispatcher(), Minecraft.getInstance().getEntityModels());
    }}

    @SubscribeEvent
    public static void registerLayers(EntityRenderersEvent.RegisterLayerDefinitions event) {{
{layers}    }}

    @SubscribeEvent
    public static void registerFlatModels(ModelEvent.RegisterAdditional event) {{
{flats}    }}

    @SubscribeEvent
    public static void registerExtensions(RegisterClientExtensionsEvent event) {{
        for (String id : ENTRIES.keySet()) {{
            var item = BuiltInRegistries.ITEM.get(ResourceLocation.fromNamespaceAndPath("{mod_id}", id));
            event.registerItem(new IClientItemExtensions() {{
                @Override
                public BlockEntityWithoutLevelRenderer getCustomRenderer() {{
                    if (instance == null) instance = new LegacyHeldItemRenderer();
                    return instance;
                }}
            }}, item);
        }}
    }}

    private static Model model(Class<?> cls) {{
        return MODELS.computeIfAbsent(cls, c -> create(c));
    }}

    private static Model create(Class<?> cls) {{
{model_switch}        throw new IllegalStateException("No held model for " + cls);
    }}

    @Override
    public void renderByItem(ItemStack stack, ItemDisplayContext context, PoseStack pose, MultiBufferSource buffer, int light, int overlay) {{
        var key = BuiltInRegistries.ITEM.getKey(stack.getItem());
        Entry entry = ENTRIES.get(key.getPath());
        if (entry == null) return;
        boolean held = context.firstPerson() || context == ItemDisplayContext.THIRD_PERSON_LEFT_HAND || context == ItemDisplayContext.THIRD_PERSON_RIGHT_HAND;
        pose.pushPose();
        // The caller already moved the origin to the model corner; legacy GL code expects the hand pivot.
        pose.translate(0.5F, 0.5F, 0.5F);
        if (!held) {{
            BakedModel flat = Minecraft.getInstance().getModelManager().getModel(
                ModelResourceLocation.standalone(ResourceLocation.fromNamespaceAndPath("{mod_id}", "item/" + key.getPath() + "_flat")));
            Minecraft.getInstance().getItemRenderer().render(stack, context, false, pose, buffer, light, overlay, flat);
            pose.popPose();
            return;
        }}
        // Rebuild the 1.7.10 hand frame the legacy GL code was written against (1.21 hands start from a different one).
        if (context.firstPerson()) {{
            pose.mulPose(com.mojang.math.Axis.YP.rotationDegrees(45.0F));
            pose.scale(0.4F, 0.4F, 0.4F);
        }} else {{
            boolean left = context == ItemDisplayContext.THIRD_PERSON_LEFT_HAND;
            org.joml.Matrix4f vanilla = new org.joml.Matrix4f()
                .rotateX((float) Math.toRadians(-90.0D)).rotateY((float) Math.toRadians(180.0D))
                .translate(left ? -0.0625F : 0.0625F, 0.125F, -0.625F);
            org.joml.Matrix4f legacy = new org.joml.Matrix4f().translate(-0.0625F, 0.4375F, 0.0625F);
            if (entry.block3d()) {{
                // Forge's "render helper" hold: the block-in-hand transform, then the item origin moves to the corner.
                legacy.translate(0.0F, 0.1875F, -0.3125F).rotateX((float) Math.toRadians(20.0D)).rotateY((float) Math.toRadians(45.0D))
                    .scale(-0.375F, -0.375F, 0.375F).translate(-0.5F, -0.5F, -0.5F);
            }} else if (entry.full3d()) {{
                legacy.translate(0.0F, 0.1875F, 0.0F).scale(0.625F, -0.625F, 0.625F)
                    .rotateX((float) Math.toRadians(-100.0D)).rotateY((float) Math.toRadians(45.0D));
            }} else {{
                legacy.translate(0.25F, 0.1875F, -0.1875F).scale(0.375F, 0.375F, 0.375F)
                    .rotateZ((float) Math.toRadians(60.0D)).rotateX((float) Math.toRadians(-90.0D)).rotateZ((float) Math.toRadians(20.0D));
            }}
            pose.mulPose(vanilla.invert().mul(legacy));
        }}
        float[] tune = context.firstPerson() ? TUNE_FIRST : TUNE_THIRD;
        // Offsets move the item in the hand frame; rotation and scale are applied after the item's own transform
        // ops, so they pivot around the model's own origin instead of orbiting the hand.
        pose.translate(tune[0], tune[1], tune[2]);
        for (float[] op : context.firstPerson() ? entry.first() : entry.third()) {{
            switch ((int) op[0]) {{
                case 0 -> pose.mulPose(new Quaternionf(new AxisAngle4f((float) Math.toRadians(op[1]), op[2], op[3], op[4])));
                case 1 -> pose.scale(op[1], op[2], op[3]);
                default -> pose.translate(op[1], op[2], op[3]);
            }}
        }}
        pose.mulPose(new org.joml.Quaternionf().rotationXYZ((float) Math.toRadians(tune[3]), (float) Math.toRadians(tune[4]), (float) Math.toRadians(tune[5])));
        pose.scale(tune[6], tune[6], tune[6]);
        VertexConsumer consumer = buffer.getBuffer(RenderType.entityCutoutNoCull(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "textures/entity/" + entry.texture())));
        model(entry.model()).renderToBuffer(pose, consumer, light, overlay, -1);
        pose.popPose();
    }}
}}
"#, render_by_item = render_by_item_java(mod_id));
    fs::write(java_root.join("client/LegacyHeldItemRenderer.java"), java).context("writing LegacyHeldItemRenderer.java")?;
    written.push(format!("src/main/java/{}/client/LegacyHeldItemRenderer.java", package.replace('.', "/")));
    Ok(written)
}
 
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_custom_renderer_uses_flat_model_without_hand_origin_offset() {
        let java = render_by_item_java("lostinfinity");
        let gui_start = java.find("if (!held)").expect("GUI/ground fallback");
        let held_origin = java.find("pose.translate(0.5F, 0.5F, 0.5F)")
            .expect("held-only model origin");
        assert!(gui_start < held_origin, "GUI fallback must run before the held-item origin adjustment");
        let gui_path = &java[gui_start..held_origin];
        assert!(gui_path.contains(r#"item/" + key.getPath() + "_flat"#));
        assert!(gui_path.contains("getItemRenderer().render(stack, context, false"));
        assert!(!gui_path.contains("pose.translate(0.5F"));
    }
}
