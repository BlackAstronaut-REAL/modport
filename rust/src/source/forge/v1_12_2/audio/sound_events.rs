//! Vanilla sound recovery for legacy mobs.
//!
//! 1.12 mods reference `SoundEvents` through SRG fields (`field_187899_gZ`) and
//! 1.7.10 mods pass sound names (`"mob.zombie.say"`). Both are normalised to the
//! 1.12 MCP constant style (`ENTITY_ZOMBIE_AMBIENT`), adjusted for later renames,
//! and resolved at runtime against the sound registry by the generated
//! `LegacySounds` helper (`entity.zombie.ambient` -> `ENTITY_ZOMBIE_AMBIENT`).

/// `searge MCP_NAME` for 1.12.2 `SoundEvents`, from MCP stable_39-1.12 fields.csv.
const SOUND_EVENTS_1_12: &str = "\
field_187511_aA ENTITY_EGG_THROW\n\
field_187512_aB ENTITY_ELDER_GUARDIAN_AMBIENT\n\
field_187513_aC ENTITY_ELDERGUARDIAN_AMBIENTLAND\n\
field_187514_aD ENTITY_ELDER_GUARDIAN_CURSE\n\
field_187515_aE ENTITY_ELDER_GUARDIAN_DEATH\n\
field_187516_aF ENTITY_ELDER_GUARDIAN_DEATH_LAND\n\
field_187517_aG ENTITY_ELDER_GUARDIAN_HURT\n\
field_187518_aH ENTITY_ELDER_GUARDIAN_HURT_LAND\n\
field_187519_aI BLOCK_ENDERCHEST_CLOSE\n\
field_187520_aJ BLOCK_ENDERCHEST_OPEN\n\
field_187521_aK ENTITY_ENDERDRAGON_AMBIENT\n\
field_187522_aL ENTITY_ENDERDRAGON_DEATH\n\
field_187523_aM ENTITY_ENDERDRAGON_FIREBALL_EPLD\n\
field_187524_aN ENTITY_ENDERDRAGON_FLAP\n\
field_187525_aO ENTITY_ENDERDRAGON_GROWL\n\
field_187526_aP ENTITY_ENDERDRAGON_HURT\n\
field_187527_aQ ENTITY_ENDERDRAGON_SHOOT\n\
field_187528_aR ENTITY_ENDEREYE_LAUNCH\n\
field_187529_aS ENTITY_ENDERMEN_AMBIENT\n\
field_187530_aT ENTITY_ENDERMEN_DEATH\n\
field_187531_aU ENTITY_ENDERMEN_HURT\n\
field_187532_aV ENTITY_ENDERMEN_SCREAM\n\
field_187533_aW ENTITY_ENDERMEN_STARE\n\
field_187534_aX ENTITY_ENDERMEN_TELEPORT\n\
field_187535_aY ENTITY_ENDERMITE_AMBIENT\n\
field_187536_aZ ENTITY_ENDERMITE_DEATH\n\
field_187537_bA ENTITY_GENERIC_EAT\n\
field_187538_aa ENTITY_CHICKEN_STEP\n\
field_187539_bB ENTITY_GENERIC_EXPLODE\n\
field_187540_ab BLOCK_CHORUS_FLOWER_DEATH\n\
field_187541_bC ENTITY_GENERIC_EXTINGUISH_FIRE\n\
field_187542_ac BLOCK_CHORUS_FLOWER_GROW\n\
field_187543_bD ENTITY_GENERIC_HURT\n\
field_187544_ad ITEM_CHORUS_FRUIT_TELEPORT\n\
field_187545_bE ENTITY_GENERIC_SMALL_FALL\n\
field_187546_ae BLOCK_CLOTH_BREAK\n\
field_187547_bF ENTITY_GENERIC_SPLASH\n\
field_187548_af BLOCK_CLOTH_FALL\n\
field_187549_bG ENTITY_GENERIC_SWIM\n\
field_187550_ag BLOCK_CLOTH_HIT\n\
field_187551_bH ENTITY_GHAST_AMBIENT\n\
field_187552_ah BLOCK_CLOTH_PLACE\n\
field_187553_bI ENTITY_GHAST_DEATH\n\
field_187554_ai BLOCK_CLOTH_STEP\n\
field_187555_bJ ENTITY_GHAST_HURT\n\
field_187556_aj BLOCK_COMPARATOR_CLICK\n\
field_187557_bK ENTITY_GHAST_SHOOT\n\
field_187558_ak ENTITY_COW_AMBIENT\n\
field_187559_bL ENTITY_GHAST_WARN\n\
field_187560_al ENTITY_COW_DEATH\n\
field_187561_bM BLOCK_GLASS_BREAK\n\
field_187562_am ENTITY_COW_HURT\n\
field_187563_bN BLOCK_GLASS_FALL\n\
field_187564_an ENTITY_COW_MILK\n\
field_187565_bO BLOCK_GLASS_HIT\n\
field_187566_ao ENTITY_COW_STEP\n\
field_187567_bP BLOCK_GLASS_PLACE\n\
field_187568_ap ENTITY_CREEPER_DEATH\n\
field_187569_bQ BLOCK_GLASS_STEP\n\
field_187570_aq ENTITY_CREEPER_HURT\n\
field_187571_bR BLOCK_GRASS_BREAK\n\
field_187572_ar ENTITY_CREEPER_PRIMED\n\
field_187573_bS BLOCK_GRASS_FALL\n\
field_187574_as BLOCK_DISPENSER_DISPENSE\n\
field_187575_bT BLOCK_GRASS_HIT\n\
field_187576_at BLOCK_DISPENSER_FAIL\n\
field_187577_bU BLOCK_GRASS_PLACE\n\
field_187578_au BLOCK_DISPENSER_LAUNCH\n\
field_187579_bV BLOCK_GRASS_STEP\n\
field_187580_av ENTITY_DONKEY_AMBIENT\n\
field_187581_bW BLOCK_GRAVEL_BREAK\n\
field_187582_aw ENTITY_DONKEY_ANGRY\n\
field_187583_bX BLOCK_GRAVEL_FALL\n\
field_187584_ax ENTITY_DONKEY_CHEST\n\
field_187585_bY BLOCK_GRAVEL_HIT\n\
field_187586_ay ENTITY_DONKEY_DEATH\n\
field_187587_bZ BLOCK_GRAVEL_PLACE\n\
field_187588_az ENTITY_DONKEY_HURT\n\
field_187589_cA ENTITY_HOSTILE_SMALL_FALL\n\
field_187590_ba ENTITY_ENDERMITE_HURT\n\
field_187591_cB ENTITY_HOSTILE_SPLASH\n\
field_187592_bb ENTITY_ENDERMITE_STEP\n\
field_187593_cC ENTITY_HOSTILE_SWIM\n\
field_187594_A ENTITY_BLAZE_AMBIENT\n\
field_187595_bc ENTITY_ENDERPEARL_THROW\n\
field_187596_cD ENTITY_IRONGOLEM_ATTACK\n\
field_187597_B ENTITY_BLAZE_BURN\n\
field_187598_bd BLOCK_END_GATEWAY_SPAWN\n\
field_187599_cE ENTITY_IRONGOLEM_DEATH\n\
field_187600_C ENTITY_BLAZE_DEATH\n\
field_187601_be ENTITY_EXPERIENCE_BOTTLE_THROW\n\
field_187602_cF ENTITY_IRONGOLEM_HURT\n\
field_187603_D ENTITY_BLAZE_HURT\n\
field_187604_bf ENTITY_EXPERIENCE_ORB_PICKUP\n\
field_187605_cG ENTITY_IRONGOLEM_STEP\n\
field_187606_E ENTITY_BLAZE_SHOOT\n\
field_187608_cH BLOCK_IRON_DOOR_CLOSE\n\
field_187609_F ENTITY_BOBBER_SPLASH\n\
field_187610_bh BLOCK_FENCE_GATE_CLOSE\n\
field_187611_cI BLOCK_IRON_DOOR_OPEN\n\
field_187612_G ENTITY_BOBBER_THROW\n\
field_187613_bi BLOCK_FENCE_GATE_OPEN\n\
field_187614_cJ BLOCK_IRON_TRAPDOOR_CLOSE\n\
field_187615_H ITEM_BOTTLE_FILL\n\
field_187616_bj ITEM_FIRECHARGE_USE\n\
field_187617_cK BLOCK_IRON_TRAPDOOR_OPEN\n\
field_187618_I ITEM_BOTTLE_FILL_DRAGONBREATH\n\
field_187619_bk ENTITY_FIREWORK_BLAST\n\
field_187620_cL ENTITY_ITEMFRAME_ADD_ITEM\n\
field_187621_J BLOCK_BREWING_STAND_BREW\n\
field_187622_bl ENTITY_FIREWORK_BLAST_FAR\n\
field_187623_cM ENTITY_ITEMFRAME_BREAK\n\
field_187624_K ITEM_BUCKET_EMPTY\n\
field_187625_bm ENTITY_FIREWORK_LARGE_BLAST\n\
field_187626_cN ENTITY_ITEMFRAME_PLACE\n\
field_187627_L ITEM_BUCKET_EMPTY_LAVA\n\
field_187628_bn ENTITY_FIREWORK_LARGE_BLAST_FAR\n\
field_187629_cO ENTITY_ITEMFRAME_REMOVE_ITEM\n\
field_187630_M ITEM_BUCKET_FILL\n\
field_187631_bo ENTITY_FIREWORK_LAUNCH\n\
field_187632_cP ENTITY_ITEMFRAME_ROTATE_ITEM\n\
field_187633_N ITEM_BUCKET_FILL_LAVA\n\
field_187634_bp ENTITY_FIREWORK_SHOOT\n\
field_187635_cQ ENTITY_ITEM_BREAK\n\
field_187636_O ENTITY_CAT_AMBIENT\n\
field_187637_bq ENTITY_FIREWORK_TWINKLE\n\
field_187638_cR ENTITY_ITEM_PICKUP\n\
field_187639_P ENTITY_CAT_DEATH\n\
field_187640_br ENTITY_FIREWORK_TWINKLE_FAR\n\
field_187641_cS BLOCK_LADDER_BREAK\n\
field_187642_Q ENTITY_CAT_HURT\n\
field_187643_bs BLOCK_FIRE_AMBIENT\n\
field_187644_cT BLOCK_LADDER_FALL\n\
field_187645_R ENTITY_CAT_PURR\n\
field_187646_bt BLOCK_FIRE_EXTINGUISH\n\
field_187647_cU BLOCK_LADDER_HIT\n\
field_187648_S ENTITY_CAT_PURREOW\n\
field_187649_bu ITEM_FLINTANDSTEEL_USE\n\
field_187650_cV BLOCK_LADDER_PLACE\n\
field_187651_T BLOCK_CHEST_CLOSE\n\
field_187652_bv BLOCK_FURNACE_FIRE_CRACKLE\n\
field_187653_cW BLOCK_LADDER_STEP\n\
field_187654_U BLOCK_CHEST_LOCKED\n\
field_187655_bw ENTITY_GENERIC_BIG_FALL\n\
field_187656_cX BLOCK_LAVA_AMBIENT\n\
field_187657_V BLOCK_CHEST_OPEN\n\
field_187658_bx ENTITY_GENERIC_BURN\n\
field_187659_cY BLOCK_LAVA_EXTINGUISH\n\
field_187660_W ENTITY_CHICKEN_AMBIENT\n\
field_187661_by ENTITY_GENERIC_DEATH\n\
field_187662_cZ BLOCK_LAVA_POP\n\
field_187663_X ENTITY_CHICKEN_DEATH\n\
field_187664_bz ENTITY_GENERIC_DRINK\n\
field_187665_Y ENTITY_CHICKEN_EGG\n\
field_187666_Z ENTITY_CHICKEN_HURT\n\
field_187667_dA MUSIC_END\n\
field_187668_ca BLOCK_GRAVEL_STEP\n\
field_187669_dB MUSIC_GAME\n\
field_187670_cb ENTITY_GUARDIAN_AMBIENT\n\
field_187671_dC MUSIC_MENU\n\
field_187672_cc ENTITY_GUARDIAN_AMBIENT_LAND\n\
field_187673_dD MUSIC_NETHER\n\
field_187674_a AMBIENT_CAVE\n\
field_187675_cd ENTITY_GUARDIAN_ATTACK\n\
field_187676_dE BLOCK_NOTE_BASEDRUM\n\
field_187677_b BLOCK_ANVIL_BREAK\n\
field_187678_ce ENTITY_GUARDIAN_DEATH\n\
field_187679_dF BLOCK_NOTE_BASS\n\
field_187680_c BLOCK_ANVIL_DESTROY\n\
field_187681_cf ENTITY_GUARDIAN_DEATH_LAND\n\
field_187682_dG BLOCK_NOTE_HARP\n\
field_187683_d BLOCK_ANVIL_FALL\n\
field_187684_cg ENTITY_GUARDIAN_FLOP\n\
field_187685_dH BLOCK_NOTE_HAT\n\
field_187686_e BLOCK_ANVIL_HIT\n\
field_187687_ch ENTITY_GUARDIAN_HURT\n\
field_187688_dI BLOCK_NOTE_SNARE\n\
field_187689_f BLOCK_ANVIL_LAND\n\
field_187690_ci ENTITY_GUARDIAN_HURT_LAND\n\
field_187691_dJ ENTITY_PAINTING_BREAK\n\
field_187692_g BLOCK_ANVIL_PLACE\n\
field_187693_cj ITEM_HOE_TILL\n\
field_187694_dK ENTITY_PAINTING_PLACE\n\
field_187695_h BLOCK_ANVIL_STEP\n\
field_187696_ck ENTITY_HORSE_AMBIENT\n\
field_187697_dL ENTITY_PIG_AMBIENT\n\
field_187698_i BLOCK_ANVIL_USE\n\
field_187699_cl ENTITY_HORSE_ANGRY\n\
field_187700_dM ENTITY_PIG_DEATH\n\
field_187701_j ENTITY_ARMORSTAND_BREAK\n\
field_187702_cm ENTITY_HORSE_ARMOR\n\
field_187703_dN ENTITY_PIG_HURT\n\
field_187704_k ENTITY_ARMORSTAND_FALL\n\
field_187705_cn ENTITY_HORSE_BREATHE\n\
field_187706_dO ENTITY_PIG_SADDLE\n\
field_187707_l ENTITY_ARMORSTAND_HIT\n\
field_187708_co ENTITY_HORSE_DEATH\n\
field_187709_dP ENTITY_PIG_STEP\n\
field_187710_m ENTITY_ARMORSTAND_PLACE\n\
field_187711_cp ENTITY_HORSE_EAT\n\
field_187712_dQ BLOCK_PISTON_CONTRACT\n\
field_187713_n ITEM_ARMOR_EQUIP_CHAIN\n\
field_187714_cq ENTITY_HORSE_GALLOP\n\
field_187715_dR BLOCK_PISTON_EXTEND\n\
field_187716_o ITEM_ARMOR_EQUIP_DIAMOND\n\
field_187717_cr ENTITY_HORSE_HURT\n\
field_187718_dS ENTITY_PLAYER_ATTACK_CRIT\n\
field_187719_p ITEM_ARMOR_EQUIP_GENERIC\n\
field_187720_cs ENTITY_HORSE_JUMP\n\
field_187721_dT ENTITY_PLAYER_ATTACK_KNOCKBACK\n\
field_187722_q ITEM_ARMOR_EQUIP_GOLD\n\
field_187723_ct ENTITY_HORSE_LAND\n\
field_187724_dU ENTITY_PLAYER_ATTACK_NODAMAGE\n\
field_187725_r ITEM_ARMOR_EQUIP_IRON\n\
field_187726_cu ENTITY_HORSE_SADDLE\n\
field_187727_dV ENTITY_PLAYER_ATTACK_STRONG\n\
field_187728_s ITEM_ARMOR_EQUIP_LEATHER\n\
field_187729_cv ENTITY_HORSE_STEP\n\
field_187730_dW ENTITY_PLAYER_ATTACK_SWEEP\n\
field_187731_t ENTITY_ARROW_HIT\n\
field_187732_cw ENTITY_HORSE_STEP_WOOD\n\
field_187733_dX ENTITY_PLAYER_ATTACK_WEAK\n\
field_187734_u ENTITY_ARROW_HIT_PLAYER\n\
field_187735_cx ENTITY_HOSTILE_BIG_FALL\n\
field_187736_dY ENTITY_PLAYER_BIG_FALL\n\
field_187737_v ENTITY_ARROW_SHOOT\n\
field_187738_cy ENTITY_HOSTILE_DEATH\n\
field_187739_dZ ENTITY_PLAYER_BURP\n\
field_187740_w ENTITY_BAT_AMBIENT\n\
field_187741_cz ENTITY_HOSTILE_HURT\n\
field_187742_x ENTITY_BAT_DEATH\n\
field_187743_y ENTITY_BAT_HURT\n\
field_187744_z ENTITY_BAT_TAKEOFF\n\
field_187745_eA BLOCK_REDSTONE_TORCH_BURNOUT\n\
field_187746_da ENTITY_LEASHKNOT_BREAK\n\
field_187747_eB BLOCK_SAND_BREAK\n\
field_187748_db ENTITY_LEASHKNOT_PLACE\n\
field_187749_eC BLOCK_SAND_FALL\n\
field_187750_dc BLOCK_LEVER_CLICK\n\
field_187751_eD BLOCK_SAND_HIT\n\
field_187752_dd ENTITY_LIGHTNING_IMPACT\n\
field_187753_eE BLOCK_SAND_PLACE\n\
field_187754_de ENTITY_LIGHTNING_THUNDER\n\
field_187755_eF BLOCK_SAND_STEP\n\
field_187756_df ENTITY_LINGERINGPOTION_THROW\n\
field_187757_eG ENTITY_SHEEP_AMBIENT\n\
field_187758_dg ENTITY_MAGMACUBE_DEATH\n\
field_187759_eH ENTITY_SHEEP_DEATH\n\
field_187760_dh ENTITY_MAGMACUBE_HURT\n\
field_187761_eI ENTITY_SHEEP_HURT\n\
field_187762_di ENTITY_MAGMACUBE_JUMP\n\
field_187763_eJ ENTITY_SHEEP_SHEAR\n\
field_187764_dj ENTITY_MAGMACUBE_SQUISH\n\
field_187765_eK ENTITY_SHEEP_STEP\n\
field_187766_dk BLOCK_METAL_BREAK\n\
field_187767_eL ITEM_SHIELD_BLOCK\n\
field_187768_dl BLOCK_METAL_FALL\n\
field_187769_eM ITEM_SHIELD_BREAK\n\
field_187770_dm BLOCK_METAL_HIT\n\
field_187771_eN ITEM_SHOVEL_FLATTEN\n\
field_187772_dn BLOCK_METAL_PLACE\n\
field_187773_eO ENTITY_SHULKER_AMBIENT\n\
field_187774_do BLOCK_METAL_PRESSPLATE_CLICK_OFF\n\
field_187775_eP ENTITY_SHULKER_BULLET_HIT\n\
field_187776_dp BLOCK_METAL_PRESSPLATE_CLICK_ON\n\
field_187777_eQ ENTITY_SHULKER_BULLET_HURT\n\
field_187778_dq BLOCK_METAL_STEP\n\
field_187779_eR ENTITY_SHULKER_CLOSE\n\
field_187780_dr ENTITY_MINECART_INSIDE\n\
field_187781_eS ENTITY_SHULKER_DEATH\n\
field_187782_ds ENTITY_MINECART_RIDING\n\
field_187783_eT ENTITY_SHULKER_HURT\n\
field_187784_dt ENTITY_MOOSHROOM_SHEAR\n\
field_187785_eU ENTITY_SHULKER_HURT_CLOSED\n\
field_187786_du ENTITY_MULE_AMBIENT\n\
field_187787_eV ENTITY_SHULKER_OPEN\n\
field_187788_dv ENTITY_MULE_DEATH\n\
field_187789_eW ENTITY_SHULKER_SHOOT\n\
field_187790_dw ENTITY_MULE_HURT\n\
field_187791_eX ENTITY_SHULKER_TELEPORT\n\
field_187792_dx MUSIC_CREATIVE\n\
field_187793_eY ENTITY_SILVERFISH_AMBIENT\n\
field_187794_dy MUSIC_CREDITS\n\
field_187795_eZ ENTITY_SILVERFISH_DEATH\n\
field_187796_dz MUSIC_DRAGON\n\
field_187797_fA ENTITY_SNOWBALL_THROW\n\
field_187798_ea ENTITY_PLAYER_DEATH\n\
field_187799_fB ENTITY_SNOWMAN_AMBIENT\n\
field_187800_eb ENTITY_PLAYER_HURT\n\
field_187801_fC ENTITY_SNOWMAN_DEATH\n\
field_187802_ec ENTITY_PLAYER_LEVELUP\n\
field_187803_fD ENTITY_SNOWMAN_HURT\n\
field_187804_ed ENTITY_PLAYER_SMALL_FALL\n\
field_187805_fE ENTITY_SNOWMAN_SHOOT\n\
field_187806_ee ENTITY_PLAYER_SPLASH\n\
field_187807_fF BLOCK_SNOW_BREAK\n\
field_187808_ef ENTITY_PLAYER_SWIM\n\
field_187809_fG BLOCK_SNOW_FALL\n\
field_187810_eg BLOCK_PORTAL_AMBIENT\n\
field_187811_fH BLOCK_SNOW_HIT\n\
field_187812_eh BLOCK_PORTAL_TRAVEL\n\
field_187813_fI BLOCK_SNOW_PLACE\n\
field_187814_ei BLOCK_PORTAL_TRIGGER\n\
field_187815_fJ BLOCK_SNOW_STEP\n\
field_187816_ej ENTITY_RABBIT_AMBIENT\n\
field_187817_fK ENTITY_SPIDER_AMBIENT\n\
field_187818_ek ENTITY_RABBIT_ATTACK\n\
field_187819_fL ENTITY_SPIDER_DEATH\n\
field_187820_el ENTITY_RABBIT_DEATH\n\
field_187821_fM ENTITY_SPIDER_HURT\n\
field_187822_em ENTITY_RABBIT_HURT\n\
field_187823_fN ENTITY_SPIDER_STEP\n\
field_187824_en ENTITY_RABBIT_JUMP\n\
field_187825_fO ENTITY_SPLASH_POTION_BREAK\n\
field_187826_eo RECORD_11\n\
field_187827_fP ENTITY_SPLASH_POTION_THROW\n\
field_187828_ep RECORD_13\n\
field_187829_fQ ENTITY_SQUID_AMBIENT\n\
field_187830_eq RECORD_BLOCKS\n\
field_187831_fR ENTITY_SQUID_DEATH\n\
field_187832_er RECORD_CAT\n\
field_187833_fS ENTITY_SQUID_HURT\n\
field_187834_es RECORD_CHIRP\n\
field_187835_fT BLOCK_STONE_BREAK\n\
field_187836_et RECORD_FAR\n\
field_187837_fU BLOCK_STONE_BUTTON_CLICK_OFF\n\
field_187838_eu RECORD_MALL\n\
field_187839_fV BLOCK_STONE_BUTTON_CLICK_ON\n\
field_187840_ev RECORD_MELLOHI\n\
field_187841_fW BLOCK_STONE_FALL\n\
field_187842_ew RECORD_STAL\n\
field_187843_fX BLOCK_STONE_HIT\n\
field_187844_ex RECORD_STRAD\n\
field_187845_fY BLOCK_STONE_PLACE\n\
field_187846_ey RECORD_WAIT\n\
field_187847_fZ BLOCK_STONE_PRESSPLATE_CLICK_OFF\n\
field_187848_ez RECORD_WARD\n\
field_187849_gA ENTITY_WITHER_DEATH\n\
field_187850_fa ENTITY_SILVERFISH_HURT\n\
field_187851_gB ENTITY_WITHER_HURT\n\
field_187852_fb ENTITY_SILVERFISH_STEP\n\
field_187853_gC ENTITY_WITHER_SHOOT\n\
field_187854_fc ENTITY_SKELETON_AMBIENT\n\
field_187855_gD ENTITY_WITHER_SPAWN\n\
field_187856_fd ENTITY_SKELETON_DEATH\n\
field_187857_gE ENTITY_WOLF_AMBIENT\n\
field_187858_fe ENTITY_SKELETON_HORSE_AMBIENT\n\
field_187859_gF ENTITY_WOLF_DEATH\n\
field_187860_ff ENTITY_SKELETON_HORSE_DEATH\n\
field_187861_gG ENTITY_WOLF_GROWL\n\
field_187862_fg ENTITY_SKELETON_HORSE_HURT\n\
field_187863_gH ENTITY_WOLF_HURT\n\
field_187864_fh ENTITY_SKELETON_HURT\n\
field_187865_gI ENTITY_WOLF_PANT\n\
field_187866_fi ENTITY_SKELETON_SHOOT\n\
field_187867_gJ ENTITY_WOLF_SHAKE\n\
field_187868_fj ENTITY_SKELETON_STEP\n\
field_187869_gK ENTITY_WOLF_STEP\n\
field_187870_fk ENTITY_SLIME_ATTACK\n\
field_187871_gL ENTITY_WOLF_WHINE\n\
field_187872_fl BLOCK_SLIME_BREAK\n\
field_187873_gM BLOCK_WOODEN_DOOR_CLOSE\n\
field_187874_fm ENTITY_SLIME_DEATH\n\
field_187875_gN BLOCK_WOODEN_DOOR_OPEN\n\
field_187876_fn BLOCK_SLIME_FALL\n\
field_187877_gO BLOCK_WOODEN_TRAPDOOR_CLOSE\n\
field_187878_fo BLOCK_SLIME_HIT\n\
field_187879_gP BLOCK_WOODEN_TRAPDOOR_OPEN\n\
field_187880_fp ENTITY_SLIME_HURT\n\
field_187881_gQ BLOCK_WOOD_BREAK\n\
field_187882_fq ENTITY_SLIME_JUMP\n\
field_187883_gR BLOCK_WOOD_BUTTON_CLICK_OFF\n\
field_187884_fr BLOCK_SLIME_PLACE\n\
field_187885_gS BLOCK_WOOD_BUTTON_CLICK_ON\n\
field_187886_fs ENTITY_SLIME_SQUISH\n\
field_187887_gT BLOCK_WOOD_FALL\n\
field_187888_ft BLOCK_SLIME_STEP\n\
field_187889_gU BLOCK_WOOD_HIT\n\
field_187890_fu ENTITY_SMALL_MAGMACUBE_DEATH\n\
field_187891_gV BLOCK_WOOD_PLACE\n\
field_187892_fv ENTITY_SMALL_MAGMACUBE_HURT\n\
field_187893_gW BLOCK_WOOD_PRESSPLATE_CLICK_OFF\n\
field_187894_fw ENTITY_SMALL_MAGMACUBE_SQUISH\n\
field_187895_gX BLOCK_WOOD_PRESSPLATE_CLICK_ON\n\
field_187896_fx ENTITY_SMALL_SLIME_DEATH\n\
field_187897_gY BLOCK_WOOD_STEP\n\
field_187898_fy ENTITY_SMALL_SLIME_HURT\n\
field_187899_gZ ENTITY_ZOMBIE_AMBIENT\n\
field_187900_fz ENTITY_SMALL_SLIME_SQUISH\n\
field_187901_ga BLOCK_STONE_PRESSPLATE_CLICK_ON\n\
field_187902_gb BLOCK_STONE_STEP\n\
field_187903_gc ENCHANT_THORNS_HIT\n\
field_187904_gd ENTITY_TNT_PRIMED\n\
field_187905_ge BLOCK_TRIPWIRE_ATTACH\n\
field_187906_gf BLOCK_TRIPWIRE_CLICK_OFF\n\
field_187907_gg BLOCK_TRIPWIRE_CLICK_ON\n\
field_187908_gh BLOCK_TRIPWIRE_DETACH\n\
field_187909_gi UI_BUTTON_CLICK\n\
field_187910_gj ENTITY_VILLAGER_AMBIENT\n\
field_187911_gk ENTITY_VILLAGER_DEATH\n\
field_187912_gl ENTITY_VILLAGER_HURT\n\
field_187913_gm ENTITY_VILLAGER_NO\n\
field_187914_gn ENTITY_VILLAGER_TRADING\n\
field_187915_go ENTITY_VILLAGER_YES\n\
field_187916_gp BLOCK_WATERLILY_PLACE\n\
field_187917_gq BLOCK_WATER_AMBIENT\n\
field_187918_gr WEATHER_RAIN\n\
field_187919_gs WEATHER_RAIN_ABOVE\n\
field_187920_gt ENTITY_WITCH_AMBIENT\n\
field_187921_gu ENTITY_WITCH_DEATH\n\
field_187922_gv ENTITY_WITCH_DRINK\n\
field_187923_gw ENTITY_WITCH_HURT\n\
field_187924_gx ENTITY_WITCH_THROW\n\
field_187925_gy ENTITY_WITHER_AMBIENT\n\
field_187926_gz ENTITY_WITHER_BREAK_BLOCK\n\
field_187927_ha ENTITY_ZOMBIE_ATTACK_DOOR_WOOD\n\
field_187928_hb ENTITY_ZOMBIE_ATTACK_IRON_DOOR\n\
field_187929_hc ENTITY_ZOMBIE_BREAK_DOOR_WOOD\n\
field_187930_hd ENTITY_ZOMBIE_DEATH\n\
field_187931_he ENTITY_ZOMBIE_HORSE_AMBIENT\n\
field_187932_hf ENTITY_ZOMBIE_HORSE_DEATH\n\
field_187933_hg ENTITY_ZOMBIE_HORSE_HURT\n\
field_187934_hh ENTITY_ZOMBIE_HURT\n\
field_187935_hi ENTITY_ZOMBIE_PIG_AMBIENT\n\
field_187936_hj ENTITY_ZOMBIE_PIG_ANGRY\n\
field_187937_hk ENTITY_ZOMBIE_PIG_DEATH\n\
field_187938_hl ENTITY_ZOMBIE_PIG_HURT\n\
field_187939_hm ENTITY_ZOMBIE_STEP\n\
field_187940_hn ENTITY_ZOMBIE_VILLAGER_AMBIENT\n\
field_187941_ho ENTITY_ZOMBIE_VILLAGER_CONVERTED\n\
field_187942_hp ENTITY_ZOMBIE_VILLAGER_CURE\n\
field_187943_hq ENTITY_ZOMBIE_VILLAGER_DEATH\n\
field_187944_hr ENTITY_ZOMBIE_VILLAGER_HURT\n\
field_187945_hs ENTITY_ZOMBIE_INFECT\n\
field_187946_ht ENTITY_ZOMBIE_VILLAGER_STEP\n\
field_190021_aL BLOCK_ENCHANTMENT_TABLE_USE\n\
field_190022_cI ENTITY_HUSK_AMBIENT\n\
field_190023_cJ ENTITY_HUSK_DEATH\n\
field_190024_cK ENTITY_HUSK_HURT\n\
field_190025_cL ENTITY_HUSK_STEP\n\
field_190026_er ENTITY_POLAR_BEAR_AMBIENT\n\
field_190027_es ENTITY_POLAR_BEAR_BABY_AMBIENT\n\
field_190028_et ENTITY_POLAR_BEAR_DEATH\n\
field_190029_eu ENTITY_POLAR_BEAR_HURT\n\
field_190030_ev ENTITY_POLAR_BEAR_STEP\n\
field_190031_ew ENTITY_POLAR_BEAR_WARNING\n\
field_190032_gu ENTITY_STRAY_AMBIENT\n\
field_190033_gv ENTITY_STRAY_DEATH\n\
field_190034_gw ENTITY_STRAY_HURT\n\
field_190035_gx ENTITY_STRAY_STEP\n\
field_190036_ha ENTITY_WITHER_SKELETON_AMBIENT\n\
field_190037_hb ENTITY_WITHER_SKELETON_DEATH\n\
field_190038_hc ENTITY_WITHER_SKELETON_HURT\n\
field_190039_hd ENTITY_WITHER_SKELETON_STEP\n\
field_191240_aK ENTITY_ELDER_GUARDIAN_FLOP\n\
field_191241_J ITEM_BOTTLE_EMPTY\n\
field_191242_bl EVOCATION_FANGS_ATTACK\n\
field_191243_bm ENTITY_EVOCATION_ILLAGER_AMBIENT\n\
field_191244_bn EVOCATION_ILLAGER_CAST_SPELL\n\
field_191245_bo EVOCATION_ILLAGER_DEATH\n\
field_191246_bp ENTITY_EVOCATION_ILLAGER_HURT\n\
field_191247_bq EVOCATION_ILLAGER_PREPARE_ATTACK\n\
field_191248_br EVOCATION_ILLAGER_PREPARE_SUMMON\n\
field_191249_bs EVOCATION_ILLAGER_PREPARE_WOLOLO\n\
field_191250_dA ENTITY_LLAMA_ANGRY\n\
field_191251_dB ENTITY_LLAMA_CHEST\n\
field_191252_dC ENTITY_LLAMA_DEATH\n\
field_191253_dD ENTITY_LLAMA_EAT\n\
field_191254_dE ENTITY_LLAMA_HURT\n\
field_191255_dF ENTITY_LLAMA_SPIT\n\
field_191256_dG ENTITY_LLAMA_STEP\n\
field_191257_dH ENTITY_LLAMA_SWAG\n\
field_191258_p ITEM_ARMOR_EQIIP_ELYTRA\n\
field_191259_dX ENTITY_MULE_CHEST\n\
field_191260_dz ENTITY_LLAMA_AMBIENT\n\
field_191261_fA BLOCK_SHULKER_BOX_CLOSE\n\
field_191262_fB BLOCK_SHULKER_BOX_OPEN\n\
field_191263_gW ITEM_TOTEM_USE\n\
field_191264_hc ENTITY_VEX_AMBIENT\n\
field_191265_hd ENTITY_VEX_CHARGE\n\
field_191266_he ENTITY_VEX_DEATH\n\
field_191267_hf ENTITY_VEX_HURT\n\
field_191268_hm VINDICATION_ILLAGER_AMBIENT\n\
field_191269_hn VINDICATION_ILLAGER_DEATH\n\
field_191270_ho ENTITY_VINDICATION_ILLAGER_HURT\n\
field_193132_s ITEM_DURABILITY_CHANGED\n\
field_193575_b BLOCK_COLORS\n\
field_193777_bb ENTITY_ENDEREYE_DEATH\n\
field_193778_H ENTITY_BOAT_PADDLE_LAND\n\
field_193779_I ENTITY_BOAT_PADDLE_WATER\n\
field_193780_J ENTITY_BOBBER_RETRIEVE\n\
field_193781_bp BLOCK_END_PORTAL_FRAME_FILL\n\
field_193782_bq BLOCK_END_PORTAL_SPAWN\n\
field_193783_dc ENTITY_ILLUSION_ILLAGER_AMBIENT\n\
field_193784_dd ENTITY_ILLAGER_CAST_SPELL\n\
field_193785_eE BLOCK_NOTE_XYLOPHONE\n\
field_193786_de ENTITY_ILLAGER_DEATH\n\
field_193787_df ENTITY_ILLUSION_ILLAGER_HURT\n\
field_193788_dg ENTITY_ILLAGER_MIRROR_MOVE\n\
field_193789_dh ENTITY_ILLAGER_PREPARE_BLINDNESS\n\
field_193790_di ENTITY_ILLAGER_PREPARE_MIRROR\n\
field_193805_fG ENTITY_PLAYER_HURT_DROWN\n\
field_193806_fH ENTITY_PLAYER_HURT_ON_FIRE\n\
field_193807_ew BLOCK_NOTE_BELL\n\
field_193808_ex BLOCK_NOTE_CHIME\n\
field_193809_ey BLOCK_NOTE_FLUTE\n\
field_193810_ez BLOCK_NOTE_GUITAR\n\
field_194226_id UI_TOAST_IN\n\
field_194227_ie UI_TOAST_OUT\n\
field_194228_if UI_TOAST_CHALLENGE_COMPLETE";

