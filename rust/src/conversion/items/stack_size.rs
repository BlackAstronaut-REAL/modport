//! Legacy ItemStack count-field and stack-limit override conversion.
//!
//! Forge exposed ItemStack.stackSize as a public field. Modern Minecraft keeps
//! the count private, so source-backed expressions are rewritten to ItemStack
//! accessors while preserving assignment-expression results with small helpers.
//! Stack-sensitive getItemStackLimit overrides are emitted as IItemExtension
//! getMaxStackSize(ItemStack) overrides on generated item subclasses.

use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

#[derive(Debug, Clone, Default)]
pub(crate) struct StackSizeRewrite {
    pub(crate) source: String,
    pub(crate) helper_methods: BTreeSet<&'static str>,
    pub(crate) rewritten_fields: usize,
    pub(crate) rewritten_methods: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct StackLimitOverride {
    pub(crate) parameter_name: String,
    pub(crate) body: String,
    pub(crate) helper_methods: BTreeSet<&'static str>,
    pub(crate) rewritten_fields: usize,
    pub(crate) rewritten_methods: usize,
}

fn code_mask(source: &str) -> Vec<bool> {
    // A byte mask keeps regex match offsets aligned with the original UTF-8
    // source while excluding comments and quoted literals.
    let bytes = source.as_bytes();
    let mut mask = vec![false; bytes.len()];
    let mut index = 0usize;
    let mut state = 0u8; // 0 code, 1 string, 2 char, 3 line comment, 4 block comment
    while index < bytes.len() {
        let byte = bytes[index];
        let next = bytes.get(index + 1).copied();
        match state {
            0 => {
                if byte == b'/' && next == Some(b'/') {
                    state = 3;
                    index += 2;
                } else if byte == b'/' && next == Some(b'*') {
                    state = 4;
                    index += 2;
                } else if byte == b'"' {
                    state = 1;
                    index += 1;
                } else if byte == b'\'' {
                    state = 2;
                    index += 1;
                } else {
                    mask[index] = true;
                    index += 1;
                }
            }
            1 | 2 => {
                let quote = if state == 1 { b'"' } else { b'\'' };
                if byte == b'\\' {
                    index = (index + 2).min(bytes.len());
                } else if byte == quote {
                    state = 0;
                    index += 1;
                } else {
                    index += 1;
                }
            }
            3 => {
                if byte == b'\n' { state = 0; }
                index += 1;
            }
            _ => {
                if byte == b'*' && next == Some(b'/') {
                    state = 0;
                    index += 2;
                } else {
                    index += 1;
                }
            }
        }
    }
    mask
}

fn is_code_span(mask: &[bool], start: usize, end: usize) -> bool {
    start < end && end <= mask.len() && mask[start..end].iter().all(|value| *value)
}

fn item_stack_variable_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?:(?:final|volatile)\s+)*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\b"
    ).expect("ItemStack local/parameter declaration regex"))
}

fn stack_field_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:stackSize|field_77994_a)\b"
    ).expect("legacy ItemStack count-field regex"))
}

fn stack_method_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?P<name>getItemDamage|func_77960_j|hasTagCompound|func_77942_o|getTagCompound|func_77978_p|hasDisplayName|func_82837_s|clearCustomName|getRepairCost|func_82838_A|func_135074_t|isItemDamaged|func_77951_h|isItemStackDamageable|func_77984_f|isItemEnchantable|func_77956_u|isItemEnchanted|func_77948_v)\s*\(\s*\)"
    ).expect("legacy ItemStack method-alias regex"))
}

fn stack_full_equality_static_call_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?:net\.minecraft\.item\.)?ItemStack\s*\.\s*areItemStacksEqual\s*\("
    ).expect("legacy ItemStack full equality helper regex"))
}

fn stack_copy_static_call_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?:net\.minecraft\.item\.)?ItemStack\s*\.\s*copyItemStack\s*\("
    ).expect("legacy ItemStack static copy helper regex"))
}

fn stack_repair_cost_setter_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?P<name>setRepairCost|func_82841_c)\s*\("
    ).expect("legacy ItemStack repair-cost setter regex"))
}

fn stack_damage_setter_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?P<name>setItemDamage|func_77964_b)\s*\("
    ).expect("legacy ItemStack damage-setter regex"))
}

fn stack_name_setter_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?P<name>setStackDisplayName|func_151001_c|setTranslatableName|func_190924_f)\s*\("
    ).expect("legacy ItemStack name-setter regex"))
}

fn stack_split_method_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?P<name>splitStack|func_77979_a)\s*\("
    ).expect("legacy ItemStack split-method regex"))
}

fn stack_variables(source: &str, additional: &[String]) -> BTreeSet<String> {
    let mask = code_mask(source);
    let mut variables = additional.iter().cloned().collect::<BTreeSet<_>>();
    for capture in item_stack_variable_regex().captures_iter(source) {
        let Some(full) = capture.get(0) else { continue };
        if !is_code_span(&mask, full.start(), full.end()) { continue; }
        if let Some(name) = capture.get(1) {
            variables.insert(name.as_str().to_owned());
        }
    }
    variables
}

fn receiver_is_item_stack(receiver: &str, variables: &BTreeSet<String>) -> bool {
    let compact: String = receiver.chars().filter(|ch| !ch.is_whitespace()).collect();
    let variable = compact.strip_prefix("this.").unwrap_or(&compact);
    variables.contains(variable)
}

fn skip_space(source: &str, mut index: usize) -> usize {
    let bytes = source.as_bytes();
    while index < bytes.len() && bytes[index].is_ascii_whitespace() { index += 1; }
    index
}

fn expression_end(source: &str, start: usize) -> usize {
    let bytes = source.as_bytes();
    let mut index = start;
    let mut parens = 0i32;
    let mut brackets = 0i32;
    let mut braces = 0i32;
    let mut quote = 0u8;
    let mut escaped = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if quote != 0 {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == quote {
                quote = 0;
            }
            index += 1;
            continue;
        }
        if byte == b'"' || byte == b'\'' {
            quote = byte;
            index += 1;
            continue;
        }
        match byte {
            b'(' => parens += 1,
            b')' if parens > 0 => parens -= 1,
            b')' if parens == 0 => break,
            b'[' => brackets += 1,
            b']' if brackets > 0 => brackets -= 1,
            b']' if brackets == 0 => break,
            b'{' => braces += 1,
            b'}' if braces > 0 => braces -= 1,
            b'}' if braces == 0 => break,
            b';' | b',' if parens == 0 && brackets == 0 && braces == 0 => break,
            _ => {}
        }
        index += 1;
    }
    while index > start && bytes[index - 1].is_ascii_whitespace() { index -= 1; }
    index
}

