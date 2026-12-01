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

public class ConvertedEntityTorpedonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_torpedon_model"), "main");
	private final ModelPart Body;
	private final ModelPart MouthR;
	private final ModelPart MouthR2;
	private final ModelPart Tail1;
	private final ModelPart T1P2;
	private final ModelPart T1P3;

	public ConvertedEntityTorpedonModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.MouthR = this.Body.getChild("MouthR");
		this.MouthR2 = this.Body.getChild("MouthR2");
		this.Tail1 = root.getChild("Tail1");
		this.T1P2 = this.Tail1.getChild("T1P2");
		this.T1P3 = this.T1P2.getChild("T1P3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(33, 0).addBox(-6.0F, -6.0F, -15.0F, 12.0F, 1.0F, 10.0F, new CubeDeformation(-0.05F)).texOffs(33, 12).addBox(-6.0F, 5.0F, -15.0F, 12.0F, 1.0F, 10.0F, new CubeDeformation(-0.05F)).texOffs(0, 42).addBox(-6.0F, -6.0F, -5.0F, 12.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.5F, 12.0F));

		PartDefinition MouthR = Body.addOrReplaceChild("MouthR",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -5.5F, -10.0F, 6.0F, 11.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(0, 22).addBox(0.0F, -4.5F, -12.0F, 5.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(15, 26).addBox(0.0F, -3.5F, -14.0F, 4.0F, 7.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(28, 28).addBox(0.0F, -2.5F, -16.0F, 3.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -5.0F, 0.0F, -0.8727F, 0.0F));

		PartDefinition MouthR2 = Body.addOrReplaceChild("MouthR2",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-6.0F, -5.5F, -10.0F, 6.0F, 11.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 22).mirror().addBox(-5.0F, -4.5F, -12.0F, 5.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(15, 26).mirror().addBox(-4.0F, -3.5F, -14.0F, 4.0F, 7.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(28, 28).mirror().addBox(-3.0F, -2.5F, -16.0F, 3.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, -5.0F, 0.0F, 0.8727F, 0.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(44, 40).addBox(-5.0F, -4.5F, -3.0F, 10.0F, 10.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(83, 2).addBox(0.0F, -14.5F, -3.0F, 1.0F, 10.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(65, 13).addBox(0.0F, 5.5F, -3.0F, 1.0F, 10.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 20.0F));

		PartDefinition T1P2 = Tail1.addOrReplaceChild("T1P2",
				CubeListBuilder.create().texOffs(88, 27).addBox(-4.0F, -3.5F, -3.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(31, 26).addBox(-12.0F, 0.5F, -3.0F, 8.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(31, 26).mirror().addBox(4.0F, 0.5F, -3.0F, 8.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 12.0F));

		PartDefinition T1P3 = T1P2.addOrReplaceChild("T1P3",
				CubeListBuilder.create().texOffs(96, 48).addBox(-3.0F, -2.5F, 0.0F, 6.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 7.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityTorpedonModelAnimation.ConvertedEntityTorpedonModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
