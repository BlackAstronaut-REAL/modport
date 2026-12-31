//! Legacy blocks whose random tick calls `spawnCreature(world, "Name", ...)` (ant and termite nests):
//! recovers which entity each block spawns and how many, so the generated block can do the same.

use serde_json::{json, Value};

fn snake(name: &str) -> String {
    name.trim().to_ascii_lowercase().chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' }).collect()
}

fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// `{"entity": "red_ant", "min": 2, "max": 7, "needs_air_above": true, "no_rain": true}` for a block id such as `orespawn_redantblock`.
pub(super) fn recover(source_text: &str, block_id: &str, mod_id: &str) -> Option<Value> {
    let start = source_text.find("func_149674_a(").or_else(|| source_text.find("updateTick("))?;
    let body = &source_text[start..];
    let body = &body[..body.find("\n   }\n").unwrap_or(body.len())];
    let guard = crate::parsing::regex_cache::cached_regex(r"this\s*==\s*[A-Za-z_$][\w$]*\s*\.\s*([A-Za-z_$][\w$]*)").ok()?;
    let spawn = crate::parsing::regex_cache::cached_regex(r#"spawnCreature\s*\(\s*[^,]+,\s*"([^"]+)""#).ok()?;
    enum Token { Guard(String), Spawn(String) }
    let mut tokens: Vec<(usize, Token)> = Vec::new();
    for capture in guard.captures_iter(body) {
        tokens.push((capture.get(0)?.start(), Token::Guard(compact(capture.get(1)?.as_str()))));
    }
    for capture in spawn.captures_iter(body) {
        tokens.push((capture.get(0)?.start(), Token::Spawn(capture.get(1)?.as_str().to_owned())));
    }
    if !tokens.iter().any(|(_, token)| matches!(token, Token::Spawn(_))) { return None; }
    tokens.sort_by_key(|(position, _)| *position);
    let mut current: Option<String> = None;
    let mut chosen: Option<String> = None;
    let mut default: Option<String> = None;
    let id = compact(block_id);
    let prefix = compact(mod_id);
    for (_, token) in tokens {
        match token {
            Token::Guard(field) => current = Some(field),
            Token::Spawn(name) => match current.take() {
                Some(field) => {
                    let field = field.strip_prefix("my").unwrap_or(&field).to_owned();
                    if (id == field || id == format!("{prefix}{field}")) && chosen.is_none() { chosen = Some(name); }
                }
                None => default = Some(name),
            },
        }
    }
    // A spawn with no guard of its own is the final `else`; only blocks without a guard of their own use it.
    let name = chosen.or(default)?;
    let count = crate::parsing::regex_cache::cached_regex(r"nextInt\(\s*(\d+)\s*\)\s*\+\s*(\d+)").ok()
        .and_then(|regex| regex.captures(body))
        .and_then(|capture| Some((capture.get(1)?.as_str().parse::<u32>().ok()?, capture.get(2)?.as_str().parse::<u32>().ok()?)));
    let (min, max) = count.map(|(bound, base)| (base, base + bound.saturating_sub(1))).unwrap_or((1, 1));
    Some(json!({
        "entity": snake(&name),
        "min": min,
        "max": max,
        "needs_air_above": body.contains("par3 + 1") || body.contains("field_150350_a"),
        "no_rain": body.contains("func_72896_J"),
    }))
}

#[cfg(test)]
mod tests {
    use super::recover;

    const NEST: &str = r#"
   public void func_149674_a(World w, int x, int y, int z, Random r) {
      if (!w.field_72995_K) {
         if (w.func_72896_J()) { return; }
         Block bid = w.func_147439_a(x, y + 1, z);
         if (bid == Blocks.field_150350_a) {
            howmany = OreSpawnMain.OreSpawnRand.nextInt(6) + 2;
            for(int i = 0; i < howmany; ++i) {
               if (this == OreSpawnMain.MyAntBlock) {
                  spawnCreature(w, "Ant", 0, 0, 0);
               } else if (this == OreSpawnMain.MyRedAntBlock) {
                  spawnCreature(w, "Red Ant", 0, 0, 0);
               } else {
                  spawnCreature(w, "Rainbow Ant", 0, 0, 0);
               }
            }
         }
      }
   }
"#;

    #[test]
    fn picks_each_blocks_own_spawn() {
        let red = recover(NEST, "orespawn_redantblock", "orespawn").unwrap();
        assert_eq!(red["entity"], "red_ant");
        assert_eq!((red["min"].as_u64(), red["max"].as_u64()), (Some(2), Some(7)));
        assert_eq!(recover(NEST, "orespawn_antblock", "orespawn").unwrap()["entity"], "ant");
        assert_eq!(recover(NEST, "orespawn_rainbowantblock", "orespawn").unwrap()["entity"], "rainbow_ant");
    }
}
