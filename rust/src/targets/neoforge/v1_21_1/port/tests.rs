//! NeoForge port regression tests.
//!
//! These modules are kept separate from the production orchestrator; their
//! fixture assertions and original test bodies are retained unchanged.

use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::mod_graph::EntityBehavior;

    #[test]
    fn emits_stack_sensitive_item_limit_override_and_preserves_stack_size_expressions() {
        let source = r#"
            public class ConditionalStackItem extends Item {
                public int getItemStackLimit(ItemStack stack) {
                    if (stack.hasTagCompound()) {
                        stack.stackSize = stack.stackSize > 16 ? 16 : stack.stackSize;
                        return stack.getItemDamage() > 0 ? 1 : 16;
                    }
                    return 64;
                }
            }
        "#;
        let recovered = crate::conversion::items::stack_size::recover_stack_limit_override(source)
            .expect("conditional getter should be recovered");
        let generated = generate_stack_limit_item_java(
            "com.example",
            "StackLimitConditionalStackItem",
            "Item",
            "Item.Properties properties",
            "super(properties);",
            &recovered,
        );
        assert!(generated.contains("public final class StackLimitConditionalStackItem extends Item"));
        assert!(generated.contains("public int getMaxStackSize(ItemStack stack)"));
        assert!(generated.contains("stack.has(net.minecraft.core.component.DataComponents.CUSTOM_DATA)"));
        assert!(generated.contains("stack.getCount() > 16"));
        assert!(generated.contains("legacyStackSetCount(stack,"));
        assert!(generated.contains("stack.getDamageValue() > 0"));
        assert!(generated.contains("return 64;"));

        let item = ItemRecord {
            id: "conditional_stack_item".to_owned(),
            class_name: "ConditionalStackItem".to_owned(),
            source_path: "ConditionalStackItem.java".to_owned(),
            source_text: source.to_owned(),
            stack_size: 64,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let registration = generate_items_java(
            "com.example",
            "example",
            std::slice::from_ref(&item),
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
        &[],
        );
        assert!(registration.contains("DeferredItem<com.example.item.StackLimitConditionalStackItem>"));
        assert!(registration.contains("new com.example.item.StackLimitConditionalStackItem(new Item.Properties().stacksTo(64))"));
    }

    #[test]
    fn item_gui_registration_opens_recovered_menu_and_keeps_sneak_gate() {
        let item = ItemRecord {
            id: "portable_beacon".to_owned(),
            class_name: "ItemPortableBeacon".to_owned(),
            source_path: "ItemPortableBeacon.java".to_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let gui = NativeGuiPlan {
            key: "item_portable_beacon_85".to_owned(),
            source_gui_id: "85".to_owned(),
            source_handler_class: "GuiHandler".to_owned(),
            source_screen_class: "GuiPortableBeacon".to_owned(),
            source_menu_class: "ContainerPortableBeacon".to_owned(),
            source_path: "GuiPortableBeacon.java".to_owned(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![crate::conversion::blocks::gui::NativeGuiSlot { index: 0, x: 18, y: 12, is_output: false, is_fuel: false }],
            buttons: Vec::new(),
            associated_blocks: Vec::new(),
            associated_items: vec!["portable_beacon".to_owned()],
            requires_sneaking: false,
            requires_not_sneaking: true,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        let generated = generate_items_java(
            "com.example", "example", std::slice::from_ref(&item), &[], &[], &[], &[], &[], &[], &[], &[gui.clone()]
        );
        let menu_class = generated_gui_menu_class(&gui);
        assert!(generated.contains("InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand)"));
        assert!(generated.contains("if (player.isCrouching()) return InteractionResultHolder.pass(stack);"));
        assert!(generated.contains(&format!("new ModMenus.{menu_class}(menuId, inventory")));
        assert!(generated.contains("container.example.item_portable_beacon_85"));
        assert!(!generated.contains("useOn(UseOnContext context)"));
        assert!(generated.contains("new ModMenus.ItemBackedContainer(stack, inventory, 1, level.registryAccess(), \"modport_gui_item_portable_beacon_85\")"));
        let menu = generate_menu_registry_java("com.example", "example", &[gui.clone()], &[], &[]);
        assert!(menu.contains("public static final class ItemBackedContainer extends SimpleContainer"));
        assert!(menu.contains("this.fromTag(root.getList(dataKey, Tag.TAG_COMPOUND), registries)"));
        assert!(menu.contains("root.put(this.dataKey, this.createTag(this.registries))"));
        assert!(menu.contains("this.ownerInventory.setChanged()"));
        assert!(menu.contains("this.backing instanceof ItemBackedContainer itemBacking && itemBacking.stillValid(player)"));

        let potion_gui = NativeGuiPlan {
            item_potion_effects: Some(crate::conversion::blocks::gui::NativeGuiItemPotionEffectsPlan {
                effect_list_tag: "PotionEffects".to_owned(),
                capacity_tag: "Capacity".to_owned(),
                default_capacity: 5,
                upgraded_capacity: 10,
                capacity_upgrade_item_id: "ultrapowered_capacitor".to_owned(),
            }),
            slots: vec![
                crate::conversion::blocks::gui::NativeGuiSlot { index: 0, x: 18, y: 12, is_output: false, is_fuel: false },
                crate::conversion::blocks::gui::NativeGuiSlot { index: 1, x: 45, y: 12, is_output: false, is_fuel: false },
            ],
            ..gui.clone()
        };
        let potion_generated = generate_items_java(
            "com.example", "example", std::slice::from_ref(&item), &[], &[], &[], &[], &[], &[], &[], &[potion_gui.clone()]
        );
        assert!(potion_generated.contains("player.getItemInHand(hand).is(ModItems."));
        assert!(potion_generated.contains("return InteractionResultHolder.pass(stack);\n            if (!level.isClientSide()"));
        assert!(potion_generated.contains("new ModMenus.ItemPotionEffectContainer(player.getItemInHand(hand), inventory"));
        assert!(!potion_generated.contains("ItemPotionEffectContainer(player.getMainHandItem()"));
        assert!(potion_generated.contains("ResourceLocation.fromNamespaceAndPath(\"example\", \"ultrapowered_capacitor\")"));
        let potion_menu = generate_menu_registry_java("com.example", "example", &[potion_gui], &[], &[]);
        assert!(potion_menu.contains("mayPlacePotion(stack)"));
        assert!(potion_menu.contains("mayPlaceUtility(stack)"));
        assert!(potion_menu.contains("mayPickupUtility()"));
        assert!(potion_menu.contains("Items.MILK_BUCKET"));
        assert!(potion_menu.contains("new ItemStack(Items.BUCKET)"));
        assert!(potion_menu.contains("PotionContents.EMPTY"));
        assert!(potion_menu.contains("root.putInt(this.capacityTag, this.upgradedCapacity)"));
        assert!(potion_menu.contains("potionBacking.stillValid(player)"));
        assert!(potion_menu.contains("for (ItemStack candidate : player.getInventory().items)"));
        assert!(potion_menu.contains("for (ItemStack candidate : player.getInventory().offhand)"));
        assert!(potion_menu.contains("if (candidate == this.host) return true;"));
    }
    #[test]
    fn item_gui_adds_use_on_when_legacy_item_use_opens_the_gui() {
        fn compiled_item_class_with_gui_callback(method_name: &str) -> Vec<u8> {
            fn push_u16(bytes: &mut Vec<u8>, value: u16) {
                bytes.extend_from_slice(&value.to_be_bytes());
            }
            fn push_u32(bytes: &mut Vec<u8>, value: u32) {
                bytes.extend_from_slice(&value.to_be_bytes());
            }
            fn utf8(bytes: &mut Vec<u8>, value: &str) {
                bytes.push(1);
                push_u16(bytes, value.len() as u16);
                bytes.extend_from_slice(value.as_bytes());
            }

            let mut bytes = Vec::new();
            push_u32(&mut bytes, 0xCAFEBABE);
            push_u16(&mut bytes, 0);
            push_u16(&mut bytes, 52);
            push_u16(&mut bytes, 12);
            utf8(&mut bytes, "CompiledGuiItem"); // #1
            bytes.push(7); push_u16(&mut bytes, 1); // #2 Class
            utf8(&mut bytes, "java/lang/Object"); // #3
            bytes.push(7); push_u16(&mut bytes, 3); // #4 Class
            utf8(&mut bytes, method_name); // #5
            utf8(&mut bytes, "()V"); // #6
            utf8(&mut bytes, "Code"); // #7
            utf8(&mut bytes, "openGui"); // #8
            utf8(&mut bytes, "()V"); // #9
            bytes.push(12); push_u16(&mut bytes, 8); push_u16(&mut bytes, 9); // #10 NameAndType
            bytes.push(10); push_u16(&mut bytes, 2); push_u16(&mut bytes, 10); // #11 Methodref

            push_u16(&mut bytes, 0x0021);
            push_u16(&mut bytes, 2);
            push_u16(&mut bytes, 4);
            push_u16(&mut bytes, 0); // interfaces
            push_u16(&mut bytes, 0); // fields
            push_u16(&mut bytes, 1); // methods
            push_u16(&mut bytes, 0x0001);
            push_u16(&mut bytes, 5);
            push_u16(&mut bytes, 6);
            push_u16(&mut bytes, 1); // method attributes
            push_u16(&mut bytes, 7);
            push_u32(&mut bytes, 17); // Code attribute length
            push_u16(&mut bytes, 1); // max stack
            push_u16(&mut bytes, 1); // max locals
            push_u32(&mut bytes, 5);
            bytes.extend_from_slice(&[0x2a, 0xb6, 0x00, 0x0b, 0xb1]);
            push_u16(&mut bytes, 0); // exception table
            push_u16(&mut bytes, 0); // code attributes
            push_u16(&mut bytes, 0); // class attributes
            bytes
        }

        let mut item = ItemRecord {
            id: "portable_beacon".to_owned(),
            class_name: "ItemPortableBeacon".to_owned(),
            source_path: "ItemPortableBeacon.java".to_owned(),
            source_text: r#"
                public boolean onItemUse(ItemStack stack, EntityPlayer player, World world) {
                    player.openGui(Mod.instance, 85, world, 0, 0, 0);
                    return true;
                }
            "#.to_owned(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let gui = NativeGuiPlan {
            key: "item_portable_beacon_85".to_owned(),
            source_gui_id: "85".to_owned(),
            source_handler_class: "GuiHandler".to_owned(),
            source_screen_class: "GuiPortableBeacon".to_owned(),
            source_menu_class: "ContainerPortableBeacon".to_owned(),
            source_path: "GuiPortableBeacon.java".to_owned(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![crate::conversion::blocks::gui::NativeGuiSlot {
                index: 0, x: 18, y: 12, is_output: false, is_fuel: false
            }],
            buttons: Vec::new(),
            associated_blocks: Vec::new(),
            associated_items: vec!["portable_beacon".to_owned()],
            requires_sneaking: false,
            requires_not_sneaking: true,
            item_potion_effects: None,
            warnings: Vec::new(),
        };

        let generated = generate_items_java(
            "com.example", "example", std::slice::from_ref(&item),
            &[], &[], &[], &[], &[], &[], &[], &[gui.clone()]
        );

        assert!(generated.contains("public InteractionResult useOn(UseOnContext context)"));
        assert!(generated.contains("ItemStack stack = context.getItemInHand()"));
        assert!(generated.contains("if (player.isCrouching()) return InteractionResult.PASS"));
        assert!(generated.contains("new ModMenus.ItemBackedContainer(stack, player.getInventory(), 1"));

        item.source_text = r#"
            public boolean onItemUseFirst(ItemStack stack, EntityPlayer player, World world) {
                player.openGui(Mod.instance, 85, world, 0, 0, 0);
                return true;
            }
        "#.to_owned();
        let pre_block_generated = generate_items_java(
            "com.example", "example", std::slice::from_ref(&item),
            &[], &[], &[], &[], &[], &[], &[], &[gui.clone()]
        );
        assert!(pre_block_generated.contains(
            "public InteractionResult onItemUseFirst(ItemStack stack, UseOnContext context)"
        ));
        assert!(!pre_block_generated.contains("public InteractionResult useOn(UseOnContext context)"));

        item.source_text = r#"
            public boolean onItemUse(ItemStack stack, EntityPlayer player, World world) {
                return true;
            }
            public void unrelatedCallback(EntityPlayer player) {
                player.openGui(Mod.instance, 85, player.world, 0, 0, 0);
            }
        "#.to_owned();
        let unrelated_gui_generated = generate_items_java(
            "com.example", "example", std::slice::from_ref(&item),
            &[], &[], &[], &[], &[], &[], &[], &[gui.clone()]
        );
        assert!(!unrelated_gui_generated.contains("public InteractionResult useOn(UseOnContext context)"));

        let temp = tempfile::tempdir().unwrap();
        let compiled_path = temp.path().join("CompiledPortableBeacon.class");
        fs::write(&compiled_path, compiled_item_class_with_gui_callback("onItemUseFirst")).unwrap();
        item.source_path = compiled_path.to_string_lossy().into_owned();
        item.source_text.clear();
        let compiled_generated = generate_items_java(
            "com.example", "example", std::slice::from_ref(&item),
            &[], &[], &[], &[], &[], &[], &[], &[gui]
        );
        assert!(compiled_generated.contains(
            "public InteractionResult onItemUseFirst(ItemStack stack, UseOnContext context)"
        ));
        assert!(!compiled_generated.contains("public InteractionResult useOn(UseOnContext context)"));
    }

    #[test]
    fn registers_dynamic_stack_limit_tool_wrapper_over_native_tiered_parent() {
        let source = r#"
            public int getItemStackLimit(ItemStack stack) {
                return stack.getItemDamage() == 0 ? 16 : 1;
            }
        "#;
        let recovered = crate::conversion::items::stack_size::recover_stack_limit_override(source)
            .expect("dynamic tool getter should be recovered");
        let tool = ToolRecord {
            id: "adaptive_sword".to_owned(),
            class_name: "AdaptiveSword".to_owned(),
            source_path: "AdaptiveSword.java".to_owned(),
            kind: "Sword".to_owned(),
            tier_field: "ADAPTIVE_SWORD".to_owned(),
            unbreakable: false,
            no_repair: false,
            harvest_level: 3,
            tag: "NEEDS_DIAMOND_TOOL".to_owned(),
            uses: 800,
            efficiency: 8.0,
            damage_bonus: 3.0,
            enchantability: 18,
            attribute_damage: 7.0,
            attribute_speed: -2.4,
            durability: 800,
            lore: Vec::new(),
            source_text: source.to_owned(),
            warnings: Vec::new(),
        };
        let generated = generate_stack_limit_item_java(
            "com.example",
            "StackLimitAdaptiveSword",
            "SwordItem",
            "Tier tier, Item.Properties properties",
            "super(tier, properties);",
            &recovered,
        );
        assert!(generated.contains("import net.minecraft.world.item.SwordItem;"));
        assert!(generated.contains("import net.minecraft.world.item.Tier;"));
        assert!(generated.contains("extends SwordItem"));
        assert!(generated.contains("StackLimitAdaptiveSword(Tier tier, Item.Properties properties)"));
        assert!(generated.contains("super(tier, properties);"));
        assert!(generated.contains("return stack.getDamageValue() == 0 ? 16 : 1;"));

        let registration = generate_tool_registration(&tool, "com.example", &[], &[], &[]);
        assert!(registration.contains("DeferredItem<com.example.item.StackLimitAdaptiveSword>"));
        assert!(registration.contains("new com.example.item.StackLimitAdaptiveSword(ModToolTiers.ADAPTIVE_SWORD"));
    }

    #[test]
    fn compiled_lore_restores_missing_styles_without_importing_other_variants() {
        let mut selected = vec![
            "Shared description".to_owned(),
            "Targets below half health".to_owned(),
        ];
        let compiled = vec![
            "§6Shared description".to_owned(),
            "§dTargets below half health".to_owned(),
            "§aTargets above half health".to_owned(),
        ];
        merge_compiled_lore_styles(&mut selected, &compiled);
        assert_eq!(selected, vec![
            "§6Shared description",
            "§dTargets below half health",
        ]);
    }

    #[test]
    fn selected_source_lore_keeps_its_own_style_over_compiled_variants() {
        let mut selected = vec![
            "§dTargets below half health".to_owned(),
            "§aTargets above half health".to_owned(),
        ];
        let compiled = vec![
            "§cTargets below half health".to_owned(),
            "§eTargets above half health".to_owned(),
        ];
        merge_compiled_lore_styles(&mut selected, &compiled);
        assert_eq!(selected, vec![
            "§dTargets below half health",
            "§aTargets above half health",
        ]);
    }

    #[test]
    fn ambiguous_compiled_variant_colors_do_not_override_source_lore() {
        let mut selected = vec!["Shared warning".to_owned()];
        let compiled = vec![
            "§cShared warning".to_owned(),
            "§6Shared warning".to_owned(),
        ];
        merge_compiled_lore_styles(&mut selected, &compiled);
        assert_eq!(selected, vec!["Shared warning"]);
    }

    #[test]
    fn real_lost_infinity_compiled_lore_is_emitted_as_styled_native_components() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemAbyssalCurse.class");
        let lore = collect_source_lore(
            fixture.to_string_lossy().as_ref(),
            "",
            &LegacyLanguageLoreIndex::load(&[], "lostinfinity"),
            "abyssal_curse",
        );
        assert!(lore.iter().any(|line| line.contains("Deals 100% Max Health Damage") && line.starts_with("§c")));
        assert!(lore.iter().any(|line| line.contains("Applies Blood Toxin.") && line.starts_with("§2")));
        assert!(lore.iter().any(|line| line.contains("If Blood Toxin is already applied") && line.starts_with("§6")));

        let java = generate_lore_item_java(
            "com.example", "LoreAbyssalCurse", "Item",
            &["net.minecraft.world.item.Item"],
            "Item.Properties properties", "super(properties);", &lore,
        );
        assert!(java.contains("ChatFormatting.RED"));
        assert!(java.contains("ChatFormatting.DARK_GREEN"));
        assert!(java.contains("ChatFormatting.GOLD"));
    }

    #[test]
    fn armor_group_material_and_atlas_names_are_not_emitted_as_extra_items() {
        let armor = ArmorSetSource {
            prefix: "BionicVeggitron".to_owned(),
            registry_name: "bionic_veggitron_armor".to_owned(),
            fields: BTreeMap::from([
                ("helmet".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
                ("body".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
                ("leggings".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
                ("boots".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
            ]),
            registered_piece_ids: BTreeMap::new(),
            source_paths: Vec::new(),
            source_text: String::new(),
        };
        let armor_sources = vec![armor];

        assert!(is_armor_group_registry_alias(
            "lostinfinity:bionic_veggitron_armor", &armor_sources
        ));
        assert!(is_armor_group_registry_alias(
            "lostinfinity:textures/armor/bionic_veggitron_armor.png", &armor_sources
        ));
        assert!(!is_armor_group_registry_alias(
            "lostinfinity:bionic_veggitron_chestplate", &armor_sources
        ));
    }

    #[test]
    fn recovers_parent_only_delayed_projectile_split_profile() {
        let source = r#"
            public class EntitySplitBomb {
                private boolean splitting = false;
                public void setSplitting() { this.splitting = true; }
                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (world.isRemote) {
                        for (int i = 0; i < 2; ++i) { spawnFlameParticle(); }
                    } else if (!this.isDead && this.splitting && this.ticksExisted >= 15
                            && this.getThrower() != null) {
                        for (int i = 0; i < 12; ++i) {
                            EntitySplitBomb child = new EntitySplitBomb(world, posX, posY, posZ);
                            child.setThrower(this.getThrower());
                            child.func_70186_c(this.motionX, this.motionY, this.motionZ, 1.5F, 20.0F);
                            world.spawnEntity(child);
                        }
                        this.playSound(SoundInit.GENERIC_POP, 1.5F, 1.0F);
                        this.setDead();
                    }
                }
            }
        "#;
        let profile = source_projectile_split_profile(source).expect("split profile");
        assert_eq!(profile.delay_ticks, 15);
        assert_eq!(profile.child_count, 12);
        assert_eq!(profile.child_velocity, 1.5);
        assert_eq!(profile.child_inaccuracy, 20.0);
        assert_eq!(profile.sound_id.as_deref(), Some("generic_pop"));
        assert_eq!(profile.sound_volume, 1.5);
        assert_eq!(profile.sound_pitch, 1.0);
    }

    #[test]
    fn split_launcher_is_opt_in_and_runtime_does_not_rearm_children() {
        let source = r#"
            public class ItemSplitLauncher {
                public void func_77659_a() {
                    EntitySplitBomb shot = new EntitySplitBomb(world, player);
                    shot.setSplitting();
                    world.spawnEntity(shot);
                }
            }
        "#;
        assert!(projectile_launch_profile("split_launcher", source).split_on_launch);
        let ordinary = r#"
            public class ItemOrdinaryLauncher {
                public void func_77659_a() {
                    EntitySplitBomb shot = new EntitySplitBomb(world, player);
                    world.spawnEntity(shot);
                }
            }
        "#;
        assert!(!projectile_launch_profile("ordinary_launcher", ordinary).split_on_launch);

        let projectile = ProjectileRecord {
            id: "split_bomb".into(),
            class_name: "EntitySplitBomb".into(),
            source_path: "EntitySplitBomb.java".into(),
            bound_item: Some("split_launcher".into()),
            bound_items: vec!["split_launcher".into()],
            primary_bound_items: vec!["split_launcher".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: None,
                homing_behavior: None,
                tick_field_behavior: None,

                split_behavior: Some(ProjectileSplitProfile {
                    delay_ticks: 15,
                    child_count: 12,
                    child_velocity: 1.5,
                    child_inaccuracy: 20.0,
                    sound_id: Some("generic_pop".into()),
                    sound_volume: 1.5,
                    sound_pitch: 1.0,
                }),
            }),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("public void setSplitting()"));
        assert!(java.contains("this.tickCount >= 15"));
        assert!(java.contains("this.isRemoved()"));
        assert!(java.contains("childIndex < 12"));
        assert!(java.contains("child.setOwner(this.getOwner())"));
        assert!(java.contains("child.shoot(motion.x, motion.y, motion.z, 1.5F, 20F)"));
        assert!(java.contains("this.discard()"));
        assert!(java.contains("GENERIC_POP"));
        assert!(!java.contains("child.setSplitting()"));
    }

    #[test]
    fn emits_registered_child_projectiles_from_a_parent_tick() {
        let projectile = ProjectileRecord {
            id: "asteroid".to_owned(),
            class_name: "EntityAsteroid".to_owned(),
            source_path: "EntityAsteroid.java".to_owned(),
            bound_item: Some("asteroid_staff".to_owned()),
            bound_items: vec!["asteroid_staff".to_owned()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: vec![ProjectileChildSpawnProfile {
                    child_class_name: "EntityMeteor".to_owned(),
                    child_registry_name: "entitymeteor".to_owned(),
                    interval_ticks: 12,
                    child_count: 1,
                    child_velocity: 2.8,
                    child_inaccuracy: 0.0,
                    spawn_height_offset: 80.0,
                    randomized_spawn_offset_radius: 1.0,
                    spawn_motion_offset_scale: 1.3,
                    randomized_spawn_direction: true,
                }],
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: None,
                homing_behavior: None,
                tick_field_behavior: None,

                split_behavior: None,
            }),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("import com.example.registry.ModEntities;"));
        assert!(generated.contains("@Override"));
        assert!(generated.contains("this.tickCount % 12 == 0"));
        assert!(generated.contains("childMotion0 = this.getDeltaMovement().normalize()"));
        assert!(generated.contains(".xRot((float)(this.getRandom().nextDouble() * Math.PI"));
        assert!(generated.contains(" * Math.PI / 2.0D - Math.PI / 4.0D"));
        assert!(generated.contains("childMotion0.x * 1.3D"));
        assert!(generated.contains("this.getRandom().nextDouble() * 2.0D - 1.0D"));
        assert!(generated.contains("ConvertedProjectileEntityMeteor child0"));
        assert!(generated.contains("ModEntities.PROJECTILE_ENTITYMETEOR.get()"));
        assert!(generated.contains("child0.setOwner(this.getOwner())"));
        assert!(generated.contains("this.getY() + 80D"));
        assert!(generated.contains("child0.shoot(childMotion0.x, childMotion0.y, childMotion0.z, 2.8F, 0F)"));
        assert!(generated.contains("this.level().addFreshEntity(child0)"));
    }

    #[test]
    fn energy_burst_keeps_its_two_source_damage_branches_when_hit_code_is_unavailable() {
        let source = crate::mcreator_projectile::ProjectileSource {
            class_name: "EntityEnergyBurst".into(),
            superclass: "EntityBaseThrowable".into(),
            registry_name: "lostinfinity:energyburst".into(),
            source_path: "EntityEnergyBurst.java".into(),
            source_text: "class EntityEnergyBurst {}".into(),
        };
        let records = collect_native_projectiles(
            &[source],
            &[],
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
        );
        assert_eq!(records.len(), 1);
        let impact = records[0].impact.as_ref().expect("Energy Burst impact profile");
        assert_eq!(impact.rules.len(), 2);
        assert_eq!(impact.rules[0].true_damage_multiplier, Some(0.33));
        assert_eq!(impact.rules[0].target_max_fraction, Some(1.0 / 3.0));
        assert_eq!(impact.rules[1].divisor, 3);
        assert_eq!(impact.rules[1].target_min_fraction, Some(1.0 / 3.0 + 0.000001));
    }

    #[test]
    fn generated_fluid_block_receives_a_flowing_fluid_instance() {
        let fluid = NativeFluidSource {
            registry_name: "acid".into(),
            block_registry_name: "acid".into(),
            bucket_registry_name: "acid_bucket".into(),
            source_class: "AcidFluidBlock".into(),
            source_path: "src/AcidFluidBlock.java".into(),
            still_texture: "block/acid_still".into(),
            flowing_texture: "block/acid_flow".into(),
            overlay_texture: None,
            warnings: Vec::new(),
        };

        let generated = generate_mod_fluids_java("com.example", "example", &[fluid]);
        assert!(generated.contains(
            "new LiquidBlock(\n            ModFluids.FLUID_ACID.get(),"
        ));
        assert!(!generated.contains(
            "new LiquidBlock(\n            () -> ModFluids.FLUID_ACID.get(),"
        ));
        assert!(generated.contains(
            "FLUIDS.register(\"acid\", ModFluids::createSource_FLUID_ACID)"
        ));
        assert!(generated.contains(
            "FLUIDS.register(\"flowing_acid\", ModFluids::createFlowing_FLUID_ACID)"
        ));
        assert!(generated.contains(
            "private static BaseFlowingFluid.Source createSource_FLUID_ACID()"
        ));
        assert!(generated.contains(
            "private static BaseFlowingFluid.Flowing createFlowing_FLUID_ACID()"
        ));
    }

    #[test]
    fn generated_dimension_toggle_uses_the_player_starting_dimension() {
        let routes = vec![
            LegacyTeleportRoute {
                destination_dimension: "demo:nonexistence".into(),
                destination_position: Some([776, 41, 348]),
                condition_dimension: Some("demo:nonexistence".into()),
                condition_matches_dimension: Some(false),
                preserve_source_position: false,
                requires_not_sneaking: false,
            },
            LegacyTeleportRoute {
                destination_dimension: "minecraft:overworld".into(),
                destination_position: None,
                condition_dimension: Some("demo:nonexistence".into()),
                condition_matches_dimension: Some(true),
                preserve_source_position: false,
                requires_not_sneaking: false,
            },
        ];
        let source = generate_legacy_action_item_java(
            "com.example.demo",
            "LegacyActionGalaxyBeacon",
            "Item",
            "Item.Properties properties",
            "super(properties);",
            &[],
            &routes,
            None,
            "demo",
        );

        assert!(source.contains(
            "String sourceDimension = serverPlayer.level().dimension().location().toString();"
        ));
        assert!(source.contains(
            "if (sourceDimension.equals(\"demo:nonexistence\") == false)"
        ));
        assert!(source.contains(
            "if (sourceDimension.equals(\"demo:nonexistence\") == true)"
        ));
        assert!(!source.contains(
            "if (serverPlayer.level().dimension().location().toString().equals("
        ));
    }

    #[test]
    fn legacy_action_item_keeps_routes_and_opens_recovered_item_gui() {
        let gui = crate::conversion::blocks::gui::NativeGuiPlan {
            key: "item_portable_beacon_85".to_owned(),
            source_gui_id: "85".to_owned(),
            source_handler_class: "GuiHandler".to_owned(),
            source_screen_class: "GuiPortableBeacon".to_owned(),
            source_menu_class: "ContainerPortableBeacon".to_owned(),
            source_path: "ItemPortableBeacon.java".to_owned(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![crate::conversion::blocks::gui::NativeGuiSlot { index: 0, x: 18, y: 12, is_output: false, is_fuel: false }],
            buttons: Vec::new(),
            associated_blocks: Vec::new(),
            associated_items: vec!["portable_beacon".to_owned()],
            requires_sneaking: false,
            requires_not_sneaking: true,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        let source = generate_legacy_action_item_java(
            "com.example", "LegacyActionPortableBeacon", "Item",
            "Item.Properties properties", "super(properties);", &[], &[], Some(&gui), "example"
        );
        assert!(source.contains("if (player.isCrouching()) return InteractionResultHolder.pass(stack);"));
        assert!(source.contains("serverPlayer.openMenu(new SimpleMenuProvider("));
        assert!(source.contains("new ModMenus."));
        assert!(source.contains("container.example.item_portable_beacon_85"));
    }
    #[test]
    fn maps_recovered_legacy_ai_tasks_and_normalizes_sound_ids() {
        let task = |target: bool, priority: i32, class: &str, args: &[&str]| AiTask {
            target, priority, class_name: class.into(), args: args.iter().map(|a| a.to_string()).collect(),
        };
        let (expr, _) = map_ai_task(&task(false, 1, "EntityAIWander", &["?", "1.5"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.5D)");
        let (expr, note) = map_ai_task(&task(false, 2, "MyEntityAIWanderALot", &["?", "16"]));
        assert!(expr.is_some() && note.contains("approximates"));
        let (expr, _) = map_ai_task(&task(true, 1, "EntityAIHurtByTarget", &["?", "1"]));
        assert!(expr.unwrap().contains("HurtByTargetGoal"));
        let (expr, note) = map_ai_task(&task(false, 3, "WeirdThing", &[]));
        assert!(expr.is_none() && note.contains("TODO"));
        let (expr, _) = map_ai_task(&task(false, 4, "WaterAvoidingRandomStrollGoal", &["?", "0.8"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomStrollGoal(this, 0.8D)");
        let (expr, _) = map_ai_task(&task(false, 5, "LeapAtTargetGoal", &["?", "0.6"]));
        assert!(expr.unwrap().contains("LeapAtTargetGoal(this, 0.6F)"));
        let (expr, _) = map_ai_task(&task(false, 6, "EntityAIMoveIndoors", &[]));
        assert_eq!(expr.unwrap(), "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new net.minecraft.world.entity.ai.goal.MoveTowardsRestrictionGoal(this, 1.0D) : new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this)");
        let (expr, _) = map_ai_task(&task(true, 2, "NearestAttackableTargetGoal", &["?", "EntityVillager"]));
        assert!(expr.unwrap().contains("Villager.class"));
        let (expr, _) = map_ai_task(&task(true, 2, "EntityAINearestAttackableTarget", &["?", "EntityCreeper", "false"]));
        assert!(expr.unwrap().contains("Creeper.class"));
        let (expr, _) = map_ai_task(&task(false, 2, "EntityAIAvoidEntity", &["?", "EntityWolf", "8.0", "0.8", "1.2"]));
        assert!(expr.unwrap().contains("Wolf.class"));
        assert!(legacy_target_entity_class("EntityNotInVanilla").ends_with("LivingEntity.class"));
        let (expr, _) = map_ai_task(&task(false, 7, "EntityAIFollowParent", &["?", "1.4"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.FollowParentGoal(this, 1.4D)");
        let (expr, _) = map_ai_task(&task(false, 8, "EntityAISit", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.SitWhenOrderedToGoal(this)");
        let (expr, _) = map_ai_task(&task(true, 3, "EntityAIOwnerHurtByTarget", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.target.OwnerHurtByTargetGoal(this)");
        let (expr, _) = map_ai_task(&task(true, 4, "EntityAIOwnerHurtTarget", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.target.OwnerHurtTargetGoal(this)");
        let (expr, _) = map_ai_task(&task(false, 9, "EntityAIMoveTowardsTarget", &["?", "1.1", "12"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.MoveTowardsTargetGoal(this, 1.1D, 12)");
        let (expr, _) = map_ai_task(&task(false, 10, "EntityAITempt", &["?", "1.2", "Items.wheat", "false"]));
        assert!(expr.unwrap().contains("minecraft:wheat"));
        let (expr, _) = map_ai_task(&task(false, 10, "EntityAITempt", &["?", "1.2", "?", "false"]));
        assert!(expr.is_none(), "an unknown food must remain unsupported instead of becoming poppy");
        assert_eq!(entity_sound_id("orespawn:Alo_Hurt").as_deref(), Some("alo_hurt"));
        assert_eq!(entity_sound_id("mob.cow.say"), None);
    }
    #[test]
    fn maps_ten_additional_generic_legacy_mob_goals() {
        let task = |class: &str, args: &[&str]| AiTask {
            target: false,
            priority: 3,
            class_name: class.into(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        };

        let (expr, note) = map_ai_task(&task("EntityAIBreakDoor", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.BreakDoorGoal(this, difficulty -> difficulty == net.minecraft.world.Difficulty.HARD)");
        assert!(note.is_empty());

        let (expr, _) = map_ai_task(&task("EntityAIBreakDoor", &["?", "180"]));
        assert!(expr.unwrap().contains("BreakDoorGoal(this, 180,"));

        let (expr, _) = map_ai_task(&task("EntityAIFollowMob", &["?", "1.25", "2.5", "12"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.FollowMobGoal(this, 1.25D, 2.5F, 12.0F)");

        let (expr, _) = map_ai_task(&task("EntityAIFollowBoat", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.FollowBoatGoal(this)");

        let (expr, _) = map_ai_task(&task("EntityAIRestrictSun", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.RestrictSunGoal(this)");

        let (expr, _) = map_ai_task(&task("EntityAITryFindWater", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.TryFindWaterGoal(this)");

        let (expr, _) = map_ai_task(&task("EntityAIBreathAir", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.BreathAirGoal(this)");

        let (expr, _) = map_ai_task(&task("EntityAIStrollThroughVillage", &["?", "40"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.StrollThroughVillageGoal(this, 40)");
        let (expr, _) = map_ai_task(&task("EntityAIStrollThroughVillage", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.StrollThroughVillageGoal(this, 10)");

        let (expr, _) = map_ai_task(&task("EntityAIMoveBackToVillage", &["?", "0.8", "true"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.MoveBackToVillageGoal(this, 0.8D, true)");

        let (expr, _) = map_ai_task(&task("EntityAIOcelotAttack", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.OcelotAttackGoal(this)");

        let (expr, _) = map_ai_task(&task("EntityAIClimbOnTopOfPowderSnow", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.ClimbOnTopOfPowderSnowGoal(this, this.level())");
    }

    #[test]
    fn maps_vanilla_and_registered_modded_entity_targets_precisely() {
        let task = |class: &str| AiTask {
            target: true,
            priority: 2,
            class_name: "EntityAINearestAttackableTarget".into(),
            args: vec!["?".into(), class.into(), "false".into()],
        };
        let cases = [
            ("EntityCaveSpider", "net.minecraft.world.entity.monster.CaveSpider.class"),
            ("EntitySilverfish", "net.minecraft.world.entity.monster.Silverfish.class"),
            ("EntityEndermite", "net.minecraft.world.entity.monster.Endermite.class"),
            ("EntityPhantom", "net.minecraft.world.entity.monster.Phantom.class"),
            ("EntityDrowned", "net.minecraft.world.entity.monster.Drowned.class"),
            ("EntityHusk", "net.minecraft.world.entity.monster.Husk.class"),
            ("EntityStray", "net.minecraft.world.entity.monster.Stray.class"),
            ("EntityWitherSkeleton", "net.minecraft.world.entity.monster.WitherSkeleton.class"),
            ("EntityVex", "net.minecraft.world.entity.monster.Vex.class"),
            ("EntityEvoker", "net.minecraft.world.entity.monster.Evoker.class"),
            ("EntityVindicator", "net.minecraft.world.entity.monster.Vindicator.class"),
            ("EntityPillager", "net.minecraft.world.entity.monster.Pillager.class"),
            ("EntityRavager", "net.minecraft.world.entity.monster.Ravager.class"),
            ("EntityShulker", "net.minecraft.world.entity.monster.Shulker.class"),
            ("EntityPiglin", "net.minecraft.world.entity.monster.piglin.Piglin.class"),
            ("EntityPiglinBrute", "net.minecraft.world.entity.monster.piglin.PiglinBrute.class"),
            ("EntityHoglin", "net.minecraft.world.entity.monster.hoglin.Hoglin.class"),
            ("EntityZoglin", "net.minecraft.world.entity.monster.Zoglin.class"),
            ("EntityStrider", "net.minecraft.world.entity.monster.Strider.class"),
            ("EntityLlama", "net.minecraft.world.entity.animal.horse.Llama.class"),
        ];
        for (legacy, expected) in cases {
            let (expression, _) = map_ai_task(&task(legacy));
            assert!(
                expression.unwrap().contains(expected),
                "legacy target {legacy} should map to {expected}"
            );
        }

        let mut imported = EntityMetadata {
            class_name: "EntityDeviantPiglin".into(),
            display_name: "Deviant Piglin".into(),
            registry_name: "deviant_piglin".into(),
            superclass: "EntityDeviantMob".into(),
            width: 0.6,
            height: 1.8,
            health: 60.0,
            movement_speed: 0.3,
            attack_damage: 8.0,
            armor: 0.0,
            follow_range: 32.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: EntityBehavior::default(),
        };
        let registered = vec![imported.clone()];
        let (expression, _) = map_ai_task_with_entities(
            &task("EntityDeviantPiglin"),
            &registered,
        );
        assert!(
            expression.unwrap().contains(&format!("{}.class", generated_entity_class(&imported))),
            "registered modded targets should use their generated entity class"
        );

        assert_eq!(
            legacy_target_entity_class_with_entities("EntityNotRegistered", &registered),
            "net.minecraft.world.entity.LivingEntity.class"
        );
    }

    #[test]
    fn emits_recovered_vanilla_breeding_items_in_the_generated_animal() {
        let mut entity = EntityMetadata {
            class_name: "EntityWheatBeast".into(),
            display_name: "Wheat Beast".into(),
            registry_name: "wheat_beast".into(),
            superclass: "EntityAnimal".into(),
            width: 0.9,
            height: 1.2,
            health: 24.0,
            movement_speed: 0.28,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: vec!["EntityAIMate".into()],
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        entity.behavior.breedable = true;
        entity.behavior.breeding_items = vec!["minecraft:wheat".into(), "minecraft:carrot".into()];
        let generated = generate_entity_java("com.example", &entity, None, None);
        assert!(generated.contains("minecraft:wheat"));
        assert!(generated.contains("minecraft:carrot"));
    }

    use tempfile::tempdir;
    use std::io::Write;

    #[test]
    fn ordinary_items_can_register_max_health_hit_hook_wrappers() {
        let item = ItemRecord {
            id: "echo_blade".to_owned(),
            class_name: "EchoBlade".to_owned(),
            source_path: "EchoBlade.java".to_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let rules = [crate::conversion::combat::plan::NativeMaxHealthAttackItemRule {
            registry_name: "echo_blade".to_owned(),
            divisor: 4,
            multiplier: 1.0,
            hit_return_value: Some(true),
            post_hit_effects: Vec::new(),
            health_conditions: crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions::default(),
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            mode_toggle_tag: None,
            lifesteal_on_hit: false,
            cooldown_true_damage: None,
        }];
        let registry = generate_items_java(
            "com.example", "example", &[item], &[], &[], &[], &[], &[], &[], &rules,
            &[],
        );
        assert!(registry.contains("DeferredItem<com.example.item.MaxHealthAttackEchoBlade>"));
        assert!(registry.contains("new com.example.item.MaxHealthAttackEchoBlade("));
        assert!(!registry.contains("\\n"), "generated registry must not contain escaped newline text");
        assert!(registry.contains(
            "ITEMS.register(\"echo_blade\", () -> new com.example.item.MaxHealthAttackEchoBlade(new Item.Properties().stacksTo(1)));"
        ));

        let generated = generate_max_health_attack_item_java(
            "com.example", "example", "MaxHealthAttackEchoBlade",
            "net.minecraft.world.item.Item", 4, 1.0, Some(true), &[],
            &crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions {
                target_health_max_fraction: Some(0.5),
                ..Default::default()
            },
            false, false, false, None
        );
        assert!(generated.contains("public class MaxHealthAttackEchoBlade extends net.minecraft.world.item.Item"));
        assert!(generated.contains("import net.minecraft.world.item.Item;"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(attacker, target, 4, 1.0F)"));
        assert!(generated.contains("target.getHealth() <= target.getMaxHealth() * 0.5F"));
        assert!(generated.contains("return true;"));
        assert!(generated.contains("public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker)"));

        let effect_scaled = generate_max_health_attack_item_java(
            "com.example", "example", "EffectScaledVenomBlade",
            "net.minecraft.world.item.Item", 5, 1.0, Some(true), &[],
            &crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions::default(),
            false, false, true, Some("bane_mode")
        );
        assert!(effect_scaled.contains("DataComponents.CUSTOM_DATA"));
        assert!(effect_scaled.contains("stackData.getBoolean(\"bane_mode\")"));
        assert!(effect_scaled.contains("target.getActiveEffects().size()"));
        assert!(effect_scaled.contains("CombatDamage.dealMaxHealthDamage(attacker, target, 5, effectCount)"));
        assert!(effect_scaled.contains("if (effectCount <= 0) return true;"));

        let exchanged = generate_max_health_attack_item_java(
            "com.example", "example", "HealthExchangeBlade",
            "net.minecraft.world.item.Item", 1, 0.0, Some(true), &[],
            &crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions::default(),
            true, true, false, None
        );
        assert!(exchanged.contains("target instanceof Player"));
        assert!(exchanged.contains("targetFraction = Math.round(target.getHealth() / target.getMaxHealth()"));
        assert!(exchanged.contains("attackerFraction = Math.round(attacker.getHealth() / attacker.getMaxHealth()"));
        assert!(exchanged.contains("target.setHealth(target.getMaxHealth() * attackerFraction)"));
        assert!(exchanged.contains("attacker.setHealth(attacker.getMaxHealth() * targetFraction)"));
        assert!(!exchanged.contains("CombatDamage.dealMaxHealthDamage"));
    }

    #[test]
    fn custom_armor_adapter_uses_the_neo_forge_humanoid_pose_copy_contract() {
        let source = generate_custom_armor_item_java(
            "demo", "RubyHelmet", "ConvertedRubyArmorModel", "ruby_armor", "helmet", 165,
            "demo_mod", Some("textures/armor/ruby_armor.png"), &[]
        );
        assert!(source.contains("public HumanoidModel<?> getHumanoidArmorModel("));
        assert!(source.contains("HumanoidModel<?> original"));
        assert!(source.contains("return this.humanoidModel;"));
        // Keep NeoForge's default getGenericArmorModel implementation: it copies the
        // original humanoid pose into the replacement returned by getHumanoidArmorModel.
        assert!(!source.contains("getGenericArmorModel("));
        assert!(source.contains("this.humanoidModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);"));
        assert!(source.contains("this.animationModel.setArmorSlot(equipmentSlot);"));
        assert!(source.contains("this.humanoidModel.body.visible = slot == EquipmentSlot.CHEST;"));
        assert!(source.contains("getArmorTexture(ItemStack stack, Entity entity, EquipmentSlot slot, ArmorMaterial.Layer layer, boolean innerModel)"));
        assert!(source.contains("ResourceLocation.fromNamespaceAndPath(\"demo_mod\", \"textures/armor/ruby_armor.png\")"));
    }

    #[test]
    fn resolves_direct_get_armor_texture_paths_from_java_source_literals() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let texture = resources.join("assets/lostinfinity/textures/armor/vampyreon_armor.png");
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&texture, b"armor texture").unwrap();
        let source = ArmorSetSource {
            prefix: "vampyreon".into(),
            registry_name: "vampyreon_armor".into(),
            fields: BTreeMap::new(),
            registered_piece_ids: BTreeMap::new(),
            source_paths: Vec::new(),
            source_text: r#"return "lostinfinity:textures/armor/vampyreon_armor.png";"#.into(),
        };
        assert_eq!(find_compiled_armor_texture_file(&resources, "lostinfinity", &source), Some(texture));
    }

    #[test]
    fn resolves_registered_block_textures_from_generated_resources() {
        let temp = tempdir().unwrap();
        let namespace = temp.path().join("assets/examplemod");
        let textures_root = namespace.join("textures");
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::create_dir_all(namespace.join("models/block")).unwrap();
        fs::create_dir_all(textures_root.join("blocks")).unwrap();
        fs::create_dir_all(textures_root.join("entity/cthulhu")).unwrap();

        // Mirror packaged output resources. No repo fixture or installed mod is required.
        fs::write(
            namespace.join("blockstates/cthulhu_spawner.json"),
            r#"{ "variants": { "facing=north": { "model": "examplemod:cthulhu_spawner" } } }"#,
        ).unwrap();
        fs::write(
            namespace.join("models/block/cthulhu_spawner.json"),
            r#"{ "parent": "block/orientable", "textures": {
                "top": "examplemod:blocks/cthulhu_spawner_top",
                "front": "examplemod:blocks/cthulhu_spawner_front",
                "side": "examplemod:blocks/cthulhu_spawner_side"
            } }"#,
        ).unwrap();
        fs::write(textures_root.join("blocks/cthulhu_spawner_front.png"), b"front").unwrap();
        fs::write(textures_root.join("blocks/cthulhu_spawner_side.png"), b"side").unwrap();
        fs::write(textures_root.join("blocks/cthulhu_spawner_top.png"), b"top").unwrap();
        fs::write(textures_root.join("entity/cthulhu/cthulhu.png"), b"unrelated entity skin").unwrap();

        let textures = TextureIndex::build(&textures_root);
        let resolved = find_block_texture_from_blockstate(
            &textures, "examplemod", &namespace, "cthulhu_spawner"
        );
        assert_eq!(
            resolved.as_deref(),
            Some("examplemod:blocks/cthulhu_spawner_front"),
            "registered blocks must use the referenced model texture, not an unrelated entity skin"
        );
    }

    #[test]
    fn finds_legacy_namespaced_armor_texture_paths_with_leading_slash() {
        let references = texture_references_from_source(
            r#"return "/lostinfinity:textures/armor/filtration_mask.png";"#,
            false,
        );
        assert!(references.iter().any(|value| value == "lostinfinity:textures/armor/filtration_mask.png"));
    }

    #[test]
    fn resource_location_textures_are_linked_but_model_variants_are_not() {
        let references = texture_references_from_source(
            r#"
                new ResourceLocation("targetmod:items/direct_icon");
                new ResourceLocation(MOD_ID, "items/namespace_constant_icon");
                new ModelResourceLocation("targetmod:ruby", "inventory");
            "#,
            false,
        );
        assert!(references.iter().any(|value| value == "targetmod:items/direct_icon"));
        assert!(references.iter().any(|value| value == "items/namespace_constant_icon"));
        assert!(!references.iter().any(|value| value == "inventory"));
        assert!(!references.iter().any(|value| value == "targetmod:ruby"));
    }

    #[test]
    fn resolves_lost_infinity_item_textures_from_legacy_class_names() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let textures = TextureIndex::build(&fixture.join("assets/lostinfinity/textures"));
        let texture = find_texture_reference_indexed(
            &textures,
            "lostinfinity",
            "ItemAbyssalCurse",
            "xol.lostinfinity.item.weapon.ItemAbyssalCurse",
        );
        assert_eq!(
            texture.as_deref(),
            Some("lostinfinity:items/abyssal_curse"),
            "a legacy Item-prefixed class should match its lowercase texture basename"
        );
    }

    #[test]
    fn emits_flying_and_swimming_navigation_goals_and_path_malus() {
        let mut flyer = EntityMetadata {
            class_name: "EntityDeviantSkyworm".to_owned(),
            display_name: "Deviant Skyworm".to_owned(),
            registry_name: "deviant_skyworm".to_owned(),
            superclass: "EntityFloatingDeviant".to_owned(),
            width: 2.5, height: 2.8, health: 200.0, movement_speed: 0.25,
            attack_damage: 0.0, armor: 0.0, follow_range: 64.0, xp: 0,
            fire_immune: false, water_mob: false, flying_mob: true,
            ai_classes: vec!["EntityAIRandomFly".to_owned()], warnings: Vec::new(),
            behavior: Default::default(),
        };
        flyer.behavior.pathfinding_malus.insert("WATER".to_owned(), -1.0);
        let generated_flyer = generate_entity_java("com.example", &flyer, None, None);
        assert!(generated_flyer.contains("FlyingPathNavigation"));
        assert!(generated_flyer.contains("FlyingMoveControl"));
        assert!(generated_flyer.contains("isNoGravity"));
        assert!(generated_flyer.contains("WaterAvoidingRandomFlyingGoal"));
        assert!(generated_flyer.contains("PathType.WATER"));

        let mut swimmer = flyer.clone();
        swimmer.class_name = "EntityDeepFish".to_owned();
        swimmer.registry_name = "deep_fish".to_owned();
        swimmer.superclass = "EntityWaterAnimal".to_owned();
        swimmer.flying_mob = false;
        swimmer.water_mob = true;
        swimmer.behavior.pathfinding_malus.clear();
        let generated_swimmer = generate_entity_java("com.example", &swimmer, None, None);
        assert!(generated_swimmer.contains("WaterBoundPathNavigation"));
        assert!(generated_swimmer.contains("SmoothSwimmingMoveControl"));
        assert!(generated_swimmer.contains("RandomSwimmingGoal"));
        assert!(!generated_swimmer.contains("FlyingPathNavigation"));
    }

    #[test]
    fn emits_spawn_placement_and_source_specific_dimension_difficulty_and_chance_rules() {
        let mut entity = EntityMetadata {
            class_name: "EntityDeviantSkyworm".to_owned(),
            display_name: "Deviant Skyworm".to_owned(),
            registry_name: "deviant_skyworm".to_owned(),
            superclass: "EntityFloatingDeviant".to_owned(),
            width: 2.5, height: 2.8, health: 200.0, movement_speed: 0.25,
            attack_damage: 0.0, armor: 0.0, follow_range: 64.0, xp: 0,
            fire_immune: false, water_mob: false, flying_mob: true,
            ai_classes: Vec::new(), warnings: Vec::new(), behavior: Default::default(),
        };
        entity.behavior.spawn_rules = crate::discovery::mod_graph::SpawnBehavior {
            has_spawn_predicate: false, dimension_id: Some(0), reject_peaceful: true, random_chance_one_in: Some(5),
        };
        let generated = generate_entity_spawn_placements_java("com.example", &[entity]);
        assert!(generated.contains("SpawnPlacementTypes.NO_RESTRICTIONS"));
        assert!(generated.contains("Heightmap.Types.WORLD_SURFACE"));
        assert!(generated.contains("level.getLevel().dimension() == Level.OVERWORLD"));
        assert!(generated.contains("level.getDifficulty() != Difficulty.PEACEFUL"));
        assert!(generated.contains("random.nextInt(5) == 0"));
        assert!(generated.contains("RegisterSpawnPlacementsEvent.Operation.REPLACE"));
    }

    #[test]
    fn applies_renderer_scale_to_regular_mob_models_without_resizing_hitbox() {
        let temp = tempdir().unwrap();
        let mut entity = EntityMetadata {
            class_name: "EntityDeviantSkyworm".to_owned(),
            display_name: "Deviant Skyworm".to_owned(),
            registry_name: "deviant_skyworm".to_owned(),
            superclass: "EntityFloatingDeviant".to_owned(),
            width: 2.5, height: 2.8, health: 200.0, movement_speed: 0.25,
            attack_damage: 0.0, armor: 0.0, follow_range: 64.0, xp: 0,
            fire_immune: false, water_mob: false, flying_mob: true,
            ai_classes: Vec::new(), warnings: Vec::new(), behavior: Default::default(),
        };
        entity.behavior.render_scale = Some(3.0);
        let generated = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity], &[], &[], &[], &[], &[]
        );
        assert!(generated.contains("poseStack.scale(3F, 3F, 3F)"));
    }


    #[test]
    fn cthulhu_renderer_preserves_the_original_fourfold_visual_scale() {
        let temp = tempdir().unwrap();
        let entity = EntityMetadata {
            class_name: "xol.lostinfinity.mob.entity.cthulhu.EntityCthulhu".to_owned(),
            display_name: "Cthulhu".to_owned(),
            registry_name: "lostinfinity:cthulhu".to_owned(),
            superclass: "EntityMultipleLives".to_owned(),
            width: 15.0,
            height: 15.0,
            health: 15000.0,
            movement_speed: 0.0,
            attack_damage: 0.0,
            armor: 0.0,
            follow_range: 96.0,
            xp: 0,
            fire_immune: false,
            water_mob: false,
            flying_mob: true,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        let generated = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity], &[], &[], &[], &[], &[]
        );
        assert!(generated.contains("poseStack.scale(4F, 4F, 4F)"));
    }

    #[test]
    fn entity_registry_uses_mob_category_enum_constants() {
        let entity = EntityMetadata {
            class_name: "EntityRubyBeast".to_owned(),
            display_name: "Ruby Beast".to_owned(),
            registry_name: "ruby_beast".to_owned(),
            superclass: "EntityMob".to_owned(),
            width: 0.8,
            height: 1.9,
            health: 30.0,
            movement_speed: 0.25,
            attack_damage: 5.0,
            armor: 2.0,
            follow_range: 24.0,
            xp: 7,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
         behavior: Default::default(), };
        let generated = generate_entities_java(
            "com.example.converted", "converted", &[entity], &[], &[], &BTreeSet::new()
        );
        assert!(generated.contains("MobCategory.MONSTER"));
        assert!(!generated.contains("MobCategory::MONSTER"));
    }

    #[test]
    fn entity_renderer_imports_generated_entity_classes_from_entity_package() {
        let temp = tempdir().unwrap();
        let entities = vec![EntityMetadata {
            class_name: "EntityRubyBeast".to_owned(),
            display_name: "Ruby Beast".to_owned(),
            registry_name: "ruby_beast".to_owned(),
            superclass: "EntityMob".to_owned(),
            width: 0.8,
            height: 1.9,
            health: 30.0,
            movement_speed: 0.25,
            attack_damage: 5.0,
            armor: 2.0,
            follow_range: 24.0,
            xp: 7,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
         behavior: Default::default(), }];

        let generated = generate_entity_renderers_java(
            "com.example.converted", "converted", temp.path(), &entities, &[], &[], &[], &[], &[]
        );

        assert!(generated.contains("package com.example.converted.client;"));
        assert!(generated.contains("import com.example.converted.entity.*;"));
        assert!(!generated.contains("import com.example.converted.client.model.*;"));
        assert!(generated.contains("MobRenderer<ConvertedEntityRubyBeast"));
        assert!(generated.contains("getTextureLocation(ConvertedEntityRubyBeast entity)"));

        let mut cow_entity = entities[0].clone();
        cow_entity.behavior.vanilla_model = Some("ModelCow".to_owned());
        let cow_generated = generate_entity_renderers_java(
            "com.example.converted", "converted", temp.path(), &[cow_entity], &[], &[], &[], &[], &[]
        );
        assert!(cow_generated.contains(
            "new MobRenderer<ConvertedEntityRubyBeast, net.minecraft.client.model.CowModel<ConvertedEntityRubyBeast>>(context"
        ));
        assert!(cow_generated.contains("getTextureLocation(ConvertedEntityRubyBeast entity)"));

        let mut spider_entity = entities[0].clone();
        spider_entity.behavior.vanilla_model = Some("ModelSpider".to_owned());
        let spider_generated = generate_entity_renderers_java(
            "com.example.converted", "converted", temp.path(), &[spider_entity], &[], &[], &[], &[], &[]
        );
        assert!(spider_generated.contains(
            "new MobRenderer<ConvertedEntityRubyBeast, net.minecraft.client.model.SpiderModel<ConvertedEntityRubyBeast>>(context"
        ));
    }

    #[test]
    fn deviant_texture_stages_are_used_by_vanilla_and_fallback_renderers() {
        let temp = tempdir().unwrap();
        let mut entity = EntityMetadata {
            class_name: "EntityDeviantPiglin".to_owned(),
            display_name: "Deviant Piglin".to_owned(),
            registry_name: "deviant_piglin".to_owned(),
            superclass: "EntityDeviantMob".to_owned(),
            width: 0.6,
            height: 1.95,
            health: 80.0,
            movement_speed: 0.3,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        entity.behavior.vanilla_model = Some("ModelPig".to_owned());
        let registration = crate::discovery::mod_graph::RendererRegistration {
            entity_class: "EntityDeviantPiglin".to_owned(),
            renderer_class: "RenderDeviantPiglin".to_owned(),
            model_class: "ModelDeviantPiglin".to_owned(),
            model_args: Vec::new(),
            renderer_args: Vec::new(),
            shadow_size: 0.5,
            visual_scale: 1.0,
            texture_refs: Vec::new(),
            mutation_texture_refs: BTreeMap::from([
                (1, "textures/entity/deviant/super_deviantpiglin_1.png".to_owned()),
                (2, "textures/entity/deviant/super_deviantpiglin_2.png".to_owned()),
                (3, "textures/entity/deviant/super_deviantpiglin_3.png".to_owned()),
            ]),
            source_class: "RenderDeviantPiglin.java".to_owned(),
            source_offset: 0,
            hidden: false,
        };
        let generated = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity.clone()], &[], &[], &[], &[],
            &[registration.clone()]
        );
        assert!(generated.contains("case 1 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_1.png\")"));
        assert!(generated.contains("case 2 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_2.png\")"));
        assert!(generated.contains("case 3 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_3.png\")"));
        assert!(generated.contains("switch (entity.getLegacyMutation())"));
        assert!(generated.contains("net.minecraft.client.model.PigModel<ConvertedEntityDeviantPiglin>"));

        entity.behavior.vanilla_model = None;
        let fallback = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity], &[], &[], &[], &[],
            &[registration]
        );
        assert!(fallback.contains("switch (entity.getLegacyMutation())"));
        assert!(fallback.contains(
            "case 3 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_3.png\")"
        ));
    }

    #[test]
    fn uses_legacy_unlocalized_name_translation_for_registry_display_name() {
        let mut localization = Map::new();
        localization.insert("item.demo.rubyBlade".to_owned(), json!("Ruby Blade"));
        localize_generated_entry(
            &mut localization,
            "item.demo.ruby_sword".to_owned(),
            "demo",
            "item",
            "ruby_sword",
            r#"class RubySword extends Item { RubySword() { setUnlocalizedName("rubyBlade"); } }"#,
        );
        assert_eq!(localization["item.demo.ruby_sword"], "Ruby Blade");
    }

    #[test]
    fn writes_item_and_block_models_with_matching_copied_textures() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let resources = tempdir().unwrap();
        let source_textures = fixture.join("assets/lostinfinity/textures");
        let target_textures = resources.path().join("assets/lostinfinity/textures");
        for entry in WalkDir::new(&source_textures).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() { continue; }
            let relative = entry.path().strip_prefix(&source_textures).unwrap();
            let destination = target_textures.join(relative);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::copy(entry.path(), destination).unwrap();
        }

        let items = vec![ItemRecord {
            id: "abyssal_curse".to_owned(),
            class_name: "ItemAbyssalCurse".to_owned(),
            source_path: fixture.join("xol/lostinfinity/item/weapon/ItemAbyssalCurse.class").to_string_lossy().into_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        }];
        let blocks = vec![BlockRecord {
            id: "cthulhu_spawner".to_owned(),
            class_name: "BlockCthulhuSpawner".to_owned(),
            source_path: fixture.join("xol/lostinfinity/block/misc/BlockCthulhuSpawner.class").to_string_lossy().into_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        }];

        write_native_resources(resources.path(), "lostinfinity", &items, &[], &blocks, &[], &[]).unwrap();

        let item_model: Value = serde_json::from_slice(&fs::read(
            resources.path().join("assets/lostinfinity/models/item/abyssal_curse.json")
        ).unwrap()).unwrap();
        assert_eq!(item_model["textures"]["layer0"], "lostinfinity:items/abyssal_curse");

        let block_model: Value = serde_json::from_slice(&fs::read(
            resources.path().join("assets/lostinfinity/models/block/cthulhu_spawner.json")
        ).unwrap()).unwrap();
        assert_eq!(
            block_model["textures"]["all"].as_str(),
            Some("lostinfinity:blocks/cthulhu_spawner_front"),
            "the class has no texture literal, so its named front-face asset must be recovered generically: {block_model}"
        );
    }

    #[test]
    fn resolves_compiled_armor_texture_paths_and_bare_item_texture_identifiers() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let textures = TextureIndex::build(&fixture.join("assets/lostinfinity/textures"));
        let class_path = fixture.join("xol/lostinfinity/item/armor/ItemFiltrationMask.class");
        let resolved = find_texture_reference_for_source_indexed(
            &textures,
            "lostinfinity",
            &class_path.to_string_lossy(),
            "",
            false,
        );
        assert_eq!(resolved.as_deref(), Some("lostinfinity:armor/filtration_mask"));

        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path().join("textures/items")).unwrap();
        fs::write(temp.path().join("textures/items/ruby_icon.png"), b"png").unwrap();
        let texture_index = TextureIndex::build(&temp.path().join("textures"));
        let bare_name = find_texture_reference_from_compiled_literals(
            &texture_index,
            "converted",
            &["ruby_icon".to_owned()],
            false,
        );
        assert_eq!(bare_name.as_deref(), Some("converted:items/ruby_icon"));
    }

    #[test]
    fn links_forge_112_item_and_block_texture_apis_to_native_121_models() {
        let temp = tempdir().unwrap();
        let textures = temp.path().join("assets/targetmod/textures");
        for relative in [
            "items/custom_item_icon.png",
            "items/obfuscated_item_icon.png",
            "blocks/custom_block_icon.png",
            "blocks/obfuscated_block_icon.png",
        ] {
            let path = textures.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"png").unwrap();
        }

        let items = vec![
            ItemRecord {
                id: "registered_item".to_owned(),
                class_name: "RegisteredItem".to_owned(),
                source_path: "RegisteredItem.java".to_owned(),
                source_text: r#"
                    public class RegisteredItem extends Item {
                        private static final String iconName = "targetmod:items/custom_item_icon";
                    }
                "#.to_owned(),
                stack_size: 64, kind: "item".to_owned(), lore: Vec::new(),
                projectile_entity: None, food: None, durability: None, rarity: None,
                fire_resistant: false, craft_remainder: None, no_repair: false,
                warnings: Vec::new(),
            },
            ItemRecord {
                id: "obfuscated_item".to_owned(),
                class_name: "ObfuscatedItem".to_owned(),
                source_path: "ObfuscatedItem.java".to_owned(),
                source_text: r#"
                    public class ObfuscatedItem extends Item {
                        public ObfuscatedItem() { func_111206_d("targetmod:items/obfuscated_item_icon"); }
                    }
                "#.to_owned(),
                stack_size: 64, kind: "item".to_owned(), lore: Vec::new(),
                projectile_entity: None, food: None, durability: None, rarity: None,
                fire_resistant: false, craft_remainder: None, no_repair: false,
                warnings: Vec::new(),
            },
        ];
        let blocks = vec![
            BlockRecord {
                id: "registered_block".to_owned(),
                class_name: "RegisteredBlock".to_owned(),
                source_path: "RegisteredBlock.java".to_owned(),
                properties: Map::new(), plant_like: false, shape: "cube".to_owned(),
                source_text: r#"
                    public class RegisteredBlock extends Block {
                        private static final ResourceLocation TEXTURE =
                            new ResourceLocation("targetmod:blocks/custom_block_icon");
                    }
                "#.to_owned(),
                warnings: Vec::new(),
            },
            BlockRecord {
                id: "obfuscated_block".to_owned(),
                class_name: "ObfuscatedBlock".to_owned(),
                source_path: "ObfuscatedBlock.java".to_owned(),
                properties: Map::new(), plant_like: false, shape: "cube".to_owned(),
                source_text: r#"
                    public class ObfuscatedBlock extends Block {
                        public ObfuscatedBlock() { func_149658_d("targetmod:blocks/obfuscated_block_icon"); }
                    }
                "#.to_owned(),
                warnings: Vec::new(),
            },
        ];

        write_native_resources(temp.path(), "targetmod", &items, &[], &blocks, &[], &[]).unwrap();

        for (id, expected) in [
            ("registered_item", "targetmod:items/custom_item_icon"),
            ("obfuscated_item", "targetmod:items/obfuscated_item_icon"),
        ] {
            let model: Value = serde_json::from_slice(&fs::read(
                temp.path().join(format!("assets/targetmod/models/item/{id}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["textures"]["layer0"], expected, "{id} model: {model}");
        }
        for (id, expected) in [
            ("registered_block", "targetmod:blocks/custom_block_icon"),
            ("obfuscated_block", "targetmod:blocks/obfuscated_block_icon"),
        ] {
            let model: Value = serde_json::from_slice(&fs::read(
                temp.path().join(format!("assets/targetmod/models/block/{id}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["textures"]["all"], expected, "{id} model: {model}");
        }
    }

    #[test]
    fn resolves_legacy_item_texture_names_to_imported_target_assets() {
        let temp = tempdir().unwrap();
        let textures = temp.path().join("textures");
        fs::create_dir_all(textures.join("items")).unwrap();
        fs::write(textures.join("items/ruby_icon.png"), b"png").unwrap();

        let resolved = find_texture_reference_from_source(
            &textures,
            "targetmod",
            r#"class RubyItem extends Item { RubyItem() { setTextureName("oldmod:items/Ruby_Icon"); } }"#,
            false,
        );
        assert_eq!(resolved.as_deref(), Some("targetmod:items/ruby_icon"));
    }

    #[test]
    fn links_compiled_filtration_mask_texture_and_custom_armor_model() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let armor_sources = crate::targets::mcreator::elements::armor::discover_armor_sources(&[fixture.clone()]).unwrap();
        let resources = tempdir().unwrap();
        let source_texture = fixture.join("assets/lostinfinity/textures/armor/filtration_mask.png");
        let target_texture = resources.path()
            .join("assets/lostinfinity/textures/armor/filtration_mask.png");
        fs::create_dir_all(target_texture.parent().unwrap()).unwrap();
        fs::copy(&source_texture, &target_texture).unwrap();

        let armors = collect_native_armors(
            &armor_sources,
            &[],
            &LegacyLanguageLoreIndex::default(),
            &BTreeMap::new(),
            &[],
            resources.path(),
            "lostinfinity",
        ).unwrap();
        let mask = armors.iter()
            .find(|armor| armor.source_prefix.eq_ignore_ascii_case("FiltrationMask"))
            .expect("Filtration Mask should become a native armor set/material");
        assert_eq!(mask.pieces.len(), 1);
        let piece = &mask.pieces[0];
        assert_eq!(piece.part, "helmet");
        assert_eq!(piece.id, "filtration_mask");
        assert_eq!(
            mask.armor_texture_path.as_deref(),
            Some("textures/armor/filtration_mask.png"),
            "NeoForge's item texture override must resolve to the copied legacy texture path without a duplicated textures/ segment"
        );
        assert!(piece.generated_model_class.as_deref().is_some_and(|name| name.contains("ModelArmorFiltrationMask")));
        assert!(piece.model_source_path.as_deref().is_some_and(|path| {
            Path::new(path).file_name().and_then(|name| name.to_str())
                == Some("ModelArmorFiltrationMask.class")
        }));
        assert!(resources.path().join("assets/lostinfinity/textures/models/armor/filtration_mask_layer_1.png").is_file());
        assert!(resources.path().join("assets/lostinfinity/textures/models/armor/filtration_mask_layer_2.png").is_file());

        let mut model_warnings = Vec::new();
        let models = collect_native_armor_models(&armors, "lostinfinity", "com.example.converted", &mut model_warnings);
        // The fixture has several armor sets with compiled geometry (Filtration Mask,
        // Bionic Veggitron, ...); every distinct geometry class must be emitted once.
        let expected_models: BTreeSet<&str> = armors.iter()
            .flat_map(|armor| armor.pieces.iter())
            .filter_map(|piece| piece.model_source_path.as_deref())
            .collect();
        assert_eq!(
            models.len(), expected_models.len(),
            "each discovered compiled armor geometry should be emitted exactly once: {model_warnings:?}"
        );
        let mask_model = models.iter()
            .find(|model| model.generated_class == "ConvertedModelArmorFiltrationMask")
            .unwrap_or_else(|| panic!("the Filtration Mask geometry should be emitted: {model_warnings:?}"));
        assert!(mask_model.model_java.contains("class ConvertedModelArmorFiltrationMask"));
        assert!(
            mask_model.model_java.contains("PartDefinition field_78116_c = bridgeHeadAnchor.addOrReplaceChild")
                || mask_model.model_java.contains("PartDefinition head = bridgeHeadAnchor.addOrReplaceChild"),
            "the legacy biped head bone must remain nested below the HumanoidModel head anchor"
        );
        assert!(
            mask_model.model_java.contains("root.getChild(\"head\").getChild(\"head\")"),
            "the animated legacy head node must be a child of the rendered head anchor"
        );
    }

    #[test]
    fn generated_armor_sources_import_their_model_types_and_lore_formatting() {
        let model = NativeArmorModelSource {
            source_path: "ModelArmorWing.class".to_owned(),
            generated_class: "ConvertedModelArmorWing".to_owned(),
            model_java: String::new(),
            animation_java: None,
        };
        let second_model = NativeArmorModelSource {
            source_path: "ModelArmorMask.class".to_owned(),
            generated_class: "ConvertedModelArmorMask".to_owned(),
            model_java: String::new(),
            animation_java: None,
        };
        let event_java = generate_armor_models_event_java(
            "com.example.converted",
            &[model, second_model],
        );
        assert!(event_java.contains(
            "import com.example.converted.client.model.ConvertedModelArmorMask;\nimport com.example.converted.client.model.ConvertedModelArmorWing;\nimport com.example.converted.NeoForgeMod;"
        ));
        assert!(event_java.contains(
            "event.registerLayerDefinition(ConvertedModelArmorWing.LAYER_LOCATION, ConvertedModelArmorWing::createBodyLayer);"
        ));
        assert!(event_java.contains(
            "event.registerLayerDefinition(ConvertedModelArmorMask.LAYER_LOCATION, ConvertedModelArmorMask::createBodyLayer);"
        ));

        let item_java = generate_custom_armor_item_java(
            "com.example.converted",
            "CustomArmorWing",
            "ConvertedModelArmorWing",
            "wing_armor",
            "helmet",
            100,
            "com.example.converted",
            Some("textures/armor/wing_armor.png"),
            &["§6Golden legacy lore".to_owned()],
        );
        assert!(item_java.contains("ResourceLocation.fromNamespaceAndPath(\"com.example.converted\", \"textures/armor/wing_armor.png\")"));
        assert!(item_java.contains("import net.minecraft.ChatFormatting;"));
        assert!(item_java.contains("ChatFormatting.GOLD"));
    }

    #[test]
    fn assigns_generated_items_and_block_items_to_recovered_creative_tabs() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("BaseBlade.java"), r#"
            class BaseBlade extends Item {
                BaseBlade() { setCreativeTab(CreativeTabs.tabCombat); }
            }
            class RubyBlade extends BaseBlade { }
        "#).unwrap();
        fs::write(temp.path().join("CustomTabs.java"), r#"
            class CustomTabs {
                public static final CreativeTabs RUBY_TAB = new CreativeTabs("ruby_gems");
                public static final Supplier<CreativeModeTab> MODERN_RUBY_TAB =
                    CREATIVE_TABS.register("modern_ruby", () -> CreativeModeTab.builder()
                        .title(Component.literal("The Ruby Arsenal"))
                        .displayItems((params, output) -> {
                            output.accept(ModItems.RUBY_GEM.get());
                            output.accept(ModItems.RUBY_BLADE.get());
                        })
                        .build());
            }
            class RubyGem extends Item {
                RubyGem() { setCreativeTab(CustomTabs.RUBY_TAB); }
            }
        "#).unwrap();
        let catalog = CreativeTabCatalog::load(&[temp.path().to_path_buf()]);
        let mut items = vec![ItemRecord {
            id: "ruby_blade".to_owned(),
            class_name: "RubyBlade".to_owned(),
            source_path: "RubyBlade.java".to_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        }];
        items.push(ItemRecord {
            id: "ruby_gem".to_owned(),
            class_name: "RubyGem".to_owned(),
            source_path: "CustomTabs.java".to_owned(),
            source_text: String::new(),
            stack_size: 64,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        });
        let blocks = vec![BlockRecord {
            id: "ruby_ore".to_owned(),
            class_name: "RubyOre".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        }];
        let block_sources = vec![BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "setCreativeTab(CreativeTabs.tabBlock);".to_owned(),
        }];

        let assignments = native_creative_tab_assignments(
            &catalog, &items, &[], &blocks, &[], &[], &block_sources,
            &BTreeMap::from([
                ("RUBY_GEM".to_owned(), BTreeSet::from(["ruby_gem".to_owned()])),
                ("RUBY_BLADE".to_owned(), BTreeSet::from(["ruby_blade".to_owned()])),
            ]),
        );
        assert!(assignments["BUILDING_BLOCKS"].contains("BLOCK_ITEM_RUBY_ORE"));
        assert!(assignments["CUSTOM::ruby_gems"].contains("ITEM_RUBY_GEM"));
        assert!(assignments["CUSTOM::modern_ruby"].contains("ITEM_RUBY_GEM"));
        assert!(assignments["CUSTOM::modern_ruby"].contains("ITEM_RUBY_BLADE"));
        assert!(!assignments.get("COMBAT").is_some_and(|fields| fields.contains("ITEM_RUBY_BLADE")));

        let generated = generate_creative_tabs_java("com.example", "example", &assignments, &[], &catalog.custom_tabs);
        assert!(generated.contains("BuildCreativeModeTabContentsEvent"));
        assert!(generated.contains("modEventBus.addListener(ModCreativeTabs::addConvertedItems)"));
        assert!(generated.contains("CreativeModeTabs.BUILDING_BLOCKS"));
        assert!(generated.contains("ModItems.ITEM_RUBY_BLADE.get()"));
        assert!(generated.contains("ModItems.BLOCK_ITEM_RUBY_ORE.get()"));
        assert!(generated.contains("DeferredRegister.create(Registries.CREATIVE_MODE_TAB, NeoForgeMod.MOD_ID)"));
        assert!(generated.contains("CREATIVE_TABS.register(\"ruby_gems\""));
        assert!(generated.contains("CREATIVE_TABS.register(\"modern_ruby\""));
        assert!(generated.contains(".title(Component.translatable(\"itemGroup.example.modern_ruby\"))"));
        assert!(generated.contains(".title(Component.translatable(\"itemGroup.example.ruby_gems\"))"));
        assert!(generated.contains("output.accept(ModItems.ITEM_RUBY_GEM.get())"));
        assert!(generated.contains("ITEM_RUBY_GEM.get()"));
        assert!(generated.find("CREATIVE_TABS.register(\"ruby_gems\"").unwrap()
            < generated.find("addConvertedItems(BuildCreativeModeTabContentsEvent").unwrap());

        // The final @Mod entrypoint, not an earlier intermediate write, must
        // attach both the custom tab DeferredRegister and the vanilla-tab listener.
        let entrypoint = generate_mod_entrypoint(
            "com.example", "example",
            false, false, false, false, false, false,
            false, false, false, false, true, false,
        );
        assert!(entrypoint.contains("import com.example.registry.ModCreativeTabs;"));
        assert!(entrypoint.contains("ModCreativeTabs.register(modEventBus);"));
        assert!(entrypoint.find("ModItems.register(modEventBus);").unwrap()
            < entrypoint.find("ModCreativeTabs.register(modEventBus);").unwrap());
    }

    #[test]
    fn infers_minimal_blocks_from_matching_blockstate_namespace_only() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("assets/demo/blockstates")).unwrap();
        fs::create_dir_all(root.join("assets/dependency/blockstates")).unwrap();
        fs::write(root.join("mcmod.info"), r#"{"modid":"demo","name":"Demo Mod"}"#).unwrap();
        fs::write(root.join("assets/demo/blockstates/ruby_ore.json"), r#"{"variants":{"":{"model":"demo:block/ruby_ore"}}}"#).unwrap();
        fs::write(root.join("assets/dependency/blockstates/other_ore.json"), r#"{"variants":{"":{"model":"dependency:block/other_ore"}}}"#).unwrap();

        let mut warnings = Vec::new();
        let found = discover_blockstate_fallbacks(&[root.to_path_buf()], "demo", &mut warnings);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].registry_name, "ruby_ore");
        assert_eq!(found[0].class_name, "ResourceBlockstateFallback");
        assert!(warnings.iter().any(|warning| warning.contains("inferred from the mod's blockstate JSON")));
    }

    #[test]
    fn detects_versioned_api_overrides_and_typed_calls_for_port_report() {
        let temp = tempdir().unwrap();
        fs::write(
            temp.path().join("ExampleItem.java"),
            r#"
                class ExampleItem extends Item {
                    public ItemStack onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                        ItemStack stack = player.getHeldItem();
                        stack.getItem();
                        GameRegistry.registerItem(this, "example_item");
                        return stack;
                    }
                }
            "#,
        ).unwrap();

        let found = detect_legacy_api_methods(&[temp.path().to_path_buf()], None);
        assert!(found.iter().any(|entry| entry.source_owner == "Item" && entry.source_method == "onItemRightClick"));
        assert!(found.iter().any(|entry| entry.source_owner == "ItemStack" && entry.source_method == "getItem"));
        assert!(found.iter().any(|entry| entry.source_owner == "GameRegistry" && entry.source_method == "registerItem"));
    }

    #[test]
    fn java_registry_field_names_keep_registry_word_boundaries() {
        assert_eq!(java_field_name("ruby_beast", "ENTITY"), "ENTITY_RUBY_BEAST");
        assert_eq!(java_field_name("iron-ore", "BLOCK"), "BLOCK_IRON_ORE");
        assert_eq!(java_field_name("1st_item", "ITEM"), "ITEM_N_1ST_ITEM");
    }

    #[test]
    fn generated_facing_blocks_register_the_facing_property_used_by_blockstates() {
        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Converted{}", java_type_identifier(id)),
            source_path: format!("{id}.class"),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("spawner", "horizontal_directional"),
            make_block("six_way_rod", "directional"),
        ];
        let generated = generate_blocks_java("com.example", "example", &blocks, &[], &[]);
        assert!(generated.contains("BlockStateProperties.HORIZONTAL_FACING"));
        assert!(generated.contains("BlockStateProperties.FACING"));
        assert!(generated.contains("createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder)"));
        assert!(generated.contains("context.getHorizontalDirection().getOpposite()"));
        assert!(generated.contains("context.getClickedFace()"));
        assert!(generated.contains("() -> new FacingBlockSpawner("));
    }

    #[test]
    fn cross_and_crop_model_families_default_to_non_solid_non_occluding() {
        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: "GenericBlock".to_owned(),
            source_path: "GenericBlock.class".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![make_block("field_grass", "cross"), make_block("field_crop", "crop")];
        let generated = generate_blocks_java("com.example", "example", &blocks, &[], &[]);
        assert_eq!(generated.matches(".noCollission()").count(), 2);
        assert_eq!(generated.matches(".noOcclusion()").count(), 2);
    }

    #[test]
    fn generated_integer_variant_blocks_register_their_blockstate_property() {
        let block = BlockRecord {
            id: "rough_coral".to_owned(),
            class_name: "BlockRoughCoral".to_owned(),
            source_path: "BlockRoughCoral.class".to_owned(),
            properties: serde_json::from_value(json!({
                "native_state_property": "amount",
                "native_state_min": 0,
                "native_state_max": 15
            })).unwrap(),
            plant_like: false,
            shape: "integer_property".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_blocks_java("com.example", "example", &[block], &[], &[]);
        assert!(generated.contains("import net.minecraft.world.level.block.state.properties.IntegerProperty;"));
        assert!(generated.contains("IntegerProperty.create(\"amount\", 0, 15)"));
        assert!(generated.contains("builder.add(AMOUNT);"));
        assert!(generated.contains("this.stateDefinition.any().setValue(AMOUNT, 0)"));
        assert!(generated.contains("FacingBlockRoughCoral extends Block"));
        assert!(generated.contains("BLOCKS.register(\"rough_coral\""));
    }

    #[test]
    fn generated_blocks_use_state_aware_native_classes_for_world_models() {
        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Converted{}", java_type_identifier(id)),
            source_path: format!("{id}.class"),
            properties: Map::new(),
            plant_like: matches!(shape, "cross" | "crop"),
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("wood_log", "pillar"),
            make_block("oak_fence", "fence"),
            make_block("stone_wall", "wall"),
            make_block("wheat_crop", "crop"),
            make_block("glass_slab", "slab"),
            make_block("brick_stairs", "stairs"),
        ];
        let generated = generate_blocks_java("com.example", "example", &blocks, &[], &[]);
        for (id, expected) in [
            ("wood_log", "new RotatedPillarBlock("),
            ("oak_fence", "new FenceBlock("),
            ("stone_wall", "new WallBlock("),
            ("wheat_crop", "new CropBlock("),
            ("glass_slab", "new SlabBlock("),
            ("brick_stairs", "new StairBlock("),
        ] {
            assert!(
                generated.contains(&format!("BLOCKS.register(\"{id}\"")),
                "missing block registration for {id}"
            );
            assert!(generated.contains(expected), "missing {expected} for {id}: {generated}");
        }
    }

    #[test]
    fn generated_blocks_apply_legacy_light_opacity_without_disabling_face_occlusion() {
        let block = BlockRecord {
            id: "filtered_glass".to_owned(),
            class_name: "FilteredGlass".to_owned(),
            source_path: "FilteredGlass.class".to_owned(),
            properties: serde_json::from_value(json!({
                "hardness": 0.3,
                "resistance": 1.5,
                "light_opacity": 4,
                "light_level": 7
            })).unwrap(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_blocks_java("com.example", "example", &[block], &[], &[]);
        assert!(generated.contains("protected int getLightBlock(BlockState state, BlockGetter level, BlockPos pos)"));
        assert!(generated.contains("return 4;"));
        assert!(generated.contains(".lightLevel(state -> 7)"));
        assert!(!generated.contains(".noOcclusion()"));
    }

    #[test]
    fn generates_missing_native_blockstates_for_logs_fences_walls_crops_and_facing() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let make_block = |id: &str, shape: &str, plant_like: bool| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Converted{}", java_type_identifier(id)),
            source_path: format!("{id}.class"),
            properties: Map::new(),
            plant_like,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("axis_log", "pillar", false),
            make_block("fence", "fence", false),
            make_block("wall", "wall", false),
            make_block("crop", "crop", true),
            make_block("cross", "cross", false),
            make_block("machine", "horizontal_directional", false),
            make_block("six_way", "directional", false),
        ];
        write_native_resources(&resources, "shapes", &[], &[], &blocks, &[], &[]).unwrap();
        let root = resources.join("assets/shapes/blockstates");
        let log: Value = serde_json::from_slice(&fs::read(root.join("axis_log.json")).unwrap()).unwrap();
        assert!(log["variants"].get("axis=x").is_some());
        assert!(log["variants"].get("axis=y").is_some());
        assert!(log["variants"].get("axis=z").is_some());

        let fence: Value = serde_json::from_slice(&fs::read(root.join("fence.json")).unwrap()).unwrap();
        assert!(fence["multipart"].as_array().unwrap().len() >= 5);
        let wall: Value = serde_json::from_slice(&fs::read(root.join("wall.json")).unwrap()).unwrap();
        assert!(wall["multipart"].as_array().unwrap().len() >= 9);
        let crop: Value = serde_json::from_slice(&fs::read(root.join("crop.json")).unwrap()).unwrap();
        assert_eq!(crop["variants"].as_object().unwrap().len(), 8);
        let cross: Value = serde_json::from_slice(&fs::read(root.join("cross.json")).unwrap()).unwrap();
        assert!(cross["variants"].get("").is_some());
        let horizontal: Value = serde_json::from_slice(&fs::read(root.join("machine.json")).unwrap()).unwrap();
        assert!(horizontal["variants"].get("facing=north").is_some());
        assert!(horizontal["variants"].get("facing=west").is_some());
        let directional: Value = serde_json::from_slice(&fs::read(root.join("six_way.json")).unwrap()).unwrap();
        assert_eq!(directional["variants"].as_object().unwrap().len(), 6);
        assert!(resources.join("assets/shapes/models/block/axis_log.json").is_file());
        assert!(resources.join("assets/shapes/models/block/fence_post.json").is_file());
        assert!(resources.join("assets/shapes/models/block/wall_side_tall.json").is_file());
        assert!(resources.join("assets/shapes/models/block/crop.json").is_file());
    }

    #[test]
    fn generated_blocks_keep_light_and_extended_behaviour_properties() {
        let block = BlockRecord {
            id: "glowing_special".to_owned(),
            class_name: "GlowingSpecial".to_owned(),
            source_path: "GlowingSpecial.java".to_owned(),
            properties: serde_json::from_value(json!({
                "hardness": 4.0,
                "resistance": 18.0,
                "friction": 0.91,
                "speed_factor": 0.7,
                "jump_factor": 1.2,
                "light_level": 13,
                "no_collision": true,
                "no_occlusion": true,
                "ignited_by_lava": true,
                "replaceable": true,
                "force_solid_off": true,
                "no_terrain_particles": true,
                "dynamic_shape": true,
                "liquid": true,
                "no_loot_table": true,
                "is_valid_spawn": false,
                "map_color": "DyeColor.ORANGE",
                "push_reaction": "DESTROY",
                "instrument": "BELL",
                "offset_type": "XYZ",
                "emissive_rendering": true,
                "is_suffocating": false,
                "is_view_blocking": false,
                "is_redstone_conductor": true,
                "has_post_process": true
            })).unwrap(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_blocks_java("com.example", "example", &[block], &[], &[]);
        for expected in [
            ".lightLevel(state -> 13)",
            ".friction(0.91F)",
            ".speedFactor(0.7F)",
            ".jumpFactor(1.2F)",
            ".noCollission()",
            ".noOcclusion()",
            ".ignitedByLava()",
            ".replaceable()",
            ".forceSolidOff()",
            ".noTerrainParticles()",
            ".dynamicShape()",
            ".liquid()",
            ".noLootTable()",
            ".isValidSpawn((state, level, pos, entityType) -> false)",
            ".mapColor(net.minecraft.world.item.DyeColor.ORANGE)",
            ".pushReaction(net.minecraft.world.level.material.PushReaction.DESTROY)",
            ".instrument(net.minecraft.world.level.block.state.properties.NoteBlockInstrument.BELL)",
            ".offsetType(BlockBehaviour.OffsetType.XYZ)",
            ".emissiveRendering((state, level, pos) -> true)",
            ".isSuffocating((state, level, pos) -> false)",
            ".isViewBlocking((state, level, pos) -> false)",
            ".isRedstoneConductor((state, level, pos) -> true)",
            ".hasPostProcess((state, level, pos) -> true)",
        ] {
            assert!(generated.contains(expected), "missing generated property {expected}: {generated}");
        }
    }

    #[test]
    fn flammability_setup_registers_recovered_legacy_fire_values_on_the_mod_bus() {
        let block = BlockRecord {
            id: "oak_log".to_owned(),
            class_name: "OakLog".to_owned(),
            source_path: "OakLog.java".to_owned(),
            properties: serde_json::from_value(json!({
                "fire_spread_speed": 5,
                "flammability": 20
            })).unwrap(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_block_flammability_java("com.example", &[block])
            .expect("flammability setup should be generated");
        assert!(generated.contains("event.enqueueWork"));
        assert!(generated.contains("FireBlock fire = (FireBlock) Blocks.FIRE;"));
        assert!(generated.contains("fire.setFlammable(ModBlocks.BLOCK_OAK_LOG.get(), 5, 20);"));

        let entrypoint = generate_mod_entrypoint(
            "com.example", "example",
            false, false, false, false, false, false,
            false, false, false, false, false, true,
        );
        assert!(entrypoint.contains("import com.example.registry.ModBlockFlammability;"));
        assert!(entrypoint.contains("modEventBus.addListener(ModBlockFlammability::setup);"));
    }

    #[test]
    fn block_mining_tags_and_static_drops_preserve_tool_and_tier_requirements() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let block = BlockRecord {
            id: "ruby_ore".to_owned(),
            class_name: "RubyOre".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            properties: serde_json::from_value(json!({
                "hardness": 3.5,
                "resistance": 12.0,
                "requires_correct_tool": true,
                "destroy_tool": "Pickaxe",
                "harvest_level": 2,
                "custom_drop_resource": "example:ruby_shard",
                "drop_amount": 3
            })).unwrap(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let mut written = Vec::new();
        write_native_block_data(&resources, "example", &[block], &mut written).unwrap();

        let pickaxe: Value = serde_json::from_slice(
            &fs::read(resources.join("data/minecraft/tags/block/mineable/pickaxe.json")).unwrap()
        ).unwrap();
        assert!(pickaxe["values"].as_array().unwrap().contains(&json!("example:ruby_ore")));
        let iron: Value = serde_json::from_slice(
            &fs::read(resources.join("data/minecraft/tags/block/needs_iron_tool.json")).unwrap()
        ).unwrap();
        assert!(iron["values"].as_array().unwrap().contains(&json!("example:ruby_ore")));

        let loot: Value = serde_json::from_slice(
            &fs::read(resources.join("data/example/loot_table/blocks/ruby_ore.json")).unwrap()
        ).unwrap();
        assert_eq!(loot["pools"][0]["entries"][0]["name"], "example:ruby_shard");
        assert_eq!(loot["pools"][0]["entries"][0]["functions"][0]["count"], 3);
        assert_eq!(loot["pools"][0]["conditions"][0]["condition"], "minecraft:survives_explosion");
        assert!(written.iter().any(|path| path.contains("mineable/pickaxe.json")));
        assert!(written.iter().any(|path| path.contains("needs_iron_tool.json")));
    }

    #[test]
    fn block_registry_uses_qualified_block_entity_classes_without_package_imports() {
        let make_block = || BlockRecord {
            id: "ruby_machine".to_owned(),
            class_name: "RubyMachine".to_owned(),
            source_path: "RubyMachine.java".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };

        let without_entity = generate_blocks_java(
            "com.example.machine", "machine", &[make_block()], &[],
            &[],
        );
        assert!(!without_entity.contains("blockentity"));

        let entity = NativeBlockEntityPlan {
            registry_name: "ruby_machine".to_owned(),
            source_class: "RubyMachineBlockEntity".to_owned(),
            source_path: "RubyMachineBlockEntity.java".to_owned(),
            associated_blocks: vec!["ruby_machine".to_owned()],
            state_fields: vec![
                crate::conversion::blocks::block_entity::BlockEntityStateField {
                    name: "energy".to_owned(), kind: "int".to_owned(),
                    default_value: "250".to_owned(), nbt_key: "StoredEnergy".to_owned(),
                },
                crate::conversion::blocks::block_entity::BlockEntityStateField {
                    name: "active".to_owned(), kind: "boolean".to_owned(),
                    default_value: "true".to_owned(), nbt_key: "Active".to_owned(),
                },
                crate::conversion::blocks::block_entity::BlockEntityStateField {
                    name: "mode".to_owned(), kind: "String".to_owned(),
                    default_value: "\"default\"".to_owned(), nbt_key: "Mode".to_owned(),
                },
            ],
            integer_grid_sync: None,
            generated_class: "ConvertedRubyMachineBlockEntity".to_owned(),
            generated_as: "native BlockEntity placeholder".to_owned(),
            gui: None,
            warnings: Vec::new(),
        };
        let emitted_entity = generate_block_entity_java("com.example.machine", "machine", &entity);
        assert!(emitted_entity.contains("private int legacy_energy = 250;"));
        assert!(emitted_entity.contains("tag.putInt(\"StoredEnergy\", this.legacy_energy);"));
        assert!(emitted_entity.contains("if (tag.contains(\"StoredEnergy\")) this.legacy_energy = tag.getInt(\"StoredEnergy\");"));
        assert!(emitted_entity.contains("private boolean legacy_active = true;"));
        assert!(emitted_entity.contains("tag.putBoolean(\"Active\", this.legacy_active);"));
        assert!(emitted_entity.contains("private String legacy_mode = \"default\";"));
        assert!(emitted_entity.contains("tag.putString(\"Mode\", this.legacy_mode == null ? \"\" : this.legacy_mode);"));

        let with_entity = generate_blocks_java(
            "com.example.machine", "machine", &[make_block()], &[entity],
            &[],
        );
        assert!(!with_entity.contains("import com.example.machine.blockentity.*;"));
        assert!(with_entity.contains(
            "new com.example.machine.blockentity.ConvertedRubyMachineBlockEntity"
        ));
    }

    #[test]
    fn normalizes_legacy_block_registry_names_to_resource_paths() {
        assert_eq!(normalized_block_id("demo:RubyOre"), "ruby_ore");
        assert_eq!(normalized_block_id("demo:deep/AncientOre"), "deep/ancient_ore");
        assert_eq!(normalized_block_id("demo:ruby_ore"), "ruby_ore");
    }

    #[test]
    fn armor_model_slot_names_distinguish_each_piece_without_mod_specific_checks() {
        assert!(armor_model_name_slot_score("ModelHeadgear.class", "helmet") > 0);
        assert!(armor_model_name_slot_score("ChestplateGeometry.class", "body") > 0);
        assert!(armor_model_name_slot_score("LegGeometry.class", "leggings") > 0);
        assert!(armor_model_name_slot_score("FootwearGeometry.class", "boots") > 0);
        assert_eq!(armor_model_name_slot_score("ModelHeadgear.class", "body"), 0);
    }

    #[test]
    fn one_model_fallback_is_not_reused_across_distinct_armor_piece_classes() {
        let models = vec!["src/ModelArmorChestplate.class".to_owned()];
        let shared = BTreeMap::from([
            ("helmet".to_owned(), "ItemRubyArmor".to_owned()),
            ("body".to_owned(), "ItemRubyArmor".to_owned()),
            ("leggings".to_owned(), "ItemRubyArmor".to_owned()),
            ("boots".to_owned(), "ItemRubyArmor".to_owned()),
        ]);
        assert_eq!(
            shared_armor_class_model_fallback(&shared, "ItemRubyArmor", &models).as_deref(),
            Some("src/ModelArmorChestplate.class")
        );
        let separate = BTreeMap::from([
            ("helmet".to_owned(), "ItemRubyHelmet".to_owned()),
            ("body".to_owned(), "ItemRubyChestplate".to_owned()),
            ("leggings".to_owned(), "ItemRubyLeggings".to_owned()),
            ("boots".to_owned(), "ItemRubyBoots".to_owned()),
        ]);
        assert_eq!(
            shared_armor_class_model_fallback(&separate, "ItemRubyChestplate", &models),
            None,
            "a chestplate-only model must not be bound to every distinct armor class"
        );
    }

    #[test]
    fn generates_native_slab_and_stair_models_and_blockstate_variants() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let texture_root = resources.join("assets/shapes/textures/block");
        fs::create_dir_all(&texture_root).unwrap();
        fs::write(texture_root.join("ruby_slab.png"), b"slab texture").unwrap();
        fs::write(texture_root.join("ruby_stairs.png"), b"stairs texture").unwrap();

        let make_block = |id: &str, class_name: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: class_name.to_owned(),
            source_path: format!("src/{class_name}.java"),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("ruby_slab", "RubySlab", "slab"),
            make_block("ruby_stairs", "RubyStairs", "stairs"),
        ];
        let generated = write_native_resources(&resources, "shapes", &[], &[], &blocks, &[], &[]).unwrap();
        let block_java = generate_blocks_java("com.example.shapes", "shapes", &blocks, &[], &[]);
        assert!(block_java.contains("new SlabBlock("));
        assert!(block_java.contains("new StairBlock(Blocks.STONE_STAIRS.defaultBlockState(),"));

        let slab_states: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/blockstates/ruby_slab.json")).unwrap()
        ).unwrap();
        assert_eq!(slab_states["variants"]["type=bottom"]["model"], "shapes:block/ruby_slab");
        assert_eq!(slab_states["variants"]["type=top"]["model"], "shapes:block/ruby_slab_top");
        assert_eq!(slab_states["variants"]["type=double"]["model"], "shapes:block/ruby_slab_double");

        let slab: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_slab.json")).unwrap()
        ).unwrap();
        let slab_top: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_slab_top.json")).unwrap()
        ).unwrap();
        let slab_double: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_slab_double.json")).unwrap()
        ).unwrap();
        assert_eq!(slab["parent"], "minecraft:block/slab");
        assert_eq!(slab_top["parent"], "minecraft:block/slab_top");
        assert_eq!(slab_double["parent"], "minecraft:block/cube_all");

        let stairs_states: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/blockstates/ruby_stairs.json")).unwrap()
        ).unwrap();
        let variants = stairs_states["variants"].as_object().unwrap();
        assert_eq!(variants.len(), 40);
        assert_eq!(variants["facing=east,half=bottom,shape=straight"]["model"], "shapes:block/ruby_stairs");
        assert_eq!(variants["facing=north,half=top,shape=inner_left"]["model"], "shapes:block/ruby_stairs_inner");
        assert_eq!(variants["facing=south,half=bottom,shape=outer_right"]["model"], "shapes:block/ruby_stairs_outer");

        let stairs: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_stairs.json")).unwrap()
        ).unwrap();
        let inner: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_stairs_inner.json")).unwrap()
        ).unwrap();
        let outer: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_stairs_outer.json")).unwrap()
        ).unwrap();
        assert_eq!(stairs["parent"], "minecraft:block/stairs");
        assert_eq!(inner["parent"], "minecraft:block/inner_stairs");
        assert_eq!(outer["parent"], "minecraft:block/outer_stairs");
        assert!(generated.iter().any(|path| path.ends_with("blockstates/ruby_stairs.json")));
        assert!(resources.join("assets/shapes/models/item/ruby_stairs.json").is_file());
    }


    #[test]
    fn common_legacy_item_setters_resolve_to_native_item_properties() {
        for version in ["1.7.10", "1.8.9", "1.12.2"] {
            let mappings = crate::conversion::mappings::legacy_api::legacy_api_dictionary_for_version(version);
            for (source_method, target_method) in [
                ("setMaxStackSize", "stacksTo"),
                ("setMaxDamage", "durability"),
                ("setContainerItem", "craftRemainder"),
            ] {
                let mapping = mappings.iter()
                    .find(|entry| entry.source_owner == "Item" && entry.source_method == source_method)
                    .unwrap_or_else(|| panic!("missing {version} Item#{source_method}"));
                assert!(mapping.target_api_methods.iter().any(|target|
                    target.owner == "Item.Properties" && target.method == target_method
                ), "{version} Item#{source_method} did not resolve to Item.Properties#{target_method}");
            }
        }

        for version in ["1.8.9", "1.12.2"] {
            let mappings = crate::conversion::mappings::legacy_api::legacy_api_dictionary_for_version(version);
            let no_repair = mappings.iter()
                .find(|entry| entry.source_owner == "Item" && entry.source_method == "setNoRepair")
                .unwrap_or_else(|| panic!("missing {version} Item#setNoRepair"));
            assert!(no_repair.target_api_methods.iter().any(|target|
                target.owner == "Item.Properties" && target.method == "setNoRepair"
            ), "{version} Item#setNoRepair did not resolve to Item.Properties#setNoRepair");
        }
    }

    #[test]
    fn common_legacy_block_setters_resolve_to_native_properties_across_releases() {
        for version in ["1.7.10", "1.8.9", "1.12.2"] {
            let mappings = crate::conversion::mappings::legacy_api::legacy_api_dictionary_for_version(version);
            for (source_method, target_method) in [
                ("setBlockUnbreakable", "strength"),
                ("setHardness", "strength"),
                ("setResistance", "strength"),
                ("setTickRandomly", "randomTicks"),
                ("setLightLevel", "lightLevel"),
            ] {
                let mapping = mappings.iter()
                    .find(|entry| entry.source_owner == "Block" && entry.source_method == source_method)
                    .unwrap_or_else(|| panic!("missing {version} Block#{source_method}"));
                assert!(mapping.target_api_methods.iter().any(|target|
                    target.owner == "BlockBehaviour.Properties" && target.method == target_method
                ), "{version} Block#{source_method} did not resolve to BlockBehaviour.Properties#{target_method}");
            }
        }

        for version in ["1.7.10", "1.8.9"] {
            let mappings = crate::conversion::mappings::legacy_api::legacy_api_dictionary_for_version(version);
            let step_sound = mappings.iter()
                .find(|entry| entry.source_owner == "Block" && entry.source_method == "setStepSound")
                .unwrap_or_else(|| panic!("missing {version} Block#setStepSound"));
            assert!(step_sound.target_api_methods.iter().any(|target|
                target.owner == "BlockBehaviour.Properties" && target.method == "sound"
            ), "{version} Block#setStepSound did not resolve to BlockBehaviour.Properties#sound");
        }

        let v112 = crate::conversion::mappings::legacy_api::legacy_api_dictionary_for_version("1.12.2");
        let sound_type = v112.iter()
            .find(|entry| entry.source_owner == "Block" && entry.source_method == "setSoundType")
            .expect("missing 1.12.2 Block#setSoundType");
        assert!(sound_type.target_api_methods.iter().any(|target|
            target.owner == "BlockBehaviour.Properties" && target.method == "sound"
        ), "1.12.2 Block#setSoundType did not resolve to BlockBehaviour.Properties#sound");

        let slipperiness = v112.iter()
            .find(|entry| entry.source_owner == "Block" && entry.source_method == "getSlipperiness")
            .expect("missing 1.12.2 Block#getSlipperiness");
        assert!(slipperiness.target_api_methods.iter().any(|target|
            target.owner == "BlockBehaviour.Properties" && target.method == "friction"
        ), "1.12.2 Block#getSlipperiness did not resolve to BlockBehaviour.Properties#friction");
    }

    #[test]
    fn ports_registered_items_blocks_and_resources_from_java_source() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("old_mod");
        let output = temp.path().join("converted");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/textures/item")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/textures/block")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/lang")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/data/oldmod/recipes")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"oldmod","name":"Old Mod","version":"1.2"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModItems.java"), r#"
            public class ModItems {
                public static final Item RUBY = new RubyItem();
                public static final Item RUBY_ORB = new RubyOrbItem();
                public static void register() {
                    GameRegistry.registerItem(RUBY, "ruby");
                    GameRegistry.registerItem(RUBY_ORB, "ruby_orb");
                }
            }
            public class RubyItem extends Item {
                public RubyItem() { setMaxStackSize(16); }
                public void addInformation(List<String> tooltip) {
                    tooltip.add(TextFormatting.GOLD + "Ruby ");
                    tooltip.add(EnumChatFormatting.BOLD + "Power");
                    tooltip.add(ChatFormatting.ITALIC + "Rare");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyOrbItem.java"), r#"
            public class RubyOrbItem extends Item {
                public void use(Level level, Player player) {
                    RubyOrbProjectile projectile = new RubyOrbProjectile();
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyOrbProjectile.java"), r#"
            public class RubyOrbProjectile extends EntityThrowable {
                public RubyOrbProjectile() {}
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ModBlocks.java"), r#"
            public class ModBlocks {
                public static final Block RUBY_ORE = new RubyOre();
                public static final Block RUBY_FLOWER = new RubyFlower();
                public static final Block BEDROCK_COPY = new UnbreakableBlock();
                public static final Block ICE_COPY = new SlipperyIce();
                public static final Block STONE_ORE = new StoneOre();
                public static final Block NO_DROP = new NoDropBlock();
                public static void register() {
                    GameRegistry.registerBlock(RUBY_ORE, "ruby_ore");
                    GameRegistry.registerBlock(RUBY_FLOWER, "ruby_flower");
                    GameRegistry.registerBlock(BEDROCK_COPY, "bedrock_copy");
                    GameRegistry.registerBlock(ICE_COPY, "ice_copy");
                    GameRegistry.registerBlock(STONE_ORE, "stone_ore");
                    GameRegistry.registerBlock(NO_DROP, "no_drop");
                }
            }
            public class RubyOre extends Block {
                public RubyOre() {
                    setHardness(3.0F);
                    setResistance(5.0F);
                    setHarvestLevel("pickaxe", 2);
                    setStepSound(Block.soundTypeMetal);
                    randomTicks();
                }
                public List<ItemStack> getDrops(World world, BlockPos pos, IBlockState state, int fortune) {
                    return Collections.singletonList(new ItemStack(ModItems.RUBY, 2));
                }
            }
            public class SlipperyIce extends Block {
                public SlipperyIce() {
                    this.slipperiness = 0.98F;
                }
            }
            public class StoneOre extends Block {
                public StoneOre() {
                    setHardness(2.0F);
                    setHarvestLevel("pickaxe", 1);
                    setStepSound(Block.soundTypeGravel);
                }
                public Item getItemDropped(IBlockState state, Random random, int fortune) {
                    return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK);
                }
                public int quantityDropped(Random random) { return 3; }
            }
            public class NoDropBlock extends BlockFalling {
                public NoDropBlock() { setHardness(1.0F); }
                public List<ItemStack> getDrops(World world, BlockPos pos, IBlockState state, int fortune) {
                    return Collections.emptyList();
                }
            }
            public class UnbreakableBlock extends Block {
                public UnbreakableBlock() {
                    setBlockUnbreakable();
                    setTickRandomly(true);
                    setLightLevel(0.8F);
                    setSoundType(SoundType.METAL);
                }
            }
            public class RubyFlower extends BlockFlower { }
        "#).unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/item/ruby.png"), b"item png").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/block/ruby_ore.png"), b"block png").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/block/ruby_flower.png"), b"flower png").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/lang/en_US.lang"),
            "item.ruby.desc=Translated tooltip from language file\\n").unwrap();
        fs::write(source.join("src/main/resources/data/oldmod/recipes/ruby.json"),
            br#"{"type":"minecraft:crafting_shaped","result":{"item":"oldmod:ruby"}}"#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.source_mod_id, "oldmod");
        assert_eq!(report.target_mod_id, "oldmod");
        assert_eq!(report.items.iter().map(|entry| entry.registry_name.as_str()).collect::<Vec<_>>(), vec!["ruby", "ruby_orb"]);
        assert_eq!(report.native_projectiles.len(), 1, "unexpected generated projectile sources: {:?}", report.native_projectiles.iter().map(|entry| entry.source_class.as_str()).collect::<Vec<_>>());
        assert_eq!(report.native_projectiles[0].registry_name, "ruby_orb_projectile");
        assert_eq!(report.native_projectiles[0].bound_item.as_deref(), Some("ruby_orb"));
        assert_eq!(report.blocks.iter().map(|entry| entry.registry_name.as_str()).collect::<Vec<_>>(), vec!["bedrock_copy", "ice_copy", "no_drop", "ruby_flower", "ruby_ore", "stone_ore"]);
        let bedrock_copy = report.blocks.iter().find(|entry| entry.registry_name == "bedrock_copy").unwrap();
        assert_eq!(bedrock_copy.hardness, -1.0);
        let ruby_ore = report.blocks.iter().find(|entry| entry.registry_name == "ruby_ore").unwrap();
        assert_eq!(ruby_ore.resistance, 3.0);
        assert!(bedrock_copy.random_ticks);
        assert_eq!(bedrock_copy.light_level, 12);
        let ice_copy = report.blocks.iter().find(|entry| entry.registry_name == "ice_copy").unwrap();
        assert_eq!(ice_copy.recovered_properties["friction"], 0.98);
        let stone_ore = report.blocks.iter().find(|entry| entry.registry_name == "stone_ore").unwrap();
        assert_eq!(stone_ore.harvest_level, 1);
        assert_eq!(stone_ore.destroy_tool.as_deref(), Some("Pickaxe"));
        assert!(report.blocks.iter().find(|block| block.registry_name == "ruby_flower").unwrap().plant_like);
        let flower_model: Value = serde_json::from_slice(&fs::read(output.join("src/main/resources/assets/oldmod/models/block/ruby_flower.json")).unwrap()).unwrap();
        assert_eq!(flower_model["parent"], "minecraft:block/cross");
        assert_eq!(flower_model["textures"]["cross"], "oldmod:block/ruby_flower");
        assert_eq!(report.items[0].lore, vec!["§6Ruby ", "§lPower", "§oRare", "Translated tooltip from language file"]);
        assert!(report.resource_files_copied >= 3);
        assert!(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java").is_file());
        assert!(output.join("src/main/resources/assets/oldmod/models/item/ruby.json").is_file());
        let projectile_entity = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/entity/ConvertedProjectileRubyOrbProjectile.java")).unwrap();
        assert!(projectile_entity.contains("extends ThrowableItemProjectile"));
        // The bound item is the launcher, not a visual payload. An unclassified
        // custom throwable uses a neutral vanilla fallback instead of rendering the gun.
        assert!(projectile_entity.contains("return Items.ENDER_PEARL;"));
        assert!(!projectile_entity.contains("ModItems.ITEM_RUBY_ORB.get()"));
        let projectile_registry = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModEntities.java")).unwrap();
        assert!(projectile_registry.contains("PROJECTILE_RUBY_ORB_PROJECTILE"));
        let projectile_renderer = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/client/ModEntityRenderers.java")).unwrap();
        assert!(projectile_renderer.contains("ThrownItemRenderer<ConvertedProjectileRubyOrbProjectile>::new"));
        let projectile_launcher = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/item/ProjectileLauncherRubyOrb.java")).unwrap();
        assert!(projectile_launcher.contains("InteractionResultHolder.sidedSuccess"));
        assert!(projectile_launcher.contains("shootFromRotation"));
        assert!(projectile_launcher.contains(
            "import com.modport.oldmod.entity.ConvertedProjectileRubyOrbProjectile;"
        ), "launcher must import its generated projectile entity from the sibling package");
        assert!(projectile_launcher.contains(
            "import net.minecraft.world.InteractionHand;"
        ), "launcher must import the NeoForge/Minecraft hand enum used by Item#use");
        let items_with_projectile = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java")).unwrap();
        assert!(items_with_projectile.contains("new com.modport.oldmod.item.ProjectileLauncherRubyOrb"));
        assert!(output.join("src/main/resources/assets/oldmod/blockstates/ruby_ore.json").is_file());
        let lore_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/item/LoreRuby.java")).unwrap();
        assert!(lore_java.contains("ChatFormatting.GOLD"));
        assert!(lore_java.contains("withBold(true)"));
        assert!(lore_java.contains("withItalic(true)"));
        let items_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java")).unwrap();
        assert!(items_java.contains("new com.modport.oldmod.item.LoreRuby"));
        let blocks_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModBlocks.java")).unwrap();
        assert!(blocks_java.contains(".requiresCorrectToolForDrops()"));
        assert!(blocks_java.contains(".randomTicks()"));
        assert!(blocks_java.contains(".sound(SoundType.METAL)"));
        assert!(blocks_java.contains(".sound(SoundType.GRAVEL)"));
        assert!(blocks_java.contains(".friction(0.98F)"));
        assert!(blocks_java.contains(".strength(-1F, 1F)"));
        assert!(blocks_java.contains(".strength(3F, 3F)"));
        assert!(blocks_java.contains(".randomTicks()"));
        assert!(blocks_java.contains(".lightLevel(state -> 12)"));
        let mineable: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/block/mineable/pickaxe.json")
        ).unwrap()).unwrap();
        assert!(mineable["values"].as_array().unwrap().contains(&json!("oldmod:ruby_ore")));
        let stone_required: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/block/needs_stone_tool.json")
        ).unwrap()).unwrap();
        assert!(stone_required["values"].as_array().unwrap().contains(&json!("oldmod:stone_ore")));
        let iron_required: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/block/needs_iron_tool.json")
        ).unwrap()).unwrap();
        assert!(iron_required["values"].as_array().unwrap().contains(&json!("oldmod:ruby_ore")));
        let loot: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/oldmod/loot_table/blocks/ruby_ore.json")
        ).unwrap()).unwrap();
        assert_eq!(loot["pools"][0]["entries"][0]["name"], "oldmod:ruby");
        assert_eq!(loot["pools"][0]["entries"][0]["functions"][0]["count"], 2);
        assert_eq!(loot["pools"][0]["entries"][0]["functions"][0]["count"].as_i64(), Some(2));
        let vanilla_loot: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/oldmod/loot_table/blocks/stone_ore.json")
        ).unwrap()).unwrap();
        assert_eq!(vanilla_loot["pools"][0]["entries"][0]["name"], "minecraft:diamond_block");
        assert_eq!(vanilla_loot["pools"][0]["entries"][0]["functions"][0]["count"], 3);
        assert_eq!(vanilla_loot["pools"][0]["entries"][0]["functions"][0]["count"].as_i64(), Some(3));
        let no_drop_loot: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/oldmod/loot_table/blocks/no_drop.json")
        ).unwrap()).unwrap();
        assert_eq!(no_drop_loot["pools"].as_array().unwrap().len(), 0);
        let no_drop = report.blocks.iter().find(|entry| entry.registry_name == "no_drop").unwrap();
        assert_eq!(no_drop.has_gravity, true);
        assert!(no_drop.generated_as.contains("FallingBlock"));
        let class_declaration = blocks_java.find("public final class ModBlocks").unwrap();
        let color_import = blocks_java.find("import net.minecraft.util.ColorRGBA;").unwrap();
        let falling_import = blocks_java.find("import net.minecraft.world.level.block.ColoredFallingBlock;").unwrap();
        assert!(color_import < class_declaration, "ColorRGBA import must remain in the Java import section");
        assert!(falling_import < class_declaration, "ColoredFallingBlock import must remain in the Java import section");
        assert!(blocks_java[class_declaration..].find("import net.minecraft.util.ColorRGBA;").is_none());
        assert!(blocks_java[class_declaration..].find("import net.minecraft.world.level.block.ColoredFallingBlock;").is_none());
        assert!(blocks_java.contains("new ColoredFallingBlock(new ColorRGBA(0xFFFFFFFF), BlockBehaviour.Properties.of()"));
        assert!(!blocks_java.contains("import net.minecraft.world.level.block.FallingBlock;"));
        assert!(!blocks_java.contains("new FallingBlock("));
        let items_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java")).unwrap();
        assert!(items_java.contains("ITEMS.register(\"ruby\""));
        assert!(items_java.contains("new BlockItem"));
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["behavior_fully_reconstructed"], false);
        assert_eq!(status["converted"]["items"], 2);
        assert_eq!(status["converted"]["throwable_projectiles"], 1);
        assert_eq!(status["converted"]["blocks"], 6);
    }

    #[test]
    fn ports_legacy_tools_as_native_simple_tier_and_tiered_item_classes() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("tool_mod");
        let output = temp.path().join("tool_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/toolmod/textures/items")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"toolmod","name":"Tool Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModTools.java"), r#"
            public class ModTools {
                public static final ToolMaterial RUBY_TIER =
                    EnumHelper.addToolMaterial("RUBY", 3, 550, 8.0F, 4.0F, 14);
                public static final ItemPickaxe RUBY_PICKAXE = new ItemPickaxe(RUBY_TIER);
                public static final ItemSword RUBY_SWORD = new ItemSword(RUBY_TIER);
                public static void register() {
                    GameRegistry.registerItem(RUBY_PICKAXE, "ruby_pickaxe");
                    GameRegistry.registerItem(RUBY_SWORD, "ruby_sword");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ItemPickaxe.java"), r#"
            public class ItemPickaxe extends Item {
                public ItemPickaxe(ToolMaterial material) {}
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ItemSword.java"), r#"
            public class ItemSword extends Item {
                public ItemSword(ToolMaterial material) {}
            }
        "#).unwrap();
        fs::write(source.join("src/main/resources/assets/toolmod/textures/items/ruby_pickaxe.png"), b"pickaxe").unwrap();
        fs::write(source.join("src/main/resources/assets/toolmod/textures/items/ruby_sword.png"), b"sword").unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        let pickaxe = report.items.iter().find(|item| item.registry_name == "ruby_pickaxe").unwrap();
        assert_eq!(pickaxe.kind, "Pickaxe");
        assert!(pickaxe.generated_as.contains("PickaxeItem"));
        let sword = report.items.iter().find(|item| item.registry_name == "ruby_sword").unwrap();
        assert_eq!(sword.kind, "Sword");
        assert!(sword.generated_as.contains("SwordItem"));

        let java_root = output.join("src/main/java/com/modport/toolmod/registry");
        let tiers = fs::read_to_string(java_root.join("ModToolTiers.java")).unwrap();
        assert!(tiers.contains("BlockTags.INCORRECT_FOR_DIAMOND_TOOL"));
        assert!(tiers.contains("550"));
        assert!(tiers.contains("8F"));
        assert!(tiers.contains("4F"));
        assert!(tiers.contains("14"));

        let items = fs::read_to_string(java_root.join("ModItems.java")).unwrap();
        assert!(items.contains("new PickaxeItem(ModToolTiers.TIER_RUBY_PICKAXE"));
        assert!(items.contains("PickaxeItem.createAttributes(ModToolTiers.TIER_RUBY_PICKAXE, 1F, -2.8F)"));
        assert!(items.contains("new SwordItem(ModToolTiers.TIER_RUBY_SWORD"));
        assert!(items.contains("SwordItem.createAttributes(ModToolTiers.TIER_RUBY_SWORD, 3F, -2.4F)"));

        assert!(output.join("src/main/resources/assets/toolmod/models/item/ruby_pickaxe.json").is_file());
        assert!(output.join("src/main/resources/assets/toolmod/models/item/ruby_sword.json").is_file());
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["converted"]["tools_and_weapons"], 2);
    }

    #[test]
    fn ports_legacy_item_durability_rarity_fire_resistance_and_container_remainder() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("property_mod");
        let output = temp.path().join("property_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"propertymod","name":"Property Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModItems.java"), r#"
            public class ModItems {
                public static final Item RUBY_TOOL = new RubyTool();
                public static void register() {
                    GameRegistry.registerItem(RUBY_TOOL, "ruby_tool");
                }
            }
            public class RubyTool extends Item {
                public RubyTool() {
                    setNoRepair();
                    setMaxDamage(47);
                    setRarity(EnumRarity.RARE);
                    setFireResistant();
                    setContainerItem(Items.BUCKET);
                }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        let item = report.items.iter().find(|item| item.registry_name == "ruby_tool").unwrap();
        assert_eq!(item.durability, Some(47));
        assert_eq!(item.rarity.as_deref(), Some("RARE"));
        assert!(item.fire_resistant);
        assert_eq!(item.craft_remainder.as_deref(), Some("BUCKET"));
        assert!(item.no_repair);
        assert!(report.detected_item_methods.iter().any(|mapping| mapping.source_method == "setNoRepair"));

        let items = fs::read_to_string(output.join("src/main/java/com/modport/propertymod/registry/ModItems.java")).unwrap();
        assert!(items.contains(".durability(47)"));
        assert!(items.contains(".rarity(Rarity.RARE)"));
        assert!(items.contains(".fireResistant()"));
        assert!(items.contains(".craftRemainder(Items.BUCKET)"));
        assert!(items.contains(".setNoRepair()"));
        assert!(items.contains("import net.minecraft.world.item.Rarity;\n"));
        assert!(items.contains("import net.minecraft.world.item.Items;\n"));
    }

    #[test]
    fn ports_registered_block_entities_with_entity_block_owners() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("machine_mod");
        let output = temp.path().join("machine_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"machinemod","name":"Machine Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyMachineBlock.java"), r#"
            public class RubyMachineBlock extends Block {
                public RubyMachineBlock() { super(BlockBehaviour.Properties.of().strength(3.0F, 5.0F)); }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyMachineBlockEntity.java"), r#"
            public class RubyMachineBlockEntity extends BlockEntity {
                public RubyMachineBlockEntity(BlockEntityType<?> type, BlockPos pos, BlockState state) {
                    super(type, pos, state);
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ModBlocks.java"), r#"
            public class ModBlocks {
                public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(MOD_ID);
                public static final DeferredBlock<Block> RUBY_MACHINE =
                    BLOCKS.register("ruby_machine", () -> new RubyMachineBlock());
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ModBlockEntities.java"), r#"
            public class ModBlockEntities {
                public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
                    DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, MOD_ID);
                public static final Supplier<BlockEntityType<RubyMachineBlockEntity>> RUBY_MACHINE =
                    BLOCK_ENTITY_TYPES.register("ruby_machine", () -> BlockEntityType.Builder.of(
                        RubyMachineBlockEntity::new, ModBlocks.RUBY_MACHINE.get()
                    ).build(null));
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.blocks.len(), 1);
        assert_eq!(report.block_entities.len(), 1);
        let entity = &report.block_entities[0];
        assert_eq!(entity.registry_name, "ruby_machine");
        assert_eq!(entity.associated_blocks, vec!["ruby_machine"]);
        assert!(entity.generated_as.contains("EntityBlock"));

        let java_root = output.join("src/main/java/com/modport/machinemod");
        let blocks = fs::read_to_string(java_root.join("registry/ModBlocks.java")).unwrap();
        assert!(blocks.contains("implements EntityBlock"));
        assert!(blocks.contains("new com.modport.machinemod.blockentity.ConvertedRubyMachineBlockEntity"));
        let registry = fs::read_to_string(java_root.join("registry/ModBlockEntities.java")).unwrap();
        assert!(registry.contains("BlockEntityType.Builder.of"));
        assert!(registry.contains("ModBlocks.BLOCK_RUBY_MACHINE.get()"));
        let generated = fs::read_to_string(java_root.join("blockentity/ConvertedRubyMachineBlockEntity.java")).unwrap();
        assert!(generated.contains("extends BlockEntity"));
        assert!(generated.contains("super(type, pos, state)"));
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["converted"]["block_entity_placeholders"], 1);
    }

    #[test]
    fn food_properties_java_uses_neoforge_1211_builder_method_names() {
        let food = FoodRecord {
            nutrition: 8,
            saturation: 0.9,
            always_edible: true,
            fast: false,
            wolf_favorite_meat: true,
            effects: vec![FoodEffectRecord {
                effect: "REGENERATION".to_owned(),
                duration_ticks: 120,
                amplifier: 1,
                probability: 0.25,
            }],
        };
        let generated = food_properties_java(&food);
        assert!(generated.contains(".nutrition(8).saturationModifier(0.9F)"));
        assert!(generated.contains(".alwaysEdible().effect("));
        assert!(!generated.contains(".meat()"));
        assert!(!generated.contains(".saturationMod("));
    }

    #[test]
    fn ports_legacy_numeric_food_potion_effects_with_seconds_to_ticks_conversion() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("numeric_food_mod");
        let output = temp.path().join("numeric_food_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(
            source.join("mcmod.info"),
            r#"{"modid":"numericfood","name":"Numeric Food","mcversion":"1.7.10"}"#,
        ).unwrap();
        fs::write(source.join("src/main/java/demo/ModFoods.java"), r#"
            public class ModFoods {
                public static final Item MEAT = new ItemFoodMeat();
                public static void register() { GameRegistry.registerItem(MEAT, "meat"); }
            }
            public class ItemFoodMeat extends ItemFood {
                public ItemFoodMeat() {
                    super(1001, 4, 0.6F, true);
                    setPotionEffect(Potion.hunger.id, 30, 0, 0.3F);
                }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        let food = report.items.iter().find(|item| item.registry_name == "meat").unwrap();
        let food_properties = food.food.as_ref().unwrap();
        assert_eq!(food_properties.nutrition, 4);
        assert!((food_properties.saturation - 0.6).abs() < 0.001);
        let effect = &food_properties.effects[0];
        assert_eq!(effect.effect, "HUNGER");
        assert!(food.food.as_ref().unwrap().wolf_favorite_meat);
        assert_eq!(effect.duration_ticks, 600);
        assert_eq!(effect.amplifier, 0);
        assert!((effect.probability - 0.3).abs() < 0.001);

        let items = fs::read_to_string(output.join("src/main/java/com/modport/numericfood/registry/ModItems.java")).unwrap();
        assert!(items.contains(".effect(() -> new MobEffectInstance(MobEffects.HUNGER, 600, 0), 0.3F)"));
    }

    #[test]
    fn ports_legacy_food_nutrition_and_saturation_into_food_properties() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("food_mod");
        let output = temp.path().join("food_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"foodmod","name":"Food Mod","mcversion":"1.12.2"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModFoods.java"), r#"
            public class ModFoods {
                public static final Item ROAST = new ItemFoodRoast();
                public static void register() { GameRegistry.registerItem(ROAST, "roast"); }
            }
            public class ItemFoodRoast extends ItemFood {
                public ItemFoodRoast() {
                    super(6, 0.8F, false);
                    setAlwaysEdible();
                    setPotionEffect(new PotionEffect(Potion.getPotionById(10), 120, 1), 0.25F);
                }
                public boolean isWolfsFavoriteMeat() { return true; }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        let food = report.items.iter().find(|item| item.registry_name == "roast").unwrap();
        let food_props = food.food.as_ref().expect("food properties should be recovered");
        assert_eq!(food_props.nutrition, 6);
        assert!((food_props.saturation - 0.8).abs() < 0.001);
        assert!(food_props.always_edible);
        assert!(food_props.wolf_favorite_meat);
        assert_eq!(food_props.effects.len(), 1);
        assert_eq!(food_props.effects[0].effect, "REGENERATION");
        assert_eq!(food_props.effects[0].duration_ticks, 120);
        assert_eq!(food_props.effects[0].amplifier, 1);
        assert!((food_props.effects[0].probability - 0.25).abs() < 0.001);

        let items = fs::read_to_string(output.join("src/main/java/com/modport/foodmod/registry/ModItems.java")).unwrap();
        assert!(items.contains("FoodProperties.Builder().nutrition(6).saturationModifier(0.8F).alwaysEdible().effect(() -> new MobEffectInstance(MobEffects.REGENERATION, 120, 1), 0.25F).build()"));
        assert!(items.contains("import net.minecraft.world.effect.MobEffectInstance;"));
        assert!(items.contains("import net.minecraft.world.effect.MobEffects;"));
        assert!(items.contains(".alwaysEdible().effect("));
        assert!(!items.contains(".meat()"));
        let wolf_food: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/item/wolf_food.json")
        ).unwrap()).unwrap();
        assert!(wolf_food["values"].as_array().unwrap().contains(&json!("foodmod:roast")));
    }

    #[test]
    fn ports_legacy_armor_as_registered_wearable_material_and_pieces() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("armor_mod");
        let output = temp.path().join("armor_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/textures/models/armor")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"oldmod","name":"Armor Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ArmorRegistry.java"), r#"
            public class ArmorRegistry {
                ItemArmor ruby_helmet;
                ItemArmor ruby_chestplate;
                ItemArmor ruby_leggings;
                ItemArmor ruby_boots;
                int ruby_armorstats = get_armorstats("ruby", 15, 3, 8, 6, 2, 12);
                void register() {
                    GameRegistry.registerItem(ruby_helmet, "ruby_helmet");
                    GameRegistry.registerItem(ruby_chestplate, "ruby_chestplate");
                    GameRegistry.registerItem(ruby_leggings, "ruby_leggings");
                    GameRegistry.registerItem(ruby_boots, "ruby_boots");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_1.png"), b"layer one").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_2.png"), b"layer two").unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.armor_sets.len(), 1);
        let armor = &report.armor_sets[0];
        assert_eq!(armor.material_id, "ruby_armor");
        assert_eq!(armor.registry_names.len(), 4);
        assert_eq!(armor.durability_multiplier, 15);
        assert_eq!(armor.enchantability, 12);
        assert_eq!(armor.defense["helmet"], 3);
        assert_eq!(armor.defense["body"], 8);
        assert_eq!(armor.defense["leggings"], 6);
        assert_eq!(armor.defense["boots"], 2);
        assert!(armor.generated_as.contains("wearable ArmorItem"));

        let java_root = output.join("src/main/java/com/modport/oldmod");
        let materials = fs::read_to_string(java_root.join("registry/ModArmorMaterials.java")).unwrap();
        assert!(materials.contains("DeferredRegister<ArmorMaterial>"));
        assert!(materials.contains("ARMOR_MATERIAL_RUBY_ARMOR"));
        assert!(materials.contains("ArmorItem.Type.CHESTPLATE, 8"));
        assert!(materials.contains("ruby"));
        let items = fs::read_to_string(java_root.join("registry/ModItems.java")).unwrap();
        assert!(items.contains("new ArmorItem("));
        assert!(items.contains("ArmorItem.Type.HELMET"));
        assert!(items.contains("ArmorItem.Type.LEGGINGS"));
        assert!(items.contains("stacksTo(1).durability(165)"));
        let entrypoint = fs::read_to_string(java_root.join("NeoForgeMod.java")).unwrap();
        assert!(entrypoint.contains("ModArmorMaterials.register(modEventBus)"));
        assert!(output.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_1.png").is_file());
        assert!(output.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_2.png").is_file());
        assert!(output.join("src/main/resources/assets/oldmod/models/item/ruby_helmet.json").is_file());
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["converted"]["armor_sets"], 1);
        assert_eq!(status["converted"]["armor_pieces"], 4);
    }

    #[test]
    fn generates_registered_entity_classes_attributes_and_client_renderer() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("entity_mod");
        let output = temp.path().join("entity_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"entitymod","name":"Entity Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/EntityRubyBeast.java"), r#"
            public class EntityRubyBeast extends EntityMob {
                public EntityRubyBeast() {
                    setSize(1.2F, 1.8F);
                    getEntityAttribute(SharedMonsterAttributes.maxHealth).setBaseValue(42.0D);
                    getEntityAttribute(SharedMonsterAttributes.movementSpeed).setBaseValue(0.28D);
                    getEntityAttribute(SharedMonsterAttributes.attackDamage).setBaseValue(7.0D);
                    tasks.addTask(1, new EntityAIAttackMelee(this, 1.0D, true));
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/EntityRegistry.java"), r#"
            public class EntityRegistry {
                RegistryObject<EntityType<EntityRubyBeast>> RUBY_BEAST =
                    ENTITY_TYPES.register("ruby_beast", () -> EntityType.Builder.of(
                        EntityRubyBeast::new, MobCategory.MONSTER).build("ruby_beast"));
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.entities.len(), 1);
        assert_eq!(report.entities[0].registry_name, "ruby_beast");
        assert!(report.entities[0].generated_as.contains("PathfinderMob"));
        assert_eq!(report.entities[0].ai_tasks.len(), 1);
        assert_eq!(report.entities[0].ai_tasks[0].priority, 1);
        assert_eq!(report.entities[0].ai_tasks[0].class_name, "EntityAIAttackMelee");
        let java = output.join("src/main/java/com/modport/entitymod");
        let entity = fs::read_to_string(java.join("entity/ConvertedEntityRubyBeast.java")).unwrap();
        assert!(entity.contains("extends PathfinderMob"));
        assert!(entity.contains("goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.MeleeAttackGoal(this, 1.0D, true))"));
        assert!(entity.contains("targetSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true))"));
        let registry = fs::read_to_string(java.join("registry/ModEntities.java")).unwrap();
        assert!(registry.contains("ENTITY_RUBY_BEAST"));
        assert!(registry.contains("EntityType.Builder.<ConvertedEntityRubyBeast>of(ConvertedEntityRubyBeast::new"));
        let attributes = fs::read_to_string(java.join("entity/ModEntityAttributes.java")).unwrap();
        assert!(attributes.contains("Attributes.MAX_HEALTH, 42D"));
        let renderers = fs::read_to_string(java.join("client/ModEntityRenderers.java")).unwrap();
        assert!(renderers.contains("registerEntityRenderer"));
        assert!(renderers.contains("context.bakeLayer(LEGACY_BIPED_64X") && !renderers.contains("ModelLayers.PLAYER"));
        let main = fs::read_to_string(java.join("NeoForgeMod.java")).unwrap();
        assert!(main.contains("ModEntityAttributes::createAttributes"));
    }

    #[test]
    fn recovers_inherited_hostile_attack_and_player_target_goals() {
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};
        let entity = EntityMetadata {
            class_name: "EntityInheritedDeviant".into(),
            display_name: "Inherited Deviant".into(),
            registry_name: "inherited_deviant".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.8, health: 100.0,
            movement_speed: 0.3, attack_damage: 8.0, armor: 2.0,
            follow_range: 32.0, xp: 25, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let java = generate_entity_java("com.example", &entity, None, None);
        assert!(java.contains("MeleeAttackGoal(this, 1.0D, true)"));
        assert!(java.contains("NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)"));
        assert!(java.contains("HurtByTargetGoal(this)"));
    }

    #[test]
    fn hostile_custom_prey_target_keeps_inherited_player_targeting() {
        use crate::discovery::mod_graph::{AiTask, EntityBehavior, EntityMetadata};

        let mut entity = EntityMetadata {
            class_name: "EntityInheritedDeviant".into(),
            display_name: "Inherited Deviant".into(),
            registry_name: "inherited_deviant".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.8, health: 100.0,
            movement_speed: 0.3, attack_damage: 8.0, armor: 2.0,
            follow_range: 32.0, xp: 25, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        entity.behavior.tasks.push(AiTask {
            target: true,
            priority: 3,
            class_name: "EntityAINearestAttackableTarget".into(),
            args: vec!["?".into(), "EntityZombie".into(), "false".into()],
        });

        let java = generate_entity_java("com.example", &entity, None, None);
        assert!(java.contains(
            "NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.monster.Zombie.class, true)"
        ));
        assert!(java.contains(
            "NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)"
        ), "a specialized prey target must not suppress inherited player hostility");
        assert!(java.contains("MeleeAttackGoal(this, 1.0D, true)"));
    }

    #[test]
    fn inherited_tameable_and_breedable_mobs_are_creatures_not_hostile_monsters() {
        let mut pet = EntityMetadata {
            class_name: "EntityPickleMan".into(),
            display_name: "Pickle Man".into(),
            registry_name: "pickle_man".into(),
            superclass: "EntityMultiLivesTameable".into(),
            width: 0.8, height: 1.9, health: 100.0,
            movement_speed: 0.3, attack_damage: 12.0, armor: 0.0,
            follow_range: 32.0, xp: 10, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        pet.behavior.tameable = true;
        pet.behavior.breedable = true;

        assert_eq!(entity_category(&pet), "CREATURE");
        let pet_java = generate_entity_java("com.example", &pet, None, None);
        assert!(pet_java.contains("extends TamableAnimal"));
        assert!(!pet_java.contains("MeleeAttackGoal(this, 1.0D, true)"));
        assert!(!pet_java.contains(
            "NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)"
        ));

        let mut breedable = pet.clone();
        breedable.class_name = "EntityBionicVeggitron".into();
        breedable.registry_name = "bionic_veggitron".into();
        breedable.superclass = "EntityMultiLivesAnimal".into();
        breedable.behavior.tameable = false;
        assert_eq!(entity_category(&breedable), "CREATURE");
        let breedable_java = generate_entity_java("com.example", &breedable, None, None);
        assert!(breedable_java.contains("extends Animal"));
        assert!(!breedable_java.contains("MeleeAttackGoal(this, 1.0D, true)"));
    }

    #[test]
    fn initializes_multiversal_ghost_owner_and_pose_in_synched_entity_data() {
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};
        let ghost = EntityMetadata {
            class_name: "EntityMultiverseGhost".into(),
            display_name: "Multiverse Ghost".into(),
            registry_name: "multiverse_ghost".into(),
            superclass: "EntityMob".into(),
            width: 0.6, height: 1.8, health: 10.0,
            movement_speed: 0.3, attack_damage: 0.0, armor: 0.0,
            follow_range: 16.0, xp: 0, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let java = generate_entity_java("com.example", &ghost, None, None);
        assert!(java.contains("implements com.example.combat.RightClickTrueDamage.MultiversalGhostOwner"));
        assert!(java.contains("initializeMultiversalOwner(String ownerId, int pose)"));
        assert!(java.contains("entityData.set(MODPORT_GHOST_OWNER, ownerId)"));
        assert!(java.contains("entityData.set(MODPORT_GHOST_POSE"));
    }

    #[test]
    fn extracts_a_jar_then_imports_its_assets() {
        let temp = tempdir().unwrap();
        let jar = temp.path().join("source.jar");
        {
            let file = fs::File::create(&jar).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer.start_file("mcmod.info", zip::write::FileOptions::default()).unwrap();
            writer.write_all(br#"{"modid":"jar_mod","name":"Jar Mod"}"#).unwrap();
            writer.start_file("assets/jar_mod/textures/item/gem.png", zip::write::FileOptions::default()).unwrap();
            writer.write_all(b"png").unwrap();
            writer.finish().unwrap();
        }
        let output = temp.path().join("out");
        let report = port_to_neoforge(
            &[jar], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        assert_eq!(report.source_mod_id, "jar_mod");
        assert!(output.join("src/main/resources/assets/jar_mod/textures/item/gem.png").is_file());
    }

    #[test]
    fn refuses_invalid_ids_without_creating_a_project() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir_all(&source).unwrap();
        let output = temp.path().join("out");
        assert!(port_to_neoforge(
            &[source], &output, Some("Bad-ID"), None, None,
            DEFAULT_NEOFORGE_VERSION, None, false
        ).is_err());
        assert!(!output.exists());
    }
    #[test]
    fn recovers_compiled_item_getter_constants_into_native_properties() {
        let food_source = EquipmentSource {
            class_name: "CompiledFoodItem".to_owned(),
            superclass: "ItemFood".to_owned(),
            registry_name: "compiled_food".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "CompiledFoodItem.class".to_owned(),
            source_text: "public double getHealAmount() { return 12.0; }\\npublic double getSaturationModifier() { return 0.8; }".to_owned(),
        };
        let food = recover_food_properties(&food_source, "").unwrap();
        assert_eq!(food.nutrition, 12);
        assert!((food.saturation - 0.8).abs() < 0.001);

        let item_source = EquipmentSource {
            class_name: "CompiledDurableItem".to_owned(),
            superclass: "Item".to_owned(),
            registry_name: "compiled_durable".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "CompiledDurableItem.class".to_owned(),
            source_text: "public double getMaxDamage() { return 321.0; }\\npublic double getItemStackLimit() { return 16.0; }".to_owned(),
        };
        assert_eq!(recover_item_properties(&item_source).durability, Some(321));
        assert_eq!(recover_constant_getter(&item_source.source_text, "getItemStackLimit"), Some(16.0));
        assert_eq!(
            crate::conversion::items::recovery::recover_item_stack_size(
                &item_source.source_text, &item_source.source_path
            ),
            16,
            "a static stack limit may exceed vanilla's common defaults while remaining item-wide"
        );

        let parameterized_limit = EquipmentSource {
            class_name: "ParameterizedStackLimit".to_owned(),
            superclass: "Item".to_owned(),
            registry_name: "parameterized_stack_limit".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "ParameterizedStackLimit.class".to_owned(),
            source_text: "public int getItemStackLimit(ItemStack stack) { return 96; }".to_owned(),
        };
        assert_eq!(
            crate::conversion::items::recovery::recover_item_stack_size(
                &parameterized_limit.source_text, &parameterized_limit.source_path
            ),
            96
        );

        let dynamic_limit = EquipmentSource {
            class_name: "DynamicStackLimit".to_owned(),
            superclass: "Item".to_owned(),
            registry_name: "dynamic_stack_limit".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "DynamicStackLimit.class".to_owned(),
            source_text: "public int getItemStackLimit(ItemStack stack) { if (stack.hasTagCompound()) return 16; return 64; }".to_owned(),
        };
        assert!(crate::conversion::items::recovery::has_dynamic_item_stack_limit(
            &dynamic_limit.source_text, &dynamic_limit.source_path
        ));
        assert_eq!(
            crate::conversion::items::recovery::recover_item_stack_size(
                &dynamic_limit.source_text, &dynamic_limit.source_path
            ),
            64,
            "a dynamic getter must not be flattened into one arbitrary stack limit"
        );

        let explicit_setter = EquipmentSource {
            class_name: "ExplicitStackLimit".to_owned(),
            superclass: "Item".to_owned(),
            registry_name: "explicit_stack_limit".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "ExplicitStackLimit.class".to_owned(),
            source_text: "public ExplicitStackLimit() { setMaxStackSize(128); }".to_owned(),
        };
        assert_eq!(
            crate::conversion::items::recovery::recover_item_stack_size(
                &explicit_setter.source_text, &explicit_setter.source_path
            ),
            128
        );
    }

    #[test]
    fn shared_armor_geometry_is_not_locked_to_the_first_equipment_slot() {
        let single_slot = BTreeSet::from(["body".to_owned()]);
        assert_eq!(armor_model_fallback_piece(&single_slot), Some("body"));

        let shared_slots = BTreeSet::from([
            "body".to_owned(),
            "helmet".to_owned(),
            "leggings".to_owned(),
            "boots".to_owned(),
        ]);
        assert_eq!(
            armor_model_fallback_piece(&shared_slots),
            None,
            "generic bones in a shared four-piece model must not all become chest-only"
        );
    }

    #[test]
    fn armor_item_icon_lookup_never_uses_the_uv_mapped_armor_atlas() {
        let temp = tempdir().unwrap();
        let textures_root = temp.path().join("assets/demo/textures");
        fs::create_dir_all(textures_root.join("items")).unwrap();
        fs::create_dir_all(textures_root.join("armor")).unwrap();
        fs::write(textures_root.join("items/filtration_mask.png"), b"inventory-icon").unwrap();
        fs::write(textures_root.join("armor/filtration_mask.png"), b"uv-atlas").unwrap();

        let index = TextureIndex::build(&textures_root);
        let compiled_literals = vec![
            "demo:armor/filtration_mask.png".to_owned(),
            "demo:items/filtration_mask.png".to_owned(),
        ];
        assert_eq!(
            find_texture_reference_from_compiled_literals(&index, "demo", &compiled_literals, false)
                .as_deref(),
            Some("demo:items/filtration_mask"),
            "the explicit item sprite must outrank the armor UV atlas"
        );

        let armor_only = r#"
            class FiltrationMask {
                ResourceLocation armorLayer = new ResourceLocation("demo:armor/filtration_mask");
            }
        "#;
        assert_eq!(
            find_texture_reference_from_source_indexed(&index, "demo", armor_only, false)
                .as_deref(),
            Some("demo:armor/filtration_mask"),
            "the general resource resolver must retain the armor material UV atlas"
        );
        assert_eq!(
            find_item_sprite_reference_from_source_indexed(&index, "demo", armor_only, false)
                .as_deref(),
            Some("demo:items/filtration_mask"),
            "item model generation must resolve the separate inventory sprite by basename"
        );

        let armor_only_root = temp.path().join("armor-only/textures");
        fs::create_dir_all(armor_only_root.join("armor")).unwrap();
        fs::write(armor_only_root.join("armor/filtration_mask.png"), b"uv-atlas").unwrap();
        let armor_only_index = TextureIndex::build(&armor_only_root);
        assert_eq!(
            find_texture_reference_indexed(&armor_only_index, "demo", "filtration_mask", "ItemFiltrationMask"),
            None,
            "registry-name fallback must not select a UV atlas when the inventory sprite is absent"
        );
    }



    #[test]
    fn raw_infinity_stones_generate_custom_right_click_cube_pickups() {
        let equipment = vec![
            EquipmentSource {
                class_name: "ItemRawInfinityStone".to_owned(),
                superclass: "Item".to_owned(),
                registry_name: "cube_duality".to_owned(),
                element_type: "item".to_owned(),
                tool_type: None,
                source_path: "ItemInit.java".to_owned(),
                source_text: String::new(),
            },
            EquipmentSource {
                class_name: "ItemRawInfinityStone".to_owned(),
                superclass: "Item".to_owned(),
                registry_name: "cube_aspiration".to_owned(),
                element_type: "item".to_owned(),
                tool_type: None,
                source_path: "ItemInit.java".to_owned(),
                source_text: String::new(),
            },
        ];
        let make_item = |id: &str| ItemRecord {
            id: id.to_owned(),
            class_name: "ItemRawInfinityStone".to_owned(),
            source_path: "ItemInit.java".to_owned(),
            source_text: String::new(),
            stack_size: 64,
            kind: "Item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let items = vec![
            make_item("cube_duality"),
            make_item("cube_aspiration"),
            make_item("gem_duality"),
        ];
        let ids = raw_cube_item_registry_ids(&equipment, &items);
        assert_eq!(ids, vec!["cube_aspiration".to_owned(), "cube_duality".to_owned()]);

        let entity = EntityMetadata {
            class_name: "EntityInfinityStone".to_owned(),
            display_name: "Infinity Stone".to_owned(),
            registry_name: "infinitystone".to_owned(),
            superclass: "EntityImmaterial".to_owned(),
            width: 0.5,
            height: 0.5,
            health: 100.0,
            movement_speed: 0.0,
            attack_damage: 0.0,
            armor: 0.0,
            follow_range: 0.0,
            xp: 0,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        let pickup = NativeRawCubePickupPlan {
            entity_registry_name: "infinitystone".to_owned(),
            source_entity_class: "EntityInfinityStone".to_owned(),
            item_ids: ids,
            texture_paths: BTreeMap::from([
                ("cube_aspiration".to_owned(), "textures/stone/cube_aspiration.png".to_owned()),
                ("cube_duality".to_owned(), "textures/stone/cube_duality.png".to_owned()),
            ]),
            visual_scale: 0.25,
            generated_as: "right-click cube pickup".to_owned(),
            warnings: Vec::new(),
        };

        let item_java = generate_raw_cube_item_java("com.example", &entity, &pickup);
        assert!(item_java.contains("hasCustomEntity(ItemStack stack)"));
        assert!(item_java.contains("createEntity(Level level, Entity location, ItemStack stack)"));
        assert!(item_java.contains("setRawCubeItemId(this.rawCubeId)"));
        assert!(item_java.contains("setRawCubeCount(stack.getCount())"));
        assert!(item_java.contains("cube.setDeltaMovement(location.getDeltaMovement())"));
        assert!(item_java.contains("cube.hasImpulse = true"));

        let entity_java = generate_raw_cube_entity_java("com.example", &entity, &pickup);
        assert!(entity_java.contains("mobInteract(Player player, InteractionHand hand)"));
        assert!(entity_java.contains("this.setNoAi(true)"));
        assert!(entity_java.contains("this.setNoGravity(false)"));
        assert!(entity_java.contains("@Override\n    public boolean isNoGravity()"));
        assert!(entity_java.contains("return false;"));
        assert!(!entity_java.contains("setNoGravity(true)"));
        assert!(entity_java.contains("player.getInventory().add(stack)"));
        assert!(entity_java.contains("case \"cube_duality\""));
        assert!(entity_java.contains("case \"cube_aspiration\""));
        assert!(entity_java.contains("public void addAdditionalSaveData(CompoundTag tag)"));
        assert!(entity_java.contains("public void readAdditionalSaveData(CompoundTag tag)"));
        assert!(!entity_java.contains("protected void addAdditionalSaveData(CompoundTag tag)"));
        assert!(!entity_java.contains("protected void readAdditionalSaveData(CompoundTag tag)"));
        assert!(entity_java.contains("tag.putString(\"RawCubeItem\""));

        let items_java = generate_items_java(
            "com.example", "example", &items, &[], &[], &[], &[], &[], &[pickup.clone()], &[],
            &[],
        );
        assert!(items_java.contains("RawCubeItem"));
        assert!(items_java.contains("cube_duality"));
        assert!(items_java.contains("cube_aspiration"));
        assert!(items_java.contains("gem_duality"));
        assert!(items_java.contains("ITEM_GEM_DUALITY = ITEMS.registerSimpleItem"));
        assert!(!items_java.contains("ITEM_GEM_DUALITY = ITEMS.register("));

        let entities_java = generate_entities_java("com.example", "example", &[entity], &[], &[pickup], &BTreeSet::new());
        assert!(entities_java.contains("MobCategory.MISC"));
        // A 0.5 × 0.5 source entity rendered at 0.25 scale must use the same
        // scale for its hitbox, rather than retaining a full-size humanoid box.
        assert!(entities_java.contains(".sized(0.125F, 0.125F)"));
    }

}

#[cfg(test)]
mod native_brewing_generator_tests {
    use super::*;

    #[test]
    fn generates_runtime_brewing_recipe_registration() {
        let recipes = vec![NativeBrewingRecipe {
            name: "brewing_explosive_sack_to_fireblood_solution".into(),
            input: "minecraft:potion".into(),
            ingredient: "lostinfinity:explosive_sack".into(),
            result: "lostinfinity:fireblood_solution".into(),
        }];
        let java = generate_native_brewing_recipes_java("com.example", "example", &recipes);
        assert!(java.contains("RegisterBrewingRecipesEvent"));
        assert!(java.contains("new Entry("));
        assert!(!java.contains("new Entry(\\\""));
        assert!(java.contains("event.getBuilder().addRecipe(new IBrewingRecipe()"));
        assert!(java.contains("input.is(item(recipe.input()))"));
        assert!(java.contains("new ItemStack(item(recipe.result()))"));
        assert!(java.contains("lostinfinity:fireblood_solution"));
    }
}

#[cfg(test)]
mod sequence_gui_tests {
    use super::*;
use crate::conversion::blocks::gui::NativeGuiButton;
use crate::conversion::blocks::gui::NativeGuiPlan;
use crate::conversion::blocks::gui::NativeGuiSlot;

    #[test]
    fn integer_grid_gui_persists_state_and_uses_native_menu_sync() {
        let gui = NativeGuiPlan {
            key: "fusion_table_fusion_table".into(),
            source_gui_id: "fusion_table".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiFusionTable".into(),
            source_menu_class: "ContainerFusionTable".into(),
            source_path: "GuiFusionTable.java".into(),
            texture_path: Some("lostinfinity:textures/gui/fusion_table.png".into()),
            image_width: 176,
            image_height: 166,
            slots: vec![
                NativeGuiSlot { index: 0, x: 19, y: 10, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 1, x: 19, y: 30, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 2, x: 142, y: 15, is_output: true, is_fuel: false },
            ],
            buttons: Vec::new(),
            associated_blocks: vec!["fusion_table".into()],
            associated_items: Vec::new(),
            requires_sneaking: false,
            requires_not_sneaking: true,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        let sync = crate::conversion::blocks::gui::NativeGuiIntegerGridSyncPlan {
            data_count: 28,
            completion: Some(crate::conversion::blocks::gui::NativeGuiGridCompletionPlan {
                progress_goal: 6,
                input_slots: [0, 1],
                output_slot: 2,
                accepted_input_item_ids: vec!["inverse_magnecronite".into(), "ionite_bar".into()],
                output_item_id: "polyionite".into(),
            }),
            board_rows: 4,
            board_columns: 6,
            board_field_start: 0,
            next_piece_fields: [24, 25],
            progress_field: 27,
            progress_field_name: "progress".into(),
            progress_goal: 6,
            random_piece_min: 1,
            random_piece_max_exclusive: 6,
            random_board_min: 1,
            random_board_max_exclusive: 13,
            positive_shape_max_exclusive: 6,
            target_board_weight: -4,
            board_x: 40,
            board_y: 16,
            cell_width: 12,
            cell_height: 12,
            cell_gap_x: 5,
            cell_gap_y: 5,
            next_piece_positions: [(21, 65), (21, 50)],
            progress_position: (39, 5),
            progress_size: (14, 8),
            progress_gap: 3,
            progress_texture: (0, 178),
            shapes: vec![
                crate::conversion::blocks::gui::NativeGuiShapeSpritePlan { id: 1, texture_x: 0, texture_y: 166 },
                crate::conversion::blocks::gui::NativeGuiShapeSpritePlan { id: 2, texture_x: 12, texture_y: 166 },
                crate::conversion::blocks::gui::NativeGuiShapeSpritePlan { id: 3, texture_x: 24, texture_y: 166 },
                crate::conversion::blocks::gui::NativeGuiShapeSpritePlan { id: 4, texture_x: 36, texture_y: 166 },
                crate::conversion::blocks::gui::NativeGuiShapeSpritePlan { id: 5, texture_x: 48, texture_y: 166 },
            ],
        };
        let entity = NativeBlockEntityPlan {
            registry_name: "fusion_table".into(),
            source_class: "TileEntityFusionTable".into(),
            source_path: "TileEntityFusionTable.java".into(),
            associated_blocks: vec!["fusion_table".into()],
            state_fields: vec![
                crate::conversion::blocks::block_entity::BlockEntityStateField {
                    name: "progress".into(), kind: "int".into(),
                    default_value: "0".into(), nbt_key: "Progress".into(),
                },
            ],
            integer_grid_sync: Some(sync.clone()),
            generated_class: "ConvertedFusionTableBlockEntity".into(),
            generated_as: "native MenuProvider block entity with integer-grid synchronization".into(),
            gui: Some(gui.clone()),
            warnings: Vec::new(),
        };

        let block_entity = generate_block_entity_java("com.example", "example", &entity);
        assert!(block_entity.contains("implements MenuProvider, ModMenus.IntegerGridState"));
        assert!(block_entity.contains("private final int[] guiData = new int[28];"));
        assert!(block_entity.contains("tag.putIntArray(\"GuiData\", this.guiData);"));
        assert!(block_entity.contains("this.guiData[24] = java.util.concurrent.ThreadLocalRandom.current().nextInt(1, 6);"));
        assert!(block_entity.contains("return this.guiData.length;"));
        assert!(block_entity.contains("this.legacy_progress = this.guiData[27];"));
        assert!(block_entity.contains("ContainerLevelAccess access"));

        let menu = generate_menu_registry_java_with_grid_sync(
            "com.example", "example", &[gui.clone()], &[], &[], &[entity.clone()]
        );
        assert!(menu.contains("this.addDataSlots(gridData);"));
        assert!(menu.contains("mayPlace(ItemStack stack) { return false; }"));
        assert!(menu.contains("public int getGridData(int index)"));
        let first_input_slot = menu.find("this.addSlot(new Slot(backing, 0, 19, 10))")
            .expect("machine input slot belongs to generated menu constructor");
        let get_grid_data_method = menu.find("public int getGridData(int index)")
            .expect("grid data accessor follows the constructor");
        assert!(first_input_slot < get_grid_data_method,
            "all backing and player slots must be emitted inside the menu constructor");
        assert!(menu.contains("this.gridData instanceof IntegerGridState grid && grid.clickGridCell(id)"));
        assert!(block_entity.contains("public boolean clickGridCell(int index)"));
        assert!(block_entity.contains("this.guiData[0 + index] = piece;"));
        assert!(block_entity.contains("this.guiData[24] = this.guiData[25];"));
        assert!(block_entity.contains("ThreadLocalRandom.current().nextInt(1, 6)"));
        assert!(block_entity.contains("current == belowNext"));
        assert!(block_entity.contains("this.guiData[27] = nextProgress;"));
        assert!(block_entity.contains("while (weight != -4)"));
        assert!(block_entity.contains("inputA.is(ModItems.ITEM_INVERSE_MAGNECRONITE.get())"));
        assert!(block_entity.contains("inputB.is(ModItems.ITEM_IONITE_BAR.get())"));
        assert!(block_entity.contains("new ItemStack(ModItems.ITEM_POLYIONITE.get())"));
        assert!(block_entity.contains("inputA.shrink(1)"));
        assert!(block_entity.contains("this.guiData[27] = 0"));

        let screen = generate_screens_java_with_grid_sync(
            "com.example", "example", &[gui], &[entity]
        );
        assert!(screen.contains("this.renderGridShape(graphics, this.menu.getGridData(23)"));
        assert!(screen.contains("this.menu.getGridData(24)"));
        assert!(screen.contains("graphics.blit(TEXTURE_GUI_FUSION_TABLE_FUSION_TABLE"));
        assert!(screen.contains("this.minecraft.gameMode.handleInventoryButtonClick(this.menu.containerId, 23)"));
        assert!(screen.contains("public boolean mouseClicked(double mouseX, double mouseY, int button)"));
        assert!(screen.contains("0, 178, 14, 8"));
    }

    #[test]
    fn sequence_gui_block_entity_and_screen_generate_button_bridge() {
        let gui = NativeGuiPlan {
            key: "chemistry_table_chemistry_table".into(),
            source_gui_id: "chemistry_table".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiChemistryTable".into(),
            source_menu_class: "ContainerChemistryTable".into(),
            source_path: "GuiChemistryTable.java".into(),
            texture_path: Some("textures/gui/chemistry_table.png".into()),
            image_width: 176,
            image_height: 166,
            slots: vec![
                NativeGuiSlot { index: 0, x: 18, y: 12, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 1, x: 18, y: 34, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 2, x: 18, y: 56, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 3, x: 142, y: 35, is_output: true, is_fuel: false },
            ],
            buttons: vec![
                NativeGuiButton { id: 0, x: 43, y: 11, width: 14, height: 17, packet_class: "PacketChemistryTable".into() },
                NativeGuiButton { id: 1, x: 43, y: 33, width: 14, height: 17, packet_class: "PacketChemistryTable".into() },
                NativeGuiButton { id: 2, x: 43, y: 55, width: 14, height: 17, packet_class: "PacketChemistryTable".into() },
            ],
            associated_blocks: vec!["chemistry_table".into()],
            associated_items: Vec::new(),
            requires_sneaking: false,
            requires_not_sneaking: false,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        assert!(crate::conversion::blocks::gui::has_selection_sequence_buttons(&gui));
        let menu = generate_menu_registry_java("com.example", "example", &[gui.clone()], &[], &[]);
        assert!(menu.contains("target.addSequenceValue(id)"));
        assert!(menu.contains("Math.min(backingSize, 3)"));
        assert!(menu.contains("mayPlace(ItemStack stack) { return false; }"));
        let button_method = menu.find("public boolean clickMenuButton").unwrap();
        let menu_class_end = menu[button_method..].find("\n    }").unwrap() + button_method;
        assert!(menu.find("this.addSlot(new Slot(playerInventory").unwrap() < button_method);
        assert!(button_method < menu_class_end);
        assert!(menu.contains("target.resetSequence()"));
        let screen = generate_screens_java("com.example", "example", &[gui.clone()]);
        assert!(screen.contains("handleInventoryButtonClick(this.menu.containerId, 0)"));
        assert!(screen.contains("this.leftPos + 43"));
        assert!(screen.contains("handleInventoryButtonClick(this.menu.containerId, 9)"));

        let mut duplicate_button_gui = gui;
        duplicate_button_gui.buttons.push(NativeGuiButton {
            id: 0, x: 43, y: 11, width: 14, height: 17,
            packet_class: "PacketChemistryTable".into(),
        });
        let deduplicated_screen = generate_screens_java("com.example", "example", &[duplicate_button_gui]);
        assert_eq!(deduplicated_screen.matches("Button sequenceButton0 =").count(), 1);
        assert_eq!(deduplicated_screen.matches("Button sequenceButton1 =").count(), 1);
        assert_eq!(deduplicated_screen.matches("Button sequenceButton2 =").count(), 1);
    }

    #[test]
    fn generates_menu_recipe_preview_and_consumption_for_taken_output() {
        let gui = NativeGuiPlan {
            key: "module_creator".into(),
            source_gui_id: "module_creator".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiModuleCreator".into(),
            source_menu_class: "ContainerModuleCreator".into(),
            source_path: "GuiModuleCreator.java".into(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![
                NativeGuiSlot { index: 0, x: 20, y: 20, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 1, x: 40, y: 20, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 2, x: 60, y: 20, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 3, x: 120, y: 20, is_output: true, is_fuel: false },
            ],
            buttons: Vec::new(),
            associated_blocks: vec!["module_creator".into()],
            associated_items: Vec::new(),
            requires_sneaking: false,
            requires_not_sneaking: false,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        let recipe = crate::conversion::recipes::machine_recipes::NativeMachineRecipePlan {
            machine_id: "module_creator".into(),
            source_recipe_class: "ModuleCreatorRecipes".into(),
            source_path: "ModuleCreatorRecipes.java".into(),
            recipe_id: "module_creator_test_output".into(),
            ingredients: (0..3).map(|index| {
                crate::conversion::recipes::machine_recipes::NativeMachineIngredient {
                    item: Some(format!("ported:ingredient_{index}")),
                    count: 1,
                }
            }).collect(),
            result_item: "ported:module_output".into(),
            result_count: 1,
            matching_mode: "unordered".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 0,
            associated_blocks: vec!["module_creator".into()],
            gui_slot_count: 4,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let menu = generate_menu_registry_java("com.example", "ported", &[gui], &[], &[recipe]);
        assert!(menu.contains("ModMachineRecipes.refreshMenu(\"module_creator\", this.backing);"));
        assert!(menu.contains("ModMachineRecipes.consumeMenuOutput(\"module_creator\""));
        assert!(menu.contains("this.backing, stack);"));
        assert!(menu.contains("public void broadcastChanges()"));
        assert!(menu.contains("index == backingSize - 1"));
        assert!(menu.contains("Math.min(backingSize, 3)"));
    }

    #[test]
    fn generates_machine_specific_fuel_slot_filter_for_custom_fuel_slots() {
        let gui = NativeGuiPlan {
            key: "nicronium_infuser".into(),
            source_gui_id: "78".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiNicroniumInfuser".into(),
            source_menu_class: "ContainerNicroniumInfuser".into(),
            source_path: "ContainerNicroniumInfuser.java".into(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![
                NativeGuiSlot { index: 0, x: 20, y: 20, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 1, x: 20, y: 50, is_output: false, is_fuel: true },
                NativeGuiSlot { index: 2, x: 140, y: 35, is_output: true, is_fuel: false },
            ],
            buttons: Vec::new(),
            associated_blocks: vec!["nicronium_infuser".into()],
            associated_items: Vec::new(),
            requires_sneaking: false,
            requires_not_sneaking: false,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        let menu = generate_menu_registry_java("com.example", "ported", &[gui], &[], &[]);
        assert!(menu.contains(r#"ModMachineRecipes.isFuelItem("nicronium_infuser", stack)"#));
        assert!(menu.contains("mayPlace(ItemStack stack) { return false; }"));
        assert!(menu.contains("Math.min(backingSize, 2)"));
    }

    #[test]
    fn generates_forgefire_charge_preview_and_inventory_consumption_in_charging_gui() {
        let gui = NativeGuiPlan {
            key: "pick_charging_table".into(),
            source_gui_id: "lostinfinity:pick_charging_table".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiPickChargingTable".into(),
            source_menu_class: "ContainerPickChargingTable".into(),
            source_path: "GuiPickChargingTable.java".into(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![
                NativeGuiSlot { index: 0, x: 27, y: 47, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 1, x: 76, y: 47, is_output: false, is_fuel: false },
                NativeGuiSlot { index: 2, x: 134, y: 47, is_output: true, is_fuel: false },
            ],
            buttons: Vec::new(),
            associated_blocks: vec!["pickchargingtable".into()],
            associated_items: Vec::new(),
            requires_sneaking: false,
            requires_not_sneaking: false,

            item_potion_effects: None,
            warnings: Vec::new(),
        };
        let charge_plan = crate::conversion::items::tool_charges::NativeToolChargePlan {
            tool_registry_name: "forgefirepickaxe".into(),
            station_registry_names: vec!["pickchargingtable".into()],
            charges_per_crystal: 25,
            maximum_charges_per_material: 250,
            depleted_ore_registry_name: None,
            replenishment_ore_registry_names: Vec::new(),
            materials: vec![crate::conversion::items::tool_charges::NativeToolChargeMaterial {
                material: "emberium".into(),
                crystal_registry_name: "reactive_crystal_emberium".into(),
                ore_registry_name: None,
                ore_chunk_registry_name: None,
            }],
        };
        let menu = generate_menu_registry_java("com.example", "ported", &[gui], &[charge_plan], &[]);
        assert!(menu.contains("MODPORT_CHARGE_TOOL = \"ported:forgefirepickaxe\""));
        assert!(menu.contains("return \"emberium\""));
        assert!(menu.contains(r#""ported:reactive_crystal_emberium".equals(id.toString())"#));
        assert!(!menu.contains(r#""ported:reactive_crystal_emberium".equals(id)"#));
        assert!(menu.contains("modportRefreshChargeOutput()"));
        assert!(menu.contains("modportIsChargeTool(stack)"));
        assert!(menu.contains("modportCrystalMaterial(stack) != null"));
        assert!(menu.contains("crystal.shrink"));
        assert!(menu.contains("slot.onTake(player, original)"));
        assert!(menu.contains("MODPORT_CHARGE_PER_CRYSTAL = 25"));
        assert!(menu.contains("MODPORT_MAX_CHARGES = 250"));
    }
}


#[cfg(test)]
mod projectile_impact_tests {
    use super::*;

    #[test]
    fn recovers_four_color_projectile_impact_conditions_and_damage() {
        let knife = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit != null) {
                    EntityLivingBase attacker = this.getThrower();
                    EntityLivingBase target = (EntityLivingBase) result.entityHit;
                    switch (this.getForm()) {
                        case 0:
                            if (attacker.func_110143_aJ() >= 4.0F * (attacker.func_110138_aP() / 5.0F)) {
                                IMaxAttack.dealMaxHealth(this, target, 5, (float)multi);
                            }
                            break;
                        case 1:
                            if (target.func_110143_aJ() <= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            }
                            break;
                        case 2:
                            if (target.func_110143_aJ() >= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            }
                            break;
                        case 3:
                            if (attacker.func_110143_aJ() <= attacker.func_110138_aP() / 5.0F) {
                                IMaxAttack.dealMaxHealth(this, target, 4, (float)multi);
                            }
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(knife).unwrap();
        assert_eq!(profile.area_radius, None);
        assert_eq!(profile.rules.len(), 4);
        assert_eq!(profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!(profile.rules[0].multiplier, 1.0);
        assert_eq!(profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!(profile.rules[1].multiplier, 3.0);
        assert_eq!(profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!(profile.rules[3].attacker_max_fraction, Some(0.2));
    }


    #[test]
    fn recovers_four_color_area_bomb_impact_and_radius() {
        let bomb = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (this.getThrower() != null) {
                    EntityLivingBase attacker = this.getThrower();
                    this.world.func_72876_a(null, this.posX, this.posY, this.posZ, 4.0F, false);
                    for (EntityLivingBase target : this.world.func_72872_a(
                        EntityLivingBase.class, this.func_174813_aQ().func_72314_b(
                            (double)4.0F, (double)4.0F, (double)4.0F))) {
                        switch (this.getForm()) {
                            case 0:
                                if (attacker.func_110143_aJ() >= 4.0F * (attacker.func_110138_aP() / 5.0F)) {
                                    IMaxAttack.dealMaxHealth(this, target, 20, 3.0F);
                                }
                                break;
                            case 1:
                                if (target.func_110143_aJ() <= target.func_110138_aP() / 2.0F) {
                                    IMaxAttack.dealMaxHealth(this, target, 10);
                                }
                                break;
                            case 2:
                                if (target.func_110143_aJ() >= target.func_110138_aP() / 2.0F) {
                                    IMaxAttack.dealMaxHealth(this, target, 10);
                                }
                                break;
                            case 3:
                                if (attacker.func_110143_aJ() <= attacker.func_110138_aP() / 5.0F) {
                                    IMaxAttack.dealMaxHealth(this, target, 5);
                                }
                        }
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(bomb).unwrap();
        assert_eq!(profile.area_radius, Some(4.0));
        assert_eq!(profile.rules.len(), 4);
        assert_eq!(profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!(profile.rules[0].divisor, 20);
        assert_eq!(profile.rules[0].multiplier, 3.0);
        assert_eq!(profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!(profile.rules[1].divisor, 10);
        assert_eq!(profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!(profile.rules[3].attacker_max_fraction, Some(0.2));
    }

    #[test]
    fn recovers_standard_projectile_damage_and_explicit_target_kills() {
        let source = r#"
            public class EntityExecutionProjectile extends EntityThrowable {
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null && result.entityHit instanceof EntityLivingBase) {
                        EntityLivingBase victim = (EntityLivingBase) result.entityHit;
                        victim.attackEntityFrom(DamageSource.causeThrownDamage(this, this.getThrower()), 17.5F);
                        victim.setDead();
                    }
                }
            }
        "#;
        let profile = crate::conversion::projectiles::projectile_impact_profile(source)
            .expect("ordinary collision damage must be recovered");
        assert_eq!(profile.direct_hit_damage, Some(17.5));
        assert!(profile.kill_target_on_direct_hit);
        let projectile = ProjectileRecord {
            id: "execution_projectile".to_owned(),
            class_name: "EntityExecutionProjectile".to_owned(),
            source_path: "EntityExecutionProjectile.java".to_owned(),
            bound_item: Some("execution_weapon".to_owned()),
            bound_items: vec!["execution_weapon".to_owned()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let generated = generate_projectile_impact_methods(&projectile);
        assert!(generated.contains("target.hurt(this.damageSources().thrown(this, attacker), 17.5F)"));
        assert!(generated.contains("target.kill();"));
    }

    #[test]
    fn recovers_area_potion_effects_from_collision_helper_methods() {
        let source = r#"
            class EntityAreaPotionProjectile {
                protected void func_70184_a(RayTraceResult result) {
                    if (this.getThrower() != null) applyAreaPayload(this.getThrower());
                }
                private void applyAreaPayload(EntityLivingBase attacker) {
                    for (EntityLivingBase target : this.world.getEntitiesOfClass(
                        EntityLivingBase.class, this.getBoundingBox().inflate(6.0D))) {
                        target.func_70690_d(new PotionEffect(PotionInit.SLOWED, 200, 1));
                    }
                }
            }
        "#;
        let effects = std::collections::BTreeMap::from([
            ("SLOWED".to_owned(), "lis:slowed".to_owned()),
        ]);
        let profile = projectile_impact_profile_with_effects(source, &effects)
            .expect("collision helper behavior should be followed");
        assert_eq!(profile.area_radius, Some(6.0));
        assert_eq!(profile.area_effects.len(), 1);
        assert_eq!(profile.area_effects[0].effect_registry_name, "lis:slowed");
        assert_eq!(profile.area_effects[0].duration_ticks, 200);
        assert_eq!(profile.area_effects[0].amplifier, 1);

        let projectile = ProjectileRecord {
            id: "area_potion".into(),
            class_name: "EntityAreaPotionProjectile".into(),
            source_path: "EntityAreaPotionProjectile.java".into(),
            bound_item: Some("area_potion_staff".into()),
            bound_items: vec!["area_potion_staff".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let generated = generate_projectile_impact_methods(&projectile);
        assert!(generated.contains("BuiltInRegistries.MOB_EFFECT.getHolderOrThrow"));
        assert!(generated.contains("ResourceKey.create(net.minecraft.core.registries.Registries.MOB_EFFECT, net.minecraft.resources.ResourceLocation.parse(\"lis:slowed\"))"));
        assert!(generated.contains("new net.minecraft.world.effect.MobEffectInstance"));
    }

    #[test]
    fn scopes_compiled_projectile_area_effects_to_each_constructor() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 24];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/EntityCompiledAreaPotion".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("PHASED".into()));
        pool[22] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 6 });
        pool[23] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 22 });

        let code = vec![
            0x2b,                         // aload_1: target
            0xbb, 0x00, 0x0a,             // new PotionEffect
            0x59,                         // dup
            0xb2, 0x00, 0x08,             // getstatic PotionInit.UNLEASHING
            0x11, 0x00, 0xc8,             // sipush 200
            0x05,                         // iconst_2
            0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
            0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
            0x2b,                         // aload_1: target
            0xbb, 0x00, 0x0a,             // new PotionEffect
            0x59,                         // dup
            0xb2, 0x00, 0x17,             // getstatic PotionInit.PHASED
            0x10, 0x50,                   // bipush 80
            0x03,                         // iconst_0
            0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
            0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
            0x2b,                         // aload_1: target
            0xbb, 0x00, 0x0a,             // new PotionEffect with no PotionInit field
            0x59,                         // dup
            0x01,                         // aconst_null potion argument
            0x10, 0x5a,                   // bipush 90
            0x04,                         // iconst_1
            0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
            0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
            0xb1,                         // return
        ];
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                name: "func_70184_a".to_owned(),
                descriptor: "(Lnet/minecraft/entity/EntityLivingBase;)V".to_owned(),
                code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
                ..MemberInfo::default()
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effects = std::collections::BTreeMap::from([
            ("UNLEASHING".to_owned(), "lis:unleashing".to_owned()),
            ("PHASED".to_owned(), "lis:phased".to_owned()),
        ]);
        let profile = compiled_projectile_impact_profile_with_effects(&class, &effects)
            .expect("compiled area-potion projectile profile should be recovered");
        assert_eq!(profile.area_effects.len(), 2);
        assert_eq!(profile.area_effects[0].effect_registry_name, "lis:unleashing");
        assert_eq!(profile.area_effects[0].duration_ticks, 200);
        assert_eq!(profile.area_effects[0].amplifier, 2);
        assert_eq!(profile.area_effects[1].effect_registry_name, "lis:phased");
        assert_eq!(profile.area_effects[1].duration_ticks, 80);
        assert_eq!(profile.area_effects[1].amplifier, 0);
    }

    #[test]
    fn recovers_compiled_four_color_lost_infinity_bomb_and_knife_impacts() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/projectile/entity");
        let bomb_bytes = fs::read(fixture_root.join("EntityGalaxyBomb.class")).unwrap();
        let bomb = crate::bytecode::ClassFile::parse(&bomb_bytes).unwrap();
        let bomb_profile = compiled_projectile_impact_profile(&bomb).unwrap();
        assert_eq!(bomb_profile.area_radius, Some(4.0));
        assert_eq!(bomb_profile.rules.len(), 4);
        assert_eq!((bomb_profile.rules[0].form, bomb_profile.rules[0].divisor), (0, 20));
        assert!((bomb_profile.rules[0].multiplier - 3.0).abs() < 0.001);
        assert_eq!(bomb_profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!((bomb_profile.rules[1].form, bomb_profile.rules[1].divisor), (1, 10));
        assert_eq!(bomb_profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!((bomb_profile.rules[2].form, bomb_profile.rules[2].divisor), (2, 10));
        assert_eq!(bomb_profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!((bomb_profile.rules[3].form, bomb_profile.rules[3].divisor), (3, 5));
        assert_eq!(bomb_profile.rules[3].attacker_max_fraction, Some(0.2));

        let knife_bytes = fs::read(fixture_root.join("EntityGalaxyKnife.class")).unwrap();
        let knife = crate::bytecode::ClassFile::parse(&knife_bytes).unwrap();
        let knife_profile = compiled_projectile_impact_profile(&knife).unwrap();
        assert_eq!(knife_profile.area_radius, None);
        assert_eq!(knife_profile.rules.len(), 4);
        assert_eq!((knife_profile.rules[0].form, knife_profile.rules[0].divisor), (0, 5));
        assert!((knife_profile.rules[0].multiplier - 1.0).abs() < 0.001);
        assert_eq!(knife_profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!((knife_profile.rules[1].form, knife_profile.rules[1].divisor), (1, 20));
        assert!((knife_profile.rules[1].multiplier - 3.0).abs() < 0.001);
        assert_eq!(knife_profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!((knife_profile.rules[2].form, knife_profile.rules[2].divisor), (2, 20));
        assert!((knife_profile.rules[2].multiplier - 3.0).abs() < 0.001);
        assert_eq!(knife_profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!((knife_profile.rules[3].form, knife_profile.rules[3].divisor), (3, 4));
        assert_eq!(knife_profile.rules[3].attacker_max_fraction, Some(0.2));
    }

    #[test]
    fn recovers_single_form_max_health_projectile_and_successful_hit_potion_upgrade() {
        let knife = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit != null && result.entityHit instanceof EntityLivingBase) {
                    EntityLivingBase hit = (EntityLivingBase)result.entityHit;
                    if (!hit.equals(this.func_85052_h())
                        && IMaxAttack.dealMaxHealth(this, hit, 5, 2.0F).didSuccessfulHit()) {
                        for (Potion potion : (List<Potion>)hit.func_70651_bq().stream()
                            .map(PotionEffect::func_188419_a).collect(Collectors.toList())) {
                            boolean flag = false;
                            if (potion instanceof PotionBasic) {
                                flag = ((PotionBasic)potion).negativeLostEffect();
                            } else if (potion.func_76398_f()) {
                                flag = true;
                            }
                            if (flag) {
                                int amplifier = Math.min(9, hit.func_70660_b(potion).func_76458_c() + 1);
                                int duration = hit.func_70660_b(potion).func_76459_b();
                                hit.func_70690_d(new PotionEffect(potion, duration + 100, amplifier));
                            }
                        }
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(knife).unwrap();
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].divisor, 5);
        assert_eq!(profile.rules[0].multiplier, 2.0);
        assert!(profile.boost_negative_effects_on_hit);
        let projectile = ProjectileRecord {
            id: "launched_knife".into(),
            class_name: "EntityLaunchedKnife".into(),
            source_path: "EntityLaunchedKnife.java".into(),
            bound_item: Some("knife_gun".into()),
            bound_items: vec!["knife_gun".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("damageResult.didSuccessfulHit()"));
        assert!(java.contains("boostNegativeEffects(target)"));
        assert!(java.contains("Math.min(9, effect.getAmplifier() + 1)"));
        assert!(java.contains("effect.getDuration() + 100"));
        assert!(java.contains("negativeLostEffect"));
    }

    #[test]
    fn recovers_effect_consumption_and_application_for_projectile_damage_branches() {
        let source = r#"
            class EntityConditionalShockProjectile {
                protected void func_70184_a(RayTraceResult result) {
                    EntityLivingBase hit = (EntityLivingBase) result.field_72308_g;
                    if (hit.func_70644_a(PotionInit.SHOCKED)) {
                        if (IMaxAttack.dealMaxHealth(this, hit, 4, 5.0F).didSuccessfulHit()) {
                            hit.func_184589_d(PotionInit.SHOCKED);
                        }
                    } else if (IMaxAttack.dealMaxHealth(this, hit, 4, 3.0F).didSuccessfulHit()) {
                        hit.func_70690_d(new PotionEffect(PotionInit.SHOCKED, 100));
                    }
                }
            }
        "#;
        let effects = BTreeMap::from([
            ("SHOCKED".to_owned(), "lis:shocked".to_owned()),
        ]);
        let impact = projectile_impact_profile_with_effects(source, &effects).unwrap();
        assert_eq!(impact.rules.len(), 2);
        let consumed = impact.rules.iter().find(|rule| rule.target_effect_required == Some(true)).unwrap();
        assert_eq!(consumed.divisor, 4);
        assert_eq!(consumed.multiplier, 5.0);
        assert!(consumed.consume_target_effect);
        let applied = impact.rules.iter().find(|rule| rule.target_effect_required == Some(false)).unwrap();
        assert_eq!(applied.divisor, 4);
        assert_eq!(applied.multiplier, 3.0);
        assert_eq!(applied.apply_target_effect_duration, Some(100));

        let projectile = ProjectileRecord {
            id: "conditional_shock".into(),
            class_name: "EntityConditionalShockProjectile".into(),
            source_path: "EntityConditionalShockProjectile.java".into(),
            bound_item: Some("conditional_shock".into()),
            bound_items: vec!["conditional_shock".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(impact),
        };
        let java = generate_projectile_impact_methods(&projectile);
        assert!(java.contains("target.hasEffect(targetEffect)"));
        assert!(java.contains("target.removeEffect(targetEffect)"));
        assert!(java.contains("new MobEffectInstance(targetEffect, rule.applyTargetEffectDuration(), 0)"));
        assert!(java.contains("damageResult.didSuccessfulHit()"));
        assert!(java.contains("lis:shocked"));
    }

    #[test]
    fn recovers_conditional_true_and_max_health_projectile_damage() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit instanceof EntityLivingBase) {
                    EntityLivingBase target = (EntityLivingBase)result.entityHit;
                    if (target.func_110143_aJ() <= target.func_110138_aP() * 0.25F) {
                        IMaxAttack.dealTrueDamage(this, target,
                            target.func_110138_aP() * 0.5F, Arrays.asList("Darkborn"));
                    } else {
                        IMaxAttack.dealMaxHealth(this, target, 2, Arrays.asList("Darkborn"));
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.rules.len(), 2);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(0.5));
        assert_eq!(profile.rules[0].target_max_fraction, Some(0.25));
        assert_eq!(profile.rules[0].damage_classes, vec!["Darkborn".to_owned()]);
        assert_eq!(profile.rules[1].divisor, 2);
        let quarter = 0.25_f32;
        assert_eq!(
            profile.rules[1].target_min_fraction,
            Some(f32::from_bits(quarter.to_bits() + 1))
        );
        assert_eq!(
            profile.rules[1].target_min_fraction.unwrap().to_bits(),
            profile.rules[0].target_max_fraction.unwrap().to_bits() + 1
        );
        assert_eq!(profile.rules[1].damage_classes, vec!["Darkborn".to_owned()]);
        let projectile = ProjectileRecord {
            id: "wormhole_shot".into(),
            class_name: "EntityWormholeShot".into(),
            source_path: "EntityWormholeShot.java".into(),
            bound_item: Some("wormhole_rifle".into()),
            bound_items: vec!["wormhole_rifle".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile.clone()),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("rule.damageClasses()"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier, rule.damageClasses())"));
    }

    #[test]
    fn recovers_ray_of_selection_groups_and_zero_gravity_projectile_behavior() {
        let source = r#"
            import java.util.regex.Pattern;
            class EntitySelectionLaser extends EntityBaseThrowable {
                static Pattern pattern_ah = Pattern.compile("[a-h]");
                static Pattern pattern_io = Pattern.compile("[i-o]");
                static Pattern pattern_pz = Pattern.compile("[p-z]");
                static Pattern pattern_09 = Pattern.compile("[0-9]");
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null && result.entityHit instanceof EntityLivingBase) {
                        EntityLivingBase target = (EntityLivingBase) result.entityHit;
                        String hit_name = target.getName().toLowerCase();
                        if (!hit_name.isEmpty() && this.regexMatch(this.selectionType, hit_name.substring(0, 1))) {
                            IMaxAttack.dealMaxHealth(this, target, 2, 3.0F);
                        }
                    }
                }
                private boolean regexMatch(int selection, String ch) {
                    switch (selection) {
                        case 0: return pattern_ah.matcher(ch).matches();
                        case 1: return pattern_io.matcher(ch).matches();
                        case 2: return pattern_pz.matcher(ch).matches();
                        case 3: return pattern_09.matcher(ch).matches();
                        default: return false;
                    }
                }
                protected float func_70185_h() { return 0.0F; }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.selection_patterns, vec!["[a-h]", "[i-o]", "[p-z]", "[0-9]"]);
        assert!(profile.zero_gravity);
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].divisor, 2);
        assert!((profile.rules[0].multiplier - 3.0).abs() < 0.0001);

        let projectile = ProjectileRecord {
            id: "selection_laser".into(),
            class_name: "EntitySelectionLaser".into(),
            source_path: "EntitySelectionLaser.java".into(),
            bound_item: Some("ray_of_selection".into()),
            bound_items: vec!["ray_of_selection".into()],
            primary_bound_items: vec!["ray_of_selection".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("protected double getDefaultGravity() { return 0.0D; }"));
        assert!(generated.contains(r#"java.util.List.of("[a-h]", "[i-o]", "[p-z]", "[0-9]")"#));
        assert!(generated.contains("targetName.substring(0, 1).matches(SELECTION_PATTERNS.get(selectedGroup))"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn extracts_projectile_selection_type_tag_from_launcher_source() {
        let source = r#"
            void use() {
                EntitySelectionLaser shot = new EntitySelectionLaser(world, player);
                shot.setSelectionType(stack.func_77978_p().func_74762_e("characters_data"));
            }
        "#;
        assert_eq!(projectile_selection_type_tag(source).as_deref(), Some("characters_data"));
    }

    #[test]
    fn recovers_energy_burst_health_threshold_for_local_hit_variable() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                EntityLivingBase hit = (EntityLivingBase) result.entityHit;
                if (hit.func_110143_aJ() <= hit.func_110138_aP() / 3.0F) {
                    IMaxAttack.dealTrueDamage(this, hit, hit.func_110138_aP() * 0.33F);
                } else {
                    IMaxAttack.dealMaxHealth(this, hit, 3);
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.rules.len(), 2);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(0.33));
        assert_eq!(profile.rules[0].target_max_fraction, Some(1.0 / 3.0));
        assert_eq!(profile.rules[1].divisor, 3);
        let one_third = 1.0_f32 / 3.0_f32;
        assert_eq!(profile.rules[0].target_max_fraction, Some(one_third));
        assert_eq!(
            profile.rules[1].target_min_fraction,
            Some(f32::from_bits(one_third.to_bits() + 1))
        );
        assert_eq!(
            profile.rules[1].target_min_fraction.unwrap().to_bits(),
            profile.rules[0].target_max_fraction.unwrap().to_bits() + 1
        );

        // Verify the normalized rules reach the generated projectile impact
        // adapter, not only the source parser.
        let java = generate_projectile_java("com.example", &ProjectileRecord {
            id: "energyburst".to_owned(),
            class_name: "EntityEnergyBurst".to_owned(),
            source_path: "EntityEnergyBurst.java".to_owned(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        });
        assert!(java.contains("rule.targetMax() != null && targetRatio > rule.targetMax()"));
        assert!(java.contains("rule.targetMin() != null && targetRatio < rule.targetMin()"));
        assert!(java.contains("CombatDamage.dealTrueDamage(this, target, target.getMaxHealth() * fraction, rule.damageClasses())"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn strict_projectile_health_thresholds_use_adjacent_f32_values() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                EntityLivingBase hit = (EntityLivingBase) result.entityHit;
                if (hit.getHealth() > hit.getMaxHealth() / 3.0F) {
                    IMaxAttack.dealMaxHealth(this, hit, 3);
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.rules.len(), 1);
        let one_third = 1.0_f32 / 3.0_f32;
        assert_eq!(
            profile.rules[0].target_min_fraction,
            Some(f32::from_bits(one_third.to_bits() + 1))
        );
        assert!(profile.rules[0].target_min_fraction.unwrap() > one_third);
        assert_eq!(
            profile.rules[0].target_min_fraction.unwrap().to_bits(),
            one_third.to_bits() + 1
        );
    }

    #[test]
    fn generates_area_bomb_impact_runtime_without_block_explosion_damage() {
        let projectile = ProjectileRecord {
            id: "galaxy_bomb".into(),
            class_name: "EntityGalaxyBomb".into(),
            source_path: "EntityGalaxyBomb.java".into(),
            bound_item: Some("moonglow_galaxy_bomb".into()),
            bound_items: vec!["moonglow_galaxy_bomb".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(4.0),
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                rules: vec![ProjectileImpactRule {
                    form: 0, divisor: 20, multiplier: 3.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: Some(0.8), attacker_max_fraction: None,
                    target_min_fraction: None, target_max_fraction: None,
                    target_effect: None, target_effect_required: None,
                    consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                }],
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
                gravity: None,
                homing_behavior: None,
        tick_field_behavior: None,

        split_behavior: None,
    }),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("protected void onHit(HitResult result)"));
        assert!(java.contains("this.getBoundingBox().inflate(4D)"));
        assert!(java.contains("getEntitiesOfClass("));
        assert!(java.contains("candidate != attacker"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn fireball_impact_profiles_share_the_single_fireball_on_hit_override() {
        let projectile = ProjectileRecord {
            id: "galaxy_dragon_fireball".into(),
            class_name: "EntityGalaxyDragonFireball".into(),
            source_path: "EntityGalaxyDragonFireball.class".into(),
            bound_item: Some("galaxy_dragon".into()),
            bound_items: vec!["galaxy_dragon".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: true,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(4.0),
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                rules: vec![ProjectileImpactRule {
                    form: 0,
                    divisor: 10,
                    multiplier: 2.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: None,
                    attacker_max_fraction: None,
                    target_min_fraction: None,
                    target_max_fraction: None,
                    target_effect: None,
                    target_effect_required: None,
                    consume_target_effect: false,
                    apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                }],
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: None,
                homing_behavior: None,
                tick_field_behavior: None,

                split_behavior: None,
            }),
        };

        let generated = generate_projectile_java("com.example", &projectile);
        assert_eq!(
            generated.matches("protected void onHit(HitResult result)").count(),
            1,
            "fireball entity must only declare its fireball collision override once"
        );
        assert!(generated.contains("private void applyRecoveredImpact(HitResult result)"));
        assert!(generated.contains("this.applyRecoveredImpact(result);"));
        assert!(generated.contains("super.onHit(result);"));
        assert!(generated.contains("this.legacyExplosionPower"));
        assert!(generated.contains("this.getBoundingBox().inflate(4D)"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn generates_projectile_impact_runtime_for_color_forms() {
        let profile = ProjectileImpactProfile {
            area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
            boost_negative_effects_on_hit: false,
                return_behavior: None,
            rules: vec![
                ProjectileImpactRule {
                    form: 0, divisor: 5, multiplier: 2.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: Some(0.8), attacker_max_fraction: None,
                    target_min_fraction: None, target_max_fraction: None,
                    target_effect: None, target_effect_required: None,
                    consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                },
                ProjectileImpactRule {
                    form: 1, divisor: 20, multiplier: 6.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: None, attacker_max_fraction: None,
                    target_min_fraction: None, target_max_fraction: Some(0.5),
                    target_effect: None, target_effect_required: None,
                    consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                },
            ],
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
                gravity: None,
                homing_behavior: None,
        tick_field_behavior: None,

        split_behavior: None,
    };
        let projectile = ProjectileRecord {
            id: "galaxy_knife".into(),
            class_name: "EntityGalaxyKnife".into(),
            source_path: "EntityGalaxyKnife.java".into(),
            bound_item: Some("moonglow_throwingknife".into()),
            bound_items: vec!["moonglow_throwingknife".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("protected void onHit(HitResult result)"));
        assert!(java.contains("rule.form() != this.getWeaponForm()"));
        assert!(java.contains("attackerRatio < rule.attackerMin()"));
        assert!(java.contains("targetRatio > rule.targetMax()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }
}

#[cfg(test)]
mod projectile_launcher_profile_tests {
    use super::*;

    #[test]
    fn resolves_color_variant_projectile_forms_from_registration_switches() {
        let source = r#"
            public class ItemGalaxyKnife {
                private String wep;
                public ItemGalaxyKnife(String regName) { this.wep = regName; }
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    EntityGalaxyKnife shot = new EntityGalaxyKnife(worldIn, playerIn);
                    shot.func_184538_a(playerIn, 0, 0, 0.0F, 2.0F, 0.0F);
                    switch (this.wep) {
                        case "moonglow_throwingknife": shot.setForm((byte)0); break;
                        case "novacron_throwingknife": shot.setForm((byte)1); break;
                        case "aurorus_throwingknife": shot.setForm((byte)2); break;
                        case "starfire_throwingknife": shot.setForm((byte)3);
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
            }
        "#;
        assert_eq!(projectile_launch_profile("moonglow_throwingknife", source).weapon_form, Some(0));
        assert_eq!(projectile_launch_profile("novacron_throwingknife", source).weapon_form, Some(1));
        assert_eq!(projectile_launch_profile("aurorus_throwingknife", source).weapon_form, Some(2));
        assert_eq!(projectile_launch_profile("starfire_throwingknife", source).weapon_form, Some(3));
    }

    #[test]
    fn keeps_source_projectile_pitch_offset_in_the_generated_launcher() {
        let source = r#"
            public class ItemAngledLauncher extends Item {
                public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    EntityAngledShot shot = new EntityAngledShot(world, player);
                    shot.func_184538_a(player, player.rotationPitch, player.rotationYaw, -12.5F, 2.25F, 0.0F);
                    return ActionResult.SUCCESS;
                }
            }
        "#;
        let profile = projectile_launch_profile("angled_launcher", source);
        assert_eq!(profile.pitch_offset, -12.5);
        let item = ItemRecord {
            id: "angled_launcher".to_owned(),
            class_name: "ItemAngledLauncher".to_owned(),
            source_path: "ItemAngledLauncher.java".to_owned(),
            source_text: source.to_owned(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: Some("angled_shot".to_owned()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let projectile = ProjectileRecord {
            id: "angled_shot".to_owned(),
            class_name: "EntityAngledShot".to_owned(),
            source_path: "EntityAngledShot.java".to_owned(),
            bound_item: Some("angled_launcher".to_owned()),
            bound_items: vec!["angled_launcher".to_owned()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let generated = generate_projectile_launcher_java_with_profile(
            "com.modport.test", "AngledLauncher", &item, &projectile, &profile
        );
        assert!(generated.contains("player, player.getXRot(), player.getYRot(), -12.5F, 2.25F, 0F"));
    }

    #[test]
    fn extracts_single_and_multishot_projectile_profiles() {
        let ink_gun = r#"
            public class ItemInkGun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    EntityInkShot shot = new EntityInkShot(worldIn, playerIn);
                    shot.func_184538_a(playerIn, playerIn.field_70125_A,
                        playerIn.field_70177_z, 0.0F, 1.0F, 0.0F);
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 800; }
            }
        "#;
        let shotgun = r#"
            public class ItemInkShotgun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    for (int i = 0; i < 5; ++i) {
                        EntityInkShot shot = new EntityInkShot(worldIn, playerIn);
                        shot.func_184538_a(playerIn, playerIn.field_70125_A,
                            playerIn.field_70177_z, 0.0F, 1.0F, 15.0F);
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let knives = r#"
            public class ItemKnifeGun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    for (int i = 0; i < 8; ++i) {
                        EntityLaunchedKnife shot = new EntityLaunchedKnife(worldIn, playerIn);
                        shot.func_184538_a(playerIn, playerIn.field_70125_A,
                            playerIn.field_70177_z, 0.0F, 2.5F, 10.0F);
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let gun = projectile_launch_profile("ink_gun", ink_gun);
        assert_eq!(gun.shot_count, 1);
        assert_eq!(gun.velocity, 1.0);
        assert_eq!(gun.inaccuracy, 0.0);
        assert_eq!(gun.cooldown_ticks, 16);
        let trident = projectile_launch_profile("infinity_trident", r#"
            public class ItemInfinityTrident {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    EntityInfinityTrident shot = new EntityInfinityTrident(worldIn, playerIn);
                    shot.func_184538_a(playerIn, 0, 0, 0.0F, 2.0F, 0.0F);
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
            }
        "#);
        assert_eq!(trident.velocity, 2.0);
        assert_eq!(trident.inaccuracy, 0.0);
        assert_eq!(trident.cooldown_ticks, 0);
        let spread = projectile_launch_profile("ink_shotgun", shotgun);
        assert_eq!(spread.shot_count, 5);
        assert_eq!(spread.inaccuracy, 15.0);
        assert_eq!(spread.cooldown_ticks, 20);
        let knife = projectile_launch_profile("knife_gun", knives);
        assert_eq!(knife.shot_count, 8);
        assert_eq!(knife.velocity, 2.5);
        assert_eq!(knife.inaccuracy, 10.0);
        assert_eq!(knife.cooldown_ticks, 20);
    }

    #[test]
    fn recovers_finite_projectile_ammo_and_emits_remaining_count_tooltip() {
        let source = r#"
            public class ItemCountedLauncher extends ItemCooldown {
                public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.func_184586_b(hand);
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                        stack.func_77978_p().func_74768_a("Bombs", 400);
                    }
                    EntityGalaxyBomb bomb = new EntityGalaxyBomb(world, player);
                    bomb.func_184538_a(player, 0, 0, 0.0F, 1.5F, 0.0F);
                    stack.func_77978_p().func_74768_a("Bombs",
                        stack.func_77978_p().func_74762_e("Bombs") - 1);
                    if (stack.func_77978_p().func_74762_e("Bombs") == 0) {
                        stack.func_190918_g(1);
                    }
                    return super.func_77659_a(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let profile = projectile_launch_profile("galaxy_bomb", source);
        assert_eq!(profile.ammo_tag.as_deref(), Some("Bombs"));
        assert_eq!(profile.maximum_ammo, Some(400));
        assert_eq!(profile.cooldown_ticks, 10);

        let item = ItemRecord {
            id: "galaxy_bomb".into(),
            class_name: "ItemCountedLauncher".into(),
            source_path: "ItemCountedLauncher.java".into(),
            source_text: source.into(),
            stack_size: 1,
            kind: "item".into(),
            lore: vec![],
            projectile_entity: Some("galaxy_bomb".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: vec![],
        };
        let projectile = ProjectileRecord {
            id: "galaxy_bomb".into(),
            class_name: "EntityGalaxyBomb".into(),
            source_path: "EntityGalaxyBomb.java".into(),
            bound_item: Some("galaxy_bomb".into()),
            bound_items: vec!["galaxy_bomb".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let java = generate_projectile_launcher_java(
            "com.example", "ProjectileLauncherGalaxyBomb", &item, &projectile
        );
        assert!(java.contains("ammoData.putInt(\"Bombs\", 400)"));
        assert!(java.contains("ammoData.putInt(\"Bombs\", ammoRemaining - 1)"));
        assert!(java.contains("if (consumeExhaustedStack) stack.shrink(1)"));
        assert!(java.contains("Bombs Remaining: "));
        assert!(java.contains("isOnCooldown(this)"));
        assert!(java.contains("import net.minecraft.world.item.TooltipFlag;"));
        assert!(java.contains("TooltipFlag tooltipFlag"));
        assert!(!java.contains("Item.TooltipFlag"));
    }

    #[test]
    fn generated_launcher_uses_source_recovered_multishot_and_cooldown() {
        let source = r#"
            public class ItemInkShotgun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    for (int i = 0; i < 5; ++i) {
                        EntityInkShot shot = new EntityInkShot(worldIn, playerIn);
                        shot.func_184538_a(playerIn, 0, 0, 0, 1.0F, 15.0F);
                        switch (this.wep) {
                            case "ink_shotgun": shot.setForm((byte)1);
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let item = ItemRecord {
            id: "ink_shotgun".into(),
            class_name: "ItemInkShotgun".into(),
            source_path: "ItemInkShotgun.java".into(),
            source_text: source.into(),
            stack_size: 1,
            kind: "item".into(),
            lore: vec![],
            projectile_entity: Some("ink_shot".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: vec![],
        };
        let projectile = ProjectileRecord {
            id: "ink_shot".into(),
            class_name: "EntityInkShot".into(),
            source_path: "EntityInkShot.java".into(),
            bound_item: Some("ink_gun".into()),
            bound_items: vec!["ink_gun".into(), "ink_shotgun".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let java = generate_projectile_launcher_java(
            "com.example", "ProjectileLauncherInkShotgun", &item, &projectile
        );
        assert!(java.contains("shot < 5"));
        assert!(java.contains("1F, 15F"));
        assert!(java.contains("addCooldown(this, 20)"));
        assert!(java.contains("isOnCooldown(this)"));
        assert!(java.contains("setWeaponForm(1)"));
    }

    #[test]
    fn discovers_generic_returning_projectile_state_and_essence_transfer() {
        let source = r#"
            class EntityReturningWeapon {
                private boolean rebound = false;
                private double speed = 0.1;
                private int essence = 0;
                protected void func_70184_a(RayTraceResult result) {
                    IMaxAttack.dealTrueDamage(this, target, target.getMaxHealth() * 0.9F);
                    ++this.essence;
                    this.rebound = true;
                }
                public void tick() {
                    if (this.rebound) {
                        EntityLivingBase thrower = this.func_85052_h();
                        Vec3d dir = thrower.getPositionVector().subtract(this.getPositionVector());
                        if (dir.length() < (double)3.5F) {
                            player.inventory.addItemStackToInventory(new ItemStack(ItemInit.returning_weapon));
                            stack.getTagCompound().setInteger("empty_data", 0);
                            stack.getTagCompound().setInteger("essence", this.essence);
                        }
                        if (this.speed < (double)1.5F) this.speed += 0.1;
                    } else if (this.field_70173_aa > 40) {
                        this.rebound = true;
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(source).expect("source-backed projectile behavior");
        let returning = profile.return_behavior.as_ref().expect("return profile");
        assert_eq!(returning.item_lock_tag, "empty_data");
        assert_eq!(returning.return_distance, 3.5);
        assert_eq!(returning.initial_speed, 0.1);
        assert_eq!(returning.maximum_speed, 1.5);
        assert_eq!(returning.speed_increment, 0.1);
        assert_eq!(returning.flight_timeout_ticks, Some(40));
        assert_eq!(returning.essence_tag.as_deref(), Some("essence"));

        let projectile = ProjectileRecord {
            id: "returning_weapon".into(),
            class_name: "EntityReturningWeapon".into(),
            source_path: "EntityReturningWeapon.java".into(),
            bound_item: Some("returning_weapon".into()),
            bound_items: vec!["returning_weapon".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("beginReturning()"));
        assert!(java.contains("import com.example.registry.ModItems;"));
        assert!(java.contains("this.tickCount > 40"));
        assert!(java.contains("data.putInt(\"empty_data\", 0)"));
        assert!(java.contains("data.putInt(\"essence\", this.getEssence())"));
        assert!(java.contains("public void setEssence(int essence)"));
        assert!(java.contains("setReturnItem(String itemId)"));
        assert!(java.contains("setReturnStackId(String stackId)"));
        assert!(java.contains("getPersistentData().getString(\"modport_return_item\")"));
        assert!(java.contains("getPersistentData().getString(\"modport_return_stack_id\")"));
        assert!(java.contains("returnStackId.equals(existingReturnId)"));
        assert!(java.contains("modport_return_receipts"));
        assert!(java.contains("receipts.contains(returnStackId)"));
        assert!(java.contains("receipts.putLong(returnStackId, now)"));
        assert!(java.contains("now - receipts.getLong(receiptId) > 1200L"));
        assert!(java.contains("if (returnStackId.isEmpty())"));
        assert!(java.contains("if (restored)"));
        assert!(java.contains("receipts.putLong(returnStackId, now)"));
        assert!(java.contains("returnStackId.equals(existingReturnId)"));
        assert!(!java.contains("new ItemStack(getReturnItem())"),
            "a return must restore the original stack rather than fabricate a replacement");
        assert!(java.contains("data.remove(\"modport_return_id\")"));
        assert!(java.contains("if (this.isRemoved()) return;"));
    }

    #[test]
    fn generates_essence_selected_infinity_trident_mk2_launch_variants() {
        let source = r#"
            public class ItemInfinityTridentMK2 extends Item {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.func_184586_b(handIn);
                    int mode = stack.func_77978_p().func_74762_e("empty_data");
                    int essence = stack.func_77978_p().func_74762_e("essence");
                    if (mode == 0) {
                        if (essence >= 10) {
                            stack.func_77978_p().func_74768_a("essence", 0);
                            if (!worldIn.field_72995_K) {
                                EntityInfinityTridentMK2 shot = new EntityInfinityTridentMK2(worldIn, playerIn);
                                shot.setThrower(playerIn);
                                shot.func_184538_a(playerIn, playerIn.field_70125_A, playerIn.field_70177_z, 0.0F, 2.0F, 0.0F);
                            }
                        } else if (!worldIn.field_72995_K) {
                            EntityInfinityTrident shot = new EntityInfinityTrident(worldIn, playerIn);
                            shot.setThrower(playerIn);
                            shot.setUpgraded();
                            shot.setEssence(essence);
                            shot.func_184538_a(playerIn, playerIn.field_70125_A, playerIn.field_70177_z, 0.0F, 2.0F, 0.0F);
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
            }
        "#;
        let mk2_return = ProjectileReturnProfile {
            item_lock_tag: "empty_data".into(),
            return_distance: 3.5,
            initial_speed: 0.1,
            maximum_speed: 1.5,
            speed_increment: 0.1,
            flight_timeout_ticks: None,
            essence_tag: None,
        };
        let mut mk2_impact = ProjectileImpactProfile {
            area_radius: Some(15.0),
            area_effects: Vec::new(),
            direct_hit_damage: None,
            kill_target_on_direct_hit: false,
            thrower_heal_max_health_fraction: None,
            child_spawns: Vec::new(),
            rules: Vec::new(),
            boost_negative_effects_on_hit: false,
            return_behavior: Some(mk2_return),
            block_impact_only: false,
            accumulate_pierced_targets: false,
            excluded_entity_class: None,
            selection_patterns: Vec::new(),
            zero_gravity: true,
                gravity: Some(0.0),
                homing_behavior: None,
            tick_field_behavior: None,

            split_behavior: None,
        };
        let mk2 = ProjectileRecord {
            id: "infinity_trident_mk2_projectile".into(),
            class_name: "EntityInfinityTridentMK2".into(),
            source_path: "EntityInfinityTridentMK2.java".into(),
            bound_item: Some("infinity_trident_mk2".into()),
            bound_items: vec!["infinity_trident_mk2".into()],
            primary_bound_items: vec!["infinity_trident_mk2".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(mk2_impact.clone()),
        };
        let mut base_return = mk2_impact.return_behavior.clone().unwrap();
        base_return.essence_tag = Some("essence".into());
        mk2_impact.return_behavior = Some(base_return);
        let base = ProjectileRecord {
            id: "infinity_trident_projectile".into(),
            class_name: "EntityInfinityTrident".into(),
            source_path: "EntityInfinityTrident.java".into(),
            bound_item: Some("infinity_trident_mk2".into()),
            bound_items: vec!["infinity_trident_mk2".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(mk2_impact),
        };
        let item = ItemRecord {
            id: "infinity_trident_mk2".into(),
            class_name: "ItemInfinityTridentMK2".into(),
            source_path: "ItemInfinityTridentMK2.java".into(),
            source_text: source.into(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: Some(mk2.id.clone()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let projectiles = vec![mk2.clone(), base];
        let launcher = generate_projectile_launcher_java_for_item_with_projectiles(
            "com.example",
            "ProjectileLauncherInfinityTridentMK2",
            &item,
            &mk2,
            &projectiles,
            &BTreeMap::new(),
        );

        assert!(launcher.contains("if (launchVariantValue >= 10)"));
        assert!(launcher.contains("new ConvertedProjectileEntityInfinityTridentMK2("));
        assert!(launcher.contains("new ConvertedProjectileEntityInfinityTrident("));
        assert!(launcher.contains("branchState.putInt(\"essence\", 0)"));
        assert!(launcher.contains("projectile.setReturnItem(\"infinity_trident_mk2\")"));
        assert!(launcher.contains("projectile.setReturnStackId(stack.getOrDefault"));
        assert!(launcher.contains("weaponState.putString(\"modport_return_id\", java.util.UUID.randomUUID().toString())"));
        assert!(launcher.contains("projectile.setEssence(stack.getOrDefault"));
        let fallback = launcher.find("} else {").expect("fallback branch");
        assert!(!launcher[..fallback].contains("projectile.setUpgraded()"));
        assert!(launcher[fallback..].contains("projectile.setUpgraded()"));
    }

    #[test]
    fn recovers_compiled_lost_infinity_infinity_trident_projectiles() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let trident_path = fixture_root.join(
            "xol/lostinfinity/projectile/entity/EntityInfinityTrident.class"
        );
        let trident_mk2_path = fixture_root.join(
            "xol/lostinfinity/projectile/entity/EntityInfinityTridentMK2.class"
        );
        let trident_bytes = fs::read(&trident_path).unwrap();
        let trident = crate::bytecode::ClassFile::parse(&trident_bytes).unwrap();
        let trident_impact = compiled_projectile_impact_profile(&trident).unwrap();
        assert_eq!(trident_impact.rules.len(), 1);
        assert!((trident_impact.rules[0].true_damage_multiplier.unwrap() - 0.9).abs() < 0.001);
        assert!(trident_impact.rules[0].damage_classes.is_empty());

        let trident_return = compiled_projectile_return_profile(&trident).unwrap();
        assert_eq!(trident_return.item_lock_tag, "empty_data");
        assert_eq!(trident_return.essence_tag.as_deref(), Some("essence"));
        assert!((trident_return.return_distance - 3.5).abs() < 0.001);
        assert!((trident_return.initial_speed - 0.1).abs() < 0.001);
        assert!((trident_return.maximum_speed - 1.5).abs() < 0.001);
        assert!((trident_return.speed_increment - 0.1).abs() < 0.001);
        assert_eq!(trident_return.flight_timeout_ticks, Some(40));

        let trident_mk2_bytes = fs::read(&trident_mk2_path).unwrap();
        let trident_mk2 = crate::bytecode::ClassFile::parse(&trident_mk2_bytes).unwrap();
        let mk2_impact = compiled_projectile_impact_profile(&trident_mk2).unwrap();
        assert_eq!(mk2_impact.rules.len(), 1);
        assert!((mk2_impact.rules[0].true_damage_multiplier.unwrap() - 1.0).abs() < 0.001);
        assert_eq!(mk2_impact.rules[0].damage_classes, vec!["Aquatic"]);
        assert!((mk2_impact.area_radius.unwrap() - 15.0).abs() < 0.001);

        let mk2_return = compiled_projectile_return_profile(&trident_mk2).unwrap();
        assert!(mk2_impact.accumulate_pierced_targets,
            "compiled MK2 impact and tick hooks form a sequential homing chain");
        assert!(!mk2_impact.block_impact_only);
        assert_eq!(mk2_impact.excluded_entity_class.as_deref(), Some("EntityImmaterial"));
        let mut mk2_chain_impact = mk2_impact.clone();
        mk2_chain_impact.return_behavior = Some(mk2_return.clone());
        let mk2_chain_projectile = ProjectileRecord {
            id: "infinity_trident_mk2_projectile".into(),
            class_name: "EntityInfinityTridentMK2".into(),
            source_path: "EntityInfinityTridentMK2.class".into(),
            bound_item: Some("infinity_trident_mk2".into()),
            bound_items: vec!["infinity_trident_mk2".into()],
            primary_bound_items: vec!["infinity_trident_mk2".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(mk2_chain_impact),
        };
        let mk2_chain_java = generate_projectile_java("com.example", &mk2_chain_projectile);
        assert!(mk2_chain_java.contains("modportChainTargets"));
        assert!(mk2_chain_java.contains("tickSequentialChain()"));
        assert!(mk2_chain_java.contains("distanceTo(this) < 0.5D"));
        assert!(mk2_chain_java.contains("scale(1.0D)"));
        assert!(mk2_chain_java.contains("ConvertedEntityImmaterial"));
        assert!(!mk2_chain_java.contains("this.tickCount > 40"),
            "MK2 has no legacy age cutoff; its complete homing chain controls return");
        assert!(!mk2_chain_java.contains("targets.size() - 1"),
            "the MK2 chain must not damage the entire radius as an immediate AOE");

        assert_eq!(mk2_return.item_lock_tag, "empty_data");
        assert_eq!(mk2_return.essence_tag, None);
        assert!((mk2_return.return_distance - 3.5).abs() < 0.001);
        assert!((mk2_return.initial_speed - 0.1).abs() < 0.001);
        assert!((mk2_return.maximum_speed - 1.5).abs() < 0.001);
        assert!((mk2_return.speed_increment - 0.1).abs() < 0.001);
        assert_eq!(mk2_return.flight_timeout_ticks, None);

        let item_root = fixture_root.join("xol/lostinfinity/item/weapon");
        let item_trident = item_root.join("ItemInfinityTrident.class");
        let item_trident_mk2 = item_root.join("ItemInfinityTridentMK2.class");
        assert!(compiled_item_projectile_use_offset(
            &item_trident, "EntityInfinityTrident"
        ).is_some());
        let primary_mk2 = compiled_item_projectile_use_offset(
            &item_trident_mk2, "EntityInfinityTridentMK2"
        ).unwrap();
        let secondary_base = compiled_item_projectile_use_offset(
            &item_trident_mk2, "EntityInfinityTrident"
        ).unwrap();
        assert!(primary_mk2 < secondary_base);

        // Verify the MK1 item class as well as its projectile: a correct
        // returning projectile is not useful if the launcher falls back to the
        // generic speed/inaccuracy defaults or omits the item lock.
        let trident_item_classes = BTreeMap::from([
            ("ItemInfinityTrident".to_owned(), item_trident.clone()),
        ]);
        let trident_launch = compiled_projectile_launch_profile(
            "ItemInfinityTrident", &trident_item_classes
        ).expect("compiled MK1 launcher profile");
        assert!((trident_launch.velocity - 2.0).abs() < 0.001);
        assert!((trident_launch.inaccuracy - 0.0).abs() < 0.001);

        let item = ItemRecord {
            id: "infinity_trident".into(),
            class_name: "ItemInfinityTrident".into(),
            source_path: "ItemInfinityTrident.class".into(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: Some("trident".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let mut impact = trident_impact;
        impact.return_behavior = Some(trident_return);
        let projectile = ProjectileRecord {
            id: "trident".into(),
            class_name: "EntityInfinityTrident".into(),
            source_path: "EntityInfinityTrident.class".into(),
            bound_item: Some("infinity_trident".into()),
            bound_items: vec!["infinity_trident".into()],
            primary_bound_items: vec!["infinity_trident".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(impact),
        };
        let launcher = generate_projectile_launcher_java_with_classes(
            "com.example", "ProjectileLauncherInfinityTrident",
            &item, &projectile, &trident_item_classes
        );
        assert!(launcher.contains("0.0F, 2F, 0F"));
        assert!(launcher.contains("weaponState.getInt(\"empty_data\") != 0"));
        assert!(launcher.contains("projectile.setReturnItem(\"infinity_trident\")"));
        assert!(launcher.contains("getInt(\"essence\")"));
        let generated_projectile = generate_projectile_java("com.example", &projectile);
        assert!(generated_projectile.contains("data.putInt(\"empty_data\", 0)"));
        assert!(generated_projectile.contains("data.putInt(\"essence\", this.getEssence())"));

        // The reference class extends plain Item and calls func_77625_d(1).
        // It is therefore a non-damageable, one-per-stack item with a projectile
        // launcher, not a SwordItem/BowItem.
        let equipment = discover_equipment_sources(&[fixture_root.clone()]).unwrap();
        let mk1_equipment = equipment.iter()
            .find(|entry| entry.class_name == "ItemInfinityTrident")
            .expect("compiled MK1 should be discovered as equipment");
        assert_eq!(mk1_equipment.element_type, "item");
        assert_eq!(mk1_equipment.tool_type, None);
        assert_eq!(
            crate::conversion::items::recovery::recover_item_stack_size(
                &mk1_equipment.source_text, &mk1_equipment.source_path
            ),
            1,
            "the compiled SRG setMaxStackSize(1) call must survive the import"
        );
        assert!(item_properties_java(&item).contains(".stacksTo(1)"));

        let launchable_ids = projectile_launcher_item_ids(
            std::slice::from_ref(&item), &equipment
        );
        assert!(launchable_ids.contains("infinity_trident"));
        assert_eq!(
            projectile_for_launcher_item("infinity_trident", std::slice::from_ref(&projectile))
                .map(|entry| entry.id.as_str()),
            Some("trident")
        );

        let launcher = generate_projectile_launcher_java_with_classes(
            "com.example", "ProjectileLauncherInfinityTrident",
            &item, &projectile, &trident_item_classes
        );
        assert!(launcher.contains("public class ProjectileLauncherInfinityTrident extends Item"));
        assert!(launcher.contains("public ProjectileLauncherInfinityTrident(Item.Properties properties)"));
        assert!(launcher.contains("super(properties);"));
        assert!(launcher.contains("0.0F, 2F, 0F"));
        assert!(launcher.contains("weaponState.getInt(\"empty_data\") != 0"));
        assert!(launcher.contains("projectile.setReturnItem(\"infinity_trident\")"));
        assert!(launcher.contains("projectile.setEssence("));

        let registration = generate_items_java(
            "com.example",
            "example",
            std::slice::from_ref(&item),
            &[],
            &[],
            &[],
            std::slice::from_ref(&projectile),
            &[],
            &[],
            &[],
            &[],
        );
        assert!(registration.contains("DeferredItem<com.example.item.ProjectileLauncherInfinityTrident>"));
        assert!(registration.contains("new com.example.item.ProjectileLauncherInfinityTrident(new Item.Properties().stacksTo(1))"));

    }

    #[test]
    fn links_compiled_infinity_trident_items_to_their_launchers_end_to_end() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let item_root = fixture_root.join("xol/lostinfinity/item/weapon");
        let entity_root = fixture_root.join("xol/lostinfinity/projectile/entity");
        let mk1_item_class = item_root.join("ItemInfinityTrident.class");
        let mk2_item_class = item_root.join("ItemInfinityTridentMK2.class");
        let base_projectile_class = entity_root.join("EntityInfinityTrident.class");
        let mk2_projectile_class = entity_root.join("EntityInfinityTridentMK2.class");
        let class_files = BTreeMap::from([
            ("ItemInfinityTrident".to_owned(), mk1_item_class.clone()),
            ("ItemInfinityTridentMK2".to_owned(), mk2_item_class.clone()),
            ("EntityInfinityTrident".to_owned(), base_projectile_class),
            ("EntityInfinityTridentMK2".to_owned(), mk2_projectile_class),
        ]);

        let projectile_sources = vec![
            ProjectileSourceInput {
                class_name: "xol/lostinfinity/projectile/entity/EntityInfinityTrident".into(),
                superclass: "xol/lostinfinity/projectile/entity/EntityBaseThrowable".into(),
                registry_name: "lostinfinity:infinity_trident_projectile".into(),
                source_path: "EntityInfinityTrident.class".into(),
                source_text: String::new(),
            },
            ProjectileSourceInput {
                class_name: "xol/lostinfinity/projectile/entity/EntityInfinityTridentMK2".into(),
                superclass: "xol/lostinfinity/projectile/entity/EntityBaseThrowable".into(),
                registry_name: "lostinfinity:infinity_trident_mk2_projectile".into(),
                source_path: "EntityInfinityTridentMK2.class".into(),
                source_text: String::new(),
            },
        ];
        let equipment = vec![
            ProjectileLauncherInput {
                class_name: "ItemInfinityTrident".into(),
                registry_name: "lostinfinity:infinity_trident".into(),
                source_text: String::new(),
                is_tool: false,
            },
            ProjectileLauncherInput {
                class_name: "ItemInfinityTridentMK2".into(),
                registry_name: "lostinfinity:infinity_trident_mk2".into(),
                source_text: String::new(),
                is_tool: false,
            },
        ];
        let launchable_item_ids = BTreeSet::from([
            "infinity_trident".to_owned(),
            "infinity_trident_mk2".to_owned(),
        ]);
        let recovered = recover_projectile_records(
            &projectile_sources,
            &equipment,
            &launchable_item_ids,
            &BTreeMap::new(),
            &class_files,
        );
        assert_eq!(recovered.len(), 2, "both compiled trident entities should be recovered");

        let mut mk1_item = ItemRecord {
            id: "infinity_trident".into(),
            class_name: "ItemInfinityTrident".into(),
            source_path: "ItemInfinityTrident.class".into(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let mk1_projectile = projectile_for_launcher_item(&mk1_item.id, &recovered)
            .expect("compiled MK1 should bind to its base returning trident");
        assert_eq!(mk1_projectile.class_name, "xol/lostinfinity/projectile/entity/EntityInfinityTrident");
        assert!(mk1_projectile.primary_bound_items.contains(&mk1_item.id));
        mk1_item.projectile_entity = Some(mk1_projectile.id.clone());

        let mk1_launcher = generate_projectile_launcher_java_for_item_with_projectiles(
            "com.example",
            "ProjectileLauncherInfinityTrident",
            &mk1_item,
            mk1_projectile,
            &recovered,
            &class_files,
        );
        let mk1_projectile_java_class = generated_projectile_class(mk1_projectile);
        let mk2_projectile_java_class = generated_projectile_class(
            recovered.iter().find(|projectile| {
                projectile.class_name.ends_with("EntityInfinityTridentMK2")
            }).expect("MK2 projectile record")
        );
        assert!(mk1_launcher.contains(&format!("new {mk1_projectile_java_class}(")));
        assert!(!mk1_launcher.contains(&format!("new {mk2_projectile_java_class}(")));
        assert!(mk1_launcher.contains("0.0F, 2F, 0F"));
        assert!(mk1_launcher.contains("weaponState.getInt(\"empty_data\") != 0"));
        assert!(mk1_launcher.contains("projectile.setReturnItem(\"infinity_trident\")"));

        let mk1_registration = generate_items_java(
            "com.example",
            "example",
            std::slice::from_ref(&mk1_item),
            &[],
            &[],
            &[],
            &recovered,
            &[],
            &[],
            &[],
            &[],
        );
        assert!(mk1_registration.contains(
            "DeferredItem<com.example.item.ProjectileLauncherInfinityTrident>"
        ));
        assert!(mk1_registration.contains(
            "new com.example.item.ProjectileLauncherInfinityTrident(new Item.Properties().stacksTo(1))"
        ));

        let mut mk2_item = ItemRecord {
            id: "infinity_trident_mk2".into(),
            class_name: "ItemInfinityTridentMK2".into(),
            source_path: "ItemInfinityTridentMK2.class".into(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let mk2_projectile = projectile_for_launcher_item(&mk2_item.id, &recovered)
            .expect("compiled MK2 should choose its full-essence projectile as primary");
        assert_eq!(mk2_projectile.class_name, "xol/lostinfinity/projectile/entity/EntityInfinityTridentMK2");
        assert!(mk2_projectile.primary_bound_items.contains(&mk2_item.id));
        mk2_item.projectile_entity = Some(mk2_projectile.id.clone());

        let mk2_launcher = generate_projectile_launcher_java_for_item_with_projectiles(
            "com.example",
            "ProjectileLauncherInfinityTridentMK2",
            &mk2_item,
            mk2_projectile,
            &recovered,
            &class_files,
        );
        assert!(mk2_launcher.contains("int launchVariantValue = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt(\"essence\")"),
            "MK2 projectile variant must be selected from essence, not the empty/trident-return lock");
        assert!(mk2_launcher.contains("if (launchVariantValue >= 10)"));
        assert!(mk2_launcher.contains("weaponState.getInt(\"empty_data\") != 0"));
        assert!(mk2_launcher.contains("weaponState.putInt(\"empty_data\", 1)"));
        assert!(mk2_launcher.contains(&format!("new {mk2_projectile_java_class}(")));
        assert!(mk2_launcher.contains(&format!("new {mk1_projectile_java_class}(")));
        assert!(mk2_launcher.contains("branchState.putInt(\"essence\", 0)"));
        assert!(mk2_launcher.contains("projectile.setReturnItem(\"infinity_trident_mk2\")"));
        let fallback = mk2_launcher.find("} else {").expect("compiled low-essence branch");
        assert!(!mk2_launcher[..fallback].contains("projectile.setUpgraded()"));
        assert!(mk2_launcher[fallback..].contains("projectile.setUpgraded()"));
        assert!(mk2_launcher[fallback..].contains("projectile.setEssence("));
    }

    #[test]
    fn recovers_compiled_astral_bow_launch_parameters_and_generated_cooldown() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let bow_path = fixture_root.join(
            "xol/lostinfinity/item/weapon/ItemAstralBow.class"
        );
        assert!(bow_path.is_file(), "compiled Lost Infinity Astral Bow fixture must exist");
        let class_files = BTreeMap::from([
            ("ItemAstralBow".to_owned(), bow_path),
        ]);
        let profile = compiled_projectile_launch_profile("ItemAstralBow", &class_files)
            .expect("compiled launcher profile");
        assert_eq!(profile.shot_count, 1);
        assert!((profile.velocity - 1.0).abs() < 0.001);
        assert!((profile.inaccuracy - 0.0).abs() < 0.001);
        assert_eq!(profile.cooldown_ticks, 15);

        let item = ItemRecord {
            id: "astral_bow".into(),
            class_name: "ItemAstralBow".into(),
            source_path: "ItemAstralBow.class".into(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: Some("astral_shot".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let projectile = ProjectileRecord {
            id: "astral_shot".into(),
            class_name: "EntityAstralShot".into(),
            source_path: "EntityAstralShot.class".into(),
            bound_item: Some("astral_bow".into()),
            bound_items: vec!["astral_bow".into()],
            primary_bound_items: vec!["astral_bow".into()],
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let generated = generate_projectile_launcher_java_with_classes(
            "com.example", "ProjectileLauncherAstralBow", &item, &projectile, &class_files
        );
        assert!(generated.contains("0.0F, 1F, 0F"));
        assert!(generated.contains("addCooldown(this, 15)"));
    }

    #[test]
    fn discovers_true_damage_projectile_impacts_and_upgrade_scaling() {
        let mk1 = r#"
            class EntityInfinityTrident {
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null) {
                        IMaxAttack.dealTrueDamage(this, (EntityLivingBase)result.entityHit,
                            ((EntityLivingBase)result.entityHit).getMaxHealth()
                                * (this.getUpgraded() ? 1.0F : 0.9F));
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(mk1).unwrap();
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(0.9));
        assert_eq!(profile.rules[0].upgraded_true_damage_multiplier, Some(1.0));
        let mk2 = r#"
            class EntityInfinityTridentMK2 {
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null) {
                        IMaxAttack.dealTrueDamage(this, (EntityLivingBase)result.entityHit,
                            ((EntityLivingBase)result.entityHit).getMaxHealth() * 1.0F,
                            Arrays.asList("Aquatic"));
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(mk2).unwrap();
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(1.0));
        assert_eq!(profile.rules[0].damage_classes, vec!["Aquatic"]);
        let upgraded_source = r#"
            class ItemInfinityTridentMK2 {
                void use() {
                    EntityInfinityTrident shot = new EntityInfinityTrident(world, player);
                    shot.setUpgraded();
                }
            }
        "#;
        assert!(projectile_launch_profile("infinity_trident_mk2", upgraded_source).upgraded);
        let projectile = ProjectileRecord {
            id: "infinity_trident".into(),
            class_name: "EntityInfinityTrident".into(),
            source_path: "EntityInfinityTrident.java".into(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("CombatDamage.dealTrueDamage(this, target, target.getMaxHealth() * fraction, rule.damageClasses())"));
        assert!(java.contains("public void setUpgraded()"));
        assert!(java.contains("public boolean getUpgraded()"));
    }

    #[test]
    fn recovers_generic_item_mode_switches_consumption_and_bar_gated_use() {
        let source = r#"
            public class ItemModeLauncher extends Item {
                public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    NBTTagCompound data = stack.getTagCompound();
                    if (player.isSneaking()) {
                        data.setBoolean("enabled", !data.getBoolean("enabled"));
                        data.setInteger("mode", data.getInteger("mode") + 1);
                        if (data.getInteger("mode") >= 4) data.setInteger("mode", 0);
                        stack.setTagCompound(data);
                        return ActionResult.SUCCESS;
                    }
                    if (this.showDurabilityBar(stack)) return ActionResult.FAIL;
                    stack.stackSize--;
                    return ActionResult.SUCCESS;
                }
            }
        "#;
        let profile = projectile_launch_profile("mode_launcher", source);
        assert_eq!(profile.boolean_mode_tag.as_deref(), Some("enabled"));
        assert_eq!(profile.boolean_mode_default, None);
        assert_eq!(profile.integer_mode_tag.as_deref(), Some("mode"));
        assert_eq!(profile.integer_mode_step, 1);
        assert_eq!(profile.integer_mode_wrap, Some((4, true)));
        assert!(profile.mode_requires_sneaking);
        assert!(profile.requires_bar_hidden);
        assert!(profile.consume_one_on_use);
    }

    #[test]
    fn discovers_custom_entity_projectiles_from_registered_item_impact_callbacks() {
        let sources = vec![ProjectileSourceInput {
            class_name: "xol.lostinfinity.projectile.EntitySkyAttack".to_owned(),
            superclass: "net.minecraft.entity.Entity".to_owned(),
            registry_name: "lostinfinity:sky_attack".to_owned(),
            source_path: "EntitySkyAttack.java".to_owned(),
            source_text: r#"
                public class EntitySkyAttack extends Entity {
                    protected void onImpact(RayTraceResult result) {
                        this.world.spawnEntityInWorld(new EntitySkyMinion(this.world));
                    }
                }
            "#.to_owned(),
        }];
        let equipment = vec![ProjectileLauncherInput {
            class_name: "ItemSkyCaster".to_owned(),
            registry_name: "lostinfinity:sky_caster".to_owned(),
            source_text: r#"
                public class ItemSkyCaster extends Item {
                    public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        EntitySkyAttack attack = new EntitySkyAttack(world, player);
                        return ActionResult.SUCCESS;
                    }
                }
            "#.to_owned(),
            is_tool: false,
        }];
        let launchable = std::collections::BTreeSet::from(["sky_caster".to_owned()]);
        let records = recover_projectile_records(
            &sources, &equipment, &launchable, &std::collections::BTreeMap::new(),
            &std::collections::BTreeMap::new()
        );
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id, "sky_attack");
        assert!(!records[0].is_arrow);
        assert!(!records[0].is_fireball);
        assert_eq!(records[0].bound_items, vec!["sky_caster".to_owned()]);
    }

}
#[cfg(test)]
mod legacy_mob_attack_event_regression_tests {
    use super::*;
    use crate::conversion::entities::legacy_interactions::{LegacyDeviatorItemAction, LegacyMobInteractionReport};

    #[test]
    fn supermutation_writes_persistent_state_particles_and_recovered_ai_speed() {
        use crate::conversion::entities::legacy_interactions::LegacySupermutationAiBehavior;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let interactions = LegacyMobInteractionReport {
            deviant_entity_classes: vec!["EntityDeviantBear".into()],
            deviator_items: vec![LegacyDeviatorItemAction {
                registry_name: "supermutationrod".into(),
                item_class: "ItemSupermutationRod".into(),
                source_path: "ItemSupermutationRod.java".into(),
                deviates: false,
                supermutates: true,
                supported_deviants: vec!["EntityDeviantBear".into()],
                prime_deviants: vec!["EntityAzross".into()],
                transforms: Vec::new(),
            }],
            supermutation_ai: vec![LegacySupermutationAiBehavior {
                entity_class: "EntityDeviantBear".into(),
                movement_speed_base: Some(0.54),
                movement_speed_per_mutation: Some(0.3),
                ranged_attack_delay_base: None,
                ranged_attack_delay_per_mutation: None,
                ranged_attack_delay_default: None,
                ranged_projectile_class: None,
                ranged_projectile_explosion_power: None,
                ranged_projectile_damage_divisor: None,
                ranged_projectile_factory_arguments: Vec::new(),
                ranged_attack_sound: None,
                ranged_before_shoot_sound: Some("SoundEvents.field_187559_bL".into()),
            }],
            ..Default::default()
        };
        let entity = EntityMetadata {
            class_name: "EntityDeviantBear".into(),
            display_name: "Deviant Bear".into(),
            registry_name: "deviant_bear".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.6, health: 1200.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 16.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let mutation_plan = crate::conversion::entities::multilife::NativeMultiLifePlan {
            entities: vec![crate::conversion::entities::multilife::NativeMultiLifeEntityPlan {
                registry_name: "deviant_bear".into(),
                source_class: "EntityMultipleLives".into(),
                max_lives: 10,
                max_lives_expression: "10".into(),
                final_death_spawn: None,
                final_death_item_drops: Vec::new(),
                mutation_progression: Some(crate::conversion::entities::multilife::NativeMutationProgression {
                    entity_class: "EntityDeviantBear".into(),
                    maximum_stage: 5,
                    increment: 1,
                }),
                minion_protection: None,
            }],
            detected_base_classes: vec!["EntityMultipleLives".into()],
            ozor_boss: None,
            droid_boss: None,
            vycellia_boss: None,
            cthulhu_boss: None,
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[entity], Some(&mutation_plan)
        );
        assert!(java.contains("import com.example.entity.*;"));
        assert!(java.contains("entity instanceof ConvertedEntityDeviantBear deviant"));
        assert!(java.contains(r#"int currentMutation = Math.max(0, target.getPersistentData().getInt("modport_legacy_mutation"))"#));
        assert!(java.contains("if (currentMutation < 5)"));
        assert!(java.contains("int nextMutation = Math.min(5, currentMutation + 1)"));
        assert!(java.contains("setLegacyMutation(target, nextMutation);"));
        assert!(java.contains("value = Math.min(value, 5);"), "the shared event setter must honor the recovered species cap");
        assert!(java.contains("private static int getLegacyMutationMaximum(LivingEntity entity)"));
        assert!(java.contains("entity instanceof ConvertedEntityDeviantBear) return 5;"));

        assert!(java.contains("The deviant has reached its maximum mutation."));
        assert!(!java.contains(r#"getInt("modport_legacy_mutation") == 0"#));
        assert!(java.contains(r#"entity.getPersistentData().putInt("modport_legacy_mutation", value)"#));
        assert_eq!(legacy_vanilla_block_constant("minecraft:magma"), "MAGMA_BLOCK");
        assert_eq!(legacy_vanilla_block_constant("minecraft:stone"), "STONE");
        assert!(java.contains("ParticleTypes.LAVA"));
        assert!(java.contains("EntityTickEvent.Post"));
        assert!(java.contains("NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSupermutationTick)"));
        assert!(java.contains("int mutation = Math.max(0, entity.getPersistentData().getInt(\"modport_legacy_mutation\"))"));
        assert!(java.contains("setLegacyMutation(mutation)"));
        assert!(java.contains("setBaseValue(0.54D + 0.3D * mutation)"));
        assert!(!java.contains("if (mutation <= 0) return;"));
        assert!(java.contains("player.sendSystemMessage"));
    }

    #[test]
    fn mutation_scaled_true_damage_uses_target_max_health_fraction() {
        use crate::conversion::entities::legacy_interactions::LegacyMutationAttackBehavior;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDeviantHusk".into(),
            display_name: "Deviant Husk".into(),
            registry_name: "deviant_husk".into(),
            superclass: "EntityDeviantMob".into(),
            width: 0.6, height: 1.95, health: 80.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 16.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let attack = LegacyMutationAttackBehavior {
            entity_class: "EntityDeviantHusk".into(),
            divisor_base: 0.5,
            divisor_per_mutation: 0.2,
            deals_true_damage: true,
        };
        let hooks = crate::conversion::entities::legacy_interactions::LegacyMaxAttackEntityHooks {
            entity_class: "EntityDeviantHusk".into(),
            hit_effect_multiplier: Some(0.65),
            hit_effect_additive: Some(0.2),
            knockback_resistance: Some(0.4),
            conditional_damage_owner_only: None,
        };
        let java = generate_entity_java_with_mutation(
            "com.example", "lostinfinity", "ported", &entity, None, None, true, false, true,
            Some(&hooks), Some(&attack), None, None, None, None, &[]
        );
        assert!(java.contains(
            "CombatDamage.dealTrueDamage(this, livingTarget, (float)(livingTarget.getMaxHealth() * (0.5D + 0.2D * this.getLegacyMutation())))"
        ));
        assert!(!java.contains("dealMaxHealthDamage(this, livingTarget"));
        assert!(java.contains("putBoolean(\"modport_legacy_conditional_damage_immune\", true)"));
        assert!(java.contains("putFloat(\"modport_legacy_hit_effect_multiplier\", 0.650000F)"));
        assert!(java.contains("putFloat(\"modport_legacy_hit_effect_additive\", 0.200000F)"));
        assert!(java.contains("putFloat(\"modport_legacy_knockback_resistance\", 0.400000F)"));
    }

    #[test]
    fn deviant_mutation_advances_only_explicitly_and_selects_supermutant_loot_at_stage_three() {
        use crate::conversion::entities::legacy_interactions::LegacyEntityLootTables;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDeviantBear".into(),
            display_name: "Deviant Bear".into(),
            registry_name: "deviant_bear".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.6, health: 120.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 32.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let tables = LegacyEntityLootTables {
            entity_class: "EntityDeviantBear".into(),
            default_table: "lostinfinity:deviantbear".into(),
            max_mutation_table: Some("lostinfinity:supermutantbear".into()),
        };
        let java = generate_entity_java_with_mutation(
            "com.example", "lostinfinity", "ported", &entity, None, None, true, false, false,
            None, None, None, None, Some(&tables), Some(2), &[],
        );
        assert!(!java.contains("healthRatio"));
        assert!(!java.contains("nextStage"));
        assert!(java.contains("this.getLegacyMutation() == 2"));
        assert!(java.contains("ResourceKey.create("));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"supermutantbear\")"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"deviantbear\")"));
        assert!(java.contains("Mth.clamp(mutation, 0, 2)"), "entity mutation setter must use the recovered maximum stage");
    }

    #[test]
    fn generated_deviant_trade_requires_stage_three_and_resets_to_stage_one() {
        use crate::conversion::entities::legacy_interactions::LegacyDeviantEntityInput;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDeviantPiglin".into(),
            display_name: "Deviant Piglin".into(),
            registry_name: "deviant_piglin".into(),
            superclass: "EntityDeviantMob".into(),
            width: 0.6, height: 1.95, health: 80.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 16.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let trade = LegacyDeviantEntityInput {
            entity_class: "EntityDeviantPiglin".into(),
            input_item: "lostinfinity:super_mutated_brew".into(),
            output_item: "lostinfinity:dark_concoction".into(),
        };
        let java = generate_entity_java_with_mutation(
            "com.example", "lostinfinity", "ported", &entity, None, Some(&trade),
            true, false, false, None, None, None, None, None, None, &[],
        );
        assert!(java.contains("public net.minecraft.world.InteractionResult mobInteract("));
        assert!(java.contains("this.getPersistentData().getInt(\"modport_legacy_mutation\") >= 3"));
        assert!(java.contains("input.is(com.example.registry.ModItems.ITEM_SUPER_MUTATED_BREW.get())"));
        assert!(java.contains("new net.minecraft.world.item.ItemStack(com.example.registry.ModItems.ITEM_DARK_CONCOCTION.get())"));
        assert!(java.contains("this.setLegacyMutation(1)"));
        assert!(java.contains("input.shrink(1)"));
        assert!(!java.contains("healthRatio"));
        assert!(!java.contains("nextStage"));
    }

    #[test]
    fn fixed_compiled_max_health_attack_does_not_require_mutation_state() {
        use crate::conversion::entities::legacy_interactions::LegacyMutationAttackBehavior;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDroidBoss".into(),
            display_name: "Droid Boss".into(),
            registry_name: "droid_boss".into(),
            superclass: "EntityMob".into(),
            width: 1.5, height: 3.2, health: 1000.0,
            movement_speed: 0.4, attack_damage: 1.0, armor: 1.0,
            follow_range: 64.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let attack = LegacyMutationAttackBehavior {
            entity_class: "EntityDroidBoss".into(),
            divisor_base: 20.0,
            divisor_per_mutation: 0.0,
            deals_true_damage: false,
        };
        let java = generate_entity_java_with_mutation(
            "com.example", "lostinfinity", "ported", &entity, None, None, false, false, false,
            None, Some(&attack), None, None, None, None, &[],
        );
        assert!(java.contains("doHurtTarget"), "generated entity omitted attack override:\\n{java}");
        assert!(
            java.contains("CombatDamage.dealMaxHealthDamage"),
            "generated entity omitted fixed max-health damage call:\\n{java}"
        );
        assert!(java.contains(
            "CombatDamage.dealMaxHealthDamage(this, livingTarget, Math.max(1, (int)Math.round(20D + 0D * 0)), 1.0F)"
        ), "unexpected fixed max-health expression:\\n{java}");
        assert!(!java.contains("getLegacyMutation()"));
    }

    #[test]
    fn generated_mutable_ranged_goal_tracks_supermutation_delay_without_vanilla_fixed_interval() {
        use crate::conversion::entities::legacy_interactions::LegacySupermutationAiBehavior;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDeviantGhast".into(),
            display_name: "Deviant Ghast".into(),
            registry_name: "deviant_ghast".into(),
            superclass: "EntityDeviantMob".into(),
            width: 4.0, height: 4.0, health: 300.0,
            movement_speed: 0.3, attack_damage: 5.0, armor: 0.0,
            follow_range: 64.0, xp: 5, fire_immune: true,
            water_mob: false, flying_mob: true, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let ranged = LegacySupermutationAiBehavior {
            entity_class: "EntityDeviantGhast".into(),
            movement_speed_base: None,
            movement_speed_per_mutation: None,
            ranged_attack_delay_base: Some(10.0),
            ranged_attack_delay_per_mutation: Some(-2.0),
            ranged_attack_delay_default: Some(8.0),
            ranged_projectile_class: Some("EntityDeviantFireball".into()),
            ranged_projectile_explosion_power: Some(4),
            ranged_projectile_damage_divisor: Some(8),
            ranged_projectile_factory_arguments: vec![
                "this.field_70170_p".into(), "parent".into(), "x".into(), "y".into(),
                "z".into(), "8".into(), "4.0F".into()
            ],
            ranged_attack_sound: Some("SoundEvents.field_187606_E".into()),
            ranged_before_shoot_sound: Some("SoundEvents.field_187559_bL".into()),
        };

        let projectile = ProjectileRecord {
            id: "deviant_fireball".into(),
            class_name: "EntityDeviantFireball".into(),
            source_path: "EntityDeviantFireball.java".into(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: true,
            impact: None,
        };
        let java = generate_entity_java_with_mutation(
            "com.example", "lostinfinity", "ported", &entity, None, None, true, false, false,
            None, None, Some(&ranged), Some(&projectile), None, None, &[]
        );
        let projectile_java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("new LegacyMutableRangedAttackGoal(this"));
        assert!(java.contains("mutation == 0 ? 8"));
        assert!(java.contains("10D + -2D * mutation"));
        assert!(java.contains("this.mob.getSensing().hasLineOfSight(target)"));
        assert!(java.contains("this.attackTimer = delay * -2"));
        assert!(java.contains("new ConvertedProjectileEntityDeviantFireball(com.example.registry.ModEntities.PROJECTILE_DEVIANT_FIREBALL.get(), this.level(), this, direction, 4, 8)"));
        assert!(java.contains("Recovered source projectile factory arguments: this.field_70170_p, parent, x, y, z, 8, 4.0F"));
        assert!(java.contains("this::playLegacyRangedBeforeShootSound"));
        assert!(java.contains("this::fireLegacyRangedProjectile, this::playLegacyRangedBeforeShootSound));\n    }"));
        assert!(!java.contains("this::playLegacyRangedBeforeShootSound));\\n"));
        assert!(java.contains("delay - 10) this.beforeShoot.run()"));
        assert!(java.contains("ENTITY_GHAST_WARN"));
        assert!(java.contains("beforePitch"));
        assert!(java.contains("this.level().playSound(null, this.blockPosition(), beforeSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, beforePitch)"));
        assert!(!java.contains("new net.minecraft.world.entity.projectile.LargeFireball"));
        assert!(projectile_java.contains("extends LargeFireball"));
        assert!(projectile_java.contains("super(level, shooter, movement, explosionPower)"));
        assert!(projectile_java.contains("this.legacyDamageDivisor = Math.max(0, legacyDamageDivisor)"));
        assert!(projectile_java.contains("getLegacyDamageDivisor()"));
        assert!(projectile_java.contains("CombatDamage.dealMaxHealthDamage("));
        assert!(projectile_java.contains("this.damageSources().fireball(this, this.getOwner()), 0.5F"));
        assert!(projectile_java.contains("Level.ExplosionInteraction.NONE"));
        assert!(projectile_java.contains("ModPortLegacyDamageDivisor"));
        assert!(!java.contains("new net.minecraft.world.entity.ai.goal.RangedAttackGoal"));
        assert_eq!(java.matches("private static final class LegacyMutableRangedAttackGoal").count(), 1);
    }

    #[test]
    fn special_harvest_runtime_uses_offhand_tool_random_count_and_weighted_replacement() {
        use crate::conversion::entities::legacy_interactions::{LegacyMobInteractionReport, LegacySpecialHarvest};
        let interactions = LegacyMobInteractionReport {
            special_harvests: vec![LegacySpecialHarvest {
                registry_name: "atomite_ore".into(),
                block_class: "BlockAtomiteOre".into(),
                source_path: "BlockAtomiteOre.java".into(),
                required_item: Some("nightmare_pickaxe".into()),
                required_item_offhand: true,
                output_item: Some("atomite_fragments".into()),
                output_min_count: 2,
                output_max_count: 4,
                replacement_block: Some("murkstone".into()),
                always_harvestable: false,
                required_metadata: Some(1),
                required_state_property: Some("active".into()),
                required_state_value: Some(true),
                replacement_chance_denominator: 10,
                replacement_chance_numerator: 3,
                runtime_supported: true,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[], None
        );
        assert!(java.contains("player.getOffhandItem().is(ModItems.ITEM_NIGHTMARE_PICKAXE.get())"));
        assert!(java.contains("EquipmentSlot.OFFHAND"));
        assert!(java.contains("net.minecraft.util.Mth.nextInt(level.getRandom(), 2, 4)"));
        assert!(java.contains("level.getRandom().nextInt(10) < 3"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_ATOMITE_FRAGMENTS.get(), net.minecraft.util.Mth.nextInt(level.getRandom(), 2, 4))"));
    }

    #[test]
    fn specific_block_use_emits_all_item_rewards_before_block_replacement() {
        use crate::conversion::entities::legacy_interactions::{
            LegacyBlockInteractionReward, LegacyMobInteractionReport, LegacySpecificBlockInteraction
        };
        let interactions = LegacyMobInteractionReport {
            block_interactions: vec![LegacySpecificBlockInteraction {
                registry_name: "present".into(),
                block_class: "BlockPresent".into(),
                source_path: "BlockPresent.java".into(),
                required_item: None,
                output_item: Some("dark_gift".into()),
                output_count: 4,
                output_items: vec![
                    LegacyBlockInteractionReward { item: "dark_gift".into(), count: 4 },
                    LegacyBlockInteractionReward { item: "bonus_dust".into(), count: 2 },
                ],
                replacement_block: Some("void_vacuum".into()),
                removes_block: false,
                consumes_item: false,
                requires_not_sneaking: false,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[], None
        );
        assert!(java.contains("ItemStack reward_0_0 = new ItemStack(ModItems.ITEM_DARK_GIFT.get(), 4);"));
        assert!(java.contains("ItemStack reward_0_1 = new ItemStack(ModItems.ITEM_BONUS_DUST.get(), 2);"));
        let first = java.find("reward_0_0 =").unwrap();
        let second = java.find("reward_0_1 =").unwrap();
        let replacement = java.find("level.setBlockAndUpdate(pos, ModBlocks.BLOCK_VOID_VACUUM.get().defaultBlockState());").unwrap();
        assert!(first < second && second < replacement);
    }

    #[test]
    fn specific_block_use_events_preserve_output_stack_size() {
        use crate::conversion::entities::legacy_interactions::{LegacyMobInteractionReport, LegacySpecificBlockInteraction};
        let interactions = LegacyMobInteractionReport {
            block_interactions: vec![LegacySpecificBlockInteraction {
                registry_name: "present".into(),
                block_class: "BlockPresent".into(),
                source_path: "BlockPresent.java".into(),
                required_item: None,
                output_item: Some("dark_gift".into()),
                output_count: 4,
                output_items: vec![crate::conversion::entities::legacy_interactions::LegacyBlockInteractionReward {
                    item: "dark_gift".into(),
                    count: 4,
                }],
                replacement_block: None,
                removes_block: true,
                consumes_item: false,
                requires_not_sneaking: false,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[], None
        );
        assert!(java.contains("ItemStack reward_0_0 = new ItemStack(ModItems.ITEM_DARK_GIFT.get(), 4);"));
        assert!(java.contains("level.removeBlock(pos, false);"));
        assert!(java.contains("NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecificBlockItemUse);"));
    }

    #[test]
    fn projectile_block_drop_events_support_custom_blocks_multiple_rewards_and_counts() {
        use crate::conversion::entities::legacy_interactions::{LegacyMobInteractionReport, LegacyProjectileBlockDrop};
        let interactions = LegacyMobInteractionReport {
            projectile_block_drops: vec![
                LegacyProjectileBlockDrop {
                    projectile_class: "EntityDeviantFireball".into(),
                    projectile_registry_name: "deviant_fireball".into(),
                    required_block_registry_name: "minecraft:iron_ore".into(),
                    drop_item_registry_name: "superheated_ingot".into(),
                    drop_count: 3,
                    removes_block: true,
                },
                LegacyProjectileBlockDrop {
                    projectile_class: "EntityDeviantFireball".into(),
                    projectile_registry_name: "deviant_fireball".into(),
                    required_block_registry_name: "lostinfinity:factory_platform".into(),
                    drop_item_registry_name: "factory_scrap".into(),
                    drop_count: 1,
                    removes_block: false,
                },
                LegacyProjectileBlockDrop {
                    projectile_class: "EntityDeviantFireball".into(),
                    projectile_registry_name: "deviant_fireball".into(),
                    required_block_registry_name: "minecraft:iron_ore".into(),
                    drop_item_registry_name: "bonus_dust".into(),
                    drop_count: 2,
                    removes_block: true,
                },
            ],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "lostinfinity", &[], &[], &interactions, &[], None
        );
        assert_eq!(java.matches("onSpecialProjectileBlockDrop").count(), 4);
        assert!(java.contains("level.getBlockState(pos).is(Blocks.IRON_ORE)"));
        assert!(java.contains("level.getBlockState(pos).is(ModBlocks.BLOCK_LOSTINFINITY_FACTORY_PLATFORM.get())"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_SUPERHEATED_INGOT.get(), 3)"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_BONUS_DUST.get(), 2)"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_FACTORY_SCRAP.get())"));
        assert_eq!(java.matches("new ItemEntity(level, pos.getX(), pos.getY(), pos.getZ()").count(), 3);
        let iron_handler = java.split("private static void onSpecialProjectileBlockDrop1").nth(1).unwrap();
        let iron_handler = iron_handler.split("\n    }").next().unwrap();
        let first_reward = iron_handler.find("reward_0").unwrap();
        let second_reward = iron_handler.find("reward_1").unwrap();
        let removal = iron_handler.find("level.removeBlock(pos, false);").unwrap();
        assert!(first_reward < second_reward && second_reward < removal);
        assert!(java.contains("level.removeBlock(pos, false);"));
        assert_eq!(java.matches("level.removeBlock(pos, false);").count(), 1);
        let block = BlockRecord {
            id: "factory_platform".to_owned(),
            class_name: "FactoryPlatform".to_owned(),
            source_path: "FactoryPlatform.class".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let registry = generate_blocks_java("com.example", "lostinfinity", &[block], &[], &[]);
        assert!(registry.contains(
            "public static final DeferredBlock<Block> BLOCK_LOSTINFINITY_FACTORY_PLATFORM = BLOCK_FACTORY_PLATFORM;"
        ));
    }

    #[test]
    fn generic_mob_item_interactions_emit_entity_use_success_events() {
        use crate::conversion::entities::legacy_interactions::{
            LegacyBlockInteractionReward, LegacyMobInteractionReport,
            LegacySpecificMobInteraction,
        };
        let interactions = LegacyMobInteractionReport {
            mob_item_interactions: vec![LegacySpecificMobInteraction {
                entity_class: "EntityCow".into(),
                required_item: "raw_crystal".into(),
                output_items: vec![LegacyBlockInteractionReward {
                    item: "charged_crystal".into(),
                    count: 2,
                }],
                consumes_item: true,
                consume_count: 1,
                rewards_to_inventory: true,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[], None
        );
        assert!(java.contains("onSpecificMobItemUse"));
        assert!(java.contains("target.getType() == EntityType.COW"));
        assert!(java.contains("player.getAbilities().instabuild"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_CHARGED_CRYSTAL.get(), 2)"));
        assert!(java.contains("event.setCancellationResult(InteractionResult.SUCCESS)"));
        assert!(java.contains("event.setCanceled(true)"));
    }

    #[test]
    fn relocator_captures_and_deploys_stack_stored_deviants_with_player_hit_mutation() {
        use crate::conversion::entities::legacy_interactions::LegacyDeviantRelocatorItem;
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let interactions = LegacyMobInteractionReport {
            deviant_relocator_items: vec![LegacyDeviantRelocatorItem {
                registry_name: "deviant_relocator".into(),
                item_class: "ItemDeviantRelocator".into(),
                source_path: "ItemDeviantRelocator.java".into(),
            }],
            deviant_entity_classes: vec!["EntityDeviantCow".into()],
            prime_entity_classes: vec!["EntityAzross".into()],
            ..Default::default()
        };
        let entities = vec![
            EntityMetadata {
                class_name: "EntityDeviantCow".into(),
                display_name: "Deviant Cow".into(),
                registry_name: "deviant_cow".into(),
                superclass: "EntityDeviantMob".into(),
                width: 0.9, height: 1.4, health: 30.0,
                movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
                follow_range: 16.0, xp: 5, fire_immune: false,
                water_mob: false, flying_mob: false, ai_classes: Vec::new(),
                warnings: Vec::new(), behavior: EntityBehavior::default(),
            },
            EntityMetadata {
                class_name: "EntityAzross".into(),
                display_name: "Azross".into(),
                registry_name: "azross".into(),
                superclass: "EntityDeviantPrime".into(),
                width: 1.0, height: 2.0, health: 1000.0,
                movement_speed: 0.3, attack_damage: 10.0, armor: 0.0,
                follow_range: 32.0, xp: 50, fire_immune: false,
                water_mob: false, flying_mob: false, ai_classes: Vec::new(),
                warnings: Vec::new(), behavior: EntityBehavior::default(),
            },
        ];
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &entities, None
        );
        assert!(java.contains("onDeviantRelocatorUse"));
        assert!(java.contains("onDeviantRelocatorEntityUse"));
        assert!(java.contains("modport_relocator_deviants"));
        assert!(java.contains("BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null)"));
        assert!(java.contains("if (supermutate) setLegacyMutation(living, getLegacyMutationMaximum(living));"));
        assert!(java.contains(r#"entity.getPersistentData().putInt("modport_legacy_mutation", value)"#));
        assert!(java.contains("target instanceof ServerPlayer"));
        assert!(java.contains("new net.minecraft.nbt.ListTag()"));
    }

    #[test]
    fn max_mutation_analyzers_use_species_specific_mutation_caps() {
        use crate::conversion::entities::legacy_interactions::{
            LegacyMobAnalyzerAction, LegacyMobInteractionReport,
        };
        use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata};

        let interactions = LegacyMobInteractionReport {
            deviant_entity_classes: vec!["EntityDeviantBear".into()],
            analyzers: vec![LegacyMobAnalyzerAction {
                registry_name: "test_analyzer".into(),
                item_class: "ItemTestAnalyzer".into(),
                source_path: "ItemTestAnalyzer.java".into(),
                charged_item: "charged_analyzer".into(),
                required_entity_classes: vec!["EntityDeviantBear".into()],
                scan_radius: 12.0,
                requires_max_mutation: true,
                consumes_required_entities: false,
                replace_each_required_entity_with: None,
                spawn_entity: None,
                spawn_y_offset: 0.0,
            }],
            ..Default::default()
        };
        let entity = EntityMetadata {
            class_name: "EntityDeviantBear".into(),
            display_name: "Deviant Bear".into(),
            registry_name: "deviant_bear".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.6, health: 1200.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 16.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let mutation_plan = crate::conversion::entities::multilife::NativeMultiLifePlan {
            entities: vec![crate::conversion::entities::multilife::NativeMultiLifeEntityPlan {
                registry_name: "deviant_bear".into(),
                source_class: "EntityMultipleLives".into(),
                max_lives: 10,
                max_lives_expression: "10".into(),
                final_death_spawn: None,
                final_death_item_drops: Vec::new(),
                mutation_progression: Some(crate::conversion::entities::multilife::NativeMutationProgression {
                    entity_class: "EntityDeviantBear".into(),
                    maximum_stage: 5,
                    increment: 1,
                }),
                minion_protection: None,
            }],
            detected_base_classes: vec!["EntityMultipleLives".into()],
            ozor_boss: None,
            droid_boss: None,
            vycellia_boss: None,
            cthulhu_boss: None,
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[entity], Some(&mutation_plan)
        );
        assert!(java.contains("entity instanceof ConvertedEntityDeviantBear) return 5;"));
        assert!(java.contains("candidate.getPersistentData().getInt(\"modport_legacy_mutation\") < getLegacyMutationMaximum(candidate)"));
    }

    #[test]
    fn attack_event_uses_main_hand_without_nonexistent_event_hand() {
        let interactions = LegacyMobInteractionReport {
            deviator_items: vec![LegacyDeviatorItemAction {
                registry_name: "deviator_rod".into(),
                item_class: "ItemDeviatorRod".into(),
                source_path: "ItemDeviatorRod.java".into(),
                deviates: false,
                supermutates: false,
                supported_deviants: Vec::new(),
                prime_deviants: Vec::new(),
                transforms: Vec::new(),
            }],
            ..Default::default()
        };
        let java = generate_legacy_mob_interaction_methods_java("com.example", &interactions, &[], None);
        assert!(java.contains("ItemStack held = player.getMainHandItem();"));
        assert!(!java.contains("event.getHand()"));
    }
}



#[cfg(test)]
mod native_projectile_visual_tests {
    use super::*;

    fn fixture_projectile(class_name: &str, is_arrow: bool) -> ProjectileRecord {
        ProjectileRecord {
            id: "visual_test_projectile".to_owned(),
            class_name: class_name.to_owned(),
            source_path: format!("{class_name}.java"),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow,
            is_fireball: false,
            impact: None,
        }
    }

    #[test]
    fn collect_native_projectiles_accepts_registered_legacy_fireball_subclasses() {
        let source = ProjectileSource {
            class_name: "EntityDeviantFireball".into(),
            superclass: "EntityFireball".into(),
            registry_name: "deviant_fireball".into(),
            source_path: "projectile/entity/EntityDeviantFireball.java".into(),
            source_text: String::new(),
        };
        let projectiles = collect_native_projectiles(
            &[source],
            &[],
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
        );
        assert_eq!(projectiles.len(), 1);
        assert!(projectiles[0].is_fireball);
        assert!(!projectiles[0].is_arrow);
    }

    #[test]
    fn arrow_projectiles_use_abstract_arrow_and_vanilla_arrow_renderer() {
        let projectile = fixture_projectile("EntityCustomArrow", true);
        let entity = generate_projectile_java("com.example", &projectile);
        assert!(entity.contains("extends AbstractArrow"));
        assert!(entity.contains("new ItemStack(Items.ARROW), null"));
        assert!(!entity.contains("getDefaultItem()"));

        let renderers = generate_entity_renderers_java(
            "com.example",
            "example",
            Path::new("."),
            &[],
            &[projectile],
            &[],
            &[],
            &[],
            &[],
        );
        assert!(renderers.contains("new ArrowRenderer<ConvertedProjectileEntityCustomArrow>"));
        assert!(renderers.contains("textures/entity/projectiles/arrow.png"));
        assert!(!renderers.contains("ThrownItemRenderer<ConvertedProjectileEntityCustomArrow>"));
    }

    #[test]
    fn generic_unlinked_throwables_do_not_silently_look_like_snowballs() {
        let projectile = fixture_projectile("EntityMysteryProjectile", false);
        let entity = generate_projectile_java("com.example", &projectile);
        assert!(entity.contains("return Items.ENDER_PEARL;"));
        assert!(!entity.contains("return Items.SNOWBALL;"));
        assert!(!entity.contains("ModItems."));
        assert!(!entity.contains("return ModItems.INK_GUN.get();"));
    }

    #[test]
    fn renderer_backed_custom_projectiles_use_their_mesh_and_texture() {
        let projectile = fixture_projectile("EntityCustomBolt", false);
        let model = NativeProjectileModelSource {
            registry_name: projectile.id.clone(),
            generated_class: "ConvertedProjectileEntityCustomBoltModel".to_owned(),
            texture_path: "textures/entity/projectiles/custom_bolt.png".to_owned(),
            renderer_rotations: Vec::new(),
            model_java: String::new(),
            animation_java: None,
        };
        let renderers = generate_entity_renderers_java(
            "com.example",
            "example",
            Path::new("."),
            &[],
            &[projectile],
            &[],
            &[model],
            &[],
            &[],
        );
        assert!(renderers.contains("ConvertedProjectileEntityCustomBoltModel.LAYER_LOCATION"));
        assert!(renderers.contains("this.model.renderToBuffer"));
        assert!(renderers.contains("custom_bolt.png"));
        assert!(renderers.contains("Axis.YP.rotationDegrees(90.0F)"),
            "model-backed projectiles need the shared 90-degree forward-axis correction");
        assert!(!renderers.contains("ThrownItemRenderer<ConvertedProjectileEntityCustomBolt>"));
    }

    #[test]
    fn projectile_sprite_fallback_builds_crossed_three_dimensional_planes() {
        let model = native_projectile_sprite_model("ProjectileSprite", 32, 16);
        assert_eq!(model.parts.len(), 2);
        assert_eq!(model.texture_width, 32);
        assert_eq!(model.texture_height, 16);
        assert!(model.cube_count() >= 2);
    }
}


#[cfg(test)]
mod legacy_item_override_predicate_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn remaps_custom_legacy_predicates_without_replacing_variant_models() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let model_path = namespace.join("models/item/selection_blade.json");
        fs::create_dir_all(model_path.parent().unwrap()).unwrap();
        fs::create_dir_all(namespace.join("textures")).unwrap();
        let original = json!({
            "parent": "minecraft:item/handheld",
            "display": { "thirdperson": { "rotation": [0, 90, 0] } },
            "overrides": [
                {
                    "predicate": { "lostinfinity:mode": 1 },
                    "model": "lostinfinity:item/bladesofduality_flipped"
                },
                {
                    "predicate": { "lostinfinity:characters": 0.33 },
                    "model": "lostinfinity:item/sword_of_selection_io"
                },
                {
                    "predicate": { "lostinfinity:characters": 0.66 },
                    "model": "lostinfinity:item/sword_of_selection_pz"
                },
                {
                    "predicate": { "lostinfinity:characters": 0.83 },
                    "model": "lostinfinity:item/sword_of_selection_09"
                },
                {
                    "predicate": { "lostinfinity:characters": 0.99 },
                    "model": "lostinfinity:item/sword_of_selection_alpha"
                },
                {
                    "predicate": { "lostinfinity:characters": 1.16 },
                    "model": "lostinfinity:item/sword_of_selection_final"
                },
                {
                    "predicate": { "minecraft:pull": 1.0 },
                    "model": "minecraft:item/bow_pulling_0"
                }
            ]
        });
        fs::write(&model_path, serde_json::to_vec_pretty(&original).unwrap()).unwrap();
        let textures = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();

        write_one_mode_item_model(
            &resources, &namespace, &textures, "demo", "selection_blade",
            "ItemSwordOfSelection", "", "", "minecraft:item/handheld", 1, &mut written
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&model_path).unwrap()).unwrap();
        let overrides = generated["overrides"].as_array().unwrap();
        assert_eq!(overrides[0]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(overrides[1]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(overrides[2]["predicate"]["custom_model_data"], json!(2));
        assert_eq!(overrides[3]["predicate"]["custom_model_data"], json!(3));
        assert_eq!(overrides[4]["predicate"]["custom_model_data"], json!(4));
        assert_eq!(overrides[5]["predicate"]["custom_model_data"], json!(5));
        assert_eq!(overrides[0]["model"], "lostinfinity:item/bladesofduality_flipped");
        assert_eq!(overrides[1]["model"], "lostinfinity:item/sword_of_selection_io");
        assert_eq!(overrides[2]["model"], "lostinfinity:item/sword_of_selection_pz");
        assert_eq!(overrides[3]["model"], "lostinfinity:item/sword_of_selection_09");
        assert_eq!(overrides[4]["model"], "lostinfinity:item/sword_of_selection_alpha");
        assert_eq!(overrides[5]["model"], "lostinfinity:item/sword_of_selection_final");
        assert_eq!(overrides[6]["predicate"]["minecraft:pull"], json!(1.0));
        assert_eq!(generated["display"]["thirdperson"]["rotation"], json!([0, 90, 0]));
        assert!(written.iter().any(|path| path.ends_with("selection_blade.json")));
        assert_eq!(written.iter().filter(|path| path.contains("_mode_")).count(), 0);
    }
    #[test]
    fn mode_override_models_skip_missing_first_variants_and_invalid_root_textures() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let models = namespace.join("models/item");
        fs::create_dir_all(&models).unwrap();
        let root_model = models.join("dawn_of_eternity.json");
        let second_variant = models.join("dawn_of_eternity_mode_1.json");
        fs::write(
            &second_variant,
            serde_json::to_vec_pretty(&json!({
                "parent": "minecraft:item/generated",
                "textures": { "layer0": "minecraft:item/iron_sword" }
            })).unwrap(),
        ).unwrap();
        fs::write(
            &root_model,
            serde_json::to_vec_pretty(&json!({
                "textures": { "layer0": "demo:items/missing_dawn_sprite" },
                "overrides": [
                    {
                        "predicate": { "demo:mode": 0.0 },
                        "model": "demo:item/missing_mode_zero"
                    },
                    {
                        "predicate": { "demo:mode": 1.0 },
                        "model": "demo:item/dawn_of_eternity_mode_1"
                    }
                ]
            })).unwrap(),
        ).unwrap();

        let textures = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources,
            &namespace,
            &textures,
            "demo",
            "dawn_of_eternity",
            "ItemDawnOfEternity",
            "ItemDawnOfEternity.java",
            "",
            "minecraft:item/generated",
            2,
            &mut written,
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&root_model).unwrap()).unwrap();
        assert_eq!(generated["parent"], "demo:item/dawn_of_eternity_mode_1");
        assert!(generated.get("textures").and_then(|value| value.get("layer0")).is_none());
        assert_eq!(generated["overrides"][0]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(generated["overrides"][1]["predicate"]["custom_model_data"], json!(2));
    }

    #[test]
    fn mode_override_models_remain_visible_without_inventory_custom_model_data() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let models = namespace.join("models/item");
        fs::create_dir_all(&models).unwrap();
        let root_model = models.join("dawn_of_eternity.json");
        let first_variant = models.join("dawn_of_eternity_mode_0.json");
        fs::write(&first_variant, serde_json::to_vec_pretty(&json!({
            "parent": "minecraft:item/generated",
            "textures": { "layer0": "demo:items/dawn_of_eternity_mode_0" }
        })).unwrap()).unwrap();
        fs::write(&root_model, serde_json::to_vec_pretty(&json!({
            "overrides": [
                {
                    "predicate": { "demo:mode": 0.0 },
                    "model": "demo:item/dawn_of_eternity_mode_0"
                },
                {
                    "predicate": { "demo:mode": 1.0 },
                    "model": "demo:item/dawn_of_eternity_mode_1"
                }
            ]
        })).unwrap()).unwrap();

        let textures = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources, &namespace, &textures, "demo", "dawn_of_eternity",
            "ItemDawnOfEternity", "ItemDawnOfEternity.java", "", "minecraft:item/generated", 2, &mut written
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&root_model).unwrap()).unwrap();
        assert_eq!(generated["parent"], "demo:item/dawn_of_eternity_mode_0");
        assert_eq!(generated["overrides"][0]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(generated["overrides"][1]["predicate"]["custom_model_data"], json!(2));
        assert!(written.iter().any(|path| path.ends_with("dawn_of_eternity.json")));
    }

    #[test]
    fn model_switch_items_keep_the_default_sprite_before_the_empty_variant() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let models = namespace.join("models/item");
        let textures = namespace.join("textures/items");
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&textures).unwrap();
        fs::write(textures.join("avenger.png"), b"sprite").unwrap();
        fs::write(
            models.join("avenger_empty.json"),
            serde_json::to_vec_pretty(&json!({
                "parent": "minecraft:item/generated",
                "textures": { "layer0": "demo:items/avenger_empty" }
            })).unwrap(),
        ).unwrap();
        let model_path = models.join("avenger.json");
        fs::write(
            &model_path,
            serde_json::to_vec_pretty(&json!({
                "parent": "minecraft:item/generated",
                "overrides": [{
                    "predicate": { "demo:empty": 0.5 },
                    "model": "demo:item/avenger_empty"
                }]
            })).unwrap(),
        ).unwrap();

        let texture_index = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources,
            &namespace,
            &texture_index,
            "demo",
            "avenger",
            "ItemAvenger",
            "ItemAvenger.java",
            "",
            "minecraft:item/handheld",
            1,
            &mut written,
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&model_path).unwrap()).unwrap();
        assert_eq!(generated["parent"], "minecraft:item/generated");
        assert_eq!(generated["textures"]["layer0"], "demo:items/avenger");
        assert_eq!(generated["overrides"][0]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(generated["overrides"][0]["model"], "demo:item/avenger_empty");
    }

    #[test]
    fn model_switch_items_recover_default_sprite_after_predicate_normalization() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let models = namespace.join("models/item");
        let textures = namespace.join("textures/items");
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&textures).unwrap();
        fs::write(textures.join("ionic_chakram.png"), b"sprite").unwrap();

        let model_path = models.join("ionic_chakram.json");
        fs::write(
            &model_path,
            serde_json::to_vec_pretty(&json!({
                "parent": "minecraft:item/generated",
                "overrides": [{
                    "predicate": { "custom_model_data": 1 },
                    "model": "demo:item/ionic_chakram_empty"
                }]
            })).unwrap(),
        ).unwrap();

        let texture_index = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources,
            &namespace,
            &texture_index,
            "demo",
            "ionic_chakram",
            "ItemIonicChakram",
            "ItemIonicChakram.java",
            "",
            "minecraft:item/generated",
            1,
            &mut written,
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&model_path).unwrap()).unwrap();
        assert_eq!(generated["parent"], "minecraft:item/generated");
        assert_eq!(generated["textures"]["layer0"], "demo:items/ionic_chakram");
        assert_eq!(generated["overrides"][0]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(generated["overrides"][0]["model"], "demo:item/ionic_chakram_empty");
    }

    #[test]
    fn normalized_model_state_keeps_an_available_override_as_last_resort() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let models = namespace.join("models/item");
        fs::create_dir_all(&models).unwrap();
        fs::write(
            models.join("avenger_empty.json"),
            serde_json::to_vec_pretty(&json!({
                "parent": "minecraft:item/generated",
                "textures": { "layer0": "minecraft:item/iron_sword" }
            })).unwrap(),
        ).unwrap();
        let model_path = models.join("avenger.json");
        fs::write(
            &model_path,
            serde_json::to_vec_pretty(&json!({
                "parent": "minecraft:item/generated",
                "overrides": [{
                    "predicate": { "custom_model_data": 1 },
                    "model": "demo:item/avenger_empty"
                }]
            })).unwrap(),
        ).unwrap();

        let texture_index = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources,
            &namespace,
            &texture_index,
            "demo",
            "avenger",
            "ItemAvenger",
            "ItemAvenger.java",
            "",
            "minecraft:item/handheld",
            1,
            &mut written,
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&model_path).unwrap()).unwrap();
        assert_eq!(generated["parent"], "demo:item/avenger_empty");
        assert!(generated.get("textures").and_then(|value| value.get("layer0")).is_none());
        assert_eq!(generated["overrides"][0]["predicate"]["custom_model_data"], json!(1));
    }

    #[test]
    fn recovers_full_health_true_damage_for_razor_of_infinity() {
        let source = r#"
            class EntityRecursor {
                private boolean rebound = false;
                private double speed = 0.1;
                protected void func_70184_a(RayTraceResult result) {
                    if (result.field_72308_g != null && this.func_85052_h() != null) {
                        EntityLivingBase thrower = this.func_85052_h();
                        if (!result.field_72308_g.equals(thrower)
                            && result.field_72308_g instanceof EntityLivingBase) {
                            IMaxAttack.dealTrueDamage(this,
                                (EntityLivingBase)result.field_72308_g,
                                ((EntityLivingBase)result.field_72308_g).func_110138_aP(),
                                Arrays.asList("Darkborn"));
                        }
                        this.rebound = true;
                    }
                }
                public void tick() {
                    if (this.rebound) {
                        EntityLivingBase thrower = this.func_85052_h();
                        if (thrower != null) {
                            Vec3d dir = thrower.getPositionVector().subtract(this.getPositionVector());
                            if (dir.length() < 3.5D) {
                                player.inventory.addItemStackToInventory(new ItemStack(ItemInit.razorOfInfinity));
                                stack.getTagCompound().setInteger("empty_data", 0);
                            }
                            if (this.speed < 1.5D) this.speed += 0.1D;
                        }
                    } else if (this.ticksExisted > 40) {
                        this.rebound = true;
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(source).expect("full-health throw impact");
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(1.0));
        let returning = profile.return_behavior.expect("return profile");
        assert_eq!(returning.item_lock_tag, "empty_data");
        assert_eq!(returning.return_distance, 3.5);
        assert_eq!(returning.initial_speed, 0.1);
        assert_eq!(returning.maximum_speed, 1.5);
        assert_eq!(returning.speed_increment, 0.1);
        assert_eq!(returning.flight_timeout_ticks, Some(40));
    }

    #[test]
    fn recovers_fury_of_feared_area_damage_bonus_per_target() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                List<EntityLivingBase> caughtCreatures = this.world.func_72872_a(
                    EntityLivingBase.class, this.getBoundingBox().func_72314_b(4.0F, 4.0F, 4.0F));
                List<EntityLivingBase> damageableCreatures = new ArrayList();
                for (EntityLivingBase creature : caughtCreatures) {
                    if (!(creature instanceof EntityParticleTrojan)
                        && !creature.equals(this.func_85052_h())) damageableCreatures.add(creature);
                }
                for (EntityLivingBase target : damageableCreatures) {
                    IMaxAttack.dealMaxHealth(this, target, 10,
                        (float)(4 + 3 * (damageableCreatures.size() - 1)));
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.area_radius, Some(4.0));
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].divisor, 10);
        assert_eq!(profile.rules[0].multiplier, 4.0);
        assert_eq!(profile.rules[0].additional_target_multiplier, 3.0);
        assert_eq!(profile.excluded_entity_class.as_deref(), Some("EntityParticleTrojan"));
        let projectile = ProjectileRecord {
            id: "fear_bomb".into(),
            class_name: "EntityFearBomb".into(),
            source_path: "EntityFearBomb.java".into(),
            bound_item: Some("fury_of_feared".into()),
            bound_items: vec!["fury_of_feared".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("additionalTargetMultiplier() * additionalTargets"));
        assert!(java.contains("targets.size() - 1"));
        assert!(java.contains("rule.divisor(), scaledMultiplier"));
    }

    #[test]
    fn recovers_apex_piercing_targets_and_delayed_block_impact() {
        let source = r#"
            private List<EntityLivingBase> hitCreatures = new ArrayList();
            protected void func_70184_a(RayTraceResult result) {
                if (!this.world.isRemote && result.typeOfHit == RayTraceResult.Type.BLOCK) {
                    for (EntityLivingBase hit : this.hitCreatures) {
                        IMaxAttack.dealMaxHealth(this, hit, 10,
                            (float)(6 + 3 * (this.hitCreatures.size() - 1)));
                    }
                    this.setDead();
                }
            }
            public void tick() {
                for (EntityLivingBase near : this.world.func_72872_a(
                    EntityLivingBase.class, this.getBoundingBox().func_186662_g(0.5F))) {
                    if (!this.hitCreatures.contains(near)) this.hitCreatures.add(near);
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert!(profile.block_impact_only);
        assert!(profile.accumulate_pierced_targets);
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].multiplier, 6.0);
        assert_eq!(profile.rules[0].additional_target_multiplier, 3.0);
        let projectile = ProjectileRecord {
            id: "piercing_shot".into(),
            class_name: "EntityPiercingShot".into(),
            source_path: "EntityPiercingShot.java".into(),
            bound_item: Some("the_apex".into()),
            bound_items: vec!["the_apex".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("modportPiercedTargets"));
        assert!(java.contains("net.minecraft.world.phys.BlockHitResult"));
        assert!(java.contains("this.modportPiercedTargets.size() - 1"));
    }

    #[test]
    fn recovers_cluster_knives_randomized_form_and_double_damage_volley() {
        let source = r#"
            public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                for (int i = 0; i < 6; ++i) {
                    EntityGalaxyKnife knife = new EntityGalaxyKnife(world, player);
                    knife.setForm((byte)this.rand.nextInt(4));
                    if (player.isSneaking()) knife.setDouble();
                    knife.func_184538_a(player, 0, 0, 0.0F, 2.5F, 0.0F);
                    world.spawnEntity(knife);
                }
                return super.func_77659_a(world, player, hand);
            }
            protected int getCooldown() { return 500; }
        "#;
        let profile = projectile_launch_profile("cluster_knives", source);
        assert_eq!(profile.shot_count, 6);
        assert_eq!(profile.random_weapon_form_bound, Some(4));
        assert!(profile.upgraded);
        assert_eq!(profile.velocity, 2.5);
        assert_eq!(profile.cooldown_ticks, 10);
        assert_eq!(profile.random_weapon_form_bound, Some(4));
        let impact = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit instanceof EntityLivingBase) {
                    EntityLivingBase target = (EntityLivingBase)result.entityHit;
                    boolean doubleDamage = this.getDouble();
                    int multi = doubleDamage ? 2 : 1;
                    switch (this.getForm()) {
                        case 0:
                            if (attacker.getHealth() >= 0.8F * attacker.getMaxHealth())
                                IMaxAttack.dealMaxHealth(this, target, 5, (float)multi);
                            break;
                        case 1:
                            if (target.getHealth() <= target.getMaxHealth() / 2.0F)
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            break;
                        case 2:
                            if (target.getHealth() >= target.getMaxHealth() / 2.0F)
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            break;
                        case 3:
                            if (attacker.getHealth() <= attacker.getMaxHealth() / 5.0F)
                                IMaxAttack.dealMaxHealth(this, target, 4, (float)multi);
                    }
                }
            }
        "#;
        let impact_profile = projectile_impact_profile(impact).unwrap();
        assert_eq!(impact_profile.rules.len(), 4);
    }


}

#[cfg(test)]
mod projectile_trail_tests {
    use super::*;

    #[test]
    fn discovers_ray_of_selection_laser_fizzle_trail_from_source() {
        let source = r#"
            class EntitySelectionLaser extends EntityBaseThrowable {
                @SideOnly(Side.CLIENT)
                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (this.field_70170_p.field_72995_K) {
                        for (int k = 0; k < 4; ++k) {
                            this.field_70170_p.func_175688_a(ParticleInit.LASER_FIZZLE,
                                this.field_70165_t + (this.field_70146_Z.nextDouble() - 0.5D) * this.field_70130_N,
                                this.field_70163_u + this.field_70146_Z.nextDouble() * this.field_70131_O - 0.25D,
                                this.field_70161_v + (this.field_70146_Z.nextDouble() - 0.5D) * this.field_70130_N,
                                (this.field_70146_Z.nextDouble() - 0.5D) * 2.0D,
                                -this.field_70146_Z.nextDouble(),
                                (this.field_70146_Z.nextDouble() - 0.5D) * 2.0D, new int[0]);
                        }
                    }
                }
            }
        "#;
        assert_eq!(
            source_projectile_trail_profile(source),
            Some(("laser_fizzle".to_owned(), 4))
        );
    }

    #[test]
    fn discovers_ray_of_selection_laser_fizzle_trail_from_compiled_fixture() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/projectile/entity/EntitySelectionLaser.class");
        let bytes = fs::read(fixture).expect("compiled EntitySelectionLaser fixture");
        let class = crate::bytecode::ClassFile::parse(&bytes).expect("parse EntitySelectionLaser");
        assert_eq!(
            compiled_projectile_trail_profile(&class),
            Some(("laser_fizzle".to_owned(), 4))
        );
    }
}


