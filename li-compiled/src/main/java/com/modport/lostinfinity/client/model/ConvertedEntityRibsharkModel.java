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

public class ConvertedEntityRibsharkModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_ribshark_model"), "main");
	private final ModelPart Body;
	private final ModelPart cube_r1;
	private final ModelPart MiddleBody;
	private final ModelPart cube_r2;
	private final ModelPart cube_r3;
	private final ModelPart FinL;
	private final ModelPart FinL2;
	private final ModelPart TailEnd;
	private final ModelPart cube_r4;
	private final ModelPart cube_r5;

	public ConvertedEntityRibsharkModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.cube_r1 = this.Body.getChild("cube_r1");
		this.MiddleBody = this.Body.getChild("MiddleBody");
		this.cube_r2 = this.MiddleBody.getChild("cube_r2");
		this.cube_r3 = this.MiddleBody.getChild("cube_r3");
		this.FinL = this.MiddleBody.getChild("FinL");
		this.FinL2 = this.MiddleBody.getChild("FinL2");
		this.TailEnd = this.MiddleBody.getChild("TailEnd");
		this.cube_r4 = this.TailEnd.getChild("cube_r4");
		this.cube_r5 = this.TailEnd.getChild("cube_r5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(39, 37).mirror().addBox(-4.25F, -4.0F, -18.25F, 5.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 10).addBox(-5.25F, -8.0F, -14.25F, 7.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 24.0F, 9.0F));

		PartDefinition cube_r1 = Body.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(0, 31).addBox(-3.0F, -2.5F, -3.0F, 6.0F, 5.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.8F, -5.25F, -16.7250004F, 0.1745F, 0.0F, 0.0F));

		PartDefinition MiddleBody = Body.addOrReplaceChild("MiddleBody",
				CubeListBuilder.create().texOffs(11, 1).mirror().addBox(-2.25F, -2.5F, 5.25F, 5.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 1).addBox(-4.25F, -4.0F, 3.25F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(26, 0).addBox(-2.25F, -4.0F, -6.75F, 4.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(26, 0).mirror().addBox(-2.3F, 2.0F, 3.25F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 1).mirror().addBox(-4.25F, -4.0F, 0.25F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(26, 0).mirror().addBox(-2.3F, 2.0F, 0.25F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 1).addBox(-4.25F, -4.0F, -2.75F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(26, 0).mirror().addBox(-2.3F, 2.0F, -2.75F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 1).mirror().addBox(-4.25F, -4.0F, -5.75F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 1).addBox(2.25F, -4.0F, -5.75F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(56, 1).mirror().addBox(2.25F, -4.0F, -2.75F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 1).addBox(2.25F, -4.0F, 0.25F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(56, 1).mirror().addBox(2.25F, -4.0F, 3.25F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(26, 0).mirror().addBox(-2.3F, 2.0F, -5.75F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-2.0F, -4.5F, -3.5F));

		PartDefinition cube_r2 = MiddleBody.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(0, 1).mirror().addBox(-0.5F, -4.5F, -2.0F, 1.0F, 9.0F, 4.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-0.25F, -4.8558002F, -0.2031F, -0.2618F, 0.0F, 0.0F));

		PartDefinition cube_r3 = MiddleBody.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(54, 27).addBox(-0.5F, -3.5F, -4.0F, 1.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.25F, -6.1627002F, 0.912F, -0.6109F, 0.0F, 0.0F));

		PartDefinition FinL = MiddleBody.addOrReplaceChild("FinL",
				CubeListBuilder.create().texOffs(20, 28).mirror().addBox(-2.5F, -0.5F, -5.0F, 5.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(4.5F, 2.0F, -0.5F, 0.3491F, -1.5707999F, 0.0F));

		PartDefinition FinL2 = MiddleBody.addOrReplaceChild("FinL2",
				CubeListBuilder.create().texOffs(20, 28).addBox(-2.5F, -0.5F, -5.0F, 5.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 2.0F, -0.5F, 0.3491F, 1.5707999F, 0.0F));

		PartDefinition TailEnd = MiddleBody.addOrReplaceChild("TailEnd",
				CubeListBuilder.create().texOffs(46, 19).addBox(-1.25F, -2.0F, -0.5F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(10, 24).addBox(-0.75F, -1.5F, 3.5F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(35, 15).addBox(-0.25F, -1.0F, 7.5F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.75F, 0.0F, 8.75F));

		PartDefinition cube_r4 = TailEnd.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(37, 23).addBox(-1.05F, -1.0F, -3.5F, 1.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.25F, 2.0F, 14.25F, -0.6981F, 0.0F, 0.0F));

		PartDefinition cube_r5 = TailEnd.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(25, 16).addBox(-0.75F, -3.0F, -1.5F, 1.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -0.5F, 12.75F, 0.7854F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityRibsharkModelAnimation.ConvertedEntityRibsharkModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("TailEnd").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
