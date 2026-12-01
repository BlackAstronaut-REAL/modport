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

public class ConvertedEntityGalacticTerrorModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_galactic_terror_model"), "main");
	private final ModelPart Body;
	private final ModelPart MouthL;
	private final ModelPart cube_r1;
	private final ModelPart MouthR;
	private final ModelPart cube_r2;
	private final ModelPart Tail1;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart Tail4;

	public ConvertedEntityGalacticTerrorModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.MouthL = root.getChild("MouthL");
		this.cube_r1 = this.MouthL.getChild("cube_r1");
		this.MouthR = root.getChild("MouthR");
		this.cube_r2 = this.MouthR.getChild("cube_r2");
		this.Tail1 = root.getChild("Tail1");
		this.Tail2 = this.Tail1.getChild("Tail2");
		this.Tail3 = this.Tail2.getChild("Tail3");
		this.Tail4 = this.Tail3.getChild("Tail4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 25).addBox(-6.0F, -1.5F, -8.0F, 12.0F, 9.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(103, 24).addBox(-3.0F, -2.5F, -7.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(103, 32).addBox(-3.0F, -2.5F, 1.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 11.0F));

		PartDefinition MouthL = partdefinition.addOrReplaceChild("MouthL",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.0F, -16.0F, 6.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-0.1F, 5.0F, -15.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-0.1F, 3.0F, -15.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-0.1F, 1.0F, -15.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 3.0F, 0.0F, -0.5672F, 0.0F));

		PartDefinition cube_r1 = MouthL.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(0, 4).addBox(-2.0F, -0.5F, 0.5F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 4).addBox(-2.0F, 1.5F, 0.5F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 4).addBox(-2.0F, 3.5F, 0.5F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(-2.0999999F, 1.5F, -14.5F, 0.0F, 0.6109F, 0.0F));

		PartDefinition MouthR = partdefinition.addOrReplaceChild("MouthR",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-6.0F, -1.0F, -16.0F, 6.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-5.9000001F, 4.0F, -15.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-5.9000001F, 2.0F, -15.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-5.9000001F, 0.0F, -15.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 14.0F, 3.0F, 0.0F, 0.6109F, 0.0F));

		PartDefinition cube_r2 = MouthR.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(0, 4).mirror().addBox(-2.0F, -0.5F, 0.5F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.1F)).mirror(false).texOffs(0, 4).mirror().addBox(-2.0F, 1.5F, 0.5F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.1F)).mirror(false).texOffs(0, 4).mirror().addBox(-2.0F, 3.5F, 0.5F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(2.0999999F, 0.5F, -14.5F, 0.0F, -0.6109F, 0.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(46, 0).addBox(-5.0F, -3.5F, -3.0F, 10.0F, 7.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(109, 40).addBox(-2.0F, -4.5F, 0.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(109, 46).addBox(-2.0F, -4.5F, 6.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 20.0F));

		PartDefinition Tail2 = Tail1.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(46, 21).addBox(-4.0F, -2.5F, -3.0F, 8.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(113, 52).addBox(-1.0F, -3.5F, 0.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(113, 56).addBox(-1.0F, -3.5F, 3.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(113, 56).addBox(-1.0F, -3.5F, 6.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 12.0F));

		PartDefinition Tail3 = Tail2.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(57, 40).addBox(-3.0F, -1.5F, 0.0F, 6.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 7.0F));

		PartDefinition Tail4 = Tail3.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(97, 0).addBox(1.0F, -6.5F, 2.0F, 1.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(97, 0).addBox(-2.0F, -6.5F, 2.0F, 1.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 5.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityGalacticTerrorModelAnimation.ConvertedEntityGalacticTerrorModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