fn srg_constant(srg: &str) -> Option<&'static str> {
    SOUND_EVENTS_1_12.lines().find_map(|line| {
        let (field, name) = line.split_once(' ')?;
        (field == srg).then_some(name)
    })
}

/// 1.12 constant -> 1.21 constant for sound ids renamed after 1.12.
fn modernize(constant: &str) -> String {
    const RENAMES: &[(&str, &str)] = &[
        ("ENTITY_ENDERMEN_", "ENTITY_ENDERMAN_"), ("ENTITY_ENDERDRAGON_", "ENTITY_ENDER_DRAGON_"),
        ("ENTITY_ZOMBIE_PIG_", "ENTITY_ZOMBIFIED_PIGLIN_"), ("ENTITY_IRONGOLEM_", "ENTITY_IRON_GOLEM_"),
        ("ENTITY_SNOWMAN_", "ENTITY_SNOW_GOLEM_"), ("ENTITY_LIGHTNING_", "ENTITY_LIGHTNING_BOLT_"),
        ("ENTITY_BOBBER_", "ENTITY_FISHING_BOBBER_"), ("ENTITY_ENDEREYE_", "ENTITY_ENDER_EYE_"),
        ("ENTITY_ENDERPEARL_", "ENTITY_ENDER_PEARL_"), ("ENTITY_FIREWORK_", "ENTITY_FIREWORK_ROCKET_"),
        ("ENTITY_ITEMFRAME_", "ENTITY_ITEM_FRAME_"), ("ENTITY_LEASHKNOT_", "ENTITY_LEASH_KNOT_"),
        ("ENTITY_ARMORSTAND_", "ENTITY_ARMOR_STAND_"), ("ENTITY_EVOCATION_ILLAGER_", "ENTITY_EVOKER_"),
        ("EVOCATION_ILLAGER_", "ENTITY_EVOKER_"), ("ENTITY_VINDICATION_ILLAGER_", "ENTITY_VINDICATOR_"),
        ("VINDICATION_ILLAGER_", "ENTITY_VINDICATOR_"), ("ENTITY_ILLUSION_ILLAGER_", "ENTITY_ILLUSIONER_"),
        ("ILLUSION_ILLAGER_", "ENTITY_ILLUSIONER_"), ("ENTITY_EVOCATION_FANGS_", "ENTITY_EVOKER_FANGS_"),
        ("ENTITY_LINGERINGPOTION_", "ENTITY_LINGERING_POTION_"), ("ENTITY_SMALL_SLIME_", "ENTITY_SLIME_"),
        ("ENTITY_MAGMACUBE_", "ENTITY_MAGMA_CUBE_"), ("ENTITY_SMALL_MAGMACUBE_", "ENTITY_MAGMA_CUBE_"),
        ("ENTITY_ENDERMITE_", "ENTITY_ENDERMITE_"), ("ENTITY_EXPERIENCE_BOTTLE_", "ENTITY_EXPERIENCE_BOTTLE_"),
        ("BLOCK_CLOTH_", "BLOCK_WOOL_"), ("BLOCK_SLIME_", "BLOCK_SLIME_BLOCK_"), ("BLOCK_WATERLILY_", "BLOCK_LILY_PAD_"),
        ("BLOCK_NOTE_", "BLOCK_NOTE_BLOCK_"), ("BLOCK_ENDERCHEST_", "BLOCK_ENDER_CHEST_"),
        ("BLOCK_WOOD_BUTTON_", "BLOCK_WOODEN_BUTTON_"), ("BLOCK_STONE_BUTTON_", "BLOCK_STONE_BUTTON_"),
        ("BLOCK_WOOD_PRESSUREPLATE_", "BLOCK_WOODEN_PRESSURE_PLATE_"), ("BLOCK_STONE_PRESSUREPLATE_", "BLOCK_STONE_PRESSURE_PLATE_"),
        ("BLOCK_METAL_PRESSUREPLATE_", "BLOCK_METAL_PRESSURE_PLATE_"), ("BLOCK_END_PORTAL_FRAME_", "BLOCK_END_PORTAL_FRAME_"),
    ];
    let mut out = constant.to_owned();
    if let Some((from, to)) = RENAMES.iter().find(|(from, _)| out.starts_with(from)) {
        out = format!("{to}{}", &out[from.len()..]);
    }
    // ENTITY_*_SMALL_HURT and friends moved to ENTITY_SLIME_HURT_SMALL in 1.13.
    if out.starts_with("ENTITY_SLIME_") && constant.starts_with("ENTITY_SMALL_SLIME_") { out.push_str("_SMALL"); }
    out
}

