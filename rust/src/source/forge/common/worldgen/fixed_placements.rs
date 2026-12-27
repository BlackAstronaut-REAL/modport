//! Recovers structures a legacy chunk generator places at fixed coordinates.
//!
//! Void dimensions such as Lost Infinity's Celestial Void and Grandmaster Outpost produce no
//! terrain and instead drop `WorldGenStructure` templates from `populate(chunkX, chunkZ)` when
//! the chunk matches a hard-coded location. A small concrete bytecode interpreter runs
//! `populate` for every chunk in a bounded window and records each template placement, so the
//! result does not depend on recognising any particular source pattern.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue, Instruction, MemberInfo};
use crate::discovery::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FixedPlacement {
    /// Template path relative to the structure folder, e.g. `grandarena/celestialarenap1`.
    pub template: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// 0 none, 1 clockwise 90, 2 clockwise 180, -1 counterclockwise 90.
    pub rotation: i32,
}

const SCAN_RADIUS: i32 = 128;
const MAX_PLACEMENTS: usize = 256;
const STEP_LIMIT: usize = 40_000;
const BUILD_STEP_LIMIT: usize = 40_000_000;
const DEPTH_LIMIT: usize = 24;

#[derive(Clone)]
enum V {
    I(i32),
    L(i64),
    F(f32),
    D(f64),
    Null,
    Unk,
    Obj(Rc<RefCell<Obj>>),
    Arr(Rc<RefCell<Vec<V>>>),
}

struct Obj {
    class: String,
    fields: HashMap<String, V>,
    text: Option<String>,
}

struct Abort;
type Res<T> = Result<T, Abort>;

impl V {
    fn int(&self) -> Res<i32> {
        match self {
            V::I(v) => Ok(*v),
            V::D(v) => Ok(v.floor() as i32),
            V::F(v) => Ok(v.floor() as i32),
            _ => Err(Abort),
        }
    }
    fn long(&self) -> Res<i64> {
        match self { V::L(v) => Ok(*v), V::I(v) => Ok(*v as i64), _ => Err(Abort) }
    }
    fn wide(&self) -> bool { matches!(self, V::L(_) | V::D(_)) }
}

struct Decoded {
    instructions: Vec<Instruction>,
    by_offset: HashMap<usize, usize>,
}

struct Machine<'a> {
    classes: HashMap<&'a str, &'a ClassFile>,
    cache: HashMap<String, Rc<Decoded>>,
    found: BTreeSet<FixedPlacement>,
    steps: usize,
    step_limit: usize,
    fail: String,
    last: (usize, u8),
    rec: Rec,
}

/// World writes made by a code-built structure, keyed by position relative to the build origin.
#[derive(Default)]
pub struct Recorded {
    /// (x, y, z) -> (block key, metadata). Keys are SRG `Blocks` fields or `os:<field>`.
    pub blocks: BTreeMap<(i32, i32, i32), (String, i32)>,
    /// (x, y, z, legacy mob name)
    pub spawners: Vec<(i32, i32, i32, String)>,
    /// Loot table id given to every chest the structure places (set after recording).
    pub loot: Option<String>,
    /// Chest position -> name of the builder field holding the loot list rolled into it (`level3ContentsList`).
    pub chest_lists: BTreeMap<(i32, i32, i32), String>,
}

#[derive(Default)]
struct Rec {
    out: Recorded,
    seed: u64,
    random: Option<V>,
    this_obj: Option<V>,
}

impl Rec {
    fn next(&mut self, bits: u32) -> i32 {
        self.seed = self.seed.wrapping_mul(0x5DEECE66D).wrapping_add(0xB) & ((1u64 << 48) - 1);
        (self.seed >> (48 - bits)) as i64 as i32
    }
    fn next_int(&mut self, bound: i32) -> i32 {
        if bound <= 0 { return 0; }
        if bound & -bound == bound { return ((bound as i64 * self.next(31) as i64) >> 31) as i32; }
        loop {
            let bits = self.next(31);
            let val = bits % bound;
            if bits.wrapping_sub(val).wrapping_add(bound - 1) >= 0 { return val; }
        }
    }
}

fn block_key(value: &V) -> Option<String> {
    let V::Obj(o) = value else { return None };
    let o = o.borrow();
    o.class.ends_with("/Block").then(|| o.text.clone()).flatten()
}

fn pos_of(value: &V) -> Option<(i32, i32, i32)> { pos_coords(value) }

fn operand_u16(i: &Instruction) -> Res<u16> {
    Ok(u16::from_be_bytes([*i.operands.first().ok_or(Abort)?, *i.operands.get(1).ok_or(Abort)?]))
}

fn argument_count(descriptor: &str) -> usize {
    let bytes = descriptor.as_bytes();
    let (mut count, mut i) = (0, 1);
    while i < bytes.len() && bytes[i] != b')' {
        while bytes[i] == b'[' { i += 1; }
        if bytes[i] == b'L' { while bytes[i] != b';' { i += 1; } }
        i += 1;
        count += 1;
    }
    count
}

fn returns_value(descriptor: &str) -> bool { !descriptor.ends_with(")V") }

fn new_obj(class: &str) -> V {
    V::Obj(Rc::new(RefCell::new(Obj { class: class.to_owned(), fields: HashMap::new(), text: None })))
}

fn block_pos(x: i32, y: i32, z: i32) -> V {
    let pos = new_obj("net/minecraft/util/math/BlockPos");
    if let V::Obj(o) = &pos {
        let mut o = o.borrow_mut();
        o.fields.insert("x".into(), V::I(x));
        o.fields.insert("y".into(), V::I(y));
        o.fields.insert("z".into(), V::I(z));
    }
    pos
}

fn pos_coords(value: &V) -> Option<(i32, i32, i32)> {
    let V::Obj(o) = value else { return None };
    let o = o.borrow();
    let get = |k: &str| match o.fields.get(k) { Some(V::I(v)) => Some(*v), _ => None };
    Some((get("x")?, get("y")?, get("z")?))
}

fn rotation_code(value: &V) -> i32 {
    let V::Obj(o) = value else { return 0 };
    match o.borrow().text.as_deref() {
        Some("CLOCKWISE_90") => 1,
        Some("CLOCKWISE_180") => 2,
        Some("COUNTERCLOCKWISE_90") => -1,
        _ => 0,
    }
}

impl<'a> Machine<'a> {
    fn decoded(&mut self, class: &ClassFile, method: &MemberInfo) -> Option<Rc<Decoded>> {
        let key = format!("{}.{}{}", class.this_name()?, method.name, method.descriptor);
        if let Some(found) = self.cache.get(&key) { return Some(found.clone()); }
        let code = method.code.as_ref()?;
        let instructions = decode_instructions(&code.code).ok()?;
        let by_offset = instructions.iter().enumerate().map(|(n, i)| (i.offset, n)).collect();
        let decoded = Rc::new(Decoded { instructions, by_offset });
        self.cache.insert(key, decoded.clone());
        Some(decoded)
    }

