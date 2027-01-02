//! Translate the hand-written rotation code of compiled 1.7.10–1.12 `ModelBase` subclasses
//! (`func_78087_a` / `func_78088_a` and the private helpers they call) into Java for a
//! NeoForge `setupAnim`. Legacy models animate by writing absolute angles into individual
//! `ModelRenderer` fields, so a faithful translation (instead of name-based guessing) animates
//! exactly the cubes the original did, including every cube a head or wing is built from.
//!
//! The translator is deliberately conservative: straight-line code with forward-only `if`/`else`,
//! float/int/double math, `MathHelper`/`Math` calls and reads of a few entity fields. Anything
//! else makes that one method fail; callers of a failed method simply skip the call.

use crate::bytecode::{decode_instructions, ClassFile, Instruction, JvmType};
use crate::bytecode::classfile::{ConstantValue, MemberInfo};
use crate::bytecode::descriptor::parse_method_descriptor;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default)]
pub struct LegacyMotion {
    /// Field declarations, instance initializer and translated helper methods.
    pub members: String,
    /// Statement(s) for `setupAnim` that run the translated legacy entry method.
    pub entry_call: String,
    pub methods_translated: usize,
    pub methods_failed: usize,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ty { I, F, D, R }

#[derive(Clone, Debug)]
struct Ex { code: String, ty: Ty, part: bool }

impl Ex {
    fn new(code: impl Into<String>, ty: Ty) -> Self { Self { code: code.into(), ty, part: false } }
}

/// Records the legacy render method's draw calls (with the GL matrix in effect) so the model can replay them.
const DRAW_SUPPORT: &str = r#"
	private final java.util.ArrayList<Object[]> lm_draws = new java.util.ArrayList<>();
	private final java.util.ArrayDeque<org.joml.Matrix4f> lm_stack = new java.util.ArrayDeque<>();
	private org.joml.Matrix4f lm_matrix = new org.joml.Matrix4f();
	private boolean lm_drawn = false;
	private boolean lm_drawUnknown = false;
	private float lm_alpha = 1.0F;
	private boolean lm_blend = false;
	private void lm_beginFrame() { lm_draws.clear(); lm_stack.clear(); lm_matrix = new org.joml.Matrix4f(); lm_drawn = false; lm_drawUnknown = false; lm_alpha = 1.0F; lm_blend = false; }
	private void lm_color(float r, float g, float b, float a) { lm_alpha = a; }
	private void lm_blendState(boolean on) { lm_blend = on; }
	private void lm_draw(ModelPart part) {
		lm_drawn = true;
		lm_draws.add(new Object[] { part, new float[] { part.x, part.y, part.z, part.xRot, part.yRot, part.zRot }, new org.joml.Matrix4f(lm_matrix), Float.valueOf(lm_blend ? lm_alpha : 1.0F) });
	}
	private void lm_rot(float a, float x, float y, float z) { lm_matrix.rotate((float) Math.toRadians(a), x, y, z); }
	private void lm_tr(float x, float y, float z) { lm_matrix.translate(x, y, z); }
	private void lm_sc(float x, float y, float z) { lm_matrix.scale(x, y, z); }
	private void lm_push() { lm_stack.push(new org.joml.Matrix4f(lm_matrix)); }
	private void lm_pop() { if (!lm_stack.isEmpty()) lm_matrix = lm_stack.pop(); }
	private void lm_renderDraws(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		for (Object[] draw : lm_draws) {
			ModelPart part = (ModelPart) draw[0];
			float[] pose = (float[]) draw[1];
			org.joml.Matrix4f matrix = (org.joml.Matrix4f) draw[2];
			float alpha = ((Float) draw[3]).floatValue();
			int color = alpha >= 1.0F ? packedColor : ((Math.round(alpha * ((packedColor >>> 24) & 255)) & 255) << 24) | (packedColor & 0xFFFFFF);
			float[] saved = { part.x, part.y, part.z, part.xRot, part.yRot, part.zRot };
			part.x = pose[0]; part.y = pose[1]; part.z = pose[2]; part.xRot = pose[3]; part.yRot = pose[4]; part.zRot = pose[5];
			poseStack.pushPose();
			poseStack.last().pose().mul(matrix);
			poseStack.last().normal().mul(new org.joml.Matrix3f(matrix));
			part.render(poseStack, vertexConsumer, packedLight, packedOverlay, color);
			poseStack.popPose();
			part.x = saved[0]; part.y = saved[1]; part.z = saved[2]; part.xRot = saved[3]; part.yRot = saved[4]; part.zRot = saved[5];
		}
	}
"#;

const PART_DESC: &str = "Lnet/minecraft/client/model/ModelRenderer;";

fn sanitize(name: &str) -> String {
    name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect()
}

fn java_type(ty: &JvmType) -> Option<&'static str> {
    Some(match ty {
        JvmType::Float => "float",
        JvmType::Int | JvmType::Boolean | JvmType::Byte | JvmType::Short | JvmType::Char => "int",
        JvmType::Double => "double",
        JvmType::Object(_) => "Entity",
        _ => return None,
    })
}

fn ty_of(ty: &JvmType) -> Option<Ty> {
    Some(match ty {
        JvmType::Float => Ty::F,
        JvmType::Int | JvmType::Boolean | JvmType::Byte | JvmType::Short | JvmType::Char => Ty::I,
        JvmType::Double => Ty::D,
        JvmType::Object(_) | JvmType::Array(_) => Ty::R,
        _ => return None,
    })
}

fn default_for(ty: &JvmType) -> Option<Ex> {
    Some(match ty {
        JvmType::Float => Ex::new("0.0F", Ty::F),
        JvmType::Int | JvmType::Boolean | JvmType::Byte | JvmType::Short | JvmType::Char => Ex::new("0", Ty::I),
        JvmType::Double => Ex::new("0.0D", Ty::D),
        JvmType::Object(_) | JvmType::Array(_) => Ex::new("null", Ty::R),
        JvmType::Void => return None,
        _ => return None,
    })
}

fn float_literal(value: f32) -> Option<String> {
    if !value.is_finite() { return None; }
    let text = format!("{value:?}");
    Some(format!("{text}F"))
}

fn double_literal(value: f64) -> Option<String> {
    if !value.is_finite() { return None; }
    Some(format!("{value:?}D"))
}

struct Context<'a> {
    class: &'a ClassFile,
    this_name: String,
    parts: &'a BTreeMap<String, String>,
    primitives: &'a BTreeMap<String, &'static str>,
    /// `name+descriptor` of helper methods that translated successfully.
    available: &'a BTreeSet<String>,
    method_names: &'a BTreeMap<String, String>,
}

fn i16_at(bytes: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]))
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]))
}

