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
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedEntityArashModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_arash_model"), "main");
	private final ModelPart bodyupperplate;
	private final ModelPart leftleg;
	private final ModelPart leftarmpipe2;
	private final ModelPart headbar3;
	private final ModelPart headbar4;
	private final ModelPart headbar2p2;
	private final ModelPart bodyupper;
	private final ModelPart headbase;
	private final ModelPart rightleg;
	private final ModelPart leftarmt;
	private final ModelPart rightarmpipe2;
	private final ModelPart rightlegt;
	private final ModelPart headbar3p2;
	private final ModelPart headbar4p2;
	private final ModelPart headbar2;
	private final ModelPart leftarmpipe1;
	private final ModelPart headbar1;
	private final ModelPart headbar1p2;
	private final ModelPart sword3;
	private final ModelPart leftarm;
	private final ModelPart bodyupperpipe;
	private final ModelPart rightarm;
	private final ModelPart body;
	private final ModelPart sword1;
	private final ModelPart head;
	private final ModelPart sword2;
	private final ModelPart rightarmpipe1;
	private final ModelPart leftlegt;
	private final ModelPart headglass;
	private final ModelPart rightarmt;

	public ConvertedEntityArashModel(ModelPart root) {
		this.root = root;
		this.bodyupperplate = root.getChild("bodyupperplate");
		this.leftleg = root.getChild("leftleg");
		this.leftarmpipe2 = root.getChild("leftarmpipe2");
		this.headbar3 = root.getChild("headbar3");
		this.headbar4 = root.getChild("headbar4");
		this.headbar2p2 = root.getChild("headbar2p2");
		this.bodyupper = root.getChild("bodyupper");
		this.headbase = root.getChild("headbase");
		this.rightleg = root.getChild("rightleg");
		this.leftarmt = root.getChild("leftarmt");
		this.rightarmpipe2 = root.getChild("rightarmpipe2");
		this.rightlegt = root.getChild("rightlegt");
		this.headbar3p2 = root.getChild("headbar3p2");
		this.headbar4p2 = root.getChild("headbar4p2");
		this.headbar2 = root.getChild("headbar2");
		this.leftarmpipe1 = root.getChild("leftarmpipe1");
		this.headbar1 = root.getChild("headbar1");
		this.headbar1p2 = root.getChild("headbar1p2");
		this.sword3 = root.getChild("sword3");
		this.leftarm = root.getChild("leftarm");
		this.bodyupperpipe = root.getChild("bodyupperpipe");
		this.rightarm = root.getChild("rightarm");
		this.body = root.getChild("body");
		this.sword1 = root.getChild("sword1");
		this.head = root.getChild("head");
		this.sword2 = root.getChild("sword2");
		this.rightarmpipe1 = root.getChild("rightarmpipe1");
		this.leftlegt = root.getChild("leftlegt");
		this.headglass = root.getChild("headglass");
		this.rightarmt = root.getChild("rightarmt");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition bodyupperplate = partdefinition.addOrReplaceChild("bodyupperplate",
				CubeListBuilder.create().texOffs(0, 55).addBox(-3.0F, -1.0F, -5.5F, 6.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-3.0F, 0.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 12.0F, 0.1F));

		PartDefinition leftarmpipe2 = partdefinition.addOrReplaceChild("leftarmpipe2",
				CubeListBuilder.create().texOffs(58, 48).addBox(-2.0F, -5.0F, 1.0F, 7.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 0.0F, 0.0F));

		PartDefinition headbar3 = partdefinition.addOrReplaceChild("headbar3",
				CubeListBuilder.create().texOffs(80, 0).addBox(3.0F, -6.0F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition headbar4 = partdefinition.addOrReplaceChild("headbar4",
				CubeListBuilder.create().texOffs(80, 0).addBox(3.0F, -3.0F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition headbar2p2 = partdefinition.addOrReplaceChild("headbar2p2",
				CubeListBuilder.create().texOffs(80, 0).addBox(-5.0F, -2.5F, -4.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bodyupper = partdefinition.addOrReplaceChild("bodyupper",
				CubeListBuilder.create().texOffs(16, 32).addBox(-6.0F, -2.0F, -4.0F, 12.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headbase = partdefinition.addOrReplaceChild("headbase",
				CubeListBuilder.create().texOffs(33, 0).addBox(-5.0F, 0.0F, -5.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 12.0F, 0.1F));

		PartDefinition leftarmt = partdefinition.addOrReplaceChild("leftarmt",
				CubeListBuilder.create().texOffs(58, 34).mirror().addBox(-3.0F, -4.0F, -3.0F, 7.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(9.0F, 0.0F, 0.0F));

		PartDefinition rightarmpipe2 = partdefinition.addOrReplaceChild("rightarmpipe2",
				CubeListBuilder.create().texOffs(58, 48).mirror().addBox(-5.0F, -5.0F, 1.0F, 7.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-9.0F, 0.0F, 0.0F));

		PartDefinition rightlegt = partdefinition.addOrReplaceChild("rightlegt",
				CubeListBuilder.create().texOffs(0, 36).addBox(-2.0F, -6.0F, -3.0F, 2.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 12.0F, 0.1F));

		PartDefinition headbar3p2 = partdefinition.addOrReplaceChild("headbar3p2",
				CubeListBuilder.create().texOffs(80, 0).addBox(4.0F, -5.5F, -4.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition headbar4p2 = partdefinition.addOrReplaceChild("headbar4p2",
				CubeListBuilder.create().texOffs(80, 0).addBox(4.0F, -2.5F, -4.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition headbar2 = partdefinition.addOrReplaceChild("headbar2",
				CubeListBuilder.create().texOffs(80, 0).addBox(-5.0F, -3.0F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition leftarmpipe1 = partdefinition.addOrReplaceChild("leftarmpipe1",
				CubeListBuilder.create().texOffs(58, 48).addBox(-2.0F, -5.0F, -2.0F, 7.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 0.0F, 0.0F));

		PartDefinition headbar1 = partdefinition.addOrReplaceChild("headbar1",
				CubeListBuilder.create().texOffs(80, 0).addBox(-5.0F, -6.0F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition headbar1p2 = partdefinition.addOrReplaceChild("headbar1p2",
				CubeListBuilder.create().texOffs(80, 0).addBox(-5.0F, -5.5F, -4.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition sword3 = partdefinition.addOrReplaceChild("sword3",
				CubeListBuilder.create().texOffs(91, 18).addBox(-3.0F, -5.0F, -9.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition leftarm = partdefinition.addOrReplaceChild("leftarm",
				CubeListBuilder.create().texOffs(58, 16).mirror().addBox(-1.0F, 2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(9.0F, 0.0F, 0.0F));

		PartDefinition bodyupperpipe = partdefinition.addOrReplaceChild("bodyupperpipe",
				CubeListBuilder.create().texOffs(16, 48).addBox(-7.0F, 2.0F, -5.0F, 14.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightarm = partdefinition.addOrReplaceChild("rightarm",
				CubeListBuilder.create().texOffs(58, 16).addBox(-3.0F, 2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(26, 16).addBox(-4.0F, 4.0F, -3.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition sword1 = partdefinition.addOrReplaceChild("sword1",
				CubeListBuilder.create().texOffs(80, 16).addBox(-2.0F, -6.0F, -8.0F, 2.0F, 20.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition sword2 = partdefinition.addOrReplaceChild("sword2",
				CubeListBuilder.create().texOffs(80, 9).addBox(-3.0F, -9.0F, -9.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition rightarmpipe1 = partdefinition.addOrReplaceChild("rightarmpipe1",
				CubeListBuilder.create().texOffs(58, 48).mirror().addBox(-5.0F, -5.0F, -2.0F, 7.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-9.0F, 0.0F, 0.0F));

		PartDefinition leftlegt = partdefinition.addOrReplaceChild("leftlegt",
				CubeListBuilder.create().texOffs(0, 36).mirror().addBox(0.0F, -6.0F, -3.0F, 2.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 12.0F, 0.1F));

		PartDefinition headglass = partdefinition.addOrReplaceChild("headglass",
				CubeListBuilder.create().texOffs(65, 0).addBox(-3.0F, -7.0F, -5.0F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition rightarmt = partdefinition.addOrReplaceChild("rightarmt",
				CubeListBuilder.create().texOffs(58, 34).addBox(-4.0F, -4.0F, -3.0F, 7.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityArashModelAnimation.ConvertedEntityArashModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.bodyupperplate.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarmpipe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar2p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyupper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarmt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarmpipe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightlegt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar3p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar4p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarmpipe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar1p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sword3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyupperpipe.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sword1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sword2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarmpipe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftlegt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headglass.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarmt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