    fn find_method(&self, class: &str, name: &str, descriptor: &str) -> Option<(&'a ClassFile, &'a MemberInfo)> {
        let mut current = *self.classes.get(class)?;
        for _ in 0..16 {
            if let Some(method) = current.methods.iter().find(|m| m.name == name && m.descriptor == descriptor && m.code.is_some()) {
                return Some((current, method));
            }
            current = *self.classes.get(current.super_name()?)?;
        }
        None
    }

    fn record(&mut self, structure: &V, pos: &V, rotation: i32) {
        let V::Obj(s) = structure else { return };
        let Some(template) = s.borrow().text.clone() else { return };
        let Some((x, y, z)) = pos_coords(pos) else { return };
        self.found.insert(FixedPlacement { template, x, y, z, rotation });
    }

    fn put(&mut self, x: i32, y: i32, z: i32, block: &V, meta: i32) {
        if let Some(key) = block_key(block) { self.rec.out.blocks.insert((x, y, z), (key, meta)); }
    }

    /// Hooks that capture world writes and supply deterministic Random/Math for code-built structures.
    fn record_hooks(&mut self, simple: &str, name: &str, receiver: &Option<V>, args: &[V]) -> Option<Option<V>> {
        let int = |n: usize| args.get(n).and_then(|v| v.int().ok());
        let dbl = |n: usize| match args.get(n) { Some(V::D(v)) => Some(*v), Some(V::F(v)) => Some(*v as f64), Some(V::I(v)) => Some(*v as f64), _ => None };
        let ret = |v: V| Some(Some(v));
        match (simple, name) {
            ("World", "func_147465_d") => { self.put(int(0)?, int(1)?, int(2)?, args.get(3)?, int(4)?); ret(V::I(1)) }
            ("World", "func_147449_b") => { self.put(int(0)?, int(1)?, int(2)?, args.get(3)?, 0); ret(V::I(1)) }
            ("OreSpawnMain", "setBlockIDWithMetadataInChunk") => { self.put(int(1)?, int(2)?, int(3)?, args.get(4)?, int(5).unwrap_or(0)); ret(V::I(1)) }
            ("OreSpawnMain", "getBlockIDInChunk") => {
                let b = new_obj("net/minecraft/block/Block");
                let key = self.rec.out.blocks.get(&(int(1)?, int(2)?, int(3)?)).map(|e| e.0.clone()).unwrap_or_else(|| "field_150350_a".into());
                if let V::Obj(o) = &b { o.borrow_mut().text = Some(key); }
                ret(b)
            }
            ("OreSpawnMain", "setBlockFast") => { self.put(int(1)?, int(2)?, int(3)?, args.get(4)?, int(5).unwrap_or(0)); ret(V::I(1)) }
            ("World", "func_72921_c") => {
                if let Some(entry) = self.rec.out.blocks.get_mut(&(int(0)?, int(1)?, int(2)?)) { entry.1 = int(3)?; }
                ret(V::I(1))
            }
            ("Boolean", "valueOf") => ret(V::I(int(0)?)),
            ("Boolean", "booleanValue") => ret(V::I(receiver.as_ref()?.int().ok()?)),
            ("World", "func_147437_c") => {
                let air = self.rec.out.blocks.get(&(int(0)?, int(1)?, int(2)?)).map_or(true, |e| e.0 == "field_150350_a");
                ret(V::I(air as i32))
            }
            ("OreSpawnMain", "setBlockSuperFast") => { self.put(int(1)?, int(2)?, int(3)?, args.get(4)?, int(5).unwrap_or(0)); ret(V::I(1)) }
            ("World", "func_147439_a") => {
                let b = new_obj("net/minecraft/block/Block");
                let key = self.rec.out.blocks.get(&(int(0)?, int(1)?, int(2)?)).map(|e| e.0.clone()).unwrap_or_else(|| "field_150350_a".into());
                if let V::Obj(o) = &b { o.borrow_mut().text = Some(key); }
                ret(b)
            }
            ("World", "func_147438_o") => {
                let te = new_obj("TileEntity");
                if let V::Obj(o) = &te {
                    let mut o = o.borrow_mut();
                    for (k, n) in ["x", "y", "z"].iter().zip(0..3) { o.fields.insert((*k).into(), V::I(int(n)?)); }
                }
                ret(te)
            }
            ("WeightedRandomChestContent", "func_76293_a") => {
                if let (Some(V::Arr(list)), Some(V::Obj(te)), Some(V::Obj(this))) = (args.get(1), args.get(2), &self.rec.this_obj) {
                    let pos = { let t = te.borrow(); (t.fields.get("x").and_then(|v| v.int().ok()), t.fields.get("y").and_then(|v| v.int().ok()), t.fields.get("z").and_then(|v| v.int().ok())) };
                    if let (Some(x), Some(y), Some(z)) = pos {
                        let name = this.borrow().fields.iter().find(|(_, v)| matches!(v, V::Arr(a) if Rc::ptr_eq(a, list))).map(|(k, _)| k.clone());
                        if let Some(name) = name { self.rec.out.chest_lists.insert((x, y, z), name); }
                    }
                }
                Some(None)
            }
            ("TileEntityMobSpawner", "func_145881_a") => ret(receiver.clone()?),
            ("MobSpawnerBaseLogic", "func_98272_a") => {
                let (x, y, z) = pos_coords(receiver.as_ref()?)?;
                let V::Obj(t) = args.first()? else { return Some(None) };
                if let Some(text) = t.borrow().text.clone() { self.rec.out.spawners.push((x, y, z, text)); }
                Some(None)
            }
            // The maze's three guardians become one spawner at the first guardian's spot.
            ("BasiliskMaze", "spawnCreature") => {
                if let (Some(V::Obj(t)), Some(x), Some(y), Some(z)) = (args.get(1), dbl(2), dbl(3), dbl(4)) {
                    if let Some(text) = t.borrow().text.clone() {
                        if self.rec.out.spawners.is_empty() { self.rec.out.spawners.push((x.floor() as i32, y.floor() as i32, z.floor() as i32, text)); }
                    }
                }
                ret(V::Null)
            }
            ("Random", "nextInt") => ret(V::I(match int(0) { Some(b) => self.rec.next_int(b), None => self.rec.next(32) })),
            ("Random", "nextBoolean") => ret(V::I((self.rec.next(1) != 0) as i32)),
            ("Random", "nextFloat") => ret(V::F(self.rec.next(24) as f32 / (1 << 24) as f32)),
            ("Random", "nextDouble") => {
                let hi = (self.rec.next(26) as i64) << 27;
                ret(V::D((hi + self.rec.next(27) as i64) as f64 / (1u64 << 53) as f64))
            }
            ("Math", "random") => {
                let hi = (self.rec.next(26) as i64) << 27;
                ret(V::D((hi + self.rec.next(27) as i64) as f64 / (1u64 << 53) as f64))
            }
            ("Math", "sin") => ret(V::D(dbl(0)?.sin())),
            ("Math", "cos") => ret(V::D(dbl(0)?.cos())),
            ("Math", "toRadians") => ret(V::D(dbl(0)?.to_radians())),
            ("Math", "sqrt") => ret(V::D(dbl(0)?.sqrt())),
            ("Math", "floor") => ret(V::D(dbl(0)?.floor())),
            ("Math", "abs") => ret(match args.first()? { V::I(v) => V::I(v.wrapping_abs()), V::D(v) => V::D(v.abs()), V::F(v) => V::F(v.abs()), _ => return None }),
            ("Math", "max") | ("Math", "min") => ret(match (args.first()?, args.get(1)?) {
                (V::I(a), V::I(b)) => V::I(if name == "max" { *a.max(b) } else { *a.min(b) }),
                (V::D(a), V::D(b)) => V::D(if name == "max" { a.max(*b) } else { a.min(*b) }),
                _ => return None,
            }),
            _ => None,
        }
    }

