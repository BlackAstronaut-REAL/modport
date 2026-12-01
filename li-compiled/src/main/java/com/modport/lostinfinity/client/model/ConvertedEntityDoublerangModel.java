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

public class ConvertedEntityDoublerangModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_doublerang_model"), "main");
	private final ModelPart BodyFront;
	private final ModelPart HeadFinTop;
	private final ModelPart HeadFinBottom;
	private final ModelPart BodyMiddle;
	private final ModelPart BodyBack;
	private final ModelPart BackTop1;
	private final ModelPart cube_r1;
	private final ModelPart BackTop2;
	private final ModelPart cube_r2;
	private final ModelPart cube_r3;
	private final ModelPart BackBot1;
	private final ModelPart cube_r4;
	private final ModelPart BackBot2;
	private final ModelPart cube_r5;
	private final ModelPart cube_r6;

	public ConvertedEntityDoublerangModel(ModelPart root) {
		this.root = root;
		this.BodyFront = root.getChild("BodyFront");
		this.HeadFinTop = this.BodyFront.getChild("HeadFinTop");
		this.HeadFinBottom = this.BodyFront.getChild("HeadFinBottom");
		this.BodyMiddle = this.BodyFront.getChild("BodyMiddle");
		this.BodyBack = this.BodyMiddle.getChild("BodyBack");
		this.BackTop1 = this.BodyBack.getChild("BackTop1");
		this.cube_r1 = this.BackTop1.getChild("cube_r1");
		this.BackTop2 = this.BackTop1.getChild("BackTop2");
		this.cube_r2 = this.BackTop2.getChild("cube_r2");
		this.cube_r3 = this.BackTop2.getChild("cube_r3");
		this.BackBot1 = this.BodyBack.getChild("BackBot1");
		this.cube_r4 = this.BackBot1.getChild("cube_r4");
		this.BackBot2 = this.BackBot1.getChild("BackBot2");
		this.cube_r5 = this.BackBot2.getChild("cube_r5");
		this.cube_r6 = this.BackBot2.getChild("cube_r6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyFront = partdefinition.addOrReplaceChild("BodyFront",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -5.0F, -4.0F, 4.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -4.0F));

		PartDefinition HeadFinTop = BodyFront.addOrReplaceChild("HeadFinTop",
				CubeListBuilder.create().texOffs(52, 24).addBox(-0.5F, -16.0F, -2.5F, 1.0F, 16.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, -4.0F, -0.5F, -0.4363F, 0.0F, 0.0F));

		PartDefinition HeadFinBottom = BodyFront.addOrReplaceChild("HeadFinBottom",
				CubeListBuilder.create().texOffs(52, 24).addBox(-0.5F, -16.0F, -2.5F, 1.0F, 16.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 4.0F, -0.5F, -2.7053001F, 0.0F, 0.0F));

		PartDefinition BodyMiddle = BodyFront.addOrReplaceChild("BodyMiddle",
				CubeListBuilder.create().texOffs(24, 6).addBox(-2.0F, -4.0F, 0.0F, 4.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 4.0F));

		PartDefinition BodyBack = BodyMiddle.addOrReplaceChild("BodyBack",
				CubeListBuilder.create().texOffs(19, 26).addBox(-3.0F, -6.0F, 0.0F, 6.0F, 12.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.0F, 12.0F));

		PartDefinition BackTop1 = BodyBack.addOrReplaceChild("BackTop1",
				CubeListBuilder.create(), PartPose.offset(0.0F, -6.0F, 4.0F));

		PartDefinition cube_r1 = BackTop1.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(0, 18).addBox(-2.5F, -3.0F, -6.0F, 5.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, 2.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition BackTop2 = BackTop1.addOrReplaceChild("BackTop2",
				CubeListBuilder.create(), PartPose.offset(0.0F, -8.0F, -2.0F));

		PartDefinition cube_r2 = BackTop2.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(37, 34).addBox(-1.0F, -11.0F, -4.0F, 1.0F, 18.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 4.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition cube_r3 = BackTop2.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(44, 1).addBox(-2.0F, -12.5F, -5.0F, 4.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 4.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition BackBot1 = BodyBack.addOrReplaceChild("BackBot1",
				CubeListBuilder.create(), PartPose.offset(0.0F, 6.0F, 4.0F));

		PartDefinition cube_r4 = BackBot1.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(0, 18).addBox(-2.5F, 17.0F, -2.0F, 5.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -18.0F, 2.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition BackBot2 = BackBot1.addOrReplaceChild("BackBot2",
				CubeListBuilder.create(), PartPose.offset(0.0F, 8.0F, -2.0F));

		PartDefinition cube_r5 = BackBot2.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(44, 1).addBox(-2.0F, 23.5F, 7.0F, 4.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -26.0F, 4.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition cube_r6 = BackBot2.addOrReplaceChild("cube_r6",
				CubeListBuilder.create().texOffs(0, 34).addBox(-1.0F, 17.0F, 1.0F, 1.0F, 18.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -26.0F, 4.0F, -0.1745F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDoublerangModelAnimation.ConvertedEntityDoublerangModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDoublerangModelAnimation.ConvertedEntityDoublerangModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("HeadFinTop").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