fn part_field_target(name: &str) -> Option<(&'static str, bool)> {
    Some(match name {
        "field_78795_f" | "rotateAngleX" => ("xRot", false),
        "field_78796_g" | "rotateAngleY" => ("yRot", false),
        "field_78808_h" | "rotateAngleZ" => ("zRot", false),
        "field_78800_c" | "rotationPointX" => ("x", false),
        "field_78797_d" | "rotationPointY" => ("y", false),
        "field_78798_e" | "rotationPointZ" => ("z", false),
        "field_78806_j" | "showModel" => ("visible", false),
        "field_78807_k" | "isHidden" => ("visible", true),
        _ => return None,
    })
}

/// Entity queries the legacy models make while posing: render-state holders and mood flags.
fn entity_call(name: &str, desc: &str, receiver: &str) -> Option<Ex> {
    match (name, desc) {
        (n, d) if n.starts_with("getRender") && d.starts_with("()L") && d.ends_with("Info;") => Some(Ex::new(format!("this.lm_info({receiver})"), Ty::R)),
        // Scale getters divide animation phases; an unresolved (zero) scale would turn every wing/limb angle into NaN.
        (n, "()F") if n.starts_with("get") && n.ends_with("Scale") => Some(Ex::new("1.0F".to_owned(), Ty::F)),
        // Health-driven poses (hydra/boss heads) read the mob's current health.
        (n, "()I") if n.starts_with("get") && n.ends_with("Health") => Some(Ex::new(format!("(({receiver} instanceof net.minecraft.world.entity.LivingEntity h_) ? (int) h_.getHealth() : 0)"), Ty::I)),
        (n, "()F") if n.starts_with("get") && n.ends_with("Health") => Some(Ex::new(format!("(({receiver} instanceof net.minecraft.world.entity.LivingEntity h_) ? h_.getHealth() : 0.0F)"), Ty::F)),
        ("getBeingRidden", "()I") => Some(Ex::new(format!("({receiver}.isVehicle() ? 1 : 0)"), Ty::I)),
        // Legacy "activity"/"activated"/head-extension flags are 1 while the mob is attacking or alert.
        // Flying mobs count as active while airborne, so their wings keep beating when they are not attacking.
        ("getActivity", "()I") => Some(Ex::new(format!("(({receiver} instanceof net.minecraft.world.entity.Mob m_ && (m_.isAggressive() || (m_.getMoveControl() instanceof net.minecraft.world.entity.ai.control.FlyingMoveControl && !m_.onGround()))) ? 1 : 0)"), Ty::I)),
        ("getAttacking" | "get_is_activated" | "getHead1Ext" | "getHead2Ext" | "getHead3Ext", "()I") => Some(Ex::new(format!("(({receiver} instanceof net.minecraft.world.entity.Mob m_ && m_.isAggressive()) ? 1 : 0)"), Ty::I)),
        ("func_70906_o", "()Z") => Some(Ex::new(format!("(({receiver} instanceof net.minecraft.world.entity.TamableAnimal t_ && t_.isInSittingPose()) ? 1 : 0)"), Ty::I)),
        ("func_70631_g_", "()Z") => Some(Ex::new(format!("(({receiver} instanceof net.minecraft.world.entity.LivingEntity e_ && e_.isBaby()) ? 1 : 0)"), Ty::I)),
        ("func_70090_H", "()Z") => Some(Ex::new(format!("({receiver}.isInWater() ? 1 : 0)"), Ty::I)),
        _ => None,
    }
}

fn entity_field(name: &str, receiver: &str) -> Option<Ex> {
    Some(match name {
        "field_70173_k" => Ex::new(format!("{receiver}.tickCount"), Ty::I),
        "field_70125_A" => Ex::new(format!("{receiver}.getXRot()"), Ty::F),
        "field_70177_z" => Ex::new(format!("{receiver}.getYRot()"), Ty::F),
        "field_70159_w" => Ex::new(format!("{receiver}.getDeltaMovement().x"), Ty::D),
        "field_70181_x" => Ex::new(format!("{receiver}.getDeltaMovement().y"), Ty::D),
        "field_70179_y" => Ex::new(format!("{receiver}.getDeltaMovement().z"), Ty::D),
        "field_70122_E" => Ex::new(format!("({receiver}.onGround() ? 1 : 0)"), Ty::I),
        "field_70165_t" => Ex::new(format!("{receiver}.getX()"), Ty::D),
        "field_70163_u" => Ex::new(format!("{receiver}.getY()"), Ty::D),
        "field_70161_v" => Ex::new(format!("{receiver}.getZ()"), Ty::D),
        _ => return None,
    })
}

fn math_helper(name: &str, args: &[Ex]) -> Option<(Ex, bool)> {
    let a = |i: usize| args.get(i).map(|e| e.code.clone());
    let f = |code: String| Some((Ex::new(code, Ty::F), true));
    match name {
        "func_76126_a" => f(format!("Mth.sin({})", a(0)?)),
        "func_76134_b" => f(format!("Mth.cos({})", a(0)?)),
        "func_76129_c" => f(format!("Mth.sqrt({})", a(0)?)),
        "func_76135_e" => f(format!("Mth.abs({})", a(0)?)),
        "func_76131_a" => f(format!("Mth.clamp({}, {}, {})", a(0)?, a(1)?, a(2)?)),
        "func_76142_g" => f(format!("Mth.wrapDegrees({})", a(0)?)),
        "func_76141_d" => Some((Ex::new(format!("Mth.floor({})", a(0)?), Ty::I), true)),
        "func_76143_f" => Some((Ex::new(format!("Mth.ceil({})", a(0)?), Ty::I), true)),
        _ => None,
    }
}

fn math_class(name: &str, args: &[Ex], ret: &JvmType) -> Option<Ex> {
    if !matches!(name, "sin" | "cos" | "tan" | "abs" | "sqrt" | "min" | "max" | "pow" | "atan2"
        | "toRadians" | "toDegrees" | "floor" | "ceil" | "round" | "atan" | "asin" | "acos") {
        return None;
    }
    let joined: Vec<String> = args.iter().map(|e| e.code.clone()).collect();
    let code = format!("Math.{name}({})", joined.join(", "));
    Some(Ex::new(code, ty_of(ret)?))
}

enum Block { If { end: usize, else_seen: bool } }

/// True when the instructions after a conditional jump only evaluate another condition
/// (loads, arithmetic, comparisons, pure calls) before the next conditional jump.
fn continues_group(instructions: &[Instruction], from: usize) -> bool {
    for instruction in instructions.iter().skip(from) {
        match instruction.opcode {
            0x01..=0x2d | 0x59 | 0x5f | 0x60..=0x83 | 0x85..=0x98 | 0xb2 | 0xb4 | 0xb8 | 0xc0 | 0xc1 => {}
            0x99..=0xa6 | 0xc6 | 0xc7 => return true,
            _ => return false,
        }
    }
    false
}

