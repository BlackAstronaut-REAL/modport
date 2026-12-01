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

public class ConvertedEntityNightshyreModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_nightshyre_model"), "main");
	private final ModelPart Body;
	private final ModelPart cube_r1;
	private final ModelPart wing1;
	private final ModelPart rotator1;
	private final ModelPart wing2;
	private final ModelPart rotator2;
	private final ModelPart Head;
	private final ModelPart horn1;
	private final ModelPart cube_r2;
	private final ModelPart cube_r3;
	private final ModelPart horn2;
	private final ModelPart cube_r4;
	private final ModelPart cube_r5;

	public ConvertedEntityNightshyreModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.cube_r1 = this.Body.getChild("cube_r1");
		this.wing1 = this.Body.getChild("wing1");
		this.rotator1 = this.wing1.getChild("rotator1");
		this.wing2 = this.Body.getChild("wing2");
		this.rotator2 = this.wing2.getChild("rotator2");
		this.Head = root.getChild("Head");
		this.horn1 = this.Head.getChild("horn1");
		this.cube_r2 = this.horn1.getChild("cube_r2");
		this.cube_r3 = this.horn1.getChild("cube_r3");
		this.horn2 = this.Head.getChild("horn2");
		this.cube_r4 = this.horn2.getChild("cube_r4");
		this.cube_r5 = this.horn2.getChild("cube_r5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 14).addBox(-6.0F, 7.0F, -3.0F, 12.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition cube_r1 = Body.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(0, 40).addBox(-7.5F, -5.0F, -11.0F, 1.0F, 6.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(21, 43).addBox(-3.0F, -2.0F, -7.0F, 1.0F, 3.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(21, 43).addBox(-5.5F, 0.0F, -5.0F, 1.0F, 3.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(21, 43).addBox(-0.5F, 0.0F, -5.0F, 1.0F, 3.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(1.5F, -5.0F, -11.0F, 1.0F, 6.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, 4.0F, 10.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition wing1 = Body.addOrReplaceChild("wing1",
				CubeListBuilder.create().texOffs(0, 21).addBox(-8.0F, -2.0F, -3.0F, 2.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(42, 37).addBox(-15.0F, -2.0F, -5.0F, 9.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(42, 43).addBox(-15.0F, -2.0F, 3.0F, 9.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(40, 21).addBox(-15.0F, -2.0F, -3.0F, 2.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 5.0F));

		PartDefinition rotator1 = wing1.addOrReplaceChild("rotator1",
				CubeListBuilder.create().texOffs(51, 23).addBox(-3.0F, -0.5F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).texOffs(51, 23).addBox(-1.0F, -0.5F, -3.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).texOffs(51, 23).addBox(-1.0F, -0.5F, 1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).texOffs(51, 23).addBox(1.0F, -0.5F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)), PartPose.offset(-10.5F, 0.5F, 0.0F));

		PartDefinition wing2 = Body.addOrReplaceChild("wing2",
				CubeListBuilder.create().texOffs(0, 21).mirror().addBox(6.0F, -2.0F, -3.0F, 2.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(42, 37).mirror().addBox(6.0F, -2.0F, -5.0F, 9.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(42, 43).mirror().addBox(6.0F, -2.0F, 3.0F, 9.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 21).mirror().addBox(13.0F, -2.0F, -3.0F, 2.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 10.0F, 5.0F));

		PartDefinition rotator2 = wing2.addOrReplaceChild("rotator2",
				CubeListBuilder.create().texOffs(51, 23).mirror().addBox(1.0F, -0.5F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).mirror(false).texOffs(51, 23).mirror().addBox(-1.0F, -0.5F, -3.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).mirror(false).texOffs(51, 23).mirror().addBox(-1.0F, -0.5F, 1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).mirror(false).texOffs(51, 23).mirror().addBox(-3.0F, -0.5F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(-0.4F)).mirror(false), PartPose.offset(10.5F, 0.5F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -4.0F, -5.0F, 10.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -3.0F));

		PartDefinition horn1 = Head.addOrReplaceChild("horn1",
				CubeListBuilder.create(), PartPose.offset(3.0F, -7.0F, -1.0F));

		PartDefinition cube_r2 = horn1.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(33, 0).addBox(-1.0F, -3.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition cube_r3 = horn1.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(42, 1).addBox(-1.0F, -5.0F, -11.0F, 1.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(-1.0F, -5.0F, -2.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.4F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -1.0036F, 0.0F, 0.0F));

		PartDefinition horn2 = Head.addOrReplaceChild("horn2",
				CubeListBuilder.create(), PartPose.offset(-3.0F, -7.0F, -1.0F));

		PartDefinition cube_r4 = horn2.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(33, 0).addBox(-1.0F, -3.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition cube_r5 = horn2.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(42, 1).addBox(-1.0F, -5.0F, -11.0F, 1.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(-1.0F, -5.0F, -2.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.4F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -1.0036F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityNightshyreModelAnimation.ConvertedEntityNightshyreModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