    fn invoke(&mut self, owner: &str, name: &str, descriptor: &str, receiver: Option<V>, args: Vec<V>, depth: usize) -> Res<Option<V>> {
        let simple = owner.rsplit('/').next().unwrap_or(owner);
        match (simple, name) {
            ("WorldGenStructure", "<init>") => {
                if let (Some(V::Obj(o)), Some(V::Obj(text))) = (&receiver, args.first()) {
                    o.borrow_mut().text = text.borrow().text.clone();
                }
                return Ok(None);
            }
            ("WorldGenStructure", "func_180709_b") => {
                if let (Some(r), Some(pos)) = (&receiver, args.get(2)) { self.record(r, pos, 0); }
                return Ok(Some(V::I(1)));
            }
            ("WorldGenStructure", "generateWithRotation") => {
                if let (Some(r), Some(pos), Some(rot)) = (&receiver, args.get(2), args.get(3)) { self.record(r, pos, rotation_code(rot)); }
                return Ok(None);
            }
            ("WorldGenStructure", "generateStructure") => {
                if let (Some(r), Some(pos), Some(rot)) = (&receiver, args.get(1), args.get(2)) { self.record(r, pos, rotation_code(rot)); }
                return Ok(None);
            }
            ("Point", "<init>") if args.len() == 2 => {
                if let Some(V::Obj(o)) = &receiver {
                    let mut o = o.borrow_mut();
                    o.fields.insert("x".to_owned(), V::I(args[0].int()?));
                    o.fields.insert("y".to_owned(), V::I(args[1].int()?));
                }
                return Ok(None);
            }
            ("Vector", "<init>") => {
                if let Some(V::Obj(o)) = &receiver { o.borrow_mut().fields.insert("items".to_owned(), V::Arr(Rc::new(RefCell::new(Vec::new())))); }
                return Ok(None);
            }
            ("Vector", "addElement" | "removeElementAt" | "elementAt" | "size" | "isEmpty" | "indexOf") => {
                let items = match &receiver { Some(V::Obj(o)) => match o.borrow().fields.get("items") { Some(V::Arr(a)) => a.clone(), _ => return Err(Abort) }, _ => return Err(Abort) };
                let mut items = items.borrow_mut();
                let point = |v: &V| -> Option<(i32, i32)> {
                    let V::Obj(o) = v else { return None };
                    let o = o.borrow();
                    match (o.fields.get("x"), o.fields.get("y")) { (Some(V::I(x)), Some(V::I(y))) => Some((*x, *y)), _ => None }
                };
                return Ok(match name {
                    "addElement" => { items.push(args.first().cloned().ok_or(Abort)?); None }
                    "removeElementAt" => { let n = args.first().ok_or(Abort)?.int()?; if n < 0 || n as usize >= items.len() { return Err(Abort); } items.remove(n as usize); None }
                    "elementAt" => { let n = args.first().ok_or(Abort)?.int()?; Some(items.get(n as usize).cloned().ok_or(Abort)?) }
                    "size" => Some(V::I(items.len() as i32)),
                    "isEmpty" => Some(V::I(items.is_empty() as i32)),
                    _ => {
                        let want = point(args.first().ok_or(Abort)?).ok_or(Abort)?;
                        Some(V::I(items.iter().position(|v| point(v) == Some(want)).map_or(-1, |i| i as i32)))
                    }
                });
            }
            ("BlockPos", "<init>") if args.len() == 3 => {
                if let Some(V::Obj(o)) = &receiver {
                    let mut o = o.borrow_mut();
                    for (key, value) in ["x", "y", "z"].iter().zip(&args) {
                        if let Ok(v) = value.int() { o.fields.insert((*key).to_owned(), V::I(v)); }
                    }
                }
                return Ok(None);
            }
            ("BlockPos", "func_177982_a") if args.len() == 3 => {
                let Some((x, y, z)) = receiver.as_ref().and_then(pos_coords) else { return Ok(Some(V::Unk)) };
                return Ok(Some(block_pos(x + args[0].int()?, y + args[1].int()?, z + args[2].int()?)));
            }
            ("BlockPos", "func_177958_n" | "func_177956_o" | "func_177952_p") => {
                let key = match name { "func_177958_n" => "x", "func_177956_o" => "y", _ => "z" };
                return Ok(Some(match receiver.as_ref().and_then(pos_coords) {
                    Some((x, y, z)) => V::I(match key { "x" => x, "y" => y, _ => z }),
                    None => V::Unk,
                }));
            }
            _ => {}
        }
        if let Some(result) = self.record_hooks(simple, name, &receiver, &args) { return Ok(result); }
        let runtime = match &receiver {
            Some(V::Obj(o)) if self.classes.contains_key(o.borrow().class.as_str()) => o.borrow().class.clone(),
            _ => owner.to_owned(),
        };
        if depth < DEPTH_LIMIT {
            // Java 8 interface default methods are inherited by the concrete
            // generator even when the constant-pool owner is the interface.
            let resolved = self.find_method(&runtime, name, descriptor)
                .or_else(|| (runtime != owner).then(|| self.find_method(owner, name, descriptor)).flatten());
            if let Some((class, method)) = resolved {
                let mut all = Vec::with_capacity(args.len() + 1);
                if let Some(r) = receiver { all.push(r); }
                all.extend(args);
                return self.call(class, method, all, depth + 1);
            }
        }
        Ok(if returns_value(descriptor) && name != "<init>" { Some(V::Unk) } else { None })
    }

