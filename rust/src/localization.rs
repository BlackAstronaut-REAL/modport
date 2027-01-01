use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone, Default)]
pub struct LocalizationCatalog {
    names: BTreeMap<String, String>,
    descriptions: BTreeMap<String, Vec<String>>,
}

impl LocalizationCatalog {
    pub fn load(roots: &[PathBuf], field_registry_map: &BTreeMap<String, BTreeSet<String>>) -> Self {
        let mut catalog = Self::default();
        for root in roots {
            if !root.is_dir() { continue; }
            let mut paths: Vec<PathBuf> = WalkDir::new(root)
                .follow_links(false).into_iter()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().is_file())
                .map(|entry| entry.into_path()).collect();
            paths.sort();

            for path in &paths {
                let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else { continue };
                let lower_name = file_name.to_ascii_lowercase();
                if lower_name.ends_with(".lang") {
                    let english = path.file_stem().and_then(|stem| stem.to_str())
                        .is_some_and(|stem| stem.eq_ignore_ascii_case("en_us"));
                    if !english { continue; }
                    let Ok(bytes) = fs::read(path) else { continue };
                    for line in String::from_utf8_lossy(&bytes).lines() {
                        let line = line.trim_start_matches('\u{feff}').trim();
                        if line.is_empty() || line.starts_with('#') { continue; }
                        if let Some((key, value)) = line.split_once('=') { catalog.add(key, value); }
                    }
                } else if lower_name == "en_us.json" {
                    let Ok(bytes) = fs::read(path) else { continue };
                    let Ok(payload) = serde_json::from_slice::<Value>(&bytes) else { continue };
                    if let Some(entries) = payload.as_object() {
                        for (key, value) in entries {
                            if let Some(value) = value.as_str() { catalog.add(key, value); }
                        }
                    }
                }
            }

            // Legacy mods often put English names directly in LanguageRegistry calls.
            for path in paths.iter().filter(|path| {
                path.extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java"))
            }) {
                let Ok(bytes) = fs::read(path) else { continue };
                catalog.add_java_localizations(&String::from_utf8_lossy(&bytes), field_registry_map);
            }
        }
        // Compiled-only mods keep their English names in LanguageRegistry bytecode calls.
        if let Ok(index) = crate::discovery::compiled_registry::scan_compiled_registrations(roots) {
            for (registry, display) in &index.registry_display_names {
                catalog.add(&format!("item.{registry}.name"), display);
                catalog.add(&format!("block.{registry}.name"), display);
                catalog.add(&format!("entity.{registry}.name"), display);
                catalog.add(registry, display);
            }
        }
        catalog
    }

    fn add(&mut self, translation_key: &str, value: &str) {
        let clean_value = value.trim();
        let lowered = translation_key.trim().to_ascii_lowercase();
        if clean_value.is_empty() || lowered.is_empty() { return; }

        self.names.entry(lowered.clone()).or_insert_with(|| clean_value.to_owned());
        self.names.entry(compact_registry(&lowered)).or_insert_with(|| clean_value.to_owned());

        let mut tokens: Vec<String> = lowered.split(|ch| ch == '.' || ch == ':')
            .filter(|token| !token.is_empty()).map(str::to_owned).collect();
        let is_description = tokens.iter().any(|token| {
            matches!(token.as_str(), "desc" | "description" | "tooltip" | "info")
        });
        if tokens.last().is_some_and(|token| {
            matches!(token.as_str(), "name" | "desc" | "description" | "tooltip")
        }) { tokens.pop(); }

        let ignored = ["item", "tile", "block", "entity", "biome", "dimension", "tooltip"];
        let candidates: Vec<&str> = tokens.iter().map(String::as_str)
            .filter(|token| !ignored.contains(token)).collect();
        if !is_description {
            for candidate in candidates.iter().rev().take(3) {
                self.names.entry((*candidate).to_owned()).or_insert_with(|| clean_value.to_owned());
                self.names.entry(compact_registry(candidate)).or_insert_with(|| clean_value.to_owned());
            }
        } else {
            for candidate in candidates.iter().rev().take(2) {
                let key = compact_registry(candidate);
                if key.is_empty() { continue; }
                let values = self.descriptions.entry(key).or_default();
                if !values.iter().any(|value| value == clean_value) { values.push(clean_value.to_owned()); }
            }
        }
    }

    fn add_java_localizations(&mut self, source: &str, field_registry_map: &BTreeMap<String, BTreeSet<String>>) {
        let add_name = crate::parsing::regex_cache::cached_regex(
            r#"(?s)\baddNameForObject\s*\(\s*([A-Za-z_$][\w$]*)\s*,\s*["'](?:en_US|en_us)["']\s*,\s*["']((?:\\.|[^"'\\])*)["']\s*\)"#
        ).expect("addNameForObject regex");
        for capture in add_name.captures_iter(source) {
            let display = decode_java_string(&capture[2]);
            if let Some(registries) = field_registry_map.get(&capture[1]) {
                for registry in registries {
                    self.add(&format!("item.{registry}.name"), &display);
                    self.add(&format!("block.{registry}.name"), &display);
                    self.add(&format!("entity.{registry}.name"), &display);
                    self.add(registry, &display);
                }
            }
        }

        let add_string = crate::parsing::regex_cache::cached_regex(
            r#"(?s)\baddStringLocalization\s*\(\s*["']([^"']+)["']\s*,\s*["'](?:en_US|en_us)["']\s*,\s*["']((?:\\.|[^"'\\])*)["']\s*\)"#
        ).expect("addStringLocalization regex");
        for capture in add_string.captures_iter(source) {
            self.add(&capture[1], &decode_java_string(&capture[2]));
        }
    }

    /// Display name registered for exactly this registry id (no suffix guessing).
    pub fn exact_name(&self, registry: &str) -> Option<String> {
        self.names.get(&compact_registry(registry)).cloned()
    }

    pub fn translated_name(&self, registry: &str, fallback: &str) -> String {
        let compact = compact_registry(registry);
        let mut candidates = vec![compact.clone()];
        for suffix in ["ingot", "ore", "block", "item", "tool", "sword", "staff", "bow",
            "helmet", "chestplate", "leggings", "boots"] {
            if compact.ends_with(suffix) && compact.len() > suffix.len() {
                candidates.push(compact[..compact.len() - suffix.len()].to_owned());
            }
        }
        for candidate in candidates {
            if let Some(value) = self.names.get(&candidate) { return value.clone(); }
        }
        fallback.to_owned()
    }

    pub fn descriptions(&self, registry: &str) -> Vec<String> {
        let compact = compact_registry(registry);
        let mut candidates = vec![compact.clone()];
        for suffix in ["ingot", "ore", "block", "item", "tool", "sword", "staff", "bow",
            "helmet", "chestplate", "leggings", "boots"] {
            if compact.ends_with(suffix) && compact.len() > suffix.len() {
                candidates.push(compact[..compact.len() - suffix.len()].to_owned());
            }
        }
        let mut result = Vec::new();
        for candidate in candidates {
            if let Some(values) = self.descriptions.get(&candidate) {
                for value in values {
                    if !result.contains(value) { result.push(value.clone()); }
                }
            }
        }
        result
    }

    pub fn extract_tooltips(source: &str) -> Vec<String> {
        let calls = crate::parsing::regex_cache::cached_regex(r#"(?s)\b(?:tooltip|list|par\d+List)\s*\.\s*add\s*\((.*?)\)\s*;"#)
            .expect("tooltip call regex");
        let literals = crate::parsing::regex_cache::cached_regex(r#""((?:\\.|[^"\\])*)""#).expect("Java string regex");
        let formatting = [
            ("BLACK", "§0"), ("DARK_BLUE", "§1"), ("DARK_GREEN", "§2"), ("DARK_AQUA", "§3"),
            ("DARK_RED", "§4"), ("DARK_PURPLE", "§5"), ("GOLD", "§6"), ("GRAY", "§7"),
            ("DARK_GRAY", "§8"), ("BLUE", "§9"), ("GREEN", "§a"), ("AQUA", "§b"),
            ("RED", "§c"), ("LIGHT_PURPLE", "§d"), ("YELLOW", "§e"), ("WHITE", "§f"),
            ("BOLD", "§l"), ("STRIKETHROUGH", "§m"), ("UNDERLINE", "§n"),
            ("ITALIC", "§o"), ("RESET", "§r"),
        ];
        let mut result = Vec::new();
        for call in calls.captures_iter(source) {
            let expression = call.get(1).map(|value| value.as_str()).unwrap_or("");
            let mut value = String::new();
            for (name, code) in formatting {
                let pattern = format!(
                    r"\b(?:TextFormatting|EnumChatFormatting|ChatFormatting|Formatting)\.{name}\b"
                );
                if crate::parsing::regex_cache::cached_regex(&pattern).is_ok_and(|regex| regex.is_match(expression)) {
                    value.push_str(code);
                }
            }
            for literal in literals.captures_iter(expression) {
                value.push_str(&decode_java_string(&literal[1]));
            }
            let value = value.trim().to_owned();
            if !value.is_empty() && !result.contains(&value) { result.push(value); }
        }
        result
    }

    pub fn item_information(&self, source: &str, registry: &str) -> Vec<String> {
        let mut result = Self::extract_tooltips(source);
        for description in self.descriptions(registry) {
            if !result.contains(&description) { result.push(description); }
        }
        result
    }
}


#[derive(Debug, Clone, Default)]
pub struct CustomCreativeTab {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Default)]
pub struct CreativeTabCatalog {
    class_tabs: BTreeMap<String, String>,
    class_parents: BTreeMap<String, String>,
    class_custom_tabs: BTreeMap<String, String>,
    custom_fields: BTreeMap<String, String>,
    /// Static item-holder fields explicitly accepted by modern tab builders.
    pub custom_item_fields: BTreeMap<String, BTreeSet<String>>,
    pub custom_tabs: BTreeMap<String, CustomCreativeTab>,
}