#[derive(Debug, Clone)]
enum FieldOperation {
    Read,
    PrefixIncrement(bool),
    PostfixIncrement(bool),
    Assign(&'static str, &'static str),
}

fn field_operation(source: &str, start: usize, end: usize) -> (FieldOperation, usize) {
    let bytes = source.as_bytes();
    let before = source[..start].trim_end();
    if before.ends_with("++") {
        let op_start = before.len() - 2;
        return (FieldOperation::PrefixIncrement(true), op_start);
    }
    if before.ends_with("--") {
        let op_start = before.len() - 2;
        return (FieldOperation::PrefixIncrement(false), op_start);
    }

    let after = skip_space(source, end);
    if source.get(after..).is_some_and(|tail| tail.starts_with("++")) {
        return (FieldOperation::PostfixIncrement(true), end);
    }
    if source.get(after..).is_some_and(|tail| tail.starts_with("--")) {
        return (FieldOperation::PostfixIncrement(false), end);
    }

    let operators: &[(&str, &str, &str)] = &[
        (">>>=", "legacyStackUnsignedShiftRight", "unused"),
        ("<<=", "legacyStackShiftLeft", "unused"),
        (">>=", "legacyStackShiftRight", "unused"),
        ("+=", "legacyStackAddCount", "unused"),
        ("-=", "legacyStackSubtractCount", "unused"),
        ("*=", "legacyStackMultiplyCount", "unused"),
        ("/=", "legacyStackDivideCount", "unused"),
        ("%=", "legacyStackRemainderCount", "unused"),
        ("&=", "legacyStackAndCount", "unused"),
        ("|=", "legacyStackOrCount", "unused"),
        ("^=", "legacyStackXorCount", "unused"),
        ("=", "legacyStackSetCount", "unused"),
    ];
    for (operator, helper, _) in operators {
        if !source.get(after..).is_some_and(|tail| tail.starts_with(operator)) { continue; }
        if *operator == "=" {
            let previous = source[..after].chars().next_back();
            let next = bytes.get(after + 1).copied();
            if matches!(previous, Some('=' | '!' | '<' | '>')) || matches!(next, Some(b'=' | b'>')) {
                continue;
            }
        }
        return (FieldOperation::Assign(*operator, *helper), after + operator.len());
    }
    (FieldOperation::Read, end)
}

fn helper_for(operation: &FieldOperation) -> Option<&'static str> {
    match operation {
        FieldOperation::Read => None,
        FieldOperation::PrefixIncrement(true) => Some("legacyStackPreIncrement"),
        FieldOperation::PrefixIncrement(false) => Some("legacyStackPreDecrement"),
        FieldOperation::PostfixIncrement(true) => Some("legacyStackPostIncrement"),
        FieldOperation::PostfixIncrement(false) => Some("legacyStackPostDecrement"),
        FieldOperation::Assign(_, helper) => Some(helper),
    }
}

fn rewrite_field_accesses(source: &mut String, variables: &BTreeSet<String>, helpers: &mut BTreeSet<&'static str>) -> usize {
    let mut rewritten = 0usize;
    let max_iterations = 4096usize;

    // Reads are independent edits. Apply them from right to left so byte offsets
    // remain stable, and leave assignment/increment targets for the next pass.
    let mask = code_mask(source);
    let reads = stack_field_regex().captures_iter(source)
        .filter_map(|capture| {
            let full = capture.get(0)?;
            let receiver = capture.name("receiver")?;
            if !is_code_span(&mask, full.start(), full.end())
                || !receiver_is_item_stack(receiver.as_str(), variables) {
                return None;
            }
            let (operation, _) = field_operation(source, full.start(), full.end());
            matches!(operation, FieldOperation::Read).then(|| (
                full.start(), full.end(), receiver.as_str().to_owned()
            ))
        }).collect::<Vec<_>>();
    for (start, end, receiver) in reads.into_iter().rev() {
        source.replace_range(start..end, &format!("{receiver}.getCount()"));
        rewritten += 1;
    }

    // Writes may nest inside other assignment expressions. Re-scan after each
    // innermost edit, avoiding stale ranges when an RHS is rewritten first.
    for _ in 0..max_iterations {
        let mask = code_mask(source);
        let candidate = stack_field_regex().captures_iter(source).filter_map(|capture| {
            let full = capture.get(0)?;
            let receiver = capture.name("receiver")?;
            if !is_code_span(&mask, full.start(), full.end())
                || !receiver_is_item_stack(receiver.as_str(), variables) {
                return None;
            }
            let (operation, rhs_start) = field_operation(source, full.start(), full.end());
            (!matches!(operation, FieldOperation::Read)).then(|| (
                full.start(), full.end(), receiver.as_str().to_owned(), operation, rhs_start
            ))
        }).last();
        let Some((start, end, receiver, operation, rhs_start)) = candidate else { break };
        let replacement = match &operation {
            FieldOperation::PrefixIncrement(_) | FieldOperation::PostfixIncrement(_) => {
                let Some(helper) = helper_for(&operation) else { break; };
                let mut actual_start = start;
                if matches!(operation, FieldOperation::PrefixIncrement(_)) {
                    let before = source[..start].trim_end();
                    actual_start = before.len().saturating_sub(2);
                }
                let after = skip_space(source, end);
                let actual_end = if matches!(operation, FieldOperation::PostfixIncrement(_)) {
                    after + 2
                } else { end };
                let value = format!("{helper}({receiver})");
                source.replace_range(actual_start..actual_end, &value);
                rewritten += 1;
                helpers.insert(helper);
                continue;
            }
            FieldOperation::Assign(operator, helper) => {
                let rhs_start = skip_space(source, rhs_start);
                let rhs_end = expression_end(source, rhs_start);
                if rhs_end <= rhs_start { break; }
                let rhs = source[rhs_start..rhs_end].trim().to_owned();
                let helper = *helper;
                let helper_name = match *operator {
                    ">>>=" => "legacyStackUnsignedShiftRight",
                    "<<=" => "legacyStackShiftLeft",
                    ">>=" => "legacyStackShiftRight",
                    "+=" => "legacyStackAddCount",
                    "-=" => "legacyStackSubtractCount",
                    "*=" => "legacyStackMultiplyCount",
                    "/=" => "legacyStackDivideCount",
                    "%=" => "legacyStackRemainderCount",
                    "&=" => "legacyStackAndCount",
                    "|=" => "legacyStackOrCount",
                    "^=" => "legacyStackXorCount",
                    _ => helper,
                };
                helpers.insert(helper_name);
                format!("{helper_name}({receiver}, ({rhs}))")
            }
            FieldOperation::Read => unreachable!(),
        };
        let end_replacement = match operation {
            FieldOperation::Assign(_, _) => expression_end(source, skip_space(source, rhs_start)),
            _ => end,
        };
        source.replace_range(start..end_replacement, &replacement);
        rewritten += 1;
    }
    rewritten
}