    fn call_with_limit(&mut self, class: &'a ClassFile, method: &'a MemberInfo, args: Vec<V>) -> Option<()> {
        self.step_limit = BUILD_STEP_LIMIT;
        self.call(class, method, args, 0).ok().map(|_| ())
    }

    fn call(&mut self, class: &'a ClassFile, method: &'a MemberInfo, args: Vec<V>, depth: usize) -> Res<Option<V>> {
        let result = self.call_inner(class, method, args, depth);
        if result.is_err() && self.fail.is_empty() { self.fail = format!("{}.{} @{} op=0x{:02x}", class.this_name().unwrap_or("?"), method.name, self.last.0, self.last.1); }
        result
    }

    fn call_inner(&mut self, class: &'a ClassFile, method: &'a MemberInfo, args: Vec<V>, depth: usize) -> Res<Option<V>> {
        let decoded = self.decoded(class, method).ok_or(Abort)?;
        let code = method.code.as_ref().ok_or(Abort)?;
        let mut locals = vec![V::Unk; code.max_locals as usize + 2];
        let mut slot = 0;
        for arg in args {
            let wide = arg.wide();
            if slot < locals.len() { locals[slot] = arg; }
            slot += if wide { 2 } else { 1 };
        }
        let mut stack: Vec<V> = Vec::new();
        let mut pc = 0usize;
        macro_rules! pop { () => { stack.pop().ok_or(Abort)? }; }
        macro_rules! jump { ($i:expr) => {{
            let delta = operand_u16($i)? as i16 as i64;
            let target = ($i.offset as i64 + delta) as usize;
            pc = *decoded.by_offset.get(&target).ok_or(Abort)?;
            continue;
        }}; }
        while pc < decoded.instructions.len() {
            self.steps += 1;
            if self.steps > self.step_limit { return Err(Abort); }
            let i = &decoded.instructions[pc];
            pc += 1;
            self.last = (i.offset, i.opcode);
            let op = i.opcode;
            match op {
                0x00 => {}
                0x01 => stack.push(V::Null),
                0x02..=0x08 => stack.push(V::I(op as i32 - 3)),
                0x09 | 0x0a => stack.push(V::L((op - 0x09) as i64)),
                0x0b..=0x0d => stack.push(V::F((op - 0x0b) as f32)),
                0x0e | 0x0f => stack.push(V::D((op - 0x0e) as f64)),
                0x10 => stack.push(V::I(*i.operands.first().ok_or(Abort)? as i8 as i32)),
                0x11 => stack.push(V::I(operand_u16(i)? as i16 as i32)),
                0x12 | 0x13 | 0x14 => {
                    let index = if op == 0x12 { *i.operands.first().ok_or(Abort)? as u16 } else { operand_u16(i)? };
                    stack.push(match class.constant(index).ok_or(Abort)? {
                        ConstantValue::Integer(v) => V::I(v),
                        ConstantValue::Float(v) => V::F(v),
                        ConstantValue::Long(v) => V::L(v),
                        ConstantValue::Double(v) => V::D(v),
                        ConstantValue::String(text) => {
                            let s = new_obj("java/lang/String");
                            if let V::Obj(o) = &s { o.borrow_mut().text = Some(text); }
                            s
                        }
                        ConstantValue::Class(_) => V::Unk,
                    });
                }
                0x15..=0x19 => stack.push(locals.get(*i.operands.first().ok_or(Abort)? as usize).cloned().ok_or(Abort)?),
                0x1a..=0x2d => stack.push(locals.get(((op - 0x1a) % 4) as usize).cloned().ok_or(Abort)?),
                0x2e..=0x35 => {
                    let idx = pop!().int()?;
                    let arr = pop!();
                    stack.push(match &arr {
                        V::Arr(a) => a.borrow().get(idx as usize).cloned().ok_or(Abort)?,
                        _ => V::Unk,
                    });
                }
                0x36..=0x3a => { let v = pop!(); let n = *i.operands.first().ok_or(Abort)? as usize; if n < locals.len() { locals[n] = v; } }
                0x3b..=0x4e => { let v = pop!(); let n = ((op - 0x3b) % 4) as usize; if n < locals.len() { locals[n] = v; } }
                0x4f..=0x56 => {
                    let v = pop!();
                    let idx = pop!().int()?;
                    if let V::Arr(a) = pop!() {
                        let mut a = a.borrow_mut();
                        if (idx as usize) < a.len() { a[idx as usize] = v; } else { return Err(Abort); }
                    }
                }
                0x57 => { pop!(); }
                0x58 => { let v = pop!(); if !v.wide() { pop!(); } }
                0x59 => { let v = stack.last().cloned().ok_or(Abort)?; stack.push(v); }
                0x5a => { let a = pop!(); let b = pop!(); stack.push(a.clone()); stack.push(b); stack.push(a); }
                0x5b => { let a = pop!(); let b = pop!(); if b.wide() { stack.push(a.clone()); stack.push(b); stack.push(a); } else { let c = pop!(); stack.push(a.clone()); stack.push(c); stack.push(b); stack.push(a); } }
                0x5c => {
                    let a = pop!();
                    if a.wide() { stack.push(a.clone()); stack.push(a); }
                    else { let b = pop!(); stack.push(b.clone()); stack.push(a.clone()); stack.push(b); stack.push(a); }
                }
                0x5f => { let a = pop!(); let b = pop!(); stack.push(a); stack.push(b); }
                0x60..=0x6f | 0x70..=0x73 | 0x78..=0x83 => {
                    let b = pop!();
                    let a = pop!();
                    stack.push(arith(op, &a, &b));
                }
                0x74 => { let a = pop!(); stack.push(a.int().map(|v| V::I(v.wrapping_neg())).unwrap_or(V::Unk)); }
                0x75 => { let a = pop!(); stack.push(a.long().map(|v| V::L(v.wrapping_neg())).unwrap_or(V::Unk)); }
                0x76 | 0x77 => { let a = pop!(); stack.push(match a { V::F(v) => V::F(-v), V::D(v) => V::D(-v), _ => V::Unk }); }
                0xc4 => {
                    // wide: the next opcode with a 16-bit local index (and a 16-bit increment for iinc).
                    let inner = *i.operands.first().ok_or(Abort)?;
                    let n = u16::from_be_bytes([*i.operands.get(1).ok_or(Abort)?, *i.operands.get(2).ok_or(Abort)?]) as usize;
                    match inner {
                        0x15..=0x19 => stack.push(locals.get(n).cloned().ok_or(Abort)?),
                        0x36..=0x3a => { let v = pop!(); if n < locals.len() { locals[n] = v; } }
                        0x84 => {
                            let delta = i16::from_be_bytes([*i.operands.get(3).ok_or(Abort)?, *i.operands.get(4).ok_or(Abort)?]) as i32;
                            if let Some(V::I(v)) = locals.get(n).cloned() { locals[n] = V::I(v.wrapping_add(delta)); } else if n < locals.len() { locals[n] = V::Unk; }
                        }
                        _ => return Err(Abort),
                    }
                }
                0x84 => {
                    let n = *i.operands.first().ok_or(Abort)? as usize;
                    let delta = *i.operands.get(1).ok_or(Abort)? as i8 as i32;
                    if let Some(V::I(v)) = locals.get(n).cloned() { locals[n] = V::I(v.wrapping_add(delta)); } else if n < locals.len() { locals[n] = V::Unk; }
                }
                0x85..=0x93 => { let a = pop!(); stack.push(convert(op, &a)); }
                0x94 => { let b = pop!(); let a = pop!(); stack.push(match (a.long(), b.long()) { (Ok(x), Ok(y)) => V::I((x > y) as i32 - (x < y) as i32), _ => V::Unk }); }
                0x95..=0x98 => {
                    let b = pop!();
                    let a = pop!();
                    let f = |v: &V| match v { V::F(x) => Some(*x as f64), V::D(x) => Some(*x), _ => None };
                    stack.push(match (f(&a), f(&b)) {
                        (Some(x), Some(y)) => V::I(if x.is_nan() || y.is_nan() { if op == 0x95 || op == 0x97 { -1 } else { 1 } } else { (x > y) as i32 - (x < y) as i32 }),
                        _ => V::Unk,
                    });
                }
                0x99..=0x9e => {
                    let v = pop!().int()?;
                    let take = match op { 0x99 => v == 0, 0x9a => v != 0, 0x9b => v < 0, 0x9c => v >= 0, 0x9d => v > 0, _ => v <= 0 };
                    if take { jump!(i); }
                }
                0x9f..=0xa4 => {
                    let b = pop!().int()?;
                    let a = pop!().int()?;
                    let take = match op { 0x9f => a == b, 0xa0 => a != b, 0xa1 => a < b, 0xa2 => a >= b, 0xa3 => a > b, _ => a <= b };
                    if take { jump!(i); }
                }
                0xa5 | 0xa6 => {
                    let b = pop!();
                    let a = pop!();
                    let same = match (&a, &b) {
                        (V::Obj(x), V::Obj(y)) => {
                            // Block objects are made per read, so blocks compare by the field they stand for.
                            let (tx, ty) = (x.borrow().text.clone(), y.borrow().text.clone());
                            match (tx, ty) { (Some(tx), Some(ty)) => tx == ty, _ => Rc::ptr_eq(x, y) }
                        }
                        (V::Null, V::Null) => true,
                        (V::Null, V::Obj(_)) | (V::Obj(_), V::Null) => false,
                        _ => return Err(Abort),
                    };
                    if same == (op == 0xa5) { jump!(i); }
                }
                0xa7 => jump!(i),
                0xac..=0xb0 => return Ok(Some(pop!())),
                0xb1 => return Ok(None),
                0xb2 => {
                    let (owner, field, sdesc) = class.member_reference(operand_u16(i)?).ok_or(Abort)?;
                    let block_type = sdesc.starts_with("Lnet/minecraft/block/")
                        || sdesc.rsplit('/').next().is_some_and(|n| n.starts_with("Block"));
                    stack.push(if block_type {
                        let b = new_obj("net/minecraft/block/Block");
                        if let V::Obj(o) = &b {
                            o.borrow_mut().text = Some(if owner.ends_with("/Blocks") { field } else { format!("os:{field}") });
                        }
                        b
                    } else if owner.ends_with("/Rotation") {
                        let r = new_obj("net/minecraft/util/Rotation");
                        if let V::Obj(o) = &r { o.borrow_mut().text = Some(field); }
                        r
                    } else if owner.ends_with("/BlockPos") && field == "field_177992_a" {
                        block_pos(0, 0, 0)
                    } else if matches!(sdesc.as_str(), "I" | "Z" | "B" | "S" | "C") {
                        // Config switches such as OreSpawnMain.LessLag read as their default (0).
                        V::I(0)
                    } else { V::Unk });
                }
                0xb3 => { pop!(); }
                0xb4 => {
                    let (_, field, descriptor) = class.member_reference(operand_u16(i)?).ok_or(Abort)?;
                    let receiver = pop!();
                    let value = match &receiver {
                        _ if field == "field_72995_K" => V::I(0),
                        _ if field == "field_73012_v" || descriptor == "Ljava/util/Random;" => {
                            if self.rec.random.is_none() { self.rec.random = Some(new_obj("java/util/Random")); }
                            self.rec.random.clone().unwrap_or(V::Unk)
                        }
                        V::Obj(o) => {
                            let o = o.borrow();
                            match o.fields.get(&field) {
                                Some(v) => v.clone(),
                                None if self.classes.contains_key(o.class.as_str()) => match descriptor.as_bytes().first() {
                                    Some(b'I' | b'Z' | b'B' | b'S' | b'C') => V::I(0),
                                    Some(b'J') => V::L(0),
                                    _ => V::Unk,
                                },
                                None => V::Unk,
                            }
                        }
                        _ => V::Unk,
                    };
                    stack.push(value);
                }
                0xb5 => {
                    let (_, field, _) = class.member_reference(operand_u16(i)?).ok_or(Abort)?;
                    let value = pop!();
                    if let V::Obj(o) = pop!() { o.borrow_mut().fields.insert(field, value); }
                }
                0xb6..=0xb9 => {
                    let (owner, name, descriptor) = class.member_reference(operand_u16(i)?).ok_or(Abort)?;
                    let mut args = Vec::new();
                    for _ in 0..argument_count(&descriptor) { args.push(pop!()); }
                    args.reverse();
                    let receiver = if op == 0xb8 { None } else { Some(pop!()) };
                    if let Some(result) = self.invoke(&owner, &name, &descriptor, receiver, args, depth)? { stack.push(result); }
                }
                0xbb => {
                    let name = class.class_name(operand_u16(i)?).ok_or(Abort)?.to_owned();
                    stack.push(new_obj(&name));
                }
                0xbc | 0xbd => {
                    let n = pop!().int()?;
                    if !(0..=65536).contains(&n) { return Err(Abort); }
                    let fill = if op == 0xbd { V::Null } else {
                        match *i.operands.first().ok_or(Abort)? { 6 => V::F(0.0), 7 => V::D(0.0), 11 => V::L(0), _ => V::I(0) }
                    };
                    stack.push(V::Arr(Rc::new(RefCell::new(vec![fill; n as usize]))));
                }
                0xc5 => {
                    let descriptor = class.class_name(operand_u16(i)?).ok_or(Abort)?.to_owned();
                    let dims = *i.operands.get(2).ok_or(Abort)? as usize;
                    let mut sizes = Vec::new();
                    for _ in 0..dims { sizes.push(pop!().int()?); }
                    sizes.reverse();
                    if sizes.iter().any(|n| !(0..=4096).contains(n)) || sizes.iter().map(|n| *n as usize).product::<usize>() > 1 << 20 { return Err(Abort); }
                    let leaf = match descriptor.trim_start_matches('[').chars().next() { Some('F') => V::F(0.0), Some('D') => V::D(0.0), Some('J') => V::L(0), Some('L') => V::Null, _ => V::I(0) };
                    fn build(sizes: &[i32], leaf: &V) -> V {
                        let items: Vec<V> = if sizes.len() == 1 { vec![leaf.clone(); sizes[0] as usize] } else { (0..sizes[0]).map(|_| build(&sizes[1..], leaf)).collect() };
                        V::Arr(Rc::new(RefCell::new(items)))
                    }
                    stack.push(build(&sizes, &leaf));
                }
                0xbe => { let a = pop!(); stack.push(match a { V::Arr(a) => V::I(a.borrow().len() as i32), _ => V::Unk }); }
                0xc0 => {}
                0xc1 => {
                    let v = pop!();
                    let target = class.class_name(operand_u16(i)?).ok_or(Abort)?.to_owned();
                    stack.push(match v {
                        V::Null => V::I(0),
                        V::Obj(o) => {
                            let mut current = o.borrow().class.clone();
                            let mut hit = current == "TileEntity";
                            for _ in 0..8 {
                                if hit || current == target { hit = true; break; }
                                match self.classes.get(current.as_str()).and_then(|c| c.super_name()) {
                                    Some(n) => current = n.to_owned(),
                                    None => break,
                                }
                            }
                            V::I(hit as i32)
                        }
                        _ => V::Unk,
                    });
                }
                0xaa | 0xab => {
                    let key = pop!().int()?;
                    let mut p = i.offset + 1;
                    while p % 4 != 0 { p += 1; }
                    let ops = &i.operands;
                    let base = p - (i.offset + 1);
                    let word = |at: usize| -> Res<i32> {
                        Ok(i32::from_be_bytes(ops.get(base + at..base + at + 4).ok_or(Abort)?.try_into().map_err(|_| Abort)?))
                    };
                    let default = word(0)?;
                    let mut delta = default;
                    if op == 0xaa {
                        let (low, high) = (word(4)?, word(8)?);
                        if key >= low && key <= high { delta = word(12 + 4 * (key - low) as usize)?; }
                    } else {
                        for n in 0..word(4)?.max(0) as usize {
                            if word(8 + 8 * n)? == key { delta = word(12 + 8 * n)?; break; }
                        }
                    }
                    let target = (i.offset as i64 + delta as i64) as usize;
                    pc = *decoded.by_offset.get(&target).ok_or(Abort)?;
                    continue;
                }
                0xc6 | 0xc7 => {
                    let v = pop!();
                    let null = match v { V::Null => true, V::Obj(_) | V::Arr(_) | V::Unk => false, _ => return Err(Abort) };
                    if null == (op == 0xc6) { jump!(i); }
                }
                _ => { if self.fail.is_empty() { self.fail = format!("op 0x{op:02x} in {}.{}", class.this_name().unwrap_or("?"), method.name); } return Err(Abort) },
            }
        }
        Err(Abort)
    }
}