/// 1.7.10 sound name (`mob.zombie.say`, `random.bow`) -> 1.12-style constant.
fn legacy_name_constant(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split('.').collect();
    match parts.as_slice() {
        ["random", what] => Some(match *what {
            "bow" => "ENTITY_ARROW_SHOOT", "bowhit" => "ENTITY_ARROW_HIT", "burp" => "ENTITY_PLAYER_BURP",
            "explode" => "ENTITY_GENERIC_EXPLODE", "fuse" => "ENTITY_TNT_PRIMED", "pop" => "ENTITY_ITEM_PICKUP",
            "splash" => "ENTITY_GENERIC_SPLASH", "hurt" => "ENTITY_PLAYER_HURT", "eat" => "ENTITY_GENERIC_EAT",
            "drink" => "ENTITY_GENERIC_DRINK", "click" => "UI_BUTTON_CLICK", "door_open" => "BLOCK_WOODEN_DOOR_OPEN",
            "door_close" => "BLOCK_WOODEN_DOOR_CLOSE", "levelup" => "ENTITY_PLAYER_LEVELUP",
            "orb" => "ENTITY_EXPERIENCE_ORB_PICKUP", "break" => "ENTITY_ITEM_BREAK", "chestopen" => "BLOCK_CHEST_OPEN",
            "chestclosed" => "BLOCK_CHEST_CLOSE", "fizz" => "BLOCK_FIRE_EXTINGUISH", "anvil_land" => "BLOCK_ANVIL_LAND",
            "anvil_use" => "BLOCK_ANVIL_USE", "glass" => "BLOCK_GLASS_BREAK", "wood_click" => "BLOCK_WOODEN_BUTTON_CLICK_ON",
            "successful_hit" => "ENTITY_ARROW_HIT_PLAYER", "swim" => "ENTITY_GENERIC_SWIM", "bite" => "ENTITY_SPIDER_AMBIENT",
            _ => return None,
        }.to_owned()),
        ["damage", what] => Some(match *what {
            "fallsmall" => "ENTITY_GENERIC_SMALL_FALL", "fallbig" => "ENTITY_GENERIC_BIG_FALL", "hit" => "ENTITY_PLAYER_HURT",
            _ => return None,
        }.to_owned()),
        ["fireworks", what] => Some(match *what {
            "launch" => "ENTITY_FIREWORK_LAUNCH", "blast" | "blast_far" => "ENTITY_FIREWORK_BLAST",
            "largeBlast" | "largeBlast_far" => "ENTITY_FIREWORK_LARGE_BLAST", "twinkle" | "twinkle_far" => "ENTITY_FIREWORK_TWINKLE",
            _ => return None,
        }.to_owned()),
        ["game", "neutral", what] | ["game", "hostile", what] => Some(match *what {
            "hurt" => "ENTITY_GENERIC_HURT", "die" => "ENTITY_GENERIC_DEATH", _ => return None,
        }.to_owned()),
        ["mob", mob, action] => {
            let entity = match *mob {
                "endermen" => "ENDERMAN", "zombiepig" => "ZOMBIFIED_PIGLIN", "irongolem" => "IRON_GOLEM",
                "enderdragon" => "ENDER_DRAGON", "magmacube" => "MAGMA_CUBE", "cow" => "COW", other => {
                    return Some(format!("ENTITY_{}_{}", other.to_ascii_uppercase(), legacy_action(mob, action)?));
                }
            };
            Some(format!("ENTITY_{entity}_{}", legacy_action(mob, action)?))
        }
        ["mob", mob, _, action] => Some(format!("ENTITY_{}_{}", mob.to_ascii_uppercase(), legacy_action(mob, action)?)),
        _ => None,
    }
}