fn local_name(slot: usize) -> String { format!("l{slot}") }

#[allow(clippy::too_many_lines)]
fn translate_method(ctx: &Context, method: &MemberInfo, java_name: &str) -> Result<String, String> {
    translate_method_mode(ctx, method, java_name, false).or_else(|structured_error| {
        translate_method_mode(ctx, method, java_name, true).map_err(|flat_error| format!("{structured_error}; flat: {flat_error}"))
    })
}

#[allow(clippy::too_many_lines)]
fn translate_method_mode(ctx: &Context, method: &MemberInfo, java_name: &str, flat: bool) -> Result<String, String> {
    let code = method.code.as_ref().ok_or("abstract")?;
    let descriptor = parse_method_descriptor(&method.descriptor).map_err(|e| e.to_string())?;
    let instructions = decode_instructions(&code.code).map_err(|e| e.to_string())?;
    if !code.exception_table.is_empty() { return Err("exception handlers".into()); }

    let return_java = match &descriptor.return_type {
        JvmType::Void => "void",
        other => java_type(other).filter(|t| *t != "Entity").ok_or("unsupported return type")?,
    };
    let mut params = Vec::new();
    let mut slot = 1usize;
    let mut locals: Vec<Option<Ex>> = vec![None; code.max_locals as usize + 2];
    for parameter in &descriptor.parameters {
        let is_part = matches!(parameter, JvmType::Object(name) if name == "net/minecraft/client/model/ModelRenderer");
        let jt = if is_part { "net.minecraft.client.model.geom.ModelPart" } else { java_type(parameter).ok_or("unsupported parameter type")? };
        params.push(format!("{jt} {}", local_name(slot)));
        if slot < locals.len() {
            locals[slot] = Some(if is_part {
                Ex { code: local_name(slot), ty: Ty::R, part: true }
            } else {
                Ex::new(local_name(slot), ty_of(parameter).ok_or("param")?)
            });
        }
        slot += parameter.slots();
    }
    let first_free = slot;

    let mut declared: BTreeMap<usize, &'static str> = BTreeMap::new();
    let mut temps = 0usize;
    let mut temp_decls: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<Ex> = Vec::new();
    let mut blocks: Vec<Block> = Vec::new();
    let mut indent = 2usize;
    let pad = |n: usize| "\t".repeat(n);

    macro_rules! pop { () => { stack.pop().ok_or_else(|| "stack underflow".to_string())? }; }
    macro_rules! bin {
        ($ty:expr, $op:expr) => {{
            let b = pop!(); let a = pop!();
            stack.push(Ex::new(format!("({} {} {})", a.code, $op, b.code), $ty));
        }};
    }

    let count = instructions.len();
    let mut group: Vec<(String, usize)> = Vec::new();
    let mut leaders: BTreeSet<usize> = BTreeSet::new();
    let mut entry_stacks: BTreeMap<usize, Vec<Ex>> = BTreeMap::new();
    let mut previous_terminated = true;
    if flat {
        for (i, ins) in instructions.iter().enumerate() {
            let is_branch = matches!(ins.opcode, 0x99..=0xa7 | 0xc6 | 0xc7);
            if is_branch {
                if let Some(delta) = i16_at(&ins.operands, 0) {
                    leaders.insert((ins.offset as i64 + i64::from(delta)) as usize);
                }
            }
            if is_branch || matches!(ins.opcode, 0xac..=0xb1) {
                if let Some(next) = instructions.get(i + 1) { leaders.insert(next.offset); }
            }
        }
        let guard_return = match return_java { "void" => "return;", "float" => "return 0.0F;", "double" => "return 0.0D;", _ => "return 0;" };
        out.push(format!("{}int pc = 0;", pad(indent)));
        out.push(format!("{}int guard = 0;", pad(indent)));
        out.push(format!("{}loop: while (true) {{", pad(indent)));
        out.push(format!("{}if (++guard > 20000) {{ {guard_return} }}", pad(indent + 1)));
        out.push(format!("{}switch (pc) {{", pad(indent + 1)));
        out.push(format!("{}case 0:", pad(indent + 1)));
        indent += 2;
    }
    for (index, instruction) in instructions.iter().enumerate() {
        let offset = instruction.offset;
        if flat && index > 0 && leaders.contains(&offset) {
            if !previous_terminated {
                let spilled = spill_stack(&mut stack, &mut temps, &mut temp_decls, &mut out, indent)?;
                entry_stacks.entry(offset).or_insert(spilled);
                out.push(format!("{}pc = {offset}; continue loop;", pad(indent)));
            }
            out.push(format!("{}case {offset}:", pad(indent - 1)));
            stack = entry_stacks.get(&offset).cloned().unwrap_or_default();
            previous_terminated = false;
        } else if flat { previous_terminated = false; }
        while let Some(Block::If { end, else_seen: _ }) = blocks.last() {
            if flat { break; }
            if *end == offset {
                blocks.pop();
                indent -= 1;
                out.push(format!("{}}}", pad(indent)));
            } else { break; }
        }
        let op = instruction.opcode;
        let next_offset = instructions.get(index + 1).map(|n| n.offset).unwrap_or(usize::MAX);
        let operands = &instruction.operands;
        match op {
            0x00 => {}
            0x01 => stack.push(Ex::new("null", Ty::R)),
            0x02..=0x08 => stack.push(Ex::new(format!("{}", op as i32 - 3), Ty::I)),
            0x0b..=0x0d => stack.push(Ex::new(format!("{}.0F", op - 0x0b), Ty::F)),
            0x0e | 0x0f => stack.push(Ex::new(format!("{}.0D", op - 0x0e), Ty::D)),
            0x10 => stack.push(Ex::new(format!("{}", operands.first().copied().unwrap_or(0) as i8), Ty::I)),
            0x11 => stack.push(Ex::new(format!("{}", i16_at(operands, 0).ok_or("sipush")?), Ty::I)),
            0x12..=0x14 => {
                let idx = if op == 0x12 { operands.first().copied().map(u16::from) } else { u16_at(operands, 0) }
                    .ok_or("ldc")?;
                match ctx.class.constant(idx) {
                    Some(ConstantValue::Float(v)) => stack.push(Ex::new(float_literal(v).ok_or("nan")?, Ty::F)),
                    Some(ConstantValue::Integer(v)) => stack.push(Ex::new(format!("{v}"), Ty::I)),
                    Some(ConstantValue::Double(v)) => stack.push(Ex::new(double_literal(v).ok_or("nan")?, Ty::D)),
                    Some(ConstantValue::String(_)) | Some(ConstantValue::Class(_)) => stack.push(Ex::new("null", Ty::R)),
                    _ => return Err("unsupported constant".into()),
                }
            }
            0x15 | 0x17 | 0x18 | 0x19 | 0x1a..=0x1d | 0x22..=0x25 | 0x26..=0x29 | 0x2a..=0x2d => {
                let slot = match op {
                    0x15 | 0x17 | 0x18 | 0x19 => *operands.first().ok_or("load")? as usize,
                    0x1a..=0x1d => (op - 0x1a) as usize,
                    0x22..=0x25 => (op - 0x22) as usize,
                    0x26..=0x29 => (op - 0x26) as usize,
                    _ => (op - 0x2a) as usize,
                };
                if slot == 0 {
                    stack.push(Ex::new("this", Ty::R));
                } else {
                    let value = locals.get(slot).cloned().flatten().ok_or("load of unset local")?;
                    stack.push(value);
                }
            }
            0x36 | 0x38 | 0x39 | 0x3a | 0x3b..=0x3e | 0x43..=0x46 | 0x47..=0x4a | 0x4b..=0x4e => {
                let slot = match op {
                    0x36 | 0x38 | 0x39 | 0x3a => *operands.first().ok_or("store")? as usize,
                    0x3b..=0x3e => (op - 0x3b) as usize,
                    0x43..=0x46 => (op - 0x43) as usize,
                    0x47..=0x4a => (op - 0x47) as usize,
                    _ => (op - 0x4b) as usize,
                };
                let value = pop!();
                if value.ty == Ty::R {
                    if slot < first_free { return Err("reference store to parameter slot".into()); }
                    // Reference locals only ever alias the entity or a part; keep the expression.
                    if slot < locals.len() { locals[slot] = Some(value); }
                } else {
                    let name = local_name(slot);
                    let jt = match value.ty { Ty::F => "float", Ty::D => "double", _ => "int" };
                    if slot >= first_free && declared.insert(slot, jt).is_some_and(|prev| prev != jt) { return Err("local retyped".into()); }
                    out.push(format!("{}{name} = {};", pad(indent), value.code));
                    if slot < locals.len() { locals[slot] = Some(Ex::new(name, value.ty)); }
                }
            }
            0x2e | 0x30 | 0x31 => {
                let index_ex = pop!(); let array = pop!();
                let ty = match op { 0x2e => Ty::I, 0x30 => Ty::F, _ => Ty::D };
                let default = match ty { Ty::I => "0", Ty::F => "0.0F", _ => "0.0D" };
                let code = if array.code.starts_with("this.lm_") { format!("{}[{}]", array.code, index_ex.code) } else { default.to_owned() };
                stack.push(Ex::new(code, ty));
            }
            0x4f | 0x51 | 0x52 => {
                let value = pop!(); let index_ex = pop!(); let array = pop!();
                if array.code.starts_with("this.lm_") {
                    out.push(format!("{}{}[{}] = {};", pad(indent), array.code, index_ex.code, value.code));
                }
            }
            0xbe => { let array = pop!(); let _ = array; stack.push(Ex::new("0", Ty::I)); }
            0x57 => { let _ = pop!(); }
            0x58 => { let top = pop!(); if matches!(top.ty, Ty::I | Ty::F | Ty::R) { let _ = pop!(); } }
            0x59 => { let top = stack.last().cloned().ok_or("dup")?; stack.push(top); }
            0x5a => {
                let value = pop!(); let below = pop!();
                temps += 1;
                let name = format!("t{temps}");
                let jt = match value.ty { Ty::F => "float", Ty::D => "double", Ty::I => "int", Ty::R => return Err("dup_x1 ref".into()) };
                temp_decls.push(format!("\t\t{jt} {name} = 0;"));
                out.push(format!("{}{name} = {};", pad(indent), value.code));
                let temp = Ex::new(name, value.ty);
                stack.push(temp.clone()); stack.push(below); stack.push(temp);
            }
            0x5f => { let n = stack.len(); if n < 2 { return Err("swap".into()); } stack.swap(n - 1, n - 2); }
            0x60 => bin!(Ty::I, "+"), 0x62 => bin!(Ty::F, "+"), 0x63 => bin!(Ty::D, "+"),
            0x64 => bin!(Ty::I, "-"), 0x66 => bin!(Ty::F, "-"), 0x67 => bin!(Ty::D, "-"),
            0x68 => bin!(Ty::I, "*"), 0x6a => bin!(Ty::F, "*"), 0x6b => bin!(Ty::D, "*"),
            0x6c => bin!(Ty::I, "/"), 0x6e => bin!(Ty::F, "/"), 0x6f => bin!(Ty::D, "/"),
            0x70 => bin!(Ty::I, "%"), 0x72 => bin!(Ty::F, "%"), 0x73 => bin!(Ty::D, "%"),
            0x78 => bin!(Ty::I, "<<"), 0x7a => bin!(Ty::I, ">>"), 0x7e => bin!(Ty::I, "&"),
            0x80 => bin!(Ty::I, "|"), 0x82 => bin!(Ty::I, "^"),
            0x74 | 0x76 | 0x77 => { let a = pop!(); stack.push(Ex::new(format!("(-{})", a.code), a.ty)); }
            0x84 => {
                let slot = *operands.first().ok_or("iinc")? as usize;
                let delta = *operands.get(1).ok_or("iinc")? as i8;
                let name = local_name(slot);
                if slot >= first_free { declared.insert(slot, "int"); }
                out.push(format!("{}{name} += {delta};", pad(indent)));
                if slot < locals.len() { locals[slot] = Some(Ex::new(name, Ty::I)); }
            }
            0x86 | 0x89 | 0x8c => { let a = pop!(); stack.push(Ex::new(format!("((float) {})", a.code), Ty::F)); }
            0x87 | 0x8a | 0x8d => { let a = pop!(); stack.push(Ex::new(format!("((double) {})", a.code), Ty::D)); }
            0x8b | 0x8e => { let a = pop!(); stack.push(Ex::new(format!("((int) {})", a.code), Ty::I)); }
            0x90 => { let a = pop!(); stack.push(Ex::new(format!("((float) {})", a.code), Ty::F)); }
            0x91 | 0x92 | 0x93 => { /* narrowing int casts: keep the value */ }
            0x95..=0x98 => {
                let b = pop!(); let a = pop!();
                stack.push(Ex { code: format!("{}\u{1}{}", a.code, b.code), ty: Ty::I, part: true });
            }
            0x99..=0xa6 | 0xc6 | 0xc7 => {
                let target = (offset as i64 + i64::from(i16_at(operands, 0).ok_or("branch")?)) as usize;
                if !flat && target <= offset { return Err("backward branch (loop)".into()); }
                let cond = match op {
                    0x99..=0x9e => {
                        let a = pop!();
                        let sym = ["==", "!=", "<", ">=", ">", "<="][(op - 0x99) as usize];
                        if a.part && a.code.contains('\u{1}') {
                            let (l, r) = a.code.split_once('\u{1}').unwrap();
                            format!("{l} {sym} {r}")
                        } else {
                            format!("{} {sym} 0", a.code)
                        }
                    }
                    0x9f..=0xa4 => {
                        let b = pop!(); let a = pop!();
                        let sym = ["==", "!=", "<", ">=", ">", "<="][(op - 0x9f) as usize];
                        format!("{} {sym} {}", a.code, b.code)
                    }
                    0xa5 | 0xa6 => {
                        let b = pop!(); let a = pop!();
                        let sym = if op == 0xa5 { "==" } else { "!=" };
                        format!("(Object) {} {sym} (Object) {}", a.code, b.code)
                    }
                    _ => {
                        let a = pop!();
                        let sym = if op == 0xc6 { "==" } else { "!=" };
                        format!("(Object) {} {sym} null", a.code)
                    }
                };
                if flat {
                    let spilled = spill_stack(&mut stack, &mut temps, &mut temp_decls, &mut out, indent)?;
                    entry_stacks.entry(target).or_insert_with(|| spilled.clone());
                    entry_stacks.entry(next_offset).or_insert(spilled);
                    out.push(format!("{}if ({cond}) {{ pc = {target}; continue loop; }}", pad(indent)));
                    continue;
                }
                if !stack.is_empty() { return Err("value left on stack across branch".into()); }
                group.push((cond, target));
                if continues_group(&instructions, index + 1) { continue; }
                // Resolve a chain of conditional jumps (&&, ||) into one `if`.
                let body_start = next_offset;
                let end = group.last().map(|(_, t)| *t).ok_or("empty group")?;
                if end == body_start { return Err("degenerate branch".into()); }
                let mut expr = "true".to_owned();
                for (jump_cond, jump_target) in group.iter().rev() {
                    expr = if *jump_target == body_start {
                        if expr == "true" { "true".to_owned() } else { format!("({jump_cond}) || ({expr})") }
                    } else if *jump_target == end {
                        if expr == "true" { format!("!({jump_cond})") } else { format!("!({jump_cond}) && ({expr})") }
                    } else {
                        return Err("unsupported branch chain".into());
                    };
                }
                group.clear();
                out.push(format!("{}if ({expr}) {{", pad(indent)));
                indent += 1;
                blocks.push(Block::If { end, else_seen: false });
            }
            0xa7 => {
                let target = (offset as i64 + i64::from(i16_at(operands, 0).ok_or("goto")?)) as usize;
                if flat {
                    let spilled = spill_stack(&mut stack, &mut temps, &mut temp_decls, &mut out, indent)?;
                    entry_stacks.entry(target).or_insert(spilled);
                    out.push(format!("{}pc = {target}; continue loop;", pad(indent)));
                    previous_terminated = true;
                    continue;
                }
                if target <= offset { return Err("backward goto (loop)".into()); }
                if target == next_offset { continue; }
                match blocks.last_mut() {
                    Some(Block::If { end, else_seen }) if *end == next_offset && !*else_seen => {
                        *end = target;
                        *else_seen = true;
                        out.push(format!("{}}} else {{", pad(indent - 1)));
                    }
                    _ => return Err("unstructured goto".into()),
                }
            }
            0xb2 => {
                let idx = u16_at(operands, 0).ok_or("getstatic")?;
                let (_, _, desc) = ctx.class.member_reference(idx).ok_or("getstatic ref")?;
                let ty = crate::bytecode::descriptor::parse_field_descriptor(&desc).map_err(|e| e.to_string())?;
                stack.push(default_for(&ty).ok_or("getstatic type")?);
            }
            0xb3 => { let _ = pop!(); }
            0xb4 => {
                let idx = u16_at(operands, 0).ok_or("getfield")?;
                let (owner, name, desc) = ctx.class.member_reference(idx).ok_or("getfield ref")?;
                let receiver = pop!();
                let field_type = crate::bytecode::descriptor::parse_field_descriptor(&desc).map_err(|e| e.to_string())?;
                if owner.ends_with("/RenderInfo") && receiver.code.starts_with("this.lm_info(") {
                    let ty = ty_of(&field_type).ok_or("renderinfo field type")?;
                    stack.push(Ex::new(format!("{}.{name}", receiver.code), ty));
                } else if owner == ctx.this_name && desc == PART_DESC {
                    match ctx.parts.get(&name) {
                        Some(identifier) => stack.push(Ex { code: format!("this.{identifier}"), ty: Ty::R, part: true }),
                        None => stack.push(Ex::new("null", Ty::R)),
                    }
                } else if receiver.part && desc != PART_DESC && part_field_target(&name).is_some() {
                    let (target, inverted) = part_field_target(&name).unwrap();
                    if target == "visible" {
                        let code = if inverted { format!("({}.visible ? 0 : 1)", receiver.code) } else { format!("({}.visible ? 1 : 0)", receiver.code) };
                        stack.push(Ex::new(code, Ty::I));
                    } else {
                        stack.push(Ex::new(format!("{}.{target}", receiver.code), Ty::F));
                    }
                } else if owner == ctx.this_name && ctx.primitives.contains_key(&name) {
                    let ty = if desc.starts_with('[') { Ty::R } else { ty_of(&field_type).ok_or("field type")? };
                    stack.push(Ex::new(format!("this.lm_{}", sanitize(&name)), ty));
                } else if receiver.code.starts_with('l') && receiver.ty == Ty::R {
                    match entity_field(&name, &receiver.code) {
                        Some(ex) => stack.push(ex),
                        None => stack.push(default_for(&field_type).ok_or("field default")?),
                    }
                } else {
                    stack.push(default_for(&field_type).ok_or("field default")?);
                }
            }
            0xb5 => {
                let idx = u16_at(operands, 0).ok_or("putfield")?;
                let (owner, name, desc) = ctx.class.member_reference(idx).ok_or("putfield ref")?;
                let value = pop!(); let receiver = pop!();
                if owner.ends_with("/RenderInfo") && receiver.code.starts_with("this.lm_info(") {
                    let jt = if desc == "I" { "int" } else { "float" };
                    let cast = if (jt == "int" && value.ty == Ty::I) || (jt == "float" && value.ty == Ty::F) { String::new() } else { format!("({jt}) ") };
                    out.push(format!("{}{}.{name} = {cast}{};", pad(indent), receiver.code, value.code));
                } else if receiver.part && part_field_target(&name).is_some() && desc != PART_DESC {
                    let (target, inverted) = part_field_target(&name).unwrap();
                    if target == "visible" {
                        let rhs = if inverted { format!("{} == 0", value.code) } else { format!("{} != 0", value.code) };
                        out.push(format!("{}{}.visible = {rhs};", pad(indent), receiver.code));
                    } else {
                        out.push(format!("{}{}.{target} = {};", pad(indent), receiver.code, value.code));
                    }
                } else if owner == ctx.this_name && ctx.primitives.contains_key(&name) && receiver.code == "this" {
                    let jt = ctx.primitives[&name];
                    let cast = match (jt, value.ty) {
                        ("float", Ty::F) | ("int", Ty::I) | ("double", Ty::D) | ("double", Ty::F) | ("float", Ty::I) | ("double", Ty::I) => String::new(),
                        (_, _) => format!("({jt}) "),
                    };
                    out.push(format!("{}this.lm_{} = {cast}{};", pad(indent), sanitize(&name), value.code));
                }
                // Writes to other objects (entities, parts' unsupported fields) are dropped.
            }
            0xb6 | 0xb7 | 0xb8 | 0xb9 => {
                let idx = u16_at(operands, 0).ok_or("invoke")?;
                let (owner, name, desc) = ctx.class.member_reference(idx).ok_or("invoke ref")?;
                let parsed = parse_method_descriptor(&desc).map_err(|e| e.to_string())?;
                let mut args = Vec::new();
                for _ in 0..parsed.parameters.len() { args.push(pop!()); }
                args.reverse();
                let receiver = if op == 0xb8 { None } else { Some(pop!()) };
                let returns = !matches!(parsed.return_type, JvmType::Void);
                let mut result: Option<Ex> = None;
                let mut handled = false;
                if owner == ctx.this_name && receiver.as_ref().is_some_and(|r| r.code == "this") {
                    let key = format!("{name}{desc}");
                    if ctx.available.contains(&key) {
                        let java = ctx.method_names.get(&key).ok_or("method name")?;
                        let rendered: Vec<String> = args.iter().zip(&parsed.parameters).map(|(arg, p)| {
                            if matches!(p, JvmType::Object(_)) && !arg.part && !arg.code.starts_with('l') { "null".to_owned() } else { arg.code.clone() }
                        }).collect();
                        let call = format!("this.{java}({})", rendered.join(", "));
                        if returns { result = Some(Ex::new(call, ty_of(&parsed.return_type).ok_or("ret")?)); }
                        else { out.push(format!("{}{call};", pad(indent))); }
                    }
                    handled = true;
                } else if receiver.as_ref().is_some_and(|r| r.code.starts_with('l') && r.ty == Ty::R) && entity_call(&name, &desc, receiver.as_ref().map(|r| r.code.as_str()).unwrap_or("")).is_some() {
                    result = entity_call(&name, &desc, receiver.as_ref().map(|r| r.code.as_str()).unwrap_or(""));
                    handled = true;
                } else if op == 0xb8 && (owner == "net/minecraft/util/math/MathHelper" || owner == "net/minecraft/util/MathHelper") {
                    if let Some((ex, _)) = math_helper(&name, &args) { result = Some(ex); handled = true; }
                } else if op == 0xb8 && owner == "java/lang/Math" {
                    if let Some(ex) = math_class(&name, &args, &parsed.return_type) { result = Some(ex); handled = true; }
                } else if owner == "net/minecraft/client/model/ModelRenderer" && matches!(name.as_str(), "func_78785_a" | "func_78791_b") && desc == "(F)V" {
                    if let Some(part) = receiver.as_ref().filter(|r| r.part) {
                        out.push(format!("{}this.lm_draw({});", pad(indent), part.code));
                    } else {
                        out.push(format!("{}this.lm_drawUnknown = true;", pad(indent)));
                    }
                    handled = true;
                } else if owner == "org/lwjgl/opengl/GL11" && op == 0xb8 && matches!(name.as_str(), "glRotatef" | "glTranslatef" | "glScalef" | "glPushMatrix" | "glPopMatrix" | "glTranslated" | "glRotated" | "glScaled") {
                    let call = match name.as_str() {
                        "glRotatef" | "glRotated" => "lm_rot", "glTranslatef" | "glTranslated" => "lm_tr", "glScalef" | "glScaled" => "lm_sc",
                        "glPushMatrix" => "lm_push", _ => "lm_pop",
                    };
                    let rendered: Vec<String> = args.iter().map(|arg| format!("(float) ({})", arg.code)).collect();
                    out.push(format!("{}this.{call}({});", pad(indent), rendered.join(", ")));
                    handled = true;
                } else if owner == "net/minecraft/client/renderer/GlStateManager" && op == 0xb8 && matches!(name.as_str(),
                    "func_179109_b" | "func_179114_b" | "func_179152_a" | "func_179094_E" | "func_179121_F" | "func_179131_c" | "func_179147_l" | "func_179084_k") {
                    let line = match name.as_str() {
                        "func_179109_b" => "lm_tr", "func_179114_b" => "lm_rot", "func_179152_a" => "lm_sc",
                        "func_179094_E" => "lm_push", "func_179121_F" => "lm_pop", "func_179131_c" => "lm_color",
                        "func_179147_l" => "lm_blendState(true", _ => "lm_blendState(false",
                    };
                    if line.starts_with("lm_blendState") {
                        out.push(format!("{}this.{line});", pad(indent)));
                    } else {
                        let rendered: Vec<String> = args.iter().map(|arg| format!("(float) ({})", arg.code)).collect();
                        out.push(format!("{}this.{line}({});", pad(indent), rendered.join(", ")));
                    }
                    handled = true;
                } else if owner == "net/minecraft/client/model/ModelRenderer" && name == "func_78793_a" {
                    if let (Some(part), 3) = (receiver.as_ref().filter(|r| r.part), args.len()) {
                        out.push(format!("{p}{r}.x = {x};\n{p}{r}.y = {y};\n{p}{r}.z = {z};",
                            p = pad(indent), r = part.code, x = args[0].code, y = args[1].code, z = args[2].code));
                    }
                    handled = true;
                }
                if !handled && std::env::var_os("MODPORT_MOTION_DEBUG").is_some() && !owner.starts_with("net/minecraft/client/model") && !owner.starts_with("java/") {
                    eprintln!("[motion-unhandled] {}: {owner}.{name}{desc}", ctx.this_name);
                }
                let _ = handled;
                if returns {
                    stack.push(result.unwrap_or_else(|| default_for(&parsed.return_type).unwrap_or(Ex::new("null", Ty::R))));
                }
            }
            0xc0 => {}
            0xc1 => { let _ = pop!(); stack.push(Ex::new("0", Ty::I)); }
            0xac | 0xae | 0xaf => {
                let value = pop!();
                out.push(format!("{}return {};", pad(indent), value.code));
                previous_terminated = true;
            }
            0xb1 => {
                if flat || index + 1 != count { out.push(format!("{}return;", pad(indent))); }
                previous_terminated = true;
            }
            other => return Err(format!("unsupported opcode 0x{other:02x}")),
        }
    }
    if !blocks.is_empty() { return Err("unclosed block".into()); }
    if flat {
        let fallback = match return_java { "void" => "return;".to_owned(), "float" => "return 0.0F;".to_owned(), "double" => "return 0.0D;".to_owned(), _ => "return 0;".to_owned() };
        out.push(format!("{}default: {fallback}", pad(indent - 1)));
        out.push(format!("{}}}", pad(indent - 1)));
        out.push(format!("{}}}", pad(indent - 2)));
    }

    let mut text = format!("\tprivate {return_java} {java_name}({}) {{\n", params.join(", "));
    for (slot, jt) in &declared {
        text.push_str(&format!("\t\t{jt} {} = 0;\n", local_name(*slot)));
    }
    for decl in &temp_decls { text.push_str(&format!("{decl}\n")); }
    for line in out { text.push_str(&line); text.push('\n'); }
    if return_java != "void" && !text.trim_end().ends_with(';') && !text.contains("return ") {
        return Err("missing return".into());
    }
    text.push_str("\t}\n");
    Ok(text)
}

