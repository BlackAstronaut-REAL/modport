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

public class ConvertedEntitySkyreModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_skyre_model"), "main");
	private final ModelPart GlowCube;
	private final ModelPart cube_r1;
	private final ModelPart Body;
	private final ModelPart Mouth1;
	private final ModelPart cube_r2;
	private final ModelPart cube_r3;
	private final ModelPart cube_r4;
	private final ModelPart cube_r5;
	private final ModelPart Mouth2;
	private final ModelPart cube_r6;
	private final ModelPart cube_r7;
	private final ModelPart cube_r8;
	private final ModelPart cube_r9;

	public ConvertedEntitySkyreModel(ModelPart root) {
		this.root = root;
		this.GlowCube = root.getChild("GlowCube");
		this.cube_r1 = this.GlowCube.getChild("cube_r1");
		this.Body = root.getChild("Body");
		this.Mouth1 = this.Body.getChild("Mouth1");
		this.cube_r2 = this.Mouth1.getChild("cube_r2");
		this.cube_r3 = this.Mouth1.getChild("cube_r3");
		this.cube_r4 = this.Mouth1.getChild("cube_r4");
		this.cube_r5 = this.Mouth1.getChild("cube_r5");
		this.Mouth2 = this.Body.getChild("Mouth2");
		this.cube_r6 = this.Mouth2.getChild("cube_r6");
		this.cube_r7 = this.Mouth2.getChild("cube_r7");
		this.cube_r8 = this.Mouth2.getChild("cube_r8");
		this.cube_r9 = this.Mouth2.getChild("cube_r9");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition GlowCube = partdefinition.addOrReplaceChild("GlowCube",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -32.0F, -8.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(8.0F)).texOffs(33, 0).addBox(-2.0F, -10.0F, -16.0F, 4.0F, 1.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition cube_r1 = GlowCube.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(33, 0).addBox(-2.0F, -0.5F, -16.0F, 4.0F, 1.0F, 32.0F, new CubeDeformation(0.0F)).texOffs(90, 49).addBox(9.0F, -0.5F, -15.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(90, 49).addBox(-15.0F, -0.5F, -15.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(90, 49).addBox(-15.0F, -0.5F, 9.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(90, 49).addBox(9.0F, -0.5F, 9.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.5F, 0.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 44).addBox(-8.0F, 0.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -12.0F, 0.0F));

		PartDefinition Mouth1 = Body.addOrReplaceChild("Mouth1",
				CubeListBuilder.create().texOffs(49, 35).addBox(-7.0F, -0.5F, -1.5F, 14.0F, 19.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(108, 0).addBox(-4.0F, 0.5F, 3.5F, 8.0F, 33.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(50, 8).addBox(-3.0F, 26.5F, 3.5F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(50, 8).addBox(-3.0F, 15.5F, 3.5F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(50, 8).addBox(-3.0F, 4.5F, 3.5F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(16, 33).addBox(-6.0F, 18.5F, -0.5F, 12.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(89, 38).addBox(-5.0F, 24.5F, 0.5F, 10.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(75, 12).addBox(-4.0F, 30.5F, 0.5F, 8.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.5F, -5.5F, -0.2618F, 0.0F, 0.0F));

		PartDefinition cube_r2 = Mouth1.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(0, 42).addBox(-0.5F, 4.0F, -24.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 1.0908F, 0.0F, 0.0F));

		PartDefinition cube_r3 = Mouth1.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(0, 50).addBox(-1.0F, 8.0F, -19.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(-1.0F, -4.0F, -14.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 0.8727F, 0.0F, 0.0F));

		PartDefinition cube_r4 = Mouth1.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(74, 20).addBox(-2.0F, 11.0F, -10.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(74, 20).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 0.5672F, 0.0F, 0.0F));

		PartDefinition cube_r5 = Mouth1.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(74, 0).addBox(-3.0F, -2.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 0.3054F, 0.0F, 0.0F));

		PartDefinition Mouth2 = Body.addOrReplaceChild("Mouth2",
				CubeListBuilder.create().texOffs(49, 35).addBox(-7.0F, -0.5F, -1.5F, 14.0F, 19.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(108, 0).addBox(-4.0F, 0.5F, 3.5F, 8.0F, 33.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(50, 8).addBox(-3.0F, 26.5F, 3.5F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(50, 8).addBox(-3.0F, 15.5F, 3.5F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(50, 8).addBox(-3.0F, 4.5F, 3.5F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(16, 33).addBox(-6.0F, 18.5F, -0.5F, 12.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(89, 38).addBox(-5.0F, 24.5F, 0.5F, 10.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(75, 12).addBox(-4.0F, 30.5F, 0.5F, 8.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.5F, 5.5F, -0.2618F, 3.1415999F, 0.0F));

		PartDefinition cube_r6 = Mouth2.addOrReplaceChild("cube_r6",
				CubeListBuilder.create().texOffs(0, 42).addBox(-0.5F, 4.0F, -24.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 1.0908F, 0.0F, 0.0F));

		PartDefinition cube_r7 = Mouth2.addOrReplaceChild("cube_r7",
				CubeListBuilder.create().texOffs(0, 50).addBox(-1.0F, 8.0F, -19.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(-1.0F, -4.0F, -14.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 0.8727F, 0.0F, 0.0F));

		PartDefinition cube_r8 = Mouth2.addOrReplaceChild("cube_r8",
				CubeListBuilder.create().texOffs(74, 20).addBox(-2.0F, 11.0F, -10.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(74, 20).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 0.5672F, 0.0F, 0.0F));

		PartDefinition cube_r9 = Mouth2.addOrReplaceChild("cube_r9",
				CubeListBuilder.create().texOffs(74, 0).addBox(-3.0F, -2.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.5F, -3.5F, 0.3054F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntitySkyreModelAnimation.ConvertedEntitySkyreModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.GlowCube.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
