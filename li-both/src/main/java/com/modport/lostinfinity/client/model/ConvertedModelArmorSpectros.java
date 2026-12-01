package com.modport.lostinfinity.client.model;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import com.mojang.math.Axis;
import net.minecraft.client.animation.KeyframeAnimations;
import net.minecraft.client.model.HierarchicalModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedModelArmorSpectros<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_spectros"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart Rib8_r1;
	private final ModelPart Rib7_r1;
	private final ModelPart Rib6_r1;
	private final ModelPart Rib5_r1;
	private final ModelPart Rib4_r1;
	private final ModelPart Rib3_r1;
	private final ModelPart Rib2_r1;
	private final ModelPart Rib1_r1;
	private final ModelPart WingR;
	private final ModelPart wingr6_r1;
	private final ModelPart wingr4_r1;
	private final ModelPart wingr2_r1;
	private final ModelPart WingL;
	private final ModelPart wingl6_r1;
	private final ModelPart wingl4_r1;
	private final ModelPart wingl2_r1;
	private final ModelPart RPlate;
	private final ModelPart LSpike9_r1;
	private final ModelPart LSpike6_r1;
	private final ModelPart LSpike5_r1;
	private final ModelPart LSpike4_r1;
	private final ModelPart LPlate;
	private final ModelPart LSpike8_r1;
	private final ModelPart LSpike5_r2;
	private final ModelPart LSpike4_r2;
	private final ModelPart LSpike3_r1;

	public ConvertedModelArmorSpectros(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.Rib8_r1 = this.field_78115_e.getChild("Rib8_r1");
		this.Rib7_r1 = this.field_78115_e.getChild("Rib7_r1");
		this.Rib6_r1 = this.field_78115_e.getChild("Rib6_r1");
		this.Rib5_r1 = this.field_78115_e.getChild("Rib5_r1");
		this.Rib4_r1 = this.field_78115_e.getChild("Rib4_r1");
		this.Rib3_r1 = this.field_78115_e.getChild("Rib3_r1");
		this.Rib2_r1 = this.field_78115_e.getChild("Rib2_r1");
		this.Rib1_r1 = this.field_78115_e.getChild("Rib1_r1");
		this.WingR = this.field_78115_e.getChild("WingR");
		this.wingr6_r1 = this.WingR.getChild("wingr6_r1");
		this.wingr4_r1 = this.WingR.getChild("wingr4_r1");
		this.wingr2_r1 = this.WingR.getChild("wingr2_r1");
		this.WingL = this.field_78115_e.getChild("WingL");
		this.wingl6_r1 = this.WingL.getChild("wingl6_r1");
		this.wingl4_r1 = this.WingL.getChild("wingl4_r1");
		this.wingl2_r1 = this.WingL.getChild("wingl2_r1");
		this.RPlate = this.field_178723_h.getChild("RPlate");
		this.LSpike9_r1 = this.RPlate.getChild("LSpike9_r1");
		this.LSpike6_r1 = this.RPlate.getChild("LSpike6_r1");
		this.LSpike5_r1 = this.RPlate.getChild("LSpike5_r1");
		this.LSpike4_r1 = this.RPlate.getChild("LSpike4_r1");
		this.LPlate = this.field_178724_i.getChild("LPlate");
		this.LSpike8_r1 = this.LPlate.getChild("LSpike8_r1");
		this.LSpike5_r2 = this.LPlate.getChild("LSpike5_r2");
		this.LSpike4_r2 = this.LPlate.getChild("LSpike4_r2");
		this.LSpike3_r1 = this.LPlate.getChild("LSpike3_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();
		PartDefinition bridgeHeadAnchor = partdefinition.addOrReplaceChild("head", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeHatAnchor = partdefinition.addOrReplaceChild("hat", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeBodyAnchor = partdefinition.addOrReplaceChild("body", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeRightArmAnchor = partdefinition.addOrReplaceChild("right_arm", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeLeftArmAnchor = partdefinition.addOrReplaceChild("left_arm", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeRightLegAnchor = partdefinition.addOrReplaceChild("right_leg", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeLeftLegAnchor = partdefinition.addOrReplaceChild("left_leg", CubeListBuilder.create(), PartPose.ZERO);

		PartDefinition field_78116_c = bridgeHeadAnchor.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(64, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(97, 11).addBox(-3.0F, -9.0F, -3.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(97, 11).addBox(2.0F, -9.0F, -3.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(120, 1).addBox(2.0F, -7.0F, 4.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.5F)).texOffs(120, 1).addBox(-3.0F, -7.0F, 4.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.5F)).texOffs(97, 0).addBox(-4.0F, -8.0F, -6.0F, 8.0F, 8.0F, 1.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = bridgeBodyAnchor.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(16, 32).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.5F)).texOffs(76, 48).addBox(-1.0F, 1.0F, -1.0F, 2.0F, 10.0F, 4.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = bridgeRightArmAnchor.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(40, 32).addBox(-3.0F, 0.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178724_i = bridgeLeftArmAnchor.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 45).addBox(-1.0F, 0.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178721_j = bridgeRightLegAnchor.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(58, 50).mirror().addBox(-2.0F, 1.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.4F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178722_k = bridgeLeftLegAnchor.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(58, 50).addBox(-2.0F, 1.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.4F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Rib8_r1 = field_78115_e.addOrReplaceChild("Rib8_r1",
				CubeListBuilder.create().texOffs(21, 51).mirror().addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(3.0F, 4.0F, -2.5F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Rib7_r1 = field_78115_e.addOrReplaceChild("Rib7_r1",
				CubeListBuilder.create().texOffs(21, 51).mirror().addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(3.0F, 6.0F, -2.5F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Rib6_r1 = field_78115_e.addOrReplaceChild("Rib6_r1",
				CubeListBuilder.create().texOffs(21, 51).mirror().addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(3.0F, 8.0F, -2.5F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Rib5_r1 = field_78115_e.addOrReplaceChild("Rib5_r1",
				CubeListBuilder.create().texOffs(21, 51).mirror().addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(3.0F, 10.0F, -2.5F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Rib4_r1 = field_78115_e.addOrReplaceChild("Rib4_r1",
				CubeListBuilder.create().texOffs(21, 51).addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-3.0F, 10.0F, -2.5F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Rib3_r1 = field_78115_e.addOrReplaceChild("Rib3_r1",
				CubeListBuilder.create().texOffs(21, 51).addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-3.0F, 8.0F, -2.5F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Rib2_r1 = field_78115_e.addOrReplaceChild("Rib2_r1",
				CubeListBuilder.create().texOffs(21, 51).addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-3.0F, 6.0F, -2.5F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Rib1_r1 = field_78115_e.addOrReplaceChild("Rib1_r1",
				CubeListBuilder.create().texOffs(21, 51).addBox(-2.0F, -1.0F, -0.5F, 4.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-3.0F, 4.0F, -2.5F, 0.0F, 0.0F, 0.2618F));

		PartDefinition WingR = field_78115_e.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(62, 44).addBox(-5.0F, -0.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.5F)).texOffs(62, 44).addBox(-5.0F, 2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.5F)).texOffs(62, 44).addBox(-5.0F, 5.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(-2.0F, 3.5F, 2.5F, 0.0F, 0.3054F, 0.0F));

		PartDefinition wingr6_r1 = WingR.addOrReplaceChild("wingr6_r1",
				CubeListBuilder.create().texOffs(78, 44).addBox(-10.0F, -2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, 0.0F, 0.0F, 0.0F, -0.3491F));

		PartDefinition wingr4_r1 = WingR.addOrReplaceChild("wingr4_r1",
				CubeListBuilder.create().texOffs(78, 44).addBox(-10.0F, -2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 0.0F, 0.0F, 0.0F, -0.3491F));

		PartDefinition wingr2_r1 = WingR.addOrReplaceChild("wingr2_r1",
				CubeListBuilder.create().texOffs(78, 44).addBox(-10.0F, -2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.3491F));

		PartDefinition WingL = field_78115_e.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(62, 44).mirror().addBox(-1.0F, -0.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.5F)).mirror(false).texOffs(62, 44).mirror().addBox(-1.0F, 2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.5F)).mirror(false).texOffs(62, 44).mirror().addBox(-1.0F, 5.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(2.0F, 3.5F, 2.5F, 0.0F, -0.3054F, 0.0F));

		PartDefinition wingl6_r1 = WingL.addOrReplaceChild("wingl6_r1",
				CubeListBuilder.create().texOffs(78, 44).mirror().addBox(4.0F, -2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 6.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition wingl4_r1 = WingL.addOrReplaceChild("wingl4_r1",
				CubeListBuilder.create().texOffs(78, 44).mirror().addBox(4.0F, -2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 3.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition wingl2_r1 = WingL.addOrReplaceChild("wingl2_r1",
				CubeListBuilder.create().texOffs(78, 44).mirror().addBox(4.0F, -2.5F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition RPlate = field_178723_h.addOrReplaceChild("RPlate",
				CubeListBuilder.create().texOffs(18, 57).mirror().addBox(1.7039F, 2.9898F, -0.75F, 5.0F, 2.0F, 5.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offset(-5.7038999F, -4.9898F, -1.75F));

		PartDefinition LSpike9_r1 = RPlate.addOrReplaceChild("LSpike9_r1",
				CubeListBuilder.create().texOffs(45, 58).mirror().addBox(0.5F, 0.0F, 1.75F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(45, 58).mirror().addBox(0.5F, 0.0F, 0.25F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(0.1877F, 6.9253998F, 0.25F, 0.0F, 0.0F, -0.0873F));

		PartDefinition LSpike6_r1 = RPlate.addOrReplaceChild("LSpike6_r1",
				CubeListBuilder.create().texOffs(40, 58).mirror().addBox(-0.5F, 0.2132F, 2.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offsetAndRotation(2.2943001F, 3.2765999F, -1.25F, 0.0F, 0.0F, 0.2618F));

		PartDefinition LSpike5_r1 = RPlate.addOrReplaceChild("LSpike5_r1",
				CubeListBuilder.create().texOffs(34, 56).mirror().addBox(-0.5F, -2.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(34, 56).mirror().addBox(-0.5F, -2.0F, 2.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.75F)).mirror(false), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition LSpike4_r1 = RPlate.addOrReplaceChild("LSpike4_r1",
				CubeListBuilder.create().texOffs(34, 49).mirror().addBox(-0.5F, -3.0F, 1.25F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(34, 49).mirror().addBox(-0.5F, -3.0F, 3.75F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offsetAndRotation(3.2943001F, 3.2765999F, -1.25F, 0.0F, 0.0F, -0.6109F));

		PartDefinition LPlate = field_178724_i.addOrReplaceChild("LPlate",
				CubeListBuilder.create().texOffs(18, 57).addBox(-6.7038999F, 2.9898F, -0.75F, 5.0F, 2.0F, 5.0F, new CubeDeformation(0.25F)), PartPose.offset(5.7038999F, -4.9898F, -1.75F));

		PartDefinition LSpike8_r1 = LPlate.addOrReplaceChild("LSpike8_r1",
				CubeListBuilder.create().texOffs(45, 58).addBox(-1.5F, 0.0F, 1.75F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(45, 58).addBox(-1.5F, 0.0F, 0.25F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-0.1877F, 6.9253998F, 0.25F, 0.0F, 0.0F, 0.0873F));

		PartDefinition LSpike5_r2 = LPlate.addOrReplaceChild("LSpike5_r2",
				CubeListBuilder.create().texOffs(40, 58).addBox(-0.5F, 0.2132F, 2.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.25F)), PartPose.offsetAndRotation(-2.2943001F, 3.2765999F, -1.25F, 0.0F, 0.0F, -0.2618F));

		PartDefinition LSpike4_r2 = LPlate.addOrReplaceChild("LSpike4_r2",
				CubeListBuilder.create().texOffs(34, 56).addBox(-0.5F, -2.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.75F)).texOffs(34, 56).addBox(-0.5F, -2.0F, 2.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.75F)), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition LSpike3_r1 = LPlate.addOrReplaceChild("LSpike3_r1",
				CubeListBuilder.create().texOffs(34, 49).addBox(-0.5F, -3.0F, 1.25F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.25F)).texOffs(34, 49).addBox(-0.5F, -3.0F, 3.75F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.25F)), PartPose.offsetAndRotation(-3.2943001F, 3.2765999F, -1.25F, 0.0F, 0.0F, 0.6109F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.field_78116_c.resetPose();
		this.field_178720_f.resetPose();
		this.field_78115_e.resetPose();
		this.field_178723_h.resetPose();
		this.field_178724_i.resetPose();
		this.field_178721_j.resetPose();
		this.field_178722_k.resetPose();
		this.Rib8_r1.resetPose();
		this.Rib7_r1.resetPose();
		this.Rib6_r1.resetPose();
		this.Rib5_r1.resetPose();
		this.Rib4_r1.resetPose();
		this.Rib3_r1.resetPose();
		this.Rib2_r1.resetPose();
		this.Rib1_r1.resetPose();
		this.WingR.resetPose();
		this.wingr6_r1.resetPose();
		this.wingr4_r1.resetPose();
		this.wingr2_r1.resetPose();
		this.WingL.resetPose();
		this.wingl6_r1.resetPose();
		this.wingl4_r1.resetPose();
		this.wingl2_r1.resetPose();
		this.RPlate.resetPose();
		this.LSpike9_r1.resetPose();
		this.LSpike6_r1.resetPose();
		this.LSpike5_r1.resetPose();
		this.LSpike4_r1.resetPose();
		this.LPlate.resetPose();
		this.LSpike8_r1.resetPose();
		this.LSpike5_r2.resetPose();
		this.LSpike4_r2.resetPose();
		this.LSpike3_r1.resetPose();
		KeyframeAnimations.animate(this, ConvertedModelArmorSpectrosAnimation.ConvertedModelArmorSpectrosIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("right_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("left_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("right_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("left_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.field_78116_c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178720_f.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_78115_e.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178723_h.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178724_i.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178721_j.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178722_k.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
	public void setArmorSlot(EquipmentSlot equipmentSlot) {
         		// HumanoidArmorLayer controls visibility on the seven vanilla anchor parts.
         		// Keep nested custom geometry visible; filtering it again here hides shared-set helmets.
         	}

}