fn rewrite_legacy_compound_tag_methods(source: &mut String) -> usize {
    let uses_legacy_stack_tag = crate::parsing::regex_cache::cached_regex(
        r"\b(?:getTagCompound|func_77978_p)\s*\("
    ).is_ok_and(|pattern| pattern.is_match(source));
    if !uses_legacy_stack_tag { return 0; }

    let aliases = [
        ("getInteger", "getInt"),
        ("setInteger", "putInt"),
        ("hasKey", "contains"),
        ("getCompoundTag", "getCompound"),
        ("getTagList", "getList"),
        ("setTag", "put"),
        ("setBoolean", "putBoolean"),
        ("setByte", "putByte"),
        ("setShort", "putShort"),
        ("setLong", "putLong"),
        ("setFloat", "putFloat"),
        ("setDouble", "putDouble"),
        ("setString", "putString"),
        ("setByteArray", "putByteArray"),
        ("setIntArray", "putIntArray"),
    ];
    let mut rewritten = 0usize;
    for (legacy, modern) in aliases {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\b", regex::escape(legacy)))
            .expect("static NBTTagCompound method alias regex");
        let mask = code_mask(source);
        let matches = pattern.find_iter(source)
            .filter(|found| {
                is_code_span(&mask, found.start(), found.end())
                    && source.get(skip_space(source, found.end())..)
                        .is_some_and(|tail| tail.starts_with('('))
            })
            .map(|found| (found.start(), found.end()))
            .collect::<Vec<_>>();
        for (start, end) in matches.into_iter().rev() {
            source.replace_range(start..end, modern);
            rewritten += 1;
        }
    }
    rewritten
}

fn rewrite_item_stack_method_calls(
    source: &mut String,
    variables: &BTreeSet<String>,
    helpers: &mut BTreeSet<&'static str>,
) -> usize {
    let mut rewritten = 0usize;
    let mut uses_null_preserving_tag_helper = false;
    let mask = code_mask(source);
    let matches = stack_method_regex().captures_iter(source).filter_map(|capture| {
        let full = capture.get(0)?;
        let receiver = capture.name("receiver")?;
        let name = capture.name("name")?;
        if !is_code_span(&mask, full.start(), full.end())
            || !receiver_is_item_stack(receiver.as_str(), variables) {
            return None;
        }
        let replacement = match name.as_str() {
            "getItemDamage" | "func_77960_j" => format!("{}.getDamageValue()", receiver.as_str()),
            "hasDisplayName" | "func_82837_s" => {
                format!("{}.hasCustomHoverName()", receiver.as_str())
            }
            "clearCustomName" | "func_135074_t" => {
                format!("{}.resetHoverName()", receiver.as_str())
            }
            "getRepairCost" | "func_82838_A" => format!(
                "{}.getOrDefault(net.minecraft.core.component.DataComponents.REPAIR_COST, 0)",
                receiver.as_str()
            ),
            "isItemDamaged" | "func_77951_h" => {
                format!("{}.isDamaged()", receiver.as_str())
            }
            "isItemStackDamageable" | "func_77984_f" => {
                format!("{}.isDamageableItem()", receiver.as_str())
            }
            "isItemEnchantable" | "func_77956_u" => {
                format!("{}.isEnchantable()", receiver.as_str())
            }
            "isItemEnchanted" | "func_77948_v" => {
                format!("{}.isEnchanted()", receiver.as_str())
            }
            "hasTagCompound" | "func_77942_o" => format!(
                "{}.has(net.minecraft.core.component.DataComponents.CUSTOM_DATA)",
                receiver.as_str()
            ),
            "getTagCompound" | "func_77978_p" => {
                uses_null_preserving_tag_helper = true;
                format!("legacyGetTagCompound({})", receiver.as_str())
            },
            _ => return None,
        };
        Some((full.start(), full.end(), replacement))
    }).collect::<Vec<_>>();
    for (start, end, replacement) in matches.into_iter().rev() {
        source.replace_range(start..end, &replacement);
        rewritten += 1;
    }
    if uses_null_preserving_tag_helper {
        helpers.insert("legacyGetTagCompound");
    }
    rewritten
}

fn rewrite_item_stack_copy_static_calls(source: &mut String, variables: &BTreeSet<String>) -> usize {
    let mask = code_mask(source);
    let argument_pattern = crate::parsing::regex_cache::cached_regex(
        r"^(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*$"
    ).expect("static ItemStack copy argument regex");
    let mut rewrites = Vec::new();

    for full in stack_copy_static_call_regex().find_iter(source) {
        if !is_code_span(&mask, full.start(), full.end()) {
            continue;
        }

        let argument_start = full.end();
        let argument_end = expression_end(source, argument_start);
        if argument_end <= argument_start {
            continue;
        }
        let close_paren = skip_space(source, argument_end);
        if source.as_bytes().get(close_paren) != Some(&b')') {
            continue;
        }

        let argument = source[argument_start..argument_end].trim();
        if !argument_pattern.is_match(argument)
            || !receiver_is_item_stack(argument, variables) {
            // Do not duplicate evaluation of complex expressions in the null
            // guard; leave those cases for a dedicated local-variable adapter.
            continue;
        }

        rewrites.push((
            full.start(),
            close_paren + 1,
            format!("({argument} == null ? null : {argument}.copy())"),
        ));
    }

    let rewritten = rewrites.len();
    for (start, end, replacement) in rewrites.into_iter().rev() {
        source.replace_range(start..end, &replacement);
    }
    rewritten
}