/// Constant assignments to primitive fields in the original constructor
/// (`this.wingspeed = 1.0F;`), used as field initializers.

static MODEL_CTOR_ARGS: std::sync::Mutex<BTreeMap<String, String>> = std::sync::Mutex::new(BTreeMap::new());

/// Legacy renderers construct models as `new ModelX(0.22F)`, and the model keeps that float as its animation speed.
/// Scans the registration classes once so the translated motion can start from the real value.
pub fn scan_model_ctor_args(class_files: &BTreeMap<String, std::path::PathBuf>) {
    let mut map = MODEL_CTOR_ARGS.lock().unwrap();
    if !map.is_empty() { return; }
    for (name, path) in class_files {
        if !(name.contains("Proxy") || name.contains("Main") || name.contains("Client")) { continue; }
        let Ok(bytes) = std::fs::read(path) else { continue };
        let Ok(class) = ClassFile::parse(&bytes) else { continue };
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            let mut last_float: Option<String> = None;
            for instruction in &instructions {
                match instruction.opcode {
                    0x0b..=0x0d => last_float = Some(format!("{}.0F", instruction.opcode - 0x0b)),
                    0x12 | 0x13 => {
                        let idx = if instruction.opcode == 0x12 { instruction.operands.first().copied().map(u16::from) } else { u16_at(&instruction.operands, 0) };
                        last_float = idx.and_then(|i| match class.constant(i) { Some(ConstantValue::Float(v)) => float_literal(v), _ => None });
                    }
                    0xb7 => {
                        if let (Some(value), Some(idx)) = (last_float.take(), u16_at(&instruction.operands, 0)) {
                            if let Some((owner, member, desc)) = class.member_reference(idx) {
                                if member == "<init>" && desc == "(F)V" { map.entry(owner.rsplit('/').next().unwrap_or(&owner).to_owned()).or_insert(value); }
                            }
                        }
                    }
                    0x59 => {}
                    _ => last_float = None,
                }
            }
        }
    }
    if map.is_empty() { map.insert(String::new(), String::new()); }
}