impl CreativeTabCatalog {
    pub fn load(roots: &[PathBuf]) -> Self {
        let mut catalog = Self::default();
        let mut class_bodies = Vec::<(String, String)>::new();
        let class_header = crate::parsing::regex_cache::cached_regex(
            r"\bclass\s+([A-Za-z_$][\w$]*)(?:\s+extends\s+([A-Za-z_$][\w.$]*))?"
        ).expect("Java class header regex");

        for root in roots {
            if !root.is_dir() { continue; }
            let mut paths: Vec<PathBuf> = WalkDir::new(root)
                .follow_links(false).into_iter()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().is_file())
                .map(|entry| entry.into_path()).collect();
            paths.sort();
            for path in paths.iter().filter(|path| {
                path.extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java"))
            }) {
                let Ok(bytes) = fs::read(path) else { continue };
                let source = String::from_utf8_lossy(&bytes);
                let Some(class_name) = path.file_stem().and_then(|value| value.to_str()) else { continue };
                // A source file may contain several package-private classes;
                // inspect each class body separately to avoid leaking one class's
                // creative tab into its siblings.
                for capture in class_header.captures_iter(&source) {
                    let child = capture.get(1).map(|value| value.as_str()).unwrap_or(class_name);
                    let parent = capture.get(2).map(|value| value.as_str()).unwrap_or("");
                    if !parent.is_empty() {
                        catalog.class_parents.insert(child.to_owned(), simple_java_name(parent));
                    }
                    let header_end = capture.get(0).map(|value| value.end()).unwrap_or(0);
                    if let Some(open_index) = source[header_end..].find('{').map(|offset| header_end + offset) {
                        if let Ok((body, _)) = crate::source::java::extract_balanced(&source, open_index, '{', '}') {
                            if let Some(tab) = direct_creative_tab(&body) {
                                catalog.class_tabs.entry(child.to_owned()).or_insert(tab);
                            }
                            class_bodies.push((child.to_owned(), body));
                        }
                    }
                }
            }
        }