fn rewrite_item_stack_name_setters(source: &mut String, variables: &BTreeSet<String>) -> usize {
    let mask = code_mask(source);
    let mut rewrites = Vec::new();
    for capture in stack_name_setter_regex().captures_iter(source) {
        let Some(full) = capture.get(0) else { continue };
        let Some(receiver) = capture.name("receiver") else { continue };
        let Some(name) = capture.name("name").map(|value| value.as_str()) else { continue };
        if !is_code_span(&mask, full.start(), full.end())
            || !receiver_is_item_stack(receiver.as_str(), variables) {
            continue;
        }

        // Keep a single argument and evaluate it exactly once. expression_end
        // balances nested calls and ignores commas inside parentheses or strings.
        let argument_start = full.end();
        let argument_end = expression_end(source, argument_start);
        if argument_end <= argument_start {
            continue;
        }
        let close_paren = skip_space(source, argument_end);
        if source.as_bytes().get(close_paren) != Some(&b')') {
            continue;
        }
        let argument = source[argument_start..argument_end].trim();
        if argument.is_empty() {
            continue;
        }

        let component_factory = match name {
            "setStackDisplayName" | "func_151001_c" => "literal",
            "setTranslatableName" | "func_190924_f" => "translatable",
            _ => continue,
        };
        rewrites.push((
            full.start(),
            close_paren + 1,
            format!(
                "{}.setHoverName(net.minecraft.network.chat.Component.{}({argument}))",
                receiver.as_str(),
                component_factory
            ),
        ));
    }

    let rewritten = rewrites.len();
    for (start, end, replacement) in rewrites.into_iter().rev() {
        source.replace_range(start..end, &replacement);
    }
    rewritten
}

fn rewrite_item_stack_repair_cost_setters(source: &mut String, variables: &BTreeSet<String>) -> usize {
    let mask = code_mask(source);
    let mut rewrites = Vec::new();
    for capture in stack_repair_cost_setter_regex().captures_iter(source) {
        let Some(full) = capture.get(0) else { continue };
        let Some(receiver) = capture.name("receiver") else { continue };
        if !is_code_span(&mask, full.start(), full.end())
            || !receiver_is_item_stack(receiver.as_str(), variables) {
            continue;
        }

        let argument_start = full.end();
        let argument_end = expression_end(source, argument_start);
        if argument_end <= argument_start {
            continue;
        }
        let close_paren = skip_space(source, argument_end);
        if source.as_bytes().get(close_paren) != Some(&b')') {
            continue;
        }
        let argument = source[argument_start..argument_end].trim();
        if argument.is_empty() {
            continue;
        }
        rewrites.push((
            full.start(),
            close_paren + 1,
            format!(
                "{}.set(net.minecraft.core.component.DataComponents.REPAIR_COST, ({argument}))",
                receiver.as_str()
            ),
        ));
    }

    let rewritten = rewrites.len();
    for (start, end, replacement) in rewrites.into_iter().rev() {
        source.replace_range(start..end, &replacement);
    }
    rewritten
}

fn rewrite_item_stack_damage_setters(
    source: &mut String,
    variables: &BTreeSet<String>,
    helpers: &mut BTreeSet<&'static str>,
) -> usize {
    let mask = code_mask(source);
    let mut rewrites = Vec::new();
    for capture in stack_damage_setter_regex().captures_iter(source) {
        let Some(full) = capture.get(0) else { continue };
        let Some(receiver) = capture.name("receiver") else { continue };
        if !is_code_span(&mask, full.start(), full.end())
            || !receiver_is_item_stack(receiver.as_str(), variables) {
            continue;
        }

        let argument_start = full.end();
        let argument_end = expression_end(source, argument_start);
        if argument_end <= argument_start {
            continue;
        }
        let close_paren = skip_space(source, argument_end);
        if source.as_bytes().get(close_paren) != Some(&b')') {
            continue;
        }
        let argument = source[argument_start..argument_end].trim();
        if argument.is_empty() {
            continue;
        }
        rewrites.push((
            full.start(),
            close_paren + 1,
            format!("legacyStackSetItemDamage({}, ({argument}))", receiver.as_str()),
        ));
    }

    let rewritten = rewrites.len();
    if rewritten > 0 {
        helpers.insert("legacyStackSetItemDamage");
    }
    for (start, end, replacement) in rewrites.into_iter().rev() {
        source.replace_range(start..end, &replacement);
    }
    rewritten
}

fn rewrite_item_stack_full_equality_calls(
    source: &mut String,
    variables: &BTreeSet<String>,
) -> usize {
    let mask = code_mask(source);
    let variable_pattern = crate::parsing::regex_cache::cached_regex(
        r"^(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*$"
    ).expect("ItemStack equality variable regex");
    let mut rewrites = Vec::new();

    for full in stack_full_equality_static_call_regex().find_iter(source) {
        if !is_code_span(&mask, full.start(), full.end()) {
            continue;
        }
        let Some(open) = full.end().checked_sub(1) else { continue };
        let Ok((arguments, after)) =
            crate::source::java::extract_balanced(source, open, '(', ')')
        else {
            continue;
        };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        if arguments.len() != 2 {
            continue;
        }
        let left = arguments[0].trim();
        let right = arguments[1].trim();
        if !variable_pattern.is_match(left)
            || !variable_pattern.is_match(right)
            || !receiver_is_item_stack(left, variables)
            || !receiver_is_item_stack(right, variables) {
            // Do not duplicate side-effecting argument evaluation or assume
            // arbitrary expressions have the same null/empty behavior.
            continue;
        }

        rewrites.push((
            full.start(),
            after,
            format!(
                "net.minecraft.world.item.ItemStack.matches({left}, {right})"
            ),
        ));
    }

    let rewritten = rewrites.len();
    for (start, end, replacement) in rewrites.into_iter().rev() {
        source.replace_range(start..end, &replacement);
    }
    rewritten
}

fn rewrite_item_stack_split_calls(source: &mut String, variables: &BTreeSet<String>) -> usize {
    let mask = code_mask(source);
    let mut rewrites = Vec::new();
    for capture in stack_split_method_regex().captures_iter(source) {
        let Some(full) = capture.get(0) else { continue };
        let Some(receiver) = capture.name("receiver") else { continue };
        if !is_code_span(&mask, full.start(), full.end())
            || !receiver_is_item_stack(receiver.as_str(), variables) {
            continue;
        }

        // ItemStack.split(int) returns the extracted copy and shrinks the source.
        // Balance nested calls in the amount expression, but reject malformed or
        // multi-argument calls rather than changing their meaning.
        let argument_start = full.end();
        let argument_end = expression_end(source, argument_start);
        if argument_end <= argument_start {
            continue;
        }
        let close_paren = skip_space(source, argument_end);
        if source.as_bytes().get(close_paren) != Some(&b')') {
            continue;
        }
        let amount = source[argument_start..argument_end].trim();
        if amount.is_empty() {
            continue;
        }
        rewrites.push((
            full.start(),
            close_paren + 1,
            format!("{}.split({amount})", receiver.as_str()),
        ));
    }

    let rewritten = rewrites.len();
    for (start, end, replacement) in rewrites.into_iter().rev() {
        source.replace_range(start..end, &replacement);
    }
    rewritten
}

