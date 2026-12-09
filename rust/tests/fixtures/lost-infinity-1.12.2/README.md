# Lost Infinity 1.12.2 smoke fixture

This directory contains a curated, byte-preserving smoke-test subset of the compiled Lost Infinity mod.

- Source repository: https://github.com/BlackAstronaut-REAL/modport-examples
- Source revision: `39bdd2fccf1103ef7af715c215486c05694416c0`
- Original source path: `1.12.2/Lost Infinity/Compiled/lostinfinity-1.16.4/`
- Mod ID: `lostinfinity`
- Display name: `Lost Infinity Stones`
- Mod version: `1.16.0`
- Minecraft version declared by `mcmod.info`: `1.12.2`
- Authors declared by `mcmod.info`: Xolova, MishiroUsui

The original expanded source payload contains 14,209 entries (13,974 files), approximately 85.1 MB uncompressed: 2,513 class files, 5,362 JSON files, 3,823 PNG files, 975 NBT structures/data files, 530 OGG sounds, and additional metadata/localization/animation resources. The folder name `lostinfinity-1.16.4` is not the Minecraft target version; the embedded metadata identifies this as a 1.12.2 mod.

This checked-in fixture intentionally retains a representative subset rather than vendoring the full 85 MB payload. It covers:

- Forge metadata and manifest
- Registration entry points for blocks, items, entities, armor, and dimensions
- Basic and special blocks, tile entities, weapons/tools/armor
- Infinity Trident and Infinity Trident MK2 item/projectile bytecode for compiled-only projectile, hit-damage, and returning-weapon regressions
- Entity bases and boss entities, entity renderers, projectiles
- Network packet registration
- Dimension/biome generation
- Legacy ModelBase classes, including Deviant Piglin, Galaxy Dragon, Cthulhu, Ozor, and an armor model
- Blockstates, block/item models, recipes, loot tables, animated entity data, localization
- Block/entity/item textures, animated texture metadata, a sound definition and sample OGG, and an NBT structure

All binary fixtures are copied from the pinned examples-repository revision without transformation. The integration test scans the mod layout and metadata, then runs the real Deviant Piglin bytecode model through the converter. Add more fixture files from the pinned source as new adapters and regression tests are implemented.