fn arith(op: u8, a: &V, b: &V) -> V {
    let r: Option<V> = (|| Some(match op {
        0x60 => V::I(a.int().ok()?.wrapping_add(b.int().ok()?)),
        0x61 => V::L(a.long().ok()?.wrapping_add(b.long().ok()?)),
        0x64 => V::I(a.int().ok()?.wrapping_sub(b.int().ok()?)),
        0x65 => V::L(a.long().ok()?.wrapping_sub(b.long().ok()?)),
        0x68 => V::I(a.int().ok()?.wrapping_mul(b.int().ok()?)),
        0x69 => V::L(a.long().ok()?.wrapping_mul(b.long().ok()?)),
        0x6c => { let d = b.int().ok()?; if d == 0 { return None; } V::I(a.int().ok()?.wrapping_div(d)) }
        0x6d => { let d = b.long().ok()?; if d == 0 { return None; } V::L(a.long().ok()?.wrapping_div(d)) }
        0x70 => { let d = b.int().ok()?; if d == 0 { return None; } V::I(a.int().ok()?.wrapping_rem(d)) }
        0x71 => { let d = b.long().ok()?; if d == 0 { return None; } V::L(a.long().ok()?.wrapping_rem(d)) }
        0x78 => V::I(a.int().ok()?.wrapping_shl(b.int().ok()? as u32 & 31)),
        0x79 => V::L(a.long().ok()?.wrapping_shl(b.int().ok()? as u32 & 63)),
        0x7a => V::I(a.int().ok()?.wrapping_shr(b.int().ok()? as u32 & 31)),
        0x7b => V::L(a.long().ok()?.wrapping_shr(b.int().ok()? as u32 & 63)),
        0x7c => V::I(((a.int().ok()? as u32) >> (b.int().ok()? as u32 & 31)) as i32),
        0x7d => V::L(((a.long().ok()? as u64) >> (b.int().ok()? as u32 & 63)) as i64),
        0x7e => V::I(a.int().ok()? & b.int().ok()?),
        0x7f => V::L(a.long().ok()? & b.long().ok()?),
        0x80 => V::I(a.int().ok()? | b.int().ok()?),
        0x81 => V::L(a.long().ok()? | b.long().ok()?),
        0x82 => V::I(a.int().ok()? ^ b.int().ok()?),
        0x83 => V::L(a.long().ok()? ^ b.long().ok()?),
        // Float and double arithmetic only feeds coordinates through explicit conversions.
        0x62 | 0x66 | 0x6a | 0x6e | 0x72 => match (a, b) {
            (V::F(x), V::F(y)) => V::F(match op { 0x62 => x + y, 0x66 => x - y, 0x6a => x * y, 0x6e => x / y, _ => x % y }),
            _ => return None,
        },
        0x63 | 0x67 | 0x6b | 0x6f | 0x73 => match (a, b) {
            (V::D(x), V::D(y)) => V::D(match op { 0x63 => x + y, 0x67 => x - y, 0x6b => x * y, 0x6f => x / y, _ => x % y }),
            _ => return None,
        },
        _ => return None,
    }))();
    r.unwrap_or(V::Unk)
}