fn legacy_action(mob: &str, action: &str) -> Option<&'static str> {
    Some(match (mob, action) {
        ("endermen", "portal") => "TELEPORT",
        ("endermen", "scream") => "SCREAM",
        ("endermen", "stare") => "STARE",
        ("ghast", "scream") => "HURT",
        ("zombiepig", "zpig") => "AMBIENT",
        ("zombiepig", "zpighurt") => "HURT",
        ("zombiepig", "zpigdeath") => "DEATH",
        ("zombiepig", "zpigangry") => "ANGRY",
        ("wolf", "bark") | ("wolf", "growl") => "AMBIENT",
        (_, "say" | "idle" | "living" | "moan" | "breathe" | "ambient" | "base" | "neutral") => "AMBIENT",
        (_, "hit" | "hurt") => "HURT",
        (_, "death" | "die") => "DEATH",
        (_, "step") => "STEP",
        (_, "attack") => "ATTACK",
        _ => return None,
    })
}

/// Vanilla sound constant for a recovered legacy sound value, or `None` when it
/// names a mod sound. Accepts `@SoundEvents.field_...`, `SoundEvents.NAME`,
/// 1.7.10 names (optionally `minecraft:`-prefixed) and 1.9+ dotted ids.
pub fn vanilla_sound_constant(raw: &str) -> Option<String> {
    let value = raw.trim().trim_start_matches('@');
    // 1.7.10 mobs wrote the bare name "splash" for the water-splash event.
    let value = if value == "splash" { "random.splash" } else { value };
    if let Some(field) = value.strip_prefix("vanilla:") { return Some(field.to_owned()); }
    if let Some(field) = value.strip_prefix("SoundEvents.") {
        let constant = srg_constant(field).map(str::to_owned)
            .or_else(|| field.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_').then(|| field.to_owned()))?;
        return Some(modernize(&constant));
    }
    let (namespace, name) = value.split_once(':').unwrap_or(("minecraft", value));
    if namespace != "minecraft" { return None; }
    if name.starts_with("mob.") || name.starts_with("random.") || name.starts_with("damage.") || name.starts_with("fireworks.") || name.starts_with("game.") {
        return legacy_name_constant(name).map(|constant| modernize(&constant));
    }
    if raw.contains(':') && name.contains('.') && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_')) {
        return Some(modernize(&name.replace('.', "_").to_ascii_uppercase()));
    }
    None
}

