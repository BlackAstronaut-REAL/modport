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

public class ConvertedWaterDragonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_water_dragon_model"), "main");
	private final ModelPart Head;
	private final ModelPart neck1;
	private final ModelPart body1;
	private final ModelPart Leg8;
	private final ModelPart Leg2;
	private final ModelPart Leg7;
	private final ModelPart Leg1;
	private final ModelPart neck2;
	private final ModelPart neck3;
	private final ModelPart neck4;
	private final ModelPart body2;
	private final ModelPart body3;
	private final ModelPart body4;
	private final ModelPart tail1;
	private final ModelPart tailmiddle;
	private final ModelPart tailtop;
	private final ModelPart tailbottom;
	private final ModelPart nose;
	private final ModelPart headfin;
	private final ModelPart rightear;
	private final ModelPart leftear;
	private final ModelPart neackfin;
	private final ModelPart Bodyfin;
	private final ModelPart jaw;

	public ConvertedWaterDragonModel(ModelPart root) {
		this.root = root;
		this.Head = root.getChild("Head");
		this.neck1 = root.getChild("neck1");
		this.body1 = root.getChild("body1");
		this.Leg8 = root.getChild("Leg8");
		this.Leg2 = root.getChild("Leg2");
		this.Leg7 = root.getChild("Leg7");
		this.Leg1 = root.getChild("Leg1");
		this.neck2 = root.getChild("neck2");
		this.neck3 = root.getChild("neck3");
		this.neck4 = root.getChild("neck4");
		this.body2 = root.getChild("body2");
		this.body3 = root.getChild("body3");
		this.body4 = root.getChild("body4");
		this.tail1 = root.getChild("tail1");
		this.tailmiddle = root.getChild("tailmiddle");
		this.tailtop = root.getChild("tailtop");
		this.tailbottom = root.getChild("tailbottom");
		this.nose = root.getChild("nose");
		this.headfin = root.getChild("headfin");
		this.rightear = root.getChild("rightear");
		this.leftear = root.getChild("leftear");
		this.neackfin = root.getChild("neackfin");
		this.Bodyfin = root.getChild("Bodyfin");
		this.jaw = root.getChild("jaw");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(79, 64).addBox(-4.0F, -4.0F, -8.0F, 7.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -3.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(29, 70).addBox(-2.0F, 0.0F, -3.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 4.0F, -5.0F, -0.1858931F, 0.0F, 0.0F));

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 33).addBox(-5.0F, -4.0F, -6.0F, 9.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 2.0F));

		PartDefinition Leg8 = partdefinition.addOrReplaceChild("Leg8",
				CubeListBuilder.create().texOffs(23, 25).addBox(0.0F, -1.0F, -1.0F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 22.0F, -2.0F, 0.0F, 0.5759587F, 0.1919862F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(80, 18).addBox(0.0F, -1.0F, -1.0F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 22.0F, 13.0F, 0.0F, -0.5759587F, 0.1919862F));

		PartDefinition Leg7 = partdefinition.addOrReplaceChild("Leg7",
				CubeListBuilder.create().texOffs(23, 18).addBox(-9.0F, -1.0F, -1.0F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 22.0F, -1.0F, 0.0F, -0.5759587F, -0.1919862F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(80, 25).addBox(-9.0F, -1.0F, -2.0F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 22.0F, 14.0F, 0.0F, 0.5759587F, -0.1919862F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(0, 11).addBox(-2.0F, 0.0F, -2.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 9.0F, -7.0F, 0.1115358F, 0.0F, 0.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(0, 22).addBox(-2.0F, 0.0F, -2.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 14.0F, -6.0F, 0.4461433F, 0.0F, 0.0F));

		PartDefinition neck4 = partdefinition.addOrReplaceChild("neck4",
				CubeListBuilder.create().texOffs(26, 12).addBox(-3.0F, 0.0F, -2.0F, 5.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 18.0F, -4.0F, 1.226894F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 52).addBox(-5.0F, -5.0F, 0.0F, 7.0F, 7.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 21.0F, 5.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(0, 69).addBox(-3.0F, -3.0F, 0.0F, 5.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 14.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(0, 89).addBox(-1.0F, -1.0F, 0.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 19.0F, 21.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(0, 82).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 19.0F, 25.0F));

		PartDefinition tailmiddle = partdefinition.addOrReplaceChild("tailmiddle",
				CubeListBuilder.create().texOffs(55, 37).addBox(-1.0F, -6.0F, 0.0F, 2.0F, 11.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 28.0F));

		PartDefinition tailtop = partdefinition.addOrReplaceChild("tailtop",
				CubeListBuilder.create().texOffs(82, 36).addBox(-1.0F, -11.0F, 0.0F, 2.0F, 11.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 28.0F, -0.6320364F, 0.0F, 0.0F));

		PartDefinition tailbottom = partdefinition.addOrReplaceChild("tailbottom",
				CubeListBuilder.create().texOffs(56, 60).addBox(0.0F, 0.0F, 0.0F, 2.0F, 11.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 23.0F, 28.0F, 0.6320361F, 0.0F, -0.0174533F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(54, 19).addBox(-3.0F, -2.0F, -5.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, -11.0F));

		PartDefinition headfin = partdefinition.addOrReplaceChild("headfin",
				CubeListBuilder.create().texOffs(0, 99).addBox(0.0F, -5.0F, 0.0F, 0.0F, 10.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, -6.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition rightear = partdefinition.addOrReplaceChild("rightear",
				CubeListBuilder.create().texOffs(38, 32).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -2.0F, -5.0F, 0.0698132F, -0.418879F, 0.0F));

		PartDefinition leftear = partdefinition.addOrReplaceChild("leftear",
				CubeListBuilder.create().texOffs(38, 32).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -2.0F, -5.0F, 0.0698132F, 0.418879F, 0.0F));

		PartDefinition neackfin = partdefinition.addOrReplaceChild("neackfin",
				CubeListBuilder.create().texOffs(42, 47).addBox(0.0F, -1.0F, 0.0F, 0.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -3.0F, -0.185895F, 0.0F, 0.0F));

		PartDefinition Bodyfin = partdefinition.addOrReplaceChild("Bodyfin",
				CubeListBuilder.create().texOffs(21, 91).addBox(0.0F, -6.0F, -3.0F, 0.0F, 10.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, 2.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(76, 8).addBox(-2.0F, 0.0F, -5.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 3.0F, -10.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedWaterDragonModelAnimation.ConvertedWaterDragonModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedWaterDragonModelAnimation.ConvertedWaterDragonModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailmiddle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailtop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailbottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neackfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bodyfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