        // Legacy custom tabs commonly look like:
        //   public static final CreativeTabs RUBY = new CreativeTabs("ruby") { ... };
        // Some mods wrap CreativeTabs in a named subclass whose constructor calls
        // super("ruby"). Recover both forms before resolving item field references.
        let tab_super = crate::parsing::regex_cache::cached_regex(
            r#"(?s)\bsuper\s*\(\s*"([^"]+)"\s*\)"#
        ).expect("custom creative tab constructor regex");
        let legacy_tab_field = crate::parsing::regex_cache::cached_regex(
            r#"\b(?:CreativeTabs?|CreativeModeTab)\s+([A-Za-z_$][\w$]*)\s*=\s*new\s+(?:[A-Za-z_$][\w$.]*\.)?(?:CreativeTabs?|CreativeModeTab)\s*\(\s*"([^"]+)""#
        ).expect("legacy creative tab field regex");
        let legacy_tab_wrapper = crate::parsing::regex_cache::cached_regex(
            r#"\b[A-Za-z_$][\w$.<>?]*\s+([A-Za-z_$][\w$]*)\s*=\s*new\s+([A-Za-z_$][\w$.]*)\s*\("#
        ).expect("wrapped creative tab field regex");
        let modern_tab_field = crate::parsing::regex_cache::cached_regex(
            r#"\b([A-Za-z_$][\w$]*)\s*=\s*[A-Za-z_$][\w$.]*register\s*\(\s*"([^"]+)"\s*,[\s\S]{0,500}?\bCreativeModeTab\.builder\s*\("#
        ).expect("modern creative tab registration regex");
        let accepted_item_field = crate::parsing::regex_cache::cached_regex(
            r"\boutput\s*\.\s*accept\s*\(\s*(?:new\s+ItemStack\s*\(\s*)?(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)"
        ).expect("creative tab accepted item field regex");
        // DeferredRegister holders are commonly accepted through .get(). Keep
        // that accessor outside the captured field name (otherwise the generic
        // expression below greedily records "get" instead of the holder field).
        let accepted_item_holder_field = crate::parsing::regex_cache::cached_regex(
            r"\boutput\s*\.\s*accept\s*\(\s*(?:new\s+ItemStack\s*\(\s*)?(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\.\s*get\s*\(\s*\)"
        ).expect("creative tab accepted registered item field regex");
        let literal_tab_title = crate::parsing::regex_cache::cached_regex(
            r#"(?s)\.title\s*\(\s*Component\.literal\s*\(\s*"((?:\\.|[^"\\])*)""#
        ).expect("creative tab literal title regex");
        let registry_tab_field = crate::parsing::regex_cache::cached_regex(
            r#"\b([A-Za-z_$][\w$]*)\s*=\s*CreativeTabRegistry\.register\s*\(\s*"([^"]+)""#
        ).expect("legacy creative tab registry regex");

        let mut custom_tab_classes = BTreeMap::<String, String>::new();
        for (class_name, body) in &class_bodies {
            let parent_is_tab = catalog.class_parents.get(class_name).is_some_and(|parent| {
                parent.ends_with("CreativeTabs") || parent.ends_with("CreativeTab")
                    || parent.ends_with("CreativeModeTab")
            });
            if parent_is_tab {
                if let Some(capture) = tab_super.captures(body) {
                    if let Some(raw_id) = capture.get(1).map(|value| value.as_str()) {
                        if let Some(id) = normalize_custom_tab_id(raw_id) {
                            custom_tab_classes.insert(class_name.clone(), id.clone());
                            catalog.custom_tabs.entry(id.clone()).or_insert_with(|| CustomCreativeTab {
                                title: creative_tab_display_title(&id),
                                id,
                            });
                        }
                    }
                }
            }
        }