fn convert(op: u8, a: &V) -> V {
    let as_f64 = |v: &V| match v { V::I(x) => Some(*x as f64), V::L(x) => Some(*x as f64), V::F(x) => Some(*x as f64), V::D(x) => Some(*x), _ => None };
    match (op, a) {
        (0x85, V::I(v)) => V::L(*v as i64),
        (0x86, V::I(v)) => V::F(*v as f32),
        (0x87, V::I(v)) => V::D(*v as f64),
        (0x88, V::L(v)) => V::I(*v as i32),
        (0x89, V::L(v)) => V::F(*v as f32),
        (0x8a, V::L(v)) => V::D(*v as f64),
        (0x8b | 0x8e, v) => as_f64(v).map(|x| V::I(x as i32)).unwrap_or(V::Unk),
        (0x8c | 0x8f, v) => as_f64(v).map(|x| V::L(x as i64)).unwrap_or(V::Unk),
        (0x8d, V::F(v)) => V::D(*v as f64),
        (0x90, V::D(v)) => V::F(*v as f32),
        (0x91, V::I(v)) => V::I(*v as i8 as i32),
        (0x92, V::I(v)) => V::I(*v as u16 as i32),
        (0x93, V::I(v)) => V::I(*v as i16 as i32),
        _ => V::Unk,
    }
}

