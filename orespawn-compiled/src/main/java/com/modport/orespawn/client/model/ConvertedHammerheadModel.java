package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedHammerheadModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_hammerhead_model"), "main");
	private final ModelPart chest;
	private final ModelPart abdomen;
	private final ModelPart neck;
	private final ModelPart head;
	private final ModelPart snout;
	private final ModelPart neck_armour;
	private final ModelPart horn_base;
	private final ModelPart horn_1;
	private final ModelPart horn_2;
	private final ModelPart horn_R;
	private final ModelPart horn_L;
	private final ModelPart back_armour1;
	private final ModelPart back_armour_2;
	private final ModelPart back_armour_3;
	private final ModelPart back_armour_3R;
	private final ModelPart back_armour_4;
	private final ModelPart back_armour_4R;
	private final ModelPart tail;
	private final ModelPart leg_1R;
	private final ModelPart leg_1;
	private final ModelPart leg_2;
	private final ModelPart leg_2R;
	private final ModelPart leg_3R;
	private final ModelPart leg_3;
	private final ModelPart leg_1Rb;
	private final ModelPart leg_1b;
	private final ModelPart leg_2b;
	private final ModelPart leg_2Rb;
	private final ModelPart leg_3Rb;
	private final ModelPart leg_3b;
	private final ModelPart fan1;
	private final ModelPart Lfan2;
	private final ModelPart Rfan2;
	private final ModelPart Lfan3;
	private final ModelPart Rfan3;
	private final ModelPart Lear;
	private final ModelPart Rear;

	public ConvertedHammerheadModel(ModelPart root) {
		this.root = root;
		this.chest = root.getChild("chest");
		this.abdomen = root.getChild("abdomen");
		this.neck = root.getChild("neck");
		this.head = root.getChild("head");
		this.snout = root.getChild("snout");
		this.neck_armour = root.getChild("neck_armour");
		this.horn_base = root.getChild("horn_base");
		this.horn_1 = root.getChild("horn_1");
		this.horn_2 = root.getChild("horn_2");
		this.horn_R = root.getChild("horn_R");
		this.horn_L = root.getChild("horn_L");
		this.back_armour1 = root.getChild("back_armour1");
		this.back_armour_2 = root.getChild("back_armour_2");
		this.back_armour_3 = root.getChild("back_armour_3");
		this.back_armour_3R = root.getChild("back_armour_3R");
		this.back_armour_4 = root.getChild("back_armour_4");
		this.back_armour_4R = root.getChild("back_armour_4R");
		this.tail = root.getChild("tail");
		this.leg_1R = root.getChild("leg_1R");
		this.leg_1 = root.getChild("leg_1");
		this.leg_2 = root.getChild("leg_2");
		this.leg_2R = root.getChild("leg_2R");
		this.leg_3R = root.getChild("leg_3R");
		this.leg_3 = root.getChild("leg_3");
		this.leg_1Rb = root.getChild("leg_1Rb");
		this.leg_1b = root.getChild("leg_1b");
		this.leg_2b = root.getChild("leg_2b");
		this.leg_2Rb = root.getChild("leg_2Rb");
		this.leg_3Rb = root.getChild("leg_3Rb");
		this.leg_3b = root.getChild("leg_3b");
		this.fan1 = root.getChild("fan1");
		this.Lfan2 = root.getChild("Lfan2");
		this.Rfan2 = root.getChild("Rfan2");
		this.Lfan3 = root.getChild("Lfan3");
		this.Rfan3 = root.getChild("Rfan3");
		this.Lear = root.getChild("Lear");
		this.Rear = root.getChild("Rear");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition chest = partdefinition.addOrReplaceChild("chest",
				CubeListBuilder.create().texOffs(0, 0).addBox(-9.0F, -1.0F, 0.0F, 19.0F, 16.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.0349066F, 0.0F, 0.0F));

		PartDefinition abdomen = partdefinition.addOrReplaceChild("abdomen",
				CubeListBuilder.create().texOffs(0, 34).addBox(-7.5F, 0.0F, 0.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, 4.0F, -0.0349066F, 0.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(146, 59).addBox(-6.5F, -0.5F, -12.0F, 14.0F, 13.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.1570796F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(101, 59).addBox(-6.0F, -0.5F, -21.0F, 13.0F, 11.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.2094395F, 0.0F, 0.0F));

		PartDefinition snout = partdefinition.addOrReplaceChild("snout",
				CubeListBuilder.create().texOffs(166, 86).addBox(-4.0F, -6.0F, -27.0F, 9.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition neck_armour = partdefinition.addOrReplaceChild("neck_armour",
				CubeListBuilder.create().texOffs(73, 0).addBox(-7.0F, -1.5F, -18.0F, 15.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.1570796F, 0.0F, 0.0F));

		PartDefinition horn_base = partdefinition.addOrReplaceChild("horn_base",
				CubeListBuilder.create().texOffs(49, 35).addBox(-7.0F, -1.5F, -27.0F, 15.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition horn_1 = partdefinition.addOrReplaceChild("horn_1",
				CubeListBuilder.create().texOffs(122, 23).addBox(-12.0F, -4.5F, -40.0F, 25.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition horn_2 = partdefinition.addOrReplaceChild("horn_2",
				CubeListBuilder.create().texOffs(106, 44).addBox(-18.0F, -3.5F, -37.0F, 37.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition horn_R = partdefinition.addOrReplaceChild("horn_R",
				CubeListBuilder.create().texOffs(158, 0).addBox(-26.0F, -5.5F, -38.5F, 8.0F, 7.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.1919862F, 0.0F, -0.0174533F));

		PartDefinition horn_L = partdefinition.addOrReplaceChild("horn_L",
				CubeListBuilder.create().texOffs(158, 0).addBox(19.0F, -5.5F, -38.5F, 8.0F, 7.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.1919862F, 0.0F, -0.0174533F));

		PartDefinition back_armour1 = partdefinition.addOrReplaceChild("back_armour1",
				CubeListBuilder.create().texOffs(0, 98).addBox(-5.0F, -2.5F, -6.0F, 9.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -4.0F, -15.0F, -0.0872665F, 0.0F, 0.0F));

		PartDefinition back_armour_2 = partdefinition.addOrReplaceChild("back_armour_2",
				CubeListBuilder.create().texOffs(0, 65).addBox(-8.0F, -4.5F, -13.0F, 17.0F, 4.0F, 28.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -3.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition back_armour_3 = partdefinition.addOrReplaceChild("back_armour_3",
				CubeListBuilder.create().texOffs(15, 104).addBox(0.5F, -3.5F, -13.0F, 4.0F, 4.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 1.0F, -2.0F, 0.0174533F, 0.1570796F, 0.0F));

		PartDefinition back_armour_3R = partdefinition.addOrReplaceChild("back_armour_3R",
				CubeListBuilder.create().texOffs(15, 104).addBox(-3.5F, -3.5F, -13.0F, 4.0F, 4.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 1.0F, -2.0F, 0.0174533F, -0.1570796F, 0.0F));

		PartDefinition back_armour_4 = partdefinition.addOrReplaceChild("back_armour_4",
				CubeListBuilder.create().texOffs(0, 65).addBox(1.5F, -1.5F, -3.0F, 3.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 5.0F, -10.0F, -0.1396263F, 0.3490659F, 0.0F));

		PartDefinition back_armour_4R = partdefinition.addOrReplaceChild("back_armour_4R",
				CubeListBuilder.create().texOffs(0, 65).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 5.0F, -11.0F, -0.1396263F, -0.3490659F, 0.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(66, 52).addBox(-2.0F, 0.0F, -3.0F, 5.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 20.0F, 0.5061455F, 0.0F, 0.0F));

		PartDefinition leg_1R = partdefinition.addOrReplaceChild("leg_1R",
				CubeListBuilder.create().texOffs(71, 102).addBox(-2.5F, -2.5F, -3.0F, 5.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 11.0F, -10.0F, -0.0872665F, 0.0F, 0.0F));

		PartDefinition leg_1 = partdefinition.addOrReplaceChild("leg_1",
				CubeListBuilder.create().texOffs(64, 76).addBox(-1.5F, -2.5F, -3.0F, 5.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 11.0F, -10.0F, -0.0872665F, 0.0F, 0.0F));

		PartDefinition leg_2 = partdefinition.addOrReplaceChild("leg_2",
				CubeListBuilder.create().texOffs(98, 28).addBox(-1.5F, -2.5F, -3.0F, 5.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 12.0F, -2.0F, -0.0523599F, 0.0F, 0.0F));

		PartDefinition leg_2R = partdefinition.addOrReplaceChild("leg_2R",
				CubeListBuilder.create().texOffs(98, 80).addBox(-1.5F, -2.5F, -3.0F, 5.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 12.0F, -2.0F, -0.0523599F, 0.0F, 0.0F));

		PartDefinition leg_3R = partdefinition.addOrReplaceChild("leg_3R",
				CubeListBuilder.create().texOffs(44, 129).addBox(-3.5F, -2.5F, -3.0F, 5.0F, 11.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 9.0F, 14.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition leg_3 = partdefinition.addOrReplaceChild("leg_3",
				CubeListBuilder.create().texOffs(44, 99).addBox(-3.5F, -2.5F, -3.0F, 5.0F, 11.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 9.0F, 14.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition leg_1Rb = partdefinition.addOrReplaceChild("leg_1Rb",
				CubeListBuilder.create().texOffs(15, 129).addBox(-2.0F, 5.5F, -3.0F, 4.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 11.0F, -10.0F));

		PartDefinition leg_1b = partdefinition.addOrReplaceChild("leg_1b",
				CubeListBuilder.create().texOffs(15, 110).addBox(-1.0F, 5.5F, -3.0F, 4.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 11.0F, -10.0F));

		PartDefinition leg_2b = partdefinition.addOrReplaceChild("leg_2b",
				CubeListBuilder.create().texOffs(57, 1).addBox(-1.0F, 5.5F, -3.0F, 4.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 12.0F, -2.0F, 0.0523599F, 0.0F, 0.0F));

		PartDefinition leg_2Rb = partdefinition.addOrReplaceChild("leg_2Rb",
				CubeListBuilder.create().texOffs(94, 106).addBox(-2.0F, 5.5F, -3.0F, 4.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 12.0F, -2.0F, 0.0523599F, 0.0F, 0.0F));

		PartDefinition leg_3Rb = partdefinition.addOrReplaceChild("leg_3Rb",
				CubeListBuilder.create().texOffs(122, 81).addBox(-2.0F, 6.5F, -5.0F, 4.0F, 9.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 9.0F, 14.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition leg_3b = partdefinition.addOrReplaceChild("leg_3b",
				CubeListBuilder.create().texOffs(122, 0).addBox(-3.0F, 6.5F, -5.0F, 4.0F, 9.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 9.0F, 14.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition fan1 = partdefinition.addOrReplaceChild("fan1",
				CubeListBuilder.create().texOffs(0, 109).addBox(-1.0F, -7.0F, -34.0F, 4.0F, 15.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition Lfan2 = partdefinition.addOrReplaceChild("Lfan2",
				CubeListBuilder.create().texOffs(0, 109).addBox(-1.0F, -3.0F, -31.5F, 4.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -14.0F, -0.2094395F, -0.122173F, 0.0F));

		PartDefinition Rfan2 = partdefinition.addOrReplaceChild("Rfan2",
				CubeListBuilder.create().texOffs(0, 109).addBox(-1.0F, -3.0F, -33.5F, 4.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, -0.2094395F, 0.122173F, 0.0F));

		PartDefinition Lfan3 = partdefinition.addOrReplaceChild("Lfan3",
				CubeListBuilder.create().texOffs(0, 109).addBox(-1.0F, 4.0F, -32.0F, 4.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, -0.3316126F, -0.2268928F, 0.0F));

		PartDefinition Rfan3 = partdefinition.addOrReplaceChild("Rfan3",
				CubeListBuilder.create().texOffs(0, 109).addBox(-1.0F, 4.0F, -32.0F, 4.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, -0.3316126F, 0.2443461F, 0.0F));

		PartDefinition Lear = partdefinition.addOrReplaceChild("Lear",
				CubeListBuilder.create().texOffs(0, 80).addBox(8.5F, 2.5F, -10.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.3665191F, 0.2268928F, 0.0F));

		PartDefinition Rear = partdefinition.addOrReplaceChild("Rear",
				CubeListBuilder.create().texOffs(0, 80).addBox(-8.5F, 2.5F, -11.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -12.0F, 0.3665191F, -0.2268928F, 0.0F));

		return LayerDefinition.create(meshdefinition, 222, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedHammerheadModelAnimation.ConvertedHammerheadModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedHammerheadModelAnimation.ConvertedHammerheadModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.snout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck_armour.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn_base.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_armour1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_armour_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_armour_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_armour_3R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_armour_4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_armour_4R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_1R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_2R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_3R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_1Rb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_2Rb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_3Rb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fan1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lfan2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rfan2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lfan3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rfan3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