/// Rewrites typed legacy ItemStack fields/methods in a Java body. Unknown
/// receivers are left untouched; only variables declared as ItemStack or
/// explicitly supplied as ItemStack method parameters are eligible.
pub(crate) fn rewrite_legacy_item_stack_accesses(
    source: &str,
    additional_stack_variables: &[String],
) -> StackSizeRewrite {
    let variables = stack_variables(source, additional_stack_variables);
    let mut result = StackSizeRewrite { source: source.to_owned(), ..Default::default() };
    result.rewritten_fields = rewrite_field_accesses(
        &mut result.source, &variables, &mut result.helper_methods
    );
    result.rewritten_methods = rewrite_legacy_compound_tag_methods(&mut result.source);
    result.rewritten_methods += rewrite_item_stack_method_calls(
        &mut result.source, &variables, &mut result.helper_methods
    );
    result.rewritten_methods += rewrite_item_stack_split_calls(&mut result.source, &variables);
    result.rewritten_methods += rewrite_item_stack_copy_static_calls(&mut result.source, &variables);
    result.rewritten_methods += rewrite_item_stack_full_equality_calls(&mut result.source, &variables);
    result.rewritten_methods += rewrite_item_stack_name_setters(&mut result.source, &variables);
    result.rewritten_methods += rewrite_item_stack_damage_setters(
        &mut result.source, &variables, &mut result.helper_methods
    );
    result.rewritten_methods += rewrite_item_stack_repair_cost_setters(&mut result.source, &variables);
    result
}

fn stack_limit_method_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:(?:public|protected)\s+)?(?:final\s+)?(?:int|Integer)\s+(?P<name>getItemStackLimit|func_77639_j)\s*\((?P<params>[^;{}]*)\)\s*\{"
    ).expect("legacy stack-limit method declaration regex"))
}



fn has_unsupported_stack_copy_static_call(
    body: &str,
    variables: &BTreeSet<String>,
) -> bool {
    let mask = code_mask(body);
    let argument_pattern = crate::parsing::regex_cache::cached_regex(
        r"^(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*$"
    ).expect("static ItemStack copy argument regex");

    for full in stack_copy_static_call_regex().find_iter(body) {
        if !is_code_span(&mask, full.start(), full.end()) {
            continue;
        }
        let argument_start = full.end();
        let argument_end = expression_end(body, argument_start);
        if argument_end <= argument_start {
            return true;
        }
        let close_paren = skip_space(body, argument_end);
        if body.as_bytes().get(close_paren) != Some(&b')') {
            return true;
        }
        let argument = body[argument_start..argument_end].trim();
        if !argument_pattern.is_match(argument)
            || !receiver_is_item_stack(argument, variables) {
            return true;
        }
    }
    false
}

fn has_unsupported_get_tag_compound_mutation(
    body: &str,
    variables: &BTreeSet<String>,
) -> bool {
    let mask = code_mask(body);
    let tag_accessor = crate::parsing::regex_cache::cached_regex(
        r"(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:getTagCompound|func_77978_p)\s*\(\s*\)"
    ).expect("legacy ItemStack tag access pattern");
    let reads_legacy_tag = tag_accessor.captures_iter(body).any(|capture| {
        let Some(full) = capture.get(0) else { return false };
        let Some(receiver) = capture.name("receiver") else { return false };
        is_code_span(&mask, full.start(), full.end())
            && receiver_is_item_stack(receiver.as_str(), variables)
    });
    if !reads_legacy_tag {
        return false;
    }

    // The returned CompoundTag is copied from CustomData. We cannot safely
    // preserve mutations through aliases (including local variables or chained
    // references) without reconstructing the complete object/alias graph.
    // Conservatively refuse this adapter whenever the same method body both
    // reads a legacy stack tag and invokes a recognized CompoundTag mutator.
    let mutator_pattern = crate::parsing::regex_cache::cached_regex(
        r"\.\s*(?:setTag|func_74782_a|setTagList|setBoolean|func_74757_a|setByte|func_74774_a|setShort|func_74762_e|setInteger|func_74768_a|setInt|putInt|setLong|setFloat|setDouble|setString|func_74778_a|setByteArray|setIntArray|setLongArray|removeTag|func_82580_o|merge)\s*\("
    ).expect("legacy NBTTagCompound mutator regex");
    let has_mutator = mutator_pattern.find_iter(body).any(|found| {
        is_code_span(&mask, found.start(), found.end())
    });
    has_mutator
}

fn has_unqualified_method_calls(body: &str) -> bool {
    static CALL: OnceLock<Regex> = OnceLock::new();
    let call = CALL.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).expect("unqualified method-call scan regex"));
    let mask = code_mask(body);
    call.captures_iter(body).any(|capture| {
        let Some(full) = capture.get(0) else { return false };
        let Some(name) = capture.get(1).map(|value| value.as_str()) else { return false };
        if !is_code_span(&mask, full.start(), full.end()) { return false; }
        if matches!(name, "if" | "for" | "while" | "switch" | "catch" | "synchronized"
            | "try" | "new" | "super" | "this" | "assert") {
            return false;
        }
        let prefix = body[..full.start()].trim_end();
        !prefix.ends_with('.')
            && !prefix.split_whitespace().next_back().is_some_and(|word| word == "new")
    })
}

fn parameter_name(parameters: &str) -> Option<Option<String>> {
    let parameters = parameters.trim();
    if parameters.is_empty() { return Some(None); }
    let item_stack = crate::parsing::regex_cache::cached_regex(
        r"(?is)^(?:(?:final)\s+)?(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)$"
    ).ok()?;
    let capture = item_stack.captures(parameters)?;
    Some(capture.get(1).map(|value| value.as_str().to_owned()))
}