/// Runs the generator's `populate(II)V` over a window of chunks and returns every structure
/// template it places at a coordinate that does not depend on an unknown (world/random) value.
pub fn recover_fixed_placements(index: &CompiledRegistryIndex, generator_class: &str) -> Vec<FixedPlacement> {
    let classes: HashMap<&str, &ClassFile> = index.parsed_classes.values()
        .filter_map(|c| c.this_name().map(|n| (n, &**c))).collect();
    let Some(generator) = classes.values().copied().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(generator_class))) else {
        return Vec::new();
    };
    let Some(populate) = generator.methods.iter().find(|m| (m.name == "func_185931_b" || m.name == "populate") && m.descriptor == "(II)V" && m.code.is_some()) else {
        return Vec::new();
    };
    let generator_name = generator.this_name().unwrap_or_default().to_owned();
    let mut machine = Machine { classes, cache: HashMap::new(), found: BTreeSet::new(), steps: 0, step_limit: STEP_LIMIT, fail: String::new(), last: (0, 0), rec: Rec::default() };
    for chunk_x in -SCAN_RADIUS..=SCAN_RADIUS {
        for chunk_z in -SCAN_RADIUS..=SCAN_RADIUS {
            machine.steps = 0;
            let receiver = new_obj(&generator_name);
            let _ = machine.call(generator, populate, vec![receiver, V::I(chunk_x), V::I(chunk_z)], 0);
            if machine.found.len() > MAX_PLACEMENTS {
                // Placements follow every chunk rather than fixed locations; a grid cannot model that.
                return Vec::new();
            }
        }
    }
    machine.found.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;


    fn lis_fixture_index() -> CompiledRegistryIndex {
        let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lis_fixed_worldgen");
        crate::discovery::compiled_registry::scan_compiled_registrations(&[fixture]).unwrap()
    }

    #[test]
    fn recovers_all_celestial_void_template_regions_from_original_bytecode() {
        let index = lis_fixture_index();
        let placements = recover_fixed_placements(&index, "ChunkGeneratorCelestialVoid");
        assert_eq!(placements.len(), 65, "all four original Celestial Void maps must be present, got {placements:?}");
        assert!(placements.iter().any(|p| p.template.starts_with("grandarena/")));
        assert!(placements.iter().any(|p| p.template.starts_with("trials/")));
        assert!(placements.iter().any(|p| p.template.starts_with("deviation/")));
        assert!(placements.iter().any(|p| p.template.starts_with("celestialmaze/")));
    }

    #[test]
    fn resolves_outpost_chunk_pairing_and_contest_coordinate_helpers() {
        let index = lis_fixture_index();
        let placements = recover_fixed_placements(&index, "ChunkGeneratorGrandmasterOutpost");
        assert!(
            placements.iter().any(|p| p.template == "contest/contest_welcome_p1"),
            "the grand hall at chunk 0,0 should be discovered from ContestCoordinates: {placements:?}"
        );
        assert!(
            placements.iter().any(|p| p.template == "contest/contest_welcome_p2"),
            "both grand hall halves should be recovered"
        );
        assert!(
            placements.len() >= 50,
            "static Outpost maps, including the Holodeck tile field, should be recovered: {} placements",
            placements.len()
        );
        assert!(
            placements.iter().any(|p| p.template == "contest/contest_redlight_basearena"),
            "Redlight's four base arenas should be recovered"
        );
        assert!(
            placements.iter().any(|p| p.template == "holodeckpiece"),
            "the Holodeck's repeated template pieces should be recovered"
        );
        assert!(
            placements.iter().any(|p| p.template == "contest/contest_bombers1"),
            "the Bombers map should be recovered"
        );
    }

    #[test]
    fn rotation_codes_follow_enum_names() {
        let r = new_obj("net/minecraft/util/Rotation");
        if let V::Obj(o) = &r { o.borrow_mut().text = Some("COUNTERCLOCKWISE_90".into()); }
        assert_eq!(rotation_code(&r), -1);
        assert_eq!(rotation_code(&V::Unk), 0);
    }

    #[test]
    fn arithmetic_propagates_unknowns_instead_of_guessing() {
        assert!(matches!(arith(0x60, &V::I(2), &V::I(3)), V::I(5)));
        assert!(matches!(arith(0x60, &V::I(2), &V::Unk), V::Unk));
        assert!(matches!(arith(0x6c, &V::I(2), &V::I(0)), V::Unk));
        assert!(matches!(arith(0x79, &V::L(1), &V::I(40)), V::L(v) if v == 1 << 40));
    }
}


/// Runs one `(World, int, int, int)` builder of a code-generating structure class at the origin
/// and returns every block and mob-spawner write it makes, relative to that origin.
pub fn record_structure_builder(index: &CompiledRegistryIndex, class_simple: &str, method: &str, extra_ints: &[i32]) -> Option<Recorded> {
    record_builder(index, class_simple, method, 12345, extra_ints, false)
}

