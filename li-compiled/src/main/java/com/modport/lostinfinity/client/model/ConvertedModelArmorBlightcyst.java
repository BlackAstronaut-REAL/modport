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

public class ConvertedModelArmorBlightcyst<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_blightcyst"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart HeadTentacle8;
	private final ModelPart HeadTentacle1;
	private final ModelPart HeadTentacle2;
	private final ModelPart HeadTentacle3;
	private final ModelPart HeadTentacle4;
	private final ModelPart HeadTentacle5;
	private final ModelPart HeadTentacle6;
	private final ModelPart HeadTentacle10;
	private final ModelPart HeadTentacle11;
	private final ModelPart HeadTentacle7;
	private final ModelPart HeadTentacle9;
	private final ModelPart Horn;
	private final ModelPart HatLayer_r1;
	private final ModelPart HatLayer_r2;
	private final ModelPart CageL;
	private final ModelPart BodyTent3;
	private final ModelPart BodyTent2;
	private final ModelPart BodyTent1;
	private final ModelPart CageR;
	private final ModelPart BodyTent6;
	private final ModelPart BodyTent5;
	private final ModelPart BodyTent4;
	private final ModelPart Tentacle1;
	private final ModelPart Tentacle2;
	private final ModelPart Tentacle3;
	private final ModelPart LeftArmLayer_r1;
	private final ModelPart LeftArmLayer_r2;
	private final ModelPart LeftArmLayer_r3;
	private final ModelPart LeftArmLayer_r4;

	public ConvertedModelArmorBlightcyst(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.HeadTentacle8 = this.field_78116_c.getChild("HeadTentacle8");
		this.HeadTentacle1 = this.field_78116_c.getChild("HeadTentacle1");
		this.HeadTentacle2 = this.field_78116_c.getChild("HeadTentacle2");
		this.HeadTentacle3 = this.field_78116_c.getChild("HeadTentacle3");
		this.HeadTentacle4 = this.field_78116_c.getChild("HeadTentacle4");
		this.HeadTentacle5 = this.field_78116_c.getChild("HeadTentacle5");
		this.HeadTentacle6 = this.field_78116_c.getChild("HeadTentacle6");
		this.HeadTentacle10 = this.field_78116_c.getChild("HeadTentacle10");
		this.HeadTentacle11 = this.field_78116_c.getChild("HeadTentacle11");
		this.HeadTentacle7 = this.field_78116_c.getChild("HeadTentacle7");
		this.HeadTentacle9 = this.field_78116_c.getChild("HeadTentacle9");
		this.Horn = this.field_78116_c.getChild("Horn");
		this.HatLayer_r1 = this.Horn.getChild("HatLayer_r1");
		this.HatLayer_r2 = this.Horn.getChild("HatLayer_r2");
		this.CageL = this.field_78115_e.getChild("CageL");
		this.BodyTent3 = this.CageL.getChild("BodyTent3");
		this.BodyTent2 = this.CageL.getChild("BodyTent2");
		this.BodyTent1 = this.CageL.getChild("BodyTent1");
		this.CageR = this.field_78115_e.getChild("CageR");
		this.BodyTent6 = this.CageR.getChild("BodyTent6");
		this.BodyTent5 = this.CageR.getChild("BodyTent5");
		this.BodyTent4 = this.CageR.getChild("BodyTent4");
		this.Tentacle1 = this.field_78115_e.getChild("Tentacle1");
		this.Tentacle2 = this.field_78115_e.getChild("Tentacle2");
		this.Tentacle3 = this.field_78115_e.getChild("Tentacle3");
		this.LeftArmLayer_r1 = this.field_178724_i.getChild("LeftArmLayer_r1");
		this.LeftArmLayer_r2 = this.field_178724_i.getChild("LeftArmLayer_r2");
		this.LeftArmLayer_r3 = this.field_178724_i.getChild("LeftArmLayer_r3");
		this.LeftArmLayer_r4 = this.field_178724_i.getChild("LeftArmLayer_r4");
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
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(88, 8).addBox(3.0F, -4.0F, -5.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.8F)).texOffs(88, 8).addBox(3.0F, -2.0F, -5.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.8F)).texOffs(88, 8).addBox(3.0F, -7.0F, -5.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.8F)).texOffs(88, 8).addBox(3.0F, -9.0F, -5.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.8F)).texOffs(64, 0).addBox(1.0F, -8.0F, -4.0F, 3.0F, 8.0F, 8.0F, new CubeDeformation(0.6F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = bridgeBodyAnchor.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(16, 32).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(86, 44).addBox(1.0F, -2.0F, 0.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(-0.5F)).texOffs(86, 44).addBox(-5.0F, -2.0F, 0.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = bridgeRightArmAnchor.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(41, 41).mirror().addBox(-5.0F, -2.0F, -2.0F, 6.0F, 3.0F, 4.0F, new CubeDeformation(0.5F)).mirror(false).texOffs(42, 38).addBox(-5.0F, -3.0F, -2.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(42, 38).addBox(-5.0F, -3.0F, 1.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(40, 49).mirror().addBox(-3.0F, 1.0F, -2.0F, 2.0F, 9.0F, 4.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(53, 50).mirror().addBox(-5.0F, 2.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(53, 57).mirror().addBox(-5.0F, 2.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false).texOffs(53, 57).mirror().addBox(-5.0F, 6.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false).texOffs(53, 50).mirror().addBox(-5.0F, 2.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(53, 50).mirror().addBox(-5.0F, 6.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(53, 50).mirror().addBox(-5.0F, 6.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178724_i = bridgeLeftArmAnchor.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(57, 33).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.5F)).texOffs(40, 49).addBox(1.0F, 1.0F, -2.0F, 2.0F, 9.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(53, 50).addBox(-1.0F, 2.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 57).addBox(3.0F, 2.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).texOffs(53, 57).addBox(3.0F, 6.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).texOffs(53, 50).addBox(-1.0F, 2.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 50).addBox(-1.0F, 6.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 50).addBox(-1.0F, 6.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178721_j = bridgeRightLegAnchor.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(53, 50).mirror().addBox(-4.0F, 1.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(53, 57).mirror().addBox(-4.0F, 1.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false).texOffs(53, 50).mirror().addBox(-4.0F, 1.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(53, 50).mirror().addBox(-4.0F, 4.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(53, 57).mirror().addBox(-4.0F, 4.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false).texOffs(53, 50).mirror().addBox(-4.0F, 4.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178722_k = bridgeLeftLegAnchor.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(18, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(53, 50).addBox(-2.0F, 1.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 57).addBox(2.0F, 1.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).texOffs(53, 50).addBox(-2.0F, 1.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 50).addBox(-2.0F, 4.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 57).addBox(2.0F, 4.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).texOffs(53, 50).addBox(-2.0F, 4.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 50).addBox(-2.0F, 7.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)).texOffs(53, 57).addBox(2.0F, 7.0F, -2.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(-0.3F)).texOffs(53, 50).addBox(-2.0F, 7.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition HeadTentacle8 = field_78116_c.addOrReplaceChild("HeadTentacle8",
				CubeListBuilder.create().texOffs(79, 1).addBox(-7.5F, -1.5F, -1.5F, 9.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -0.5F, -4.5F));

		PartDefinition HeadTentacle1 = field_78116_c.addOrReplaceChild("HeadTentacle1",
				CubeListBuilder.create().texOffs(79, 1).addBox(-7.5F, -1.5F, -1.5F, 9.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -7.5F, -4.5F));

		PartDefinition HeadTentacle2 = field_78116_c.addOrReplaceChild("HeadTentacle2",
				CubeListBuilder.create().texOffs(79, 1).addBox(-7.5F, -1.5F, -1.5F, 9.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -5.5F, 4.5F));

		PartDefinition HeadTentacle3 = field_78116_c.addOrReplaceChild("HeadTentacle3",
				CubeListBuilder.create().texOffs(79, 1).addBox(-7.5F, -1.5F, -1.5F, 9.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -0.5F, 4.5F));

		PartDefinition HeadTentacle4 = field_78116_c.addOrReplaceChild("HeadTentacle4",
				CubeListBuilder.create().texOffs(104, 1).addBox(-6.5F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -2.5F, 4.5F));

		PartDefinition HeadTentacle5 = field_78116_c.addOrReplaceChild("HeadTentacle5",
				CubeListBuilder.create().texOffs(104, 1).addBox(-6.5F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -7.5F, 4.5F));

		PartDefinition HeadTentacle6 = field_78116_c.addOrReplaceChild("HeadTentacle6",
				CubeListBuilder.create().texOffs(104, 1).addBox(-6.5F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -2.5F, -4.5F));

		PartDefinition HeadTentacle10 = field_78116_c.addOrReplaceChild("HeadTentacle10",
				CubeListBuilder.create().texOffs(104, 1).addBox(-6.5F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -8.5F, 0.0F));

		PartDefinition HeadTentacle11 = field_78116_c.addOrReplaceChild("HeadTentacle11",
				CubeListBuilder.create().texOffs(104, 1).addBox(-6.5F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -8.5F, 2.5F));

		PartDefinition HeadTentacle7 = field_78116_c.addOrReplaceChild("HeadTentacle7",
				CubeListBuilder.create().texOffs(106, 8).addBox(-5.5F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -5.5F, -4.5F));

		PartDefinition HeadTentacle9 = field_78116_c.addOrReplaceChild("HeadTentacle9",
				CubeListBuilder.create().texOffs(106, 8).addBox(-5.5F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offset(4.5F, -8.5F, -2.5F));

		PartDefinition Horn = field_78116_c.addOrReplaceChild("Horn",
				CubeListBuilder.create(), PartPose.offset(8.0F, -10.0F, -1.0F));

		PartDefinition HatLayer_r1 = Horn.addOrReplaceChild("HatLayer_r1",
				CubeListBuilder.create().texOffs(82, 22).addBox(-7.0F, -3.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.9599F));

		PartDefinition HatLayer_r2 = Horn.addOrReplaceChild("HatLayer_r2",
				CubeListBuilder.create().texOffs(65, 18).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-0.5F)).texOffs(116, 16).addBox(-5.0F, -8.0F, -0.5F, 4.0F, 10.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.4363F));

		PartDefinition CageL = field_78115_e.addOrReplaceChild("CageL",
				CubeListBuilder.create().texOffs(88, 31).addBox(-0.5F, -14.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(88, 31).addBox(-0.5F, -16.2999992F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(88, 31).addBox(-0.5F, -25.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(112, 34).addBox(2.5F, -25.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).texOffs(112, 34).addBox(2.5F, -23.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).texOffs(112, 34).addBox(2.5F, -21.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).texOffs(112, 34).addBox(2.5F, -18.5F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).texOffs(112, 34).addBox(2.5F, -16.2999992F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).texOffs(112, 34).addBox(2.5F, -14.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition BodyTent3 = CageL.addOrReplaceChild("BodyTent3",
				CubeListBuilder.create().texOffs(90, 14).addBox(-4.1999998F, -0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(103, 28).addBox(-4.0F, -1.5F, -1.5F, 5.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)), PartPose.offset(4.5F, -17.0F, -2.5F));

		PartDefinition BodyTent2 = CageL.addOrReplaceChild("BodyTent2",
				CubeListBuilder.create().texOffs(90, 14).addBox(-4.1999998F, -0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(87, 38).addBox(-3.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)), PartPose.offset(4.5F, -19.5F, -2.5F));

		PartDefinition BodyTent1 = CageL.addOrReplaceChild("BodyTent1",
				CubeListBuilder.create().texOffs(90, 14).addBox(-4.1999998F, -0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(103, 28).addBox(-4.0F, -1.5F, -1.5F, 5.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)), PartPose.offset(4.5F, -21.5F, -2.5F));

		PartDefinition CageR = field_78115_e.addOrReplaceChild("CageR",
				CubeListBuilder.create().texOffs(88, 31).mirror().addBox(-5.5F, -14.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(88, 31).mirror().addBox(-5.5F, -16.2999992F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(88, 31).mirror().addBox(-5.5F, -25.0F, -4.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(112, 34).mirror().addBox(-5.5F, -25.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(112, 34).mirror().addBox(-5.5F, -23.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(112, 34).mirror().addBox(-5.5F, -21.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(112, 34).mirror().addBox(-5.5F, -18.5F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(112, 34).mirror().addBox(-5.5F, -16.2999992F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(112, 34).mirror().addBox(-5.5F, -14.0F, -2.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition BodyTent6 = CageR.addOrReplaceChild("BodyTent6",
				CubeListBuilder.create().texOffs(90, 14).mirror().addBox(2.2F, -0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(103, 28).mirror().addBox(-1.0F, -1.5F, -1.5F, 5.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(-4.5F, -17.0F, -2.5F));

		PartDefinition BodyTent5 = CageR.addOrReplaceChild("BodyTent5",
				CubeListBuilder.create().texOffs(90, 14).mirror().addBox(2.2F, -0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(72, 47).mirror().addBox(-1.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(-4.5F, -19.5F, -2.5F));

		PartDefinition BodyTent4 = CageR.addOrReplaceChild("BodyTent4",
				CubeListBuilder.create().texOffs(90, 14).mirror().addBox(2.2F, -0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(103, 28).mirror().addBox(-1.0F, -1.5F, -1.5F, 5.0F, 3.0F, 3.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(-4.5F, -21.5F, -2.5F));

		PartDefinition Tentacle1 = field_78115_e.addOrReplaceChild("Tentacle1",
				CubeListBuilder.create().texOffs(104, 42).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 16.0F, 6.0F, new CubeDeformation(-2.0F)), PartPose.offset(3.0F, 1.0F, 2.0F));

		PartDefinition Tentacle2 = field_78115_e.addOrReplaceChild("Tentacle2",
				CubeListBuilder.create().texOffs(104, 42).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 16.0F, 6.0F, new CubeDeformation(-2.0F)), PartPose.offset(-3.0F, 1.0F, 2.0F));

		PartDefinition Tentacle3 = field_78115_e.addOrReplaceChild("Tentacle3",
				CubeListBuilder.create().texOffs(104, 42).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 16.0F, 6.0F, new CubeDeformation(-2.0F)), PartPose.offset(0.0F, 5.0F, 2.0F));

		PartDefinition LeftArmLayer_r1 = field_178724_i.addOrReplaceChild("LeftArmLayer_r1",
				CubeListBuilder.create().texOffs(75, 33).addBox(0.0F, -4.5F, -3.0F, 3.0F, 7.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(75, 33).addBox(0.0F, -4.5F, -6.0F, 3.0F, 7.0F, 3.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(1.0F, -4.5F, 3.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition LeftArmLayer_r2 = field_178724_i.addOrReplaceChild("LeftArmLayer_r2",
				CubeListBuilder.create().texOffs(62, 41).addBox(1.0F, -6.5F, -3.0F, 3.0F, 4.0F, 3.0F, new CubeDeformation(-0.6F)).texOffs(62, 41).addBox(1.0F, -6.5F, -6.0F, 3.0F, 4.0F, 3.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(1.0F, -4.5F, 3.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition LeftArmLayer_r3 = field_178724_i.addOrReplaceChild("LeftArmLayer_r3",
				CubeListBuilder.create().texOffs(75, 33).addBox(0.0F, -4.5F, -3.0F, 3.0F, 7.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(75, 33).addBox(0.0F, -4.5F, -6.0F, 3.0F, 7.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(66, 57).addBox(-3.0F, 1.5F, -6.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.3F)), PartPose.offsetAndRotation(4.0F, -2.5F, 3.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition LeftArmLayer_r4 = field_178724_i.addOrReplaceChild("LeftArmLayer_r4",
				CubeListBuilder.create().texOffs(62, 41).addBox(1.0F, -6.5F, -3.0F, 3.0F, 4.0F, 3.0F, new CubeDeformation(-0.6F)).texOffs(62, 41).addBox(1.0F, -6.5F, -6.0F, 3.0F, 4.0F, 3.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(4.0F, -2.5F, 3.0F, 0.0F, 0.0F, 0.3491F));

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
		this.HeadTentacle8.resetPose();
		this.HeadTentacle1.resetPose();
		this.HeadTentacle2.resetPose();
		this.HeadTentacle3.resetPose();
		this.HeadTentacle4.resetPose();
		this.HeadTentacle5.resetPose();
		this.HeadTentacle6.resetPose();
		this.HeadTentacle10.resetPose();
		this.HeadTentacle11.resetPose();
		this.HeadTentacle7.resetPose();
		this.HeadTentacle9.resetPose();
		this.Horn.resetPose();
		this.HatLayer_r1.resetPose();
		this.HatLayer_r2.resetPose();
		this.CageL.resetPose();
		this.BodyTent3.resetPose();
		this.BodyTent2.resetPose();
		this.BodyTent1.resetPose();
		this.CageR.resetPose();
		this.BodyTent6.resetPose();
		this.BodyTent5.resetPose();
		this.BodyTent4.resetPose();
		this.Tentacle1.resetPose();
		this.Tentacle2.resetPose();
		this.Tentacle3.resetPose();
		this.LeftArmLayer_r1.resetPose();
		this.LeftArmLayer_r2.resetPose();
		this.LeftArmLayer_r3.resetPose();
		this.LeftArmLayer_r4.resetPose();
		KeyframeAnimations.animate(this, ConvertedModelArmorBlightcystAnimation.ConvertedModelArmorBlightcystIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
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