/// Generated runtime resolver: matches a constant against the live sound
/// registry (`entity.zombie.ambient` <-> `ENTITY_ZOMBIE_AMBIENT`); unknown
/// constants stay silent rather than crashing.
pub fn legacy_sounds_java(package: &str) -> String {
    format!(r#"package {package}.registry;

import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.sounds.SoundEvent;

public final class LegacySounds {{
    private static Map<String, SoundEvent> byConstant;

    private LegacySounds() {{}}

    public static SoundEvent vanilla(String constant) {{
        if (byConstant == null) {{
            Map<String, SoundEvent> map = new HashMap<>();
            for (var entry : BuiltInRegistries.SOUND_EVENT.entrySet()) {{
                if (!"minecraft".equals(entry.getKey().location().getNamespace())) continue;
                map.put(entry.getKey().location().getPath().replace('.', '_').toUpperCase(Locale.ROOT), entry.getValue());
            }}
            byConstant = map;
        }}
        return byConstant.get(constant);
    }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_srg_legacy_names_and_renames() {
        assert_eq!(vanilla_sound_constant("@SoundEvents.field_190036_ha").as_deref(), Some("ENTITY_WITHER_SKELETON_AMBIENT"));
        assert_eq!(vanilla_sound_constant("mob.endermen.idle").as_deref(), Some("ENTITY_ENDERMAN_AMBIENT"));
        assert_eq!(vanilla_sound_constant("minecraft:mob.villager.hit").as_deref(), Some("ENTITY_VILLAGER_HURT"));
        assert_eq!(vanilla_sound_constant("random.bow").as_deref(), Some("ENTITY_ARROW_SHOOT"));
        assert_eq!(vanilla_sound_constant("orespawn:alien_living"), None);
        assert_eq!(vanilla_sound_constant("minecraft:entity.zombie.ambient").as_deref(), Some("ENTITY_ZOMBIE_AMBIENT"));
    }
}