/// Recover a source/decompiled stack-sensitive getter body. Compiled-only
/// overrides are deliberately not guessed as Java source; callers retain the
/// explicit warning from the bytecode recovery path in that case.
pub(crate) fn recover_stack_limit_override(source_text: &str) -> Option<StackLimitOverride> {
    let mask = code_mask(source_text);
    for capture in stack_limit_method_regex().captures_iter(source_text) {
        let Some(full) = capture.get(0) else { continue };
        if !is_code_span(&mask, full.start(), full.end()) { continue; }
        let Some(parameters) = capture.name("params").map(|value| value.as_str()) else { continue };
        let Some(parameter) = parameter_name(parameters) else { continue };
        let Some(method_name) = capture.name("name").map(|value| value.as_str()) else { continue };
        let Some(open) = full.end().checked_sub(1) else { continue };
        let Ok((body, _)) = crate::source::java::extract_balanced(source_text, open, '{', '}') else {
            continue;
        };

        let synthetic = format!("public int {method_name}({parameters}) {{{body}}}");
        if crate::conversion::items::recovery::recover_constant_getter(&synthetic, method_name).is_some() {
            continue;
        }

        let parameter_name = parameter.clone().unwrap_or_else(|| {
            let body_variables = stack_variables(&body, &[]);
            if body_variables.contains("stack") { "_modportStack".to_owned() }
            else { "stack".to_owned() }
        });
        let additional = parameter.into_iter().collect::<Vec<_>>();
        let variables = stack_variables(&body, &additional);

        // Do not emit a wrapper whose body still refers to a source-class
        // ItemStack field or helper method that was not carried across. Such
        // cases are left visible as a warning instead of producing broken Java.
        let unsupported_stack_field = stack_field_regex().captures_iter(&body).any(|found| {
            found.name("receiver")
                .is_some_and(|receiver| !receiver_is_item_stack(receiver.as_str(), &variables))
        });
        let unsupported_stack_method = stack_method_regex().captures_iter(&body)
            .chain(stack_split_method_regex().captures_iter(&body))
            .chain(stack_name_setter_regex().captures_iter(&body))
            .chain(stack_damage_setter_regex().captures_iter(&body))
            .chain(stack_repair_cost_setter_regex().captures_iter(&body))
            .any(|found| {
                found.name("receiver")
                    .is_some_and(|receiver| !receiver_is_item_stack(receiver.as_str(), &variables))
            });
        if unsupported_stack_field
            || unsupported_stack_method
            || has_unsupported_stack_copy_static_call(&body, &variables)
            || has_unsupported_get_tag_compound_mutation(&body, &variables)
            || body.contains("this.")
            || body.contains("super.")
            || has_unqualified_method_calls(&body) {
            continue;
        }

        let rewritten = rewrite_legacy_item_stack_accesses(&body, &additional);
        return Some(StackLimitOverride {
            parameter_name,
            body: rewritten.source,
            helper_methods: rewritten.helper_methods,
            rewritten_fields: rewritten.rewritten_fields,
            rewritten_methods: rewritten.rewritten_methods,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_stack_size_reads_writes_and_increment_results_only_on_itemstacks() {
        let source = r#"
            void mutate(ItemStack stack, int amount, String label) {
                int before = stack.stackSize;
                int old = stack.stackSize++;
                int next = ++stack.stackSize;
                int assigned = (stack.stackSize = amount);
                stack.stackSize += amount;
                stack.stackSize -= 2;
                stack.stackSize *= 3;
                stack.stackSize /= 2;
                stack.stackSize %= 5;
                label = "leave stack.stackSize alone";
                // stack.stackSize = 99;
                OtherStack.stackSize = 7;
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains("stack.getCount()"));
        assert!(rewritten.source.contains("legacyStackPostIncrement(stack)"));
        assert!(rewritten.source.contains("legacyStackPreIncrement(stack)"));
        assert!(rewritten.source.contains("legacyStackSetCount(stack, (amount))"));
        assert!(rewritten.source.contains("legacyStackAddCount(stack, (amount))"));
        assert!(rewritten.source.contains("legacyStackSubtractCount(stack, (2))"));
        assert!(rewritten.source.contains("legacyStackMultiplyCount(stack, (3))"));
        assert!(rewritten.source.contains("legacyStackDivideCount(stack, (2))"));
        assert!(rewritten.source.contains("legacyStackRemainderCount(stack, (5))"));
        assert!(rewritten.source.contains("label = \"leave stack.stackSize alone\""));
        assert!(rewritten.source.contains("// stack.stackSize = 99;"));
        assert!(rewritten.source.contains("OtherStack.stackSize = 7"));
        assert!(rewritten.helper_methods.contains("legacyStackSetCount"));
        assert_eq!(rewritten.rewritten_fields, 9);
    }

    #[test]
    fn rejects_stack_limit_adapter_when_legacy_compound_tag_is_mutated() {
        let direct = r#"
            public int getItemStackLimit(ItemStack stack) {
                stack.getTagCompound().setInteger("charges", 4);
                return 64;
            }
        "#;
        let local = r#"
            public int getItemStackLimit(ItemStack stack) {
                NBTTagCompound data = stack.getTagCompound();
                data.setInteger("charges", 4);
                return 64;
            }
        "#;
        let read_only = r#"
            public int getItemStackLimit(ItemStack stack) {
                NBTTagCompound data = stack.getTagCompound();
                return data.getInteger("charges") > 0 ? 16 : 64;
            }
        "#;
        assert!(recover_stack_limit_override(direct).is_none());
        assert!(recover_stack_limit_override(local).is_none());
        assert!(recover_stack_limit_override(read_only).is_some());
    }

    #[test]
    fn rejects_stack_limit_tag_mutations_through_aliased_compound_variables() {
        let alias = r#"
            public int getItemStackLimit(ItemStack stack) {
                NBTTagCompound data = stack.getTagCompound();
                NBTTagCompound alias = data;
                alias.setInteger("charges", 4);
                return 64;
            }
        "#;
        assert!(recover_stack_limit_override(alias).is_none());
    }

    #[test]
    fn rewrites_common_itemstack_damage_and_tag_accessors() {
        let source = r#"
            int limit(ItemStack stack) {
                if (stack.hasTagCompound()) return stack.getItemDamage() > 0 ? 1 : 16;
                return stack.func_77978_p().getInteger("limit");
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains("stack.has(net.minecraft.core.component.DataComponents.CUSTOM_DATA)"));
        assert!(rewritten.source.contains("stack.getDamageValue()"));
        assert!(rewritten.source.contains("legacyGetTagCompound(stack).getInt(\"limit\")"));
        assert!(rewritten.helper_methods.contains("legacyGetTagCompound"));
    }

    #[test]
    fn rewrites_literal_and_translatable_stack_name_setters() {
        let source = r#"
            ItemStack setLiteral(ItemStack stack, String label, int mode) {
                return stack.setStackDisplayName("Mode " + mode + " " + label);
            }
            ItemStack setTranslated(ItemStack stack, String key) {
                return stack.func_190924_f(key);
            }
            ItemStack setLiteralSrg(ItemStack stack, String label) {
                return stack.func_151001_c(label);
            }
            ItemStack unrelated(OtherStack other, String label) {
                return other.setStackDisplayName(label);
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains(
            "stack.setHoverName(net.minecraft.network.chat.Component.literal(\"Mode \" + mode + \" \" + label))"
        ));
        assert!(rewritten.source.contains(
            "stack.setHoverName(net.minecraft.network.chat.Component.translatable(key))"
        ));
        assert!(rewritten.source.contains(
            "stack.setHoverName(net.minecraft.network.chat.Component.literal(label))"
        ));
        assert!(rewritten.source.contains("other.setStackDisplayName(label)"));
        assert_eq!(rewritten.rewritten_methods, 3);
    }

    #[test]
    fn rewrites_srg_custom_name_clear_method() {
        let source = "void clear(ItemStack stack) { stack.func_135074_t(); }";
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains("stack.resetHoverName()"));
        assert_eq!(rewritten.rewritten_methods, 1);
    }

    #[test]
    fn rewrites_legacy_custom_name_queries_and_clear_for_typed_itemstacks() {
        let source = r#"
            boolean hasName(ItemStack stack) {
                return stack.hasDisplayName();
            }
            boolean hasSrgName(ItemStack stack) {
                return stack.func_82837_s();
            }
            void clearName(ItemStack stack) {
                stack.clearCustomName();
            }
            boolean unrelated(OtherStack other) {
                return other.hasDisplayName();
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains("stack.hasCustomHoverName()"));
        assert!(rewritten.source.contains("stack.resetHoverName()"));
        assert!(rewritten.source.contains("other.hasDisplayName()"));
        assert_eq!(rewritten.rewritten_methods, 3);
    }

    #[test]
    fn rewrites_legacy_item_enchantability_and_enchanted_state_queries() {
        let source = r#"
            boolean canEnchant(ItemStack stack) { return stack.isItemEnchantable(); }
            boolean canEnchantSrg(ItemStack stack) { return stack.func_77956_u(); }
            boolean enchanted(ItemStack stack) { return stack.isItemEnchanted(); }
            boolean enchantedSrg(ItemStack stack) { return stack.func_77948_v(); }
            boolean unrelated(OtherStack other) { return other.isItemEnchantable(); }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert_eq!(rewritten.source.matches("stack.isEnchantable()").count(), 2);
        assert_eq!(rewritten.source.matches("stack.isEnchanted()").count(), 2);
        assert!(rewritten.source.contains("other.isItemEnchantable()"));
        assert_eq!(rewritten.rewritten_methods, 4);
    }

    #[test]
    fn rewrites_legacy_repair_cost_getters_and_setters() {
        let source = r#"
            int getCost(ItemStack stack) { return stack.getRepairCost(); }
            int getCostSrg(ItemStack stack) { return stack.func_82838_A(); }
            void setCost(ItemStack stack, int value) { stack.setRepairCost(value); }
            void setCostSrg(ItemStack stack, int value) { stack.func_82841_c(Math.max(0, value)); }
            int unrelated(OtherStack other) { return other.getRepairCost(); }
            void unrelatedSet(OtherStack other, int value) { other.setRepairCost(value); }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert_eq!(
            rewritten.source.matches(
                "stack.getOrDefault(net.minecraft.core.component.DataComponents.REPAIR_COST, 0)"
            ).count(),
            2
        );
        assert!(rewritten.source.contains(
            "stack.set(net.minecraft.core.component.DataComponents.REPAIR_COST, (value))"
        ));
        assert!(rewritten.source.contains(
            "stack.set(net.minecraft.core.component.DataComponents.REPAIR_COST, (Math.max(0, value)))"
        ));
        assert!(rewritten.source.contains("other.getRepairCost()"));
        assert!(rewritten.source.contains("other.setRepairCost(value)"));
        assert_eq!(rewritten.rewritten_methods, 4);
    }

    #[test]
    fn rewrites_legacy_itemstack_damage_setters_through_item_hook() {
        let source = r#"
            void mutate(ItemStack stack, int damage) {
                stack.setItemDamage(Math.max(0, damage + 1));
                stack.func_77964_b(damage);
            }
            void unrelated(OtherStack other, int damage) {
                other.setItemDamage(damage);
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains(
            "legacyStackSetItemDamage(stack, (Math.max(0, damage + 1)))"
        ));
        assert!(rewritten.source.contains("legacyStackSetItemDamage(stack, (damage))"));
        assert!(rewritten.source.contains("other.setItemDamage(damage)"));
        assert!(rewritten.helper_methods.contains("legacyStackSetItemDamage"));
        assert_eq!(rewritten.rewritten_methods, 2);
    }

    #[test]
    fn rewrites_legacy_stack_damage_state_and_capability_queries() {
        let source = r#"
            boolean damaged(ItemStack stack) { return stack.isItemDamaged(); }
            boolean damagedSrg(ItemStack stack) { return stack.func_77951_h(); }
            boolean damageable(ItemStack stack) { return stack.isItemStackDamageable(); }
            boolean damageableSrg(ItemStack stack) { return stack.func_77984_f(); }
            boolean unrelated(OtherStack other) { return other.isItemDamaged(); }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert_eq!(rewritten.source.matches("stack.isDamaged()").count(), 2);
        assert_eq!(rewritten.source.matches("stack.isDamageableItem()").count(), 2);
        assert!(rewritten.source.contains("other.isItemDamaged()"));
        assert_eq!(rewritten.rewritten_methods, 4);
    }

    #[test]
    fn rewrites_split_stack_for_typed_receivers_and_preserves_unknown_calls() {
        let source = r#"
            ItemStack split(ItemStack stack, int amount) {
                ItemStack first = stack.splitStack(amount);
                ItemStack second = stack.func_77979_a(Math.min(2, amount));
                return first;
            }
            ItemStack unrelated(OtherStack other, int amount) {
                return other.splitStack(amount);
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains("stack.split(amount)"));
        assert!(rewritten.source.contains("stack.split(Math.min(2, amount))"));
        assert!(rewritten.source.contains("other.splitStack(amount)"));
        assert_eq!(rewritten.rewritten_methods, 2);
    }

    #[test]
    fn rewrites_full_stack_equality_for_two_typed_itemstack_arguments() {
        let source = r#"
            boolean same(ItemStack first, ItemStack second) {
                return ItemStack.areItemStacksEqual(first, second);
            }
            boolean sameQualified(ItemStack first, ItemStack second) {
                return net.minecraft.item.ItemStack.areItemStacksEqual(first, second);
            }
            boolean computed(ItemStack first, ItemStack second) {
                return ItemStack.areItemStacksEqual(first.copy(), second);
            }
            boolean unrelated(ItemStack first, OtherStack other) {
                return ItemStack.areItemStacksEqual(first, other);
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert_eq!(
            rewritten.source.matches(
                "net.minecraft.world.item.ItemStack.matches(first, second)"
            ).count(),
            2
        );
        assert!(rewritten.source.contains(
            "ItemStack.areItemStacksEqual(first.copy(), second)"
        ));
        assert!(rewritten.source.contains(
            "ItemStack.areItemStacksEqual(first, other)"
        ));
        assert_eq!(rewritten.rewritten_methods, 2);
    }

    #[test]
    fn preserves_null_semantics_for_typed_static_copy_itemstack_calls() {
        let source = r#"
            ItemStack copyOrNull(ItemStack stack) {
                return ItemStack.copyItemStack(stack);
            }
            ItemStack qualifiedCopy(ItemStack stack) {
                return net.minecraft.item.ItemStack.copyItemStack(stack);
            }
            ItemStack unsafeCopy(ItemStack stack, Supplier<ItemStack> supplier) {
                return ItemStack.copyItemStack(supplier.get());
            }
            ItemStack unrelated(OtherStack other) {
                return ItemStack.copyItemStack(other);
            }
        "#;
        let rewritten = rewrite_legacy_item_stack_accesses(source, &[]);
        assert!(rewritten.source.contains("(stack == null ? null : stack.copy())"));
        assert_eq!(rewritten.source.matches("(stack == null ? null : stack.copy())").count(), 2);
        assert!(rewritten.source.contains("ItemStack.copyItemStack(supplier.get())"));
        assert!(rewritten.source.contains("ItemStack.copyItemStack(other)"));
        assert_eq!(rewritten.rewritten_methods, 2);
    }

    #[test]
    fn extracts_and_rewrites_a_conditional_stack_limit_override() {
        let source = r#"
            public int getItemStackLimit(ItemStack stack) {
                if (stack.stackSize > 16) return 16;
                if (stack.getItemDamage() > 0) return 1;
                return 64;
            }
        "#;
        let recovered = recover_stack_limit_override(source).unwrap();
        assert_eq!(recovered.parameter_name, "stack");
        assert!(recovered.body.contains("stack.getCount() > 16"));
        assert!(recovered.body.contains("stack.getDamageValue() > 0"));
    }


    #[test]
    fn stack_limit_source_adapter_applies_shared_custom_name_rewrites() {
        let source = r#"
            public int getItemStackLimit(ItemStack stack) {
                if (stack.hasDisplayName()) {
                    stack.clearCustomName();
                    stack.setStackDisplayName("Mode " + stack.getCount());
                    stack.setTranslatableName("item.example.mode");
                }
                return stack.getCount() > 16 ? 16 : 64;
            }
        "#;
        let recovered = recover_stack_limit_override(source)
            .expect("typed ItemStack name operations should be adapted");
        assert!(recovered.body.contains("stack.hasCustomHoverName()"));
        assert!(recovered.body.contains("stack.resetHoverName()"));
        assert!(recovered.body.contains(
            "stack.setHoverName(net.minecraft.network.chat.Component.literal(\"Mode \" + stack.getCount()))"
        ));
        assert!(recovered.body.contains(
            "stack.setHoverName(net.minecraft.network.chat.Component.translatable(\"item.example.mode\"))"
        ));
    }

    #[test]
    fn stack_limit_recovery_translates_repair_cost_component_access() {
        let source = r#"
            public int getItemStackLimit(ItemStack stack) {
                int currentPenalty = stack.getRepairCost();
                stack.setRepairCost(Math.max(0, currentPenalty + 1));
                return stack.getCount() > 16 ? 16 : 64;
            }
        "#;
        let recovered = recover_stack_limit_override(source)
            .expect("supported stack-sensitive getter with repair-cost updates");
        assert!(recovered.body.contains(
            "stack.getOrDefault(net.minecraft.core.component.DataComponents.REPAIR_COST, 0)"
        ));
        assert!(recovered.body.contains(
            "stack.set(net.minecraft.core.component.DataComponents.REPAIR_COST, (Math.max(0, currentPenalty + 1)))"
        ));
        assert_eq!(recovered.rewritten_methods, 2);
    }

    #[test]
    fn stack_limit_recovery_carries_item_specific_damage_setter_helper() {
        let source = r#"
            public int getItemStackLimit(ItemStack stack) {
                if (stack.getItemDamage() > 0) {
                    stack.setItemDamage(Math.max(0, stack.getItemDamage() - 1));
                }
                return 16;
            }
        "#;
        let recovered = recover_stack_limit_override(source)
            .expect("supported stack-sensitive getter with item damage mutation");
        assert!(recovered.body.contains(
            "legacyStackSetItemDamage(stack, (Math.max(0, stack.getDamageValue() - 1)))"
        ));
        assert!(recovered.helper_methods.contains("legacyStackSetItemDamage"));
    }

    #[test]
    fn refuses_stack_limit_adapter_with_unsupported_static_stack_copy() {
        let complex_argument = r#"
            public int getItemStackLimit(ItemStack stack) {
                Supplier<ItemStack> supplier = null;
                ItemStack copy = ItemStack.copyItemStack(supplier.get());
                return copy.getCount() > 16 ? 16 : 64;
            }
        "#;
        let unrelated_argument = r#"
            public int getItemStackLimit(ItemStack stack) {
                OtherStack other = new OtherStack();
                ItemStack copy = ItemStack.copyItemStack(other);
                return copy.getCount() > 16 ? 16 : 64;
            }
        "#;
        assert!(recover_stack_limit_override(complex_argument).is_none());
        assert!(recover_stack_limit_override(unrelated_argument).is_none());
    }

    #[test]
    fn refuses_stack_limit_adapter_with_unrelated_stack_method_receiver() {
        let source = r#"
            public int getItemStackLimit(ItemStack stack) {
                OtherStack other = new OtherStack();
                other.setRepairCost(4);
                return stack.getCount() > 16 ? 16 : 64;
            }
        "#;
        assert!(recover_stack_limit_override(source).is_none());
    }

    #[test]
    fn refuses_stack_limit_bodies_that_depend_on_unported_class_members() {
        let helper_call = r#"
            public int getItemStackLimit(ItemStack stack) {
                return recoverLimit(stack);
            }
        "#;
        let instance_field = r#"
            private int customLimit = 16;
            public int getItemStackLimit(ItemStack stack) {
                return Math.min(stack.getCount(), this.customLimit);
            }
        "#;
        assert!(recover_stack_limit_override(helper_call).is_none());
        assert!(recover_stack_limit_override(instance_field).is_none());
    }

    #[test]
    fn extracts_srg_stack_limit_override_and_zero_argument_signature() {
        let srg = "public int func_77639_j(ItemStack held) { return held.stackSize > 1 ? 16 : 64; }";
        let recovered = recover_stack_limit_override(srg).unwrap();
        assert_eq!(recovered.parameter_name, "held");
        assert!(recovered.body.contains("held.getCount()"));
        let zero_arg = "public int getItemStackLimit() { return 32; }";
        assert!(recover_stack_limit_override(zero_arg).is_none(), "constant getter should use stacksTo");
    }
}