/// Like `record_structure_builder` with an explicit random seed; `with_chunk` selects the
/// `(World, int, int, int, Chunk)` shape used by chunk-provider tree builders.
pub fn record_builder(index: &CompiledRegistryIndex, class_simple: &str, method: &str, seed: u64, extra_ints: &[i32], with_chunk: bool) -> Option<Recorded> {
    let classes: HashMap<&str, &ClassFile> = index.parsed_classes.values()
        .filter_map(|c| c.this_name().map(|n| (n, &**c))).collect();
    let class = classes.values().copied().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(class_simple)))?;
    let tail = if with_chunk { "Lnet/minecraft/world/chunk/Chunk;".to_owned() } else { "I".repeat(extra_ints.len()) };
    let descriptor = format!("(Lnet/minecraft/world/World;III{tail}{})V", if with_chunk { "I".repeat(extra_ints.len()) } else { String::new() });
    let m = class.methods.iter().find(|m| m.name == method && m.descriptor == descriptor && m.code.is_some())?;
    let name = class.this_name()?.to_owned();
    let mut machine = Machine { classes, cache: HashMap::new(), found: BTreeSet::new(), steps: 0, step_limit: STEP_LIMIT, fail: String::new(), last: (0, 0), rec: Rec { seed: (seed ^ 0x5DEECE66D) & ((1u64 << 48) - 1), ..Rec::default() } };
    let mut args = vec![new_obj(&name), new_obj("net/minecraft/world/World"), V::I(0), V::I(0), V::I(0)];
    machine.rec.this_obj = Some(args[0].clone());
    if with_chunk { args.push(new_obj("net/minecraft/world/chunk/Chunk")); }
    args.extend(extra_ints.iter().map(|v| V::I(*v)));
    machine.steps = 0;
    if let Some(init) = class.methods.iter().find(|m| m.name == "<init>" && m.descriptor == "()V" && m.code.is_some()) {
        // Constructors fill lookup tables (`king`, `queen`, ...) that the builders index.
        machine.step_limit = BUILD_STEP_LIMIT;
        let _ = machine.call(class, init, vec![args[0].clone()], 0);
        machine.fail.clear();
        machine.steps = 0;
    }
    let result = machine.call_with_limit(class, m, args);
    if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() {
        eprintln!("builder {method}: ok={} steps={} blocks={} fail={}", result.is_some(), machine.steps, machine.rec.out.blocks.len(), machine.fail);
    }
    (result.is_some() && !machine.rec.out.blocks.is_empty()).then_some(machine.rec.out)
}

/// Records an instance builder of any parameter shape: `(World, int x, int y, int z, ...)`, with the
/// remaining parameters filled from `ints` (every further `I`/`Z`, in order), `blocks` (each `Block`,
/// as a `Blocks` field name or `os:Field`) and a fresh `Chunk` where one is asked for.
pub fn record_tree_method(index: &CompiledRegistryIndex, class_simple: &str, method: &str, ints: &[i32], blocks: &[&str], seed: u64) -> Option<Recorded> {
    let classes: HashMap<&str, &ClassFile> = index.parsed_classes.values()
        .filter_map(|c| c.this_name().map(|n| (n, &**c))).collect();
    let class = classes.values().copied().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(class_simple)))?;
    let m = class.methods.iter().find(|m| m.name == method && m.descriptor.starts_with("(Lnet/minecraft/world/World;III") && m.code.is_some())?;
    let name = class.this_name()?.to_owned();
    let mut machine = Machine { classes, cache: HashMap::new(), found: BTreeSet::new(), steps: 0, step_limit: BUILD_STEP_LIMIT, fail: String::new(), last: (0, 0), rec: Rec { seed: (seed ^ 0x5DEECE66D) & ((1u64 << 48) - 1), ..Rec::default() } };
    let mut args = vec![new_obj(&name)];
    let descriptor = &m.descriptor;
    let bytes = descriptor.as_bytes();
    let (mut i, mut next_int, mut next_block) = (1, 0usize, 0usize);
    while i < bytes.len() && bytes[i] != b')' {
        match bytes[i] {
            b'I' | b'Z' => { args.push(V::I(ints.get(next_int).copied().unwrap_or(0))); next_int += 1; i += 1; }
            b'L' => {
                let end = descriptor[i..].find(';')? + i;
                let ty = &descriptor[i + 1..end];
                if ty.ends_with("/Block") {
                    let b = new_obj("net/minecraft/block/Block");
                    if let V::Obj(o) = &b { o.borrow_mut().text = Some(blocks.get(next_block)?.to_string()); }
                    next_block += 1;
                    args.push(b);
                } else { args.push(new_obj(ty)); }
                i = end + 1;
            }
            _ => return None,
        }
    }
    let result = machine.call_with_limit(class, m, args);
    if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() {
        eprintln!("tree {method}: ok={} steps={} blocks={} fail={}", result.is_some(), machine.steps, machine.rec.out.blocks.len(), machine.fail);
    }
    (result.is_some() && !machine.rec.out.blocks.is_empty()).then_some(machine.rec.out)
}

/// Constructs `class_simple` (its first constructor taking a `World` first, other parameters
/// zeroed) and returns the block keys held by the named array field, e.g. a flat generator's
/// `cachedBlockIDs` layer table. `None` entries are empty layers.
pub fn construct_block_array(index: &CompiledRegistryIndex, class_simple: &str, field: &str) -> Option<Vec<Option<String>>> {
    let classes: HashMap<&str, &ClassFile> = index.parsed_classes.values()
        .filter_map(|c| c.this_name().map(|n| (n, &**c))).collect();
    let class = classes.values().copied().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(class_simple)))?;
    let ctor = class.methods.iter().find(|m| m.name == "<init>" && m.code.is_some() && m.descriptor.starts_with("(Lnet/minecraft/world/World;"))?;
    let name = class.this_name()?.to_owned();
    let mut machine = Machine { classes, cache: HashMap::new(), found: BTreeSet::new(), steps: 0, step_limit: BUILD_STEP_LIMIT, fail: String::new(), last: (0, 0), rec: Rec { seed: 1, ..Rec::default() } };
    let receiver = new_obj(&name);
    let mut args = vec![receiver.clone(), new_obj("net/minecraft/world/World")];
    let descriptor = &ctor.descriptor;
    let mut i = descriptor.find(';')? + 1;
    let bytes = descriptor.as_bytes();
    while i < bytes.len() && bytes[i] != b')' {
        match bytes[i] {
            b'J' => args.push(V::L(1)),
            b'D' => args.push(V::D(0.0)),
            b'F' => args.push(V::F(0.0)),
            b'L' => { while bytes[i] != b';' { i += 1; } args.push(V::Null); }
            b'[' => { while bytes[i] == b'[' { i += 1; } if bytes[i] == b'L' { while bytes[i] != b';' { i += 1; } } args.push(V::Null); }
            _ => args.push(V::I(0)),
        }
        i += 1;
    }
    machine.call(class, ctor, args, 0).ok()?;
    let V::Obj(o) = receiver else { return None };
    let V::Arr(arr) = o.borrow().fields.get(field)?.clone() else { return None };
    let out = arr.borrow().iter().map(|v| block_key(v)).collect();
    Some(out)
}