fn constructor_defaults(
    class: &ClassFile,
    this_name: &str,
    primitives: &BTreeMap<String, &'static str>,
) -> BTreeMap<String, String> {
    let mut output = BTreeMap::new();
    let Some(init) = class.methods.iter().find(|m| m.name == "<init>" && m.code.is_some()) else { return output };
    let Ok(instructions) = decode_instructions(&init.code.as_ref().unwrap().code) else { return output };
    let ctor_arg = MODEL_CTOR_ARGS.lock().unwrap().get(this_name.rsplit('/').next().unwrap_or(this_name)).cloned();
    let mut receiver_loaded = false;
    let mut constant: Option<String> = None;
    for instruction in &instructions {
        let op = instruction.opcode;
        match op {
            0x2a => { receiver_loaded = true; constant = None; }
            // `this.field = f1` stores the constructor's float argument.
            0x22..=0x25 if receiver_loaded => constant = ctor_arg.clone(),
            0x02..=0x08 if receiver_loaded => constant = Some(format!("{}", op as i32 - 3)),
            0x0b..=0x0d if receiver_loaded => constant = Some(format!("{}.0F", op - 0x0b)),
            0x0e | 0x0f if receiver_loaded => constant = Some(format!("{}.0D", op - 0x0e)),
            0x10 if receiver_loaded => constant = Some(format!("{}", instruction.operands.first().copied().unwrap_or(0) as i8)),
            0x11 if receiver_loaded => constant = i16_at(&instruction.operands, 0).map(|v| v.to_string()),
            0x12..=0x14 if receiver_loaded => {
                let idx = if op == 0x12 { instruction.operands.first().copied().map(u16::from) } else { u16_at(&instruction.operands, 0) };
                constant = idx.and_then(|i| match class.constant(i) {
                    Some(ConstantValue::Float(v)) => float_literal(v),
                    Some(ConstantValue::Integer(v)) => Some(v.to_string()),
                    Some(ConstantValue::Double(v)) => double_literal(v),
                    _ => None,
                });
            }
            0xb5 => {
                if let (true, Some(value), Some(idx)) = (receiver_loaded, constant.take(), u16_at(&instruction.operands, 0)) {
                    if let Some((owner, name, _)) = class.member_reference(idx) {
                        if owner == this_name && primitives.contains_key(&name) { output.insert(name, value); }
                    }
                }
                receiver_loaded = false;
            }
            _ => { receiver_loaded = false; constant = None; }
        }
    }
    output
}