        let mut pending_custom_item_fields = BTreeMap::<String, BTreeSet<String>>::new();
        let mut pending_custom_tab_titles = BTreeMap::<String, String>::new();
        for (owner, body) in &class_bodies {
            let mut register_field = |field: &str, raw_id: &str| {
                let Some(id) = normalize_custom_tab_id(raw_id) else { return };
                catalog.custom_fields.entry(format!("{owner}.{field}")).or_insert(id.clone());
                catalog.custom_fields.entry(field.to_owned()).or_insert(id.clone());
                catalog.custom_tabs.entry(id.clone()).or_insert_with(|| CustomCreativeTab {
                    title: creative_tab_display_title(&id),
                    id,
                });
            };

            for capture in legacy_tab_field.captures_iter(body) {
                register_field(&capture[1], &capture[2]);
            }
            for capture in legacy_tab_wrapper.captures_iter(body) {
                let wrapper = simple_java_name(&capture[2]);
                if let Some(id) = custom_tab_classes.get(&wrapper) {
                    register_field(&capture[1], id);
                }
            }
            for capture in modern_tab_field.captures_iter(body) {
                let field = capture.get(1).map(|value| value.as_str()).unwrap_or("");
                let id = normalize_custom_tab_id(&capture[2]);
                register_field(field, &capture[2]);

                // Modern tabs own their item list in displayItems(), unlike legacy
                // items which carry an individual setCreativeTab() call.
                let registration_end = capture.get(0).map(|value| value.end()).unwrap_or(0);
                let remaining = &body[registration_end..];
                let next_registration = modern_tab_field.find(remaining)
                    .map(|matched| matched.start())
                    .unwrap_or(remaining.len());
                let this_registration = &remaining[..next_registration];
                if let Some(id) = id.as_ref() {
                    if let Some(title) = literal_tab_title.captures(this_registration)
                        .and_then(|capture| capture.get(1))
                        .map(|value| decode_java_string(value.as_str()))
                    {
                        pending_custom_tab_titles.insert(id.clone(), title);
                    }
                }
                if let Some(relative_display) = this_registration.find(".displayItems") {
                    let display_marker = registration_end + relative_display;
                    if let Some(relative_open) = body[display_marker..].find('(') {
                        let open = display_marker + relative_open;
                        if let Ok((display_body, _)) = crate::source::java::extract_balanced(
                            body, open, '(', ')'
                        ) {
                            if let Some(id) = id {
                                let fields = pending_custom_item_fields.entry(id).or_default();
                                for accepted in accepted_item_holder_field.captures_iter(&display_body) {
                                    if let Some(field) = accepted.get(1) {
                                        fields.insert(field.as_str().to_owned());
                                    }
                                }
                                for accepted in accepted_item_field.captures_iter(&display_body) {
                                    if let Some(field) = accepted.get(1) {
                                        // The generic matcher sees the trailing method name in
                                        // holder.get(); the dedicated matcher above recovers the
                                        // actual registry-holder field.
                                        if field.as_str() != "get" {
                                            fields.insert(field.as_str().to_owned());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for capture in registry_tab_field.captures_iter(body) {
                register_field(&capture[1], &capture[2]);
            }
        }

        for (id, fields) in pending_custom_item_fields {
            catalog.custom_item_fields.entry(id).or_default().extend(fields);
        }
        for (id, title) in pending_custom_tab_titles {
            if let Some(tab) = catalog.custom_tabs.get_mut(&id) {
                tab.title = title;
            }
        }

        // Compiled-only inputs (including original jars) have no Java source to
        // inspect. Recover the same tab declarations and item references from
        // their class-file constructor/field bytecode before source overrides.
        scan_compiled_creative_tabs(&mut catalog, roots);

        // Resolve custom tab selections from both constructor calls and
        // getCreativeTab() overrides, then propagate them through inheritance.
        for (class_name, body) in &class_bodies {
            if let Some(tab) = direct_custom_creative_tab(body, &catalog.custom_fields) {
                catalog.class_custom_tabs.insert(class_name.clone(), tab);
            }
        }

        for _ in 0..24 {
            let mut additions = Vec::new();
            for (child, parent) in &catalog.class_parents {
                if catalog.class_tabs.contains_key(child) { continue; }
                if let Some(tab) = catalog.class_tabs.get(parent) {
                    additions.push((child.clone(), tab.clone()));
                }
            }
            if additions.is_empty() { break; }
            for (child, tab) in additions {
                catalog.class_tabs.entry(child).or_insert(tab);
            }
        }
        for _ in 0..24 {
            let mut additions = Vec::new();
            for (child, parent) in &catalog.class_parents {
                if catalog.class_custom_tabs.contains_key(child) { continue; }
                if let Some(tab) = catalog.class_custom_tabs.get(parent) {
                    additions.push((child.clone(), tab.clone()));
                }
            }
            if additions.is_empty() { break; }
            for (child, tab) in additions {
                catalog.class_custom_tabs.entry(child).or_insert(tab);
            }
        }
        catalog
    }

    /// Resolve a source-defined tab selected by an item or inherited from its parent.
    /// Vanilla selections remain handled by resolve() so existing MCreator behavior
    /// continues to use its supported tab names.
    pub fn resolve_custom(&self, class_name: &str, source_text: &str) -> Option<String> {
        if let Some(tab) = direct_custom_creative_tab(source_text, &self.custom_fields) {
            return Some(tab);
        }
        let mut current = simple_java_name(class_name);
        let mut visited = BTreeSet::new();
        for _ in 0..24 {
            if current.is_empty() || !visited.insert(current.clone()) { break; }
            if let Some(tab) = self.class_custom_tabs.get(&current) {
                return Some(tab.clone());
            }
            let Some(parent) = self.class_parents.get(&current) else { break };
            current = parent.clone();
        }
        None
    }

    pub fn resolve(&self, class_name: &str, source_text: &str) -> Option<String> {
        if let Some(tab) = direct_creative_tab(source_text) {
            return Some(tab);
        }
        let mut current = simple_java_name(class_name);
        let mut visited = BTreeSet::new();
        for _ in 0..24 {
            if current.is_empty() || !visited.insert(current.clone()) { break; }
            if let Some(tab) = self.class_tabs.get(&current) {
                return Some(tab.clone());
            }
            let Some(parent) = self.class_parents.get(&current) else { break };
            current = parent.clone();
        }
        None
    }
}

fn normalize_custom_tab_id(value: &str) -> Option<String> {
    let tail = value.trim().rsplit(|ch| matches!(ch, ':' | '.' | '/')).next().unwrap_or(value.trim());
    let mut id = String::new();
    let mut separator = false;
    let mut previous = None;
    for ch in tail.chars() {
        if ch.is_ascii_alphanumeric() {
            // CamelCase legacy tab labels should become stable registry ids too.
            if ch.is_ascii_uppercase()
                && previous.is_some_and(|prior: char| prior.is_ascii_lowercase() || prior.is_ascii_digit())
            {
                separator = true;
            }
            if separator && !id.is_empty() { id.push('_'); }
            id.push(ch.to_ascii_lowercase());
            separator = false;
            previous = Some(ch);
        } else {
            separator = true;
            previous = Some(ch);
        }
    }
    (!id.is_empty()).then_some(id)
}

fn creative_tab_display_title(id: &str) -> String {
    id.split(|ch| ch == '_' || ch == '-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn direct_custom_creative_tab(source: &str, fields: &BTreeMap<String, String>) -> Option<String> {
    let assignment = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b(?:setCreativeTab|func_77637_a|func_149647_a)\s*\(\s*([A-Za-z_$][\w.$]*)"
    ).ok()?;
    let returned = crate::parsing::regex_cache::cached_regex(
        r"(?s)\bgetCreativeTabs?\s*\([^)]*\)\s*\{[^}]*?\breturn\s+([A-Za-z_$][\w.$]*)"
    ).ok()?;
    let reference = assignment.captures(source).or_else(|| returned.captures(source))?
        .get(1)?.as_str();
    if let Some(id) = fields.get(reference) {
        return Some(id.clone());
    }
    let parts: Vec<&str> = reference.split('.').collect();
    if parts.len() >= 2 {
        let qualified = format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        if let Some(id) = fields.get(&qualified) {
            return Some(id.clone());
        }
    }
    fields.get(parts.last().copied().unwrap_or(reference)).cloned()
}

fn simple_java_name(value: &str) -> String {
    value.rsplit(|ch| ch == '.' || ch == '/').next().unwrap_or(value).trim().to_owned()
}

fn is_creative_tab_type(value: &str) -> bool {
    matches!(
        simple_java_name(value).as_str(),
        "CreativeTabs" | "CreativeTab" | "CreativeModeTab"
    )
}

fn is_creative_tab_descriptor(value: &str) -> bool {
    value.contains("CreativeTabs") || value.contains("CreativeTab")
}

fn compiled_ldc_string(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => instruction.operands.first().map(|value| *value as u16),
        0x13 | 0x14 if instruction.operands.len() >= 2 => {
            Some(u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]))
        }
        _ => None,
    }?;
    match class.constant(index)? {
        crate::bytecode::ConstantValue::String(value) => Some(value),
        _ => None,
    }
}

fn compiled_new_class(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    if instruction.opcode != 0xbb || instruction.operands.len() < 2 { return None; }
    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    class.class_name(index).map(simple_java_name)
}

fn compiled_constructor_tab_id(class: &crate::bytecode::ClassFile) -> Option<String> {
    let parent = class.super_name()?;
    if !is_creative_tab_type(parent) { return None; }
    for method in class.methods.iter().filter(|method| method.name == "<init>") {
        let Some(code) = &method.code else { continue };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue };
        let mut last_string = None;
        for instruction in &instructions {
            if let Some(value) = compiled_ldc_string(class, instruction) {
                last_string = Some(value);
            }
            if instruction.opcode != 0xb7 || instruction.operands.len() < 2 { continue; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((owner, name, descriptor)) = class.member_reference(index) else { continue };
            if name == "<init>"
                && simple_java_name(&owner) == simple_java_name(parent)
                && descriptor.contains("Ljava/lang/String;")
            {
                if let Some(id) = last_string.as_deref().and_then(normalize_custom_tab_id) {
                    return Some(id);
                }
            }
        }
    }
    None
}

fn compiled_custom_tab_field_reference(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
    fields: &BTreeMap<String, String>,
) -> Option<String> {
    if instruction.opcode != 0xb2 || instruction.operands.len() < 2 { return None; }
    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    let (owner, field, descriptor) = class.member_reference(index)?;
    let qualified = format!("{}.{}", simple_java_name(&owner), field);
    fields.get(&qualified).or_else(|| {
        is_creative_tab_descriptor(&descriptor).then(|| fields.get(&field)).flatten()
    }).cloned()
}

fn scan_compiled_creative_tabs(catalog: &mut CreativeTabCatalog, roots: &[PathBuf]) {
    let Ok(index) = crate::discovery::compiled_registry::scan_compiled_registrations(roots) else { return };
    let mut classes: Vec<_> = index.parsed_classes.iter().collect();
    classes.sort_by(|(left, _), (right, _)| left.cmp(right));

    let mut compiled_tab_classes = BTreeMap::<String, String>::new();
    for (_, class) in &classes {
        let Some(class_name) = class.this_name().map(simple_java_name) else { continue };
        if let Some(parent) = class.super_name() {
            catalog.class_parents.entry(class_name.clone())
                .or_insert_with(|| simple_java_name(parent));
        }
        if let Some(id) = compiled_constructor_tab_id(class) {
            compiled_tab_classes.insert(class_name, id.clone());
            catalog.custom_tabs.entry(id.clone()).or_insert_with(|| CustomCreativeTab {
                title: creative_tab_display_title(&id),
                id,
            });
        }
    }

    // Resolve static CreativeTabs fields from their initializer bytecode.
    // Handles anonymous class instances, named subclasses which call super(String),
    // and registry helper calls.
    for (_, class) in &classes {
        for method in &class.methods {
            let Some(code) = &method.code else { continue };
            let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue };
            let mut new_tab_class: Option<String> = None;
            let mut last_string: Option<String> = None;
            for instruction in &instructions {
                if let Some(value) = compiled_new_class(class, instruction) {
                    new_tab_class = Some(value);
                }
                if let Some(value) = compiled_ldc_string(class, instruction) {
                    last_string = Some(value);
                }
                if instruction.opcode != 0xb3 || instruction.operands.len() < 2 { continue; }
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((owner, field, descriptor)) = class.member_reference(index) else { continue };
                let declared_class = descriptor.strip_prefix('L')
                    .and_then(|value| value.strip_suffix(';'))
                    .map(simple_java_name);
                let declared_tab = is_creative_tab_descriptor(&descriptor)
                    || declared_class.as_ref().is_some_and(|name| compiled_tab_classes.contains_key(name));
                if declared_tab {
                    let id = new_tab_class.as_ref()
                        .and_then(|name| compiled_tab_classes.get(name).cloned())
                        .or_else(|| declared_class.as_ref().and_then(|name| compiled_tab_classes.get(name).cloned()))
                        .or_else(|| last_string.as_deref().and_then(normalize_custom_tab_id));
                    if let Some(id) = id {
                        let simple_owner = simple_java_name(&owner);
                        catalog.custom_fields.entry(format!("{simple_owner}.{field}"))
                            .or_insert(id.clone());
                        catalog.custom_fields.entry(field).or_insert(id.clone());
                        catalog.custom_tabs.entry(id.clone()).or_insert_with(|| CustomCreativeTab {
                            title: creative_tab_display_title(&id),
                            id,
                        });
                    }
                }
                new_tab_class = None;
                last_string = None;
            }
        }
    }

    // Recover item -> custom-tab references from getstatic; setCreativeTab()
    // bytecode sequences. This supports compiled-only legacy jars.
    for (_, class) in &classes {
        let Some(class_name) = class.this_name().map(simple_java_name) else { continue };
        for method in &class.methods {
            let Some(code) = &method.code else { continue };
            let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue };
            let getter = matches!(method.name.as_str(), "getCreativeTab" | "getCreativeTabs");
            for (instruction_index, instruction) in instructions.iter().enumerate() {
                let mut selected = None;
                if getter && instruction.opcode == 0xb2 {
                    selected = compiled_custom_tab_field_reference(class, instruction, &catalog.custom_fields);
                } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                    && instruction.operands.len() >= 2
                {
                    let method_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((_, name, _)) = class.member_reference(method_index) else { continue };
                    if !matches!(name.as_str(), "setCreativeTab" | "func_77637_a" | "func_149647_a") {
                        continue;
                    }
                    let start = instruction_index.saturating_sub(4);
                    selected = instructions[start..instruction_index].iter().rev()
                        .find_map(|previous| compiled_custom_tab_field_reference(
                            class, previous, &catalog.custom_fields
                        ));
                }
                if let Some(tab) = selected {
                    catalog.class_custom_tabs.entry(class_name.clone()).or_insert(tab);
                    break;
                }
            }
        }
    }
}

fn direct_creative_tab(source: &str) -> Option<String> {
    let pattern = crate::parsing::regex_cache::cached_regex(
        r"\b(?:setCreativeTab|func_77637_a|func_149647_a)\s*\(\s*(?:CreativeTabs|CreativeModeTabs)\.([A-Za-z_$][\w$]*)"
    ).ok()?;
    let field = pattern.captures(source)?.get(1)?.as_str();
    Some(match field {
        "field_78030_b" | "tabBlock" | "BUILDING_BLOCKS" => "BUILDING_BLOCKS",
        "field_78031_c" | "tabDecorations" | "NATURAL_BLOCKS" => "DECORATIONS",
        "field_78028_d" | "tabRedstone" | "REDSTONE_BLOCKS" => "REDSTONE",
        "field_78029_e" | "tabTransport" | "FUNCTIONAL_BLOCKS" => "TRANSPORTATION",
        "field_78026_f" | "field_78027_g" | "field_78036_m" | "tabMisc" => "MISC",
        "SPAWN_EGGS" => "SPAWN_EGGS",
        "field_78039_h" | "tabFood" | "FOOD_AND_DRINKS" => "FOOD",
        "field_78040_i" | "tabTools" | "TOOLS_AND_UTILITIES" => "TOOLS",
        "field_78037_j" | "tabCombat" | "COMBAT" => "COMBAT",
        "field_78038_k" | "tabBrewing" => "BREWING",
        "field_78035_l" | "tabMaterials" | "INGREDIENTS" => "MATERIALS",
        "OP_BLOCKS" => "OP_BLOCKS",
        _ => return None,
    }.to_owned())
}


/// Convert Forge 1.12 language keys into the namespaced keys used by modern
/// registries. The source language file is kept as input data; generated output
/// receives the target keys so effects, enchantments, menus and tabs render
/// names instead of their registry identifiers.
/// Entity types are registered under lowercase paths (`Bomb-Omb` -> `bomb_omb`, `AttackSquid` -> `attack_squid`
/// but `CaterKiller` -> `caterkiller`), so each legacy entity name gets every plausible registry spelling.
fn entity_registry_variants(name: &str) -> Vec<String> {
    let sanitize = |text: &str| -> String {
        text.trim().to_ascii_lowercase().chars()
            .map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' { ch } else { '_' })
            .collect()
    };
    let mut split = String::new();
    let mut previous_lower = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_uppercase() && previous_lower { split.push('_'); }
        previous_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        split.push(ch);
    }
    let mut variants = vec![sanitize(name)];
    let snake = sanitize(&split);
    if !variants.contains(&snake) { variants.push(snake); }
    variants
}

fn migrated_language_key(key: &str, source_mod_id: &str, target_mod_id: &str) -> Option<String> {
    let key = key.trim();
    if key.is_empty() { return None; }
    let source_prefix = format!("{source_mod_id}.");
    let strip_source = |value: &str| {
        value.strip_prefix(&source_prefix).unwrap_or(value).to_owned()
    };

    if let Some(id) = key.strip_prefix("itemGroup.") {
        return Some(format!("itemGroup.{target_mod_id}.{}", strip_source(id)));
    }
    if let Some(rest) = key.strip_prefix("item.") {
        if let Some(id) = rest.strip_suffix(".name") {
            return Some(format!("item.{target_mod_id}.{}", strip_source(id)));
        }
        if let Some(id) = rest.strip_suffix(".desc")
            .or_else(|| rest.strip_suffix(".description"))
            .or_else(|| rest.strip_suffix(".tooltip")) {
            return Some(format!("item.{target_mod_id}.{}.description", strip_source(id)));
        }
    }
    if let Some(rest) = key.strip_prefix("tile.") {
        if let Some(id) = rest.strip_suffix(".name") {
            return Some(format!("block.{target_mod_id}.{}", strip_source(id)));
        }
    }
    if let Some(rest) = key.strip_prefix("block.") {
        if let Some(id) = rest.strip_suffix(".name") {
            return Some(format!("block.{target_mod_id}.{}", strip_source(id)));
        }
    }
    if let Some(rest) = key.strip_prefix("entity.") {
        if let Some(id) = rest.strip_suffix(".name") {
            return Some(format!("entity.{target_mod_id}.{}", strip_source(id)));
        }
    }
    for prefix in ["effect.", "potion.", "enchantment."] {
        if let Some(id) = key.strip_prefix(prefix) {
            let id = id.strip_suffix(".name").unwrap_or(id);
            let category = if prefix == "potion." { "effect." } else { prefix };
            return Some(format!("{category}{target_mod_id}.{}", strip_source(id)));
        }
    }
    if let Some(id) = key.strip_prefix("container.") {
        return Some(format!("container.{target_mod_id}.{}", strip_source(id)));
    }
    if let Some(id) = key.strip_prefix("gui.") {
        return Some(format!("container.{target_mod_id}.{}", strip_source(id)));
    }
    for prefix in ["description.", "death.attack.", "subtitles.", "advancements.", "tooltip."] {
        if let Some(rest) = key.strip_prefix(prefix) {
            if let Some(rest) = rest.strip_prefix(&source_prefix) {
                return Some(format!("{prefix}{target_mod_id}.{rest}"));
            }
        }
    }
    // Preserve already-modern keys, Minecraft keys, and unclassified custom
    // strings rather than discarding text that another generated adapter uses.
    Some(key.to_owned())
}

/// Read English language files belonging to the source mod and return modern
/// translation keys. Dependency language files are intentionally excluded.
pub fn migrate_legacy_language_entries(
    roots: &[PathBuf],
    source_mod_id: &str,
    target_mod_id: &str,
) -> BTreeMap<String, String> {
    let mut output = BTreeMap::new();
    let asset_marker = format!("/assets/{source_mod_id}/");
    let relative_asset_marker = format!("assets/{source_mod_id}/");
    let mut paths = Vec::new();
    for root in roots {
        if !root.exists() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() { continue; }
            let path = entry.into_path();
            let filename = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
            if !filename.eq_ignore_ascii_case("en_us.lang")
                && !filename.eq_ignore_ascii_case("en_us.json") {
                continue;
            }
            let normalized = path.to_string_lossy().replace('\\', "/");
            if !normalized.contains(&asset_marker)
                && !normalized.starts_with(&relative_asset_marker) {
                continue;
            }
            paths.push(path);
        }
    }
    paths.sort();
    for path in paths {
        let Ok(bytes) = fs::read(&path) else { continue };
        let mut source_entries = BTreeMap::<String, String>::new();
        if path.extension().and_then(|value| value.to_str())
            .is_some_and(|value| value.eq_ignore_ascii_case("json")) {
            if let Ok(Value::Object(entries)) = serde_json::from_slice::<Value>(&bytes) {
                for (key, value) in entries {
                    if let Some(value) = value.as_str() {
                        source_entries.insert(key, value.to_owned());
                    }
                }
            }
        } else {
            for line in String::from_utf8_lossy(&bytes).lines() {
                let line = line.trim_start_matches('\u{feff}').trim();
                if line.is_empty() || line.starts_with('#') { continue; }
                if let Some((key, value)) = line.split_once('=') {
                    source_entries.insert(key.trim().to_owned(), decode_java_string(value));
                }
            }
        }
        for (key, value) in source_entries {
            if value.trim().is_empty() { continue; }
            if let Some(modern_key) = migrated_language_key(&key, source_mod_id, target_mod_id) {
                output.insert(modern_key, value);
            }
        }
    }
    // Forge projects often register translated strings in Java instead of
    // packaging an en_us.lang resource. Recover those calls too, but only
    // accept keys which belong to known game translation categories.
    let field_registry_map = crate::targets::mcreator::recipes::source_field_registered_names(roots, source_mod_id);
    let add_string = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\baddStringLocalization\s*\(\s*["']([^"']+)["']\s*,\s*["'](?:en_US|en_us)["']\s*,\s*["']((?:\\.|[^"'\\])*)["']\s*\)"#
    ).unwrap();
    let add_name = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\baddNameForObject\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*["'](?:en_US|en_us)["']\s*,\s*["']((?:\\.|[^"'\\])*)["']\s*\)"#
    ).unwrap();
    let mut java_paths = Vec::new();
    for root in roots {
        if !root.exists() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java")) {
                java_paths.push(entry.into_path());
            }
        }
    }
    java_paths.sort();
    java_paths.dedup();
    for path in java_paths {
        let Ok(bytes) = fs::read(&path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        for capture in add_string.captures_iter(&source) {
            let key = capture.get(1).map(|value| value.as_str()).unwrap_or("");
            let value = capture.get(2).map(|value| decode_java_string(value.as_str())).unwrap_or_default();
            let recognized = [
                "itemGroup.", "item.", "tile.", "block.", "entity.", "effect.",
                "potion.", "enchantment.", "container.", "gui.", "description.",
                "death.attack.", "subtitles.", "advancements.", "tooltip.",
            ].iter().any(|prefix| key.starts_with(prefix));
            if !recognized || value.trim().is_empty() { continue; }
            if let Some(modern_key) = migrated_language_key(key, source_mod_id, target_mod_id) {
                output.insert(modern_key, value);
            }
        }
        for capture in add_name.captures_iter(&source) {
            let field = capture.get(1).map(|value| value.as_str()).unwrap_or("");
            let value = capture.get(2).map(|value| decode_java_string(value.as_str())).unwrap_or_default();
            if value.trim().is_empty() { continue; }
            if let Some(registries) = field_registry_map.get(field) {
                for registry in registries {
                    let registry = registry.rsplit(':').next().unwrap_or(registry);
                    for category in ["item", "block", "entity"] {
                        output.entry(format!("{category}.{target_mod_id}.{registry}"))
                            .or_insert_with(|| value.clone());
                    }
                }
            }
        }
    }
    let prefix = format!("entity.{target_mod_id}.");
    let entity_keys: Vec<String> = output.keys().filter(|key| key.starts_with(&prefix)).cloned().collect();
    for key in entity_keys {
        let name = key[prefix.len()..].to_owned();
        if name.starts_with("ore_spawn") { continue; }
        let value = output[&key].clone();
        for variant in entity_registry_variants(&name) {
            output.entry(format!("{prefix}{variant}")).or_insert_with(|| value.clone());
        }
    }

    output
}

pub fn compact_registry(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

fn decode_java_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' { output.push(ch); continue; }
        let Some(escaped) = chars.next() else { output.push('\\'); break };
        match escaped {
            'n' => output.push('\n'), 'r' => output.push('\r'), 't' => output.push('\t'),
            'b' => output.push('\u{0008}'), 'f' => output.push('\u{000c}'),
            '\\' => output.push('\\'), '\'' => output.push('\''), '"' => output.push('"'),
            'u' => {
                while chars.peek() == Some(&'u') { chars.next(); }
                let digits: String = chars.by_ref().take(4).collect();
                if digits.len() == 4 {
                    if let Ok(codepoint) = u32::from_str_radix(&digits, 16) {
                        if let Some(decoded) = char::from_u32(codepoint) { output.push(decoded); }
                    }
                }
            }
            digit @ '0'..='7' => {
                let mut octal = String::from(digit);
                for _ in 0..2 {
                    if chars.peek().is_some_and(|next| matches!(next, '0'..='7')) {
                        octal.push(chars.next().unwrap_or('0'));
                    } else { break; }
                }
                if let Ok(codepoint) = u32::from_str_radix(&octal, 8) {
                    if let Some(decoded) = char::from_u32(codepoint) { output.push(decoded); }
                }
            }
            other => output.push(other),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn reads_legacy_lang_and_modern_json_names_and_descriptions() {
        let temp = tempdir().unwrap();
        let lang = temp.path().join("assets/demo/lang/en_US.lang");
        let json_path = temp.path().join("assets/demo/lang/en_us.json");
        fs::create_dir_all(lang.parent().unwrap()).unwrap();
        fs::write(&lang, concat!(
            "# english names\n",
            "item.ruby_ingot.name=Ruby Ingot\n",
            "item.ruby_ingot.desc=Shines \\u0026 glows\n"
        )).unwrap();
        fs::write(&json_path, r#"{
            "block.ruby_ore": "Ruby Ore",
            "block.ruby_ore.tooltip": "Mined deep underground"
        }"#).unwrap();
        let catalog = LocalizationCatalog::load(&[temp.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(catalog.translated_name("ruby_ingot", "Ruby"), "Ruby Ingot");
        assert_eq!(catalog.descriptions("ruby_ingot"), vec![r"Shines \u0026 glows"]);
        assert_eq!(catalog.translated_name("ruby_ore", "Ore"), "Ruby Ore");
        assert_eq!(catalog.descriptions("ruby_ore"), vec!["Mined deep underground"]);
    }

    #[test]
    fn resolves_vanilla_creative_tabs_through_java_inheritance() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("BaseBlock.java"), r#"
            class BaseBlock extends Block {
                BaseBlock() { setCreativeTab(CreativeTabs.tabBlock); }
            }
        "#).unwrap();
        fs::write(temp.path().join("RubyBlock.java"), r#"
            class RubyBlock extends BaseBlock { }
        "#).unwrap();
        fs::write(temp.path().join("RubySword.java"), r#"
            class RubySword extends Item {
                RubySword() { this.setCreativeTab(CreativeModeTabs.TOOLS_AND_UTILITIES); }
            }
        "#).unwrap();

        let tabs = CreativeTabCatalog::load(&[temp.path().to_path_buf()]);
        assert_eq!(tabs.resolve("RubyBlock", ""), Some("BUILDING_BLOCKS".to_owned()));
        assert_eq!(tabs.resolve("RubySword", ""), Some("TOOLS".to_owned()));
        assert_eq!(
            tabs.resolve("DirectItem", "setCreativeTab(CreativeTabs.tabCombat);"),
            Some("COMBAT".to_owned())
        );
    }

    #[test]
    fn discovers_legacy_and_modern_custom_creative_tabs_and_item_inheritance() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("ModTabs.java"), r#"
            class RubyCreativeTab extends CreativeTabs {
                RubyCreativeTab() { super("ruby_gems"); }
            }
            class ModTabs {
                public static final RubyCreativeTab RUBY_TAB = new RubyCreativeTab();
                public static final Supplier<CreativeModeTab> MAGIC_TAB =
                    CREATIVE_TABS.register("magic_items", () -> CreativeModeTab.builder()
                        .title(Component.literal("The Arcane Collection"))
                        .icon(() -> new ItemStack(Items.AMETHYST_SHARD))
                        .displayItems((params, output) -> output.accept(Items.AMETHYST_SHARD))
                        .build());
            }
        "#).unwrap();
        fs::write(temp.path().join("BaseRubyItem.java"), r#"
            class BaseRubyItem extends Item {
                BaseRubyItem() { setCreativeTab(ModTabs.RUBY_TAB); }
            }
            class RubyItem extends BaseRubyItem { }
        "#).unwrap();
        fs::write(temp.path().join("MagicItem.java"), r#"
            class MagicItem extends Item {
                public CreativeTabs getCreativeTab() { return ModTabs.MAGIC_TAB; }
            }
        "#).unwrap();

        let tabs = CreativeTabCatalog::load(&[temp.path().to_path_buf()]);
        assert_eq!(tabs.custom_tabs.get("ruby_gems").map(|tab| tab.title.as_str()), Some("Ruby Gems"));
        assert_eq!(tabs.custom_tabs.get("magic_items").map(|tab| tab.title.as_str()), Some("The Arcane Collection"));
        assert_eq!(tabs.custom_item_fields.get("magic_items"), Some(&BTreeSet::from(["AMETHYST_SHARD".to_owned()])));
        assert_eq!(tabs.resolve_custom("BaseRubyItem", ""), Some("ruby_gems".to_owned()));
        assert_eq!(tabs.resolve_custom("RubyItem", ""), Some("ruby_gems".to_owned()));
        assert_eq!(tabs.resolve_custom("MagicItem", ""), Some("magic_items".to_owned()));
    }

    #[test]
    fn reads_java_language_registry_calls_and_formatted_tooltips() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Names.java"), r#"
            class Names {
                void init() {
                    LanguageRegistry.instance().addNameForObject(RUBY, "en_US", "Ruby \u0026 Gold");
                    LanguageRegistry.instance().addStringLocalization("item.java_ruby.name", "en_US", "Java Ruby");
                }
            }
        "#).unwrap();
        let fields = BTreeMap::from([(
            "RUBY".to_owned(), BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let catalog = LocalizationCatalog::load(&[temp.path().to_path_buf()], &fields);
        assert_eq!(catalog.translated_name("ruby_gem", "Gem"), "Ruby & Gold");
        assert_eq!(catalog.translated_name("java_ruby", "Fallback"), "Java Ruby");
        assert_eq!(
            LocalizationCatalog::extract_tooltips("tooltip.add(TextFormatting.GOLD + \"A golden blade\");"),
            vec!["§6A golden blade"]
        );
        assert_eq!(
            LocalizationCatalog::extract_tooltips("par3List.add(EnumChatFormatting.ITALIC + \"Very sharp\");"),
            vec!["§oVery sharp"]
        );
    }

    #[test]
    fn migrates_java_language_registry_calls_for_effects_enchants_and_gui_text() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path().join("src/main/java/demo")).unwrap();
        fs::write(temp.path().join("src/main/java/demo/Language.java"), r#"
            class Language {
                void register() {
                    LanguageRegistry.instance().addStringLocalization(
                        "effect.shocked", "en_US", "Shocked");
                    LanguageRegistry.instance().addStringLocalization(
                        "enchantment.ancient_power.name", "en_US", "Ancient Power");
                    LanguageRegistry.instance().addStringLocalization(
                        "gui.starforge", "en_US", "The Starforge");
                    LanguageRegistry.instance().addStringLocalization(
                        "description.lostinfinity.jei.machine", "en_US", "A machine description");
                }
            }
        "#).unwrap();
        let lang_path = temp.path().join("assets/lostinfinity/lang/en_us.lang");
        fs::create_dir_all(lang_path.parent().unwrap()).unwrap();
        fs::write(&lang_path, "").unwrap();
        let entries = migrate_legacy_language_entries(
            &[temp.path().to_path_buf()], "lostinfinity", "ported"
        );
        assert_eq!(entries["effect.ported.shocked"], "Shocked");
        assert_eq!(entries["enchantment.ported.ancient_power"], "Ancient Power");
        assert_eq!(entries["container.ported.starforge"], "The Starforge");
        assert_eq!(entries["description.ported.jei.machine"], "A machine description");
    }

    #[test]
    fn migrates_legacy_lang_keys_for_items_blocks_entities_effects_enchants_tabs_and_guis() {
        let temp = tempdir().unwrap();
        let lang = temp.path().join("assets/lostinfinity/lang/en_us.lang");
        fs::create_dir_all(lang.parent().unwrap()).unwrap();
        fs::write(&lang, concat!(
            "item.module_container.name=Module Container\n",
            "tile.cthulhu_spawner.name=Inter-dimensional Rift Generator\n",
            "entity.lostinfinity.portaleffect.name=Portal\n",
            "effect.shocked=Shocked\n",
            "effect.blood_toxin=Blood Toxin\n",
            "enchantment.ancient_power=Ancient Power\n",
            "itemGroup.tab_stones=Lost Infinity Stones\n",
            "gui.fusion_table=Fusion Table\n",
            "container.starforge=The Starforge\n",
            "description.lostinfinity.jei.ingots=Forged in Nonexistence\n",
            "subtitles.lostinfinity.starforge=The Starforge hums\n"
        )).unwrap();
        let entries = migrate_legacy_language_entries(
            &[temp.path().to_path_buf()], "lostinfinity", "lostinfinity"
        );
        assert_eq!(entries["item.lostinfinity.module_container"], "Module Container");
        assert_eq!(entries["block.lostinfinity.cthulhu_spawner"], "Inter-dimensional Rift Generator");
        assert_eq!(entries["entity.lostinfinity.portaleffect"], "Portal");
        assert_eq!(entries["effect.lostinfinity.shocked"], "Shocked");
        assert_eq!(entries["effect.lostinfinity.blood_toxin"], "Blood Toxin");
        assert_eq!(entries["enchantment.lostinfinity.ancient_power"], "Ancient Power");
        assert_eq!(entries["itemGroup.lostinfinity.tab_stones"], "Lost Infinity Stones");
        assert_eq!(entries["container.lostinfinity.fusion_table"], "Fusion Table");
        assert_eq!(entries["container.lostinfinity.starforge"], "The Starforge");
        assert_eq!(entries["description.lostinfinity.jei.ingots"], "Forged in Nonexistence");
        assert_eq!(entries["subtitles.lostinfinity.starforge"], "The Starforge hums");
    }

}