/// Materialize a non-empty operand stack into temps so it survives a basic-block boundary.
fn spill_stack(
    stack: &mut Vec<Ex>,
    temps: &mut usize,
    temp_decls: &mut Vec<String>,
    out: &mut Vec<String>,
    indent: usize,
) -> Result<Vec<Ex>, String> {
    let mut spilled = Vec::new();
    for value in stack.iter() {
        if value.ty == Ty::R { spilled.push(value.clone()); continue; }
        *temps += 1;
        let name = format!("t{temps}");
        let jt = match value.ty { Ty::F => "float", Ty::D => "double", _ => "int" };
        temp_decls.push(format!("\t\t{jt} {name} = 0;"));
        out.push(format!("{}{name} = {};", "\t".repeat(indent), value.code));
        spilled.push(Ex::new(name, value.ty));
    }
    *stack = spilled.clone();
    Ok(spilled)
}

/// Translate the model class. `part_identifier` maps a bytecode `ModelRenderer` field name to the
/// identifier the generated model class uses for that part.
pub fn translate_model_motion(
    class: &ClassFile,
    part_identifier: &dyn Fn(&str) -> Option<String>,
) -> Option<LegacyMotion> {
    let this_name = class.this_name()?.to_owned();
    let mut parts = BTreeMap::new();
    let mut primitives = BTreeMap::new();
    for field in &class.fields {
        if field.access_flags & 0x0008 != 0 { continue; }
        if field.descriptor == PART_DESC {
            if let Some(identifier) = part_identifier(&field.name) { parts.insert(field.name.clone(), identifier); }
        } else if let Ok(ty) = crate::bytecode::descriptor::parse_field_descriptor(&field.descriptor) {
            if let Some(jt) = java_type(&ty).filter(|t| *t != "Entity") { primitives.insert(field.name.clone(), jt); }
            else if let JvmType::Array(inner) = &ty {
                let array_type = match inner.as_ref() { JvmType::Float => Some("float[]"), JvmType::Int => Some("int[]"), JvmType::Double => Some("double[]"), _ => None };
                if let Some(array_type) = array_type { primitives.insert(field.name.clone(), array_type); }
            }
        }
    }
    if parts.is_empty() { return None; }

    let mut method_names = BTreeMap::new();
    let mut candidates: Vec<&MemberInfo> = Vec::new();
    for method in &class.methods {
        if method.name == "<init>" || method.name == "<clinit>" || method.code.is_none() { continue; }
        if method.access_flags & 0x0008 != 0 { continue; }
        let key = format!("{}{}", method.name, method.descriptor);
        method_names.insert(key, format!("lm_{}_{}", sanitize(&method.name), method_names.len()));
        candidates.push(method);
    }
    // setRotationAngles (func_78087_a) is the animation entry point. render
    // (func_78088_a) only submits model parts and must never run from setupAnim.
    let mut entry_key = candidates.iter().map(|m| format!("{}{}", m.name, m.descriptor))
        .find(|key| key.starts_with("func_78087_a(FFFFFFLnet/minecraft/entity/Entity;)V"))
        .or_else(|| candidates.iter().map(|m| format!("{}{}", m.name, m.descriptor))
            .find(|key| key.starts_with("func_78088_a(Lnet/minecraft/entity/Entity;FFFFFF)V")))?;

    let mut available: BTreeSet<String> = method_names.keys().cloned().collect();
    let mut translated: BTreeMap<String, String> = BTreeMap::new();
    let mut failures: BTreeMap<String, String> = BTreeMap::new();
    for _ in 0..4 {
        translated.clear();
        failures.clear();
        for method in &candidates {
            let key = format!("{}{}", method.name, method.descriptor);
            let ctx = Context {
                class, this_name: this_name.clone(), parts: &parts, primitives: &primitives,
                available: &available, method_names: &method_names,
            };
            match translate_method(&ctx, method, &method_names[&key]) {
                Ok(text) => { translated.insert(key, text); }
                Err(reason) => { failures.insert(key, reason); }
            }
        }
        let now: BTreeSet<String> = translated.keys().cloned().collect();
        if now == available { break; }
        available = now;
    }
    if std::env::var_os("MODPORT_MOTION_DEBUG").is_some() {
        for (key, reason) in &failures { eprintln!("[motion] {this_name}.{key}: {reason}"); }
    }
    // 1.7.10 models often leave setRotationAngles empty and animate inside render (which then
    // also submits the parts, a call the translator drops), so run render's rotation logic instead.
    {
        let writes = |text: &str| text.contains("Rot =") || text.contains(".x =") || text.contains(".y =") || text.contains(".z =");
        let render_key = candidates.iter().map(|m| format!("{}{}", m.name, m.descriptor))
            .find(|key| key.starts_with("func_78088_a(Lnet/minecraft/entity/Entity;FFFFFF)V"));
        if let Some(render_key) = render_key {
            let entry_trivial = translated.get(&entry_key).map_or(true, |t| !writes(t));
            if entry_trivial && translated.get(&render_key).is_some_and(|t| writes(t)) { entry_key = render_key; }
        }
    }
    if !translated.contains_key(&entry_key) { return None; }

    // Entry arguments follow the legacy parameter order.
    let entry = candidates.iter().find(|m| format!("{}{}", m.name, m.descriptor) == entry_key)?;
    let parsed = parse_method_descriptor(&entry.descriptor).ok()?;
    let mut floats = ["limbSwing", "limbSwingAmount", "ageInTicks", "netHeadYaw", "headPitch", "0.0625F"].into_iter();
    let args: Vec<String> = parsed.parameters.iter().map(|p| match p {
        JvmType::Float => floats.next().unwrap_or("0.0F").to_owned(),
        _ => "entity".to_owned(),
    }).collect();
    let draws = translated.values().any(|text| text.contains("this.lm_draw("));
    let entry_call = format!("{}\t\tthis.{}({});\n", if draws { "\t\tthis.lm_beginFrame();\n" } else { "" }, method_names[&entry_key], args.join(", "));

    let initial = constructor_defaults(class, &this_name, &primitives);
    let mut members = String::new();
    members.push_str("\t// --- Legacy model motion translated from the original model bytecode ---\n");
    for (name, jt) in &primitives {
        let value = initial.get(name).cloned().unwrap_or_else(|| "0".to_owned());
        if jt.ends_with("[]") {
            members.push_str(&format!("\tprivate {jt} lm_{} = new {}[512];\n", sanitize(name), jt.trim_end_matches("[]")));
        } else {
            members.push_str(&format!("\tprivate {jt} lm_{} = ({jt}) {value};\n", sanitize(name)));
        }
    }
    members.push_str("\tprivate static final class LmInfo { int ri1, ri2, ri3, ri4; float rf1, rf2, rf3, rf4; }\n");
    members.push_str("\tprivate final java.util.Map<Entity, LmInfo> lm_infos = new java.util.WeakHashMap<>();\n");
    members.push_str("\tprivate LmInfo lm_info(Entity entity) { return lm_infos.computeIfAbsent(entity, key -> new LmInfo()); }\n");
    members.push('\n');
    for text in translated.values() { members.push_str(text); members.push('\n'); }
    members.push_str(DRAW_SUPPORT);

    let mut warnings = Vec::new();
    for (key, reason) in &failures {
        warnings.push(format!("Legacy model method {key} was not translated: {reason}."));
    }
    Some(LegacyMotion {
        members, entry_call,
        methods_translated: translated.len(), methods_failed: failures.len(), warnings,
    })
}

#[allow(dead_code)]
fn _unused(_: &Instruction) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn compiled_lost_infinity_piglin_model_runs_rotation_logic_from_setup_anim() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/model/deviant/ModelDeviantPiglin.class",
        );
        let bytes = fs::read(fixture).expect("compiled Piglin model fixture");
        let class = ClassFile::parse(&bytes).unwrap();
        let motion = translate_model_motion(&class, &|name| Some(name.to_owned()))
            .expect("Piglin rotation method should translate");
        assert!(motion.entry_call.contains("lm_func_78087_a_"));
        assert!(!motion.entry_call.contains("lm_func_78088_a_"));
        assert!(motion.members.contains("Mth.cos("));
        assert!(motion.members.contains(".xRot ="));
    }
}
