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

public class ConvertedEntityGorgerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_gorger_model"), "main");
	private final ModelPart Body;
	private final ModelPart MouthL;
	private final ModelPart MouthR;
	private final ModelPart LeafL;
	private final ModelPart LeafR;

	public ConvertedEntityGorgerModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.MouthL = root.getChild("MouthL");
		this.MouthR = root.getChild("MouthR");
		this.LeafL = root.getChild("LeafL");
		this.LeafR = root.getChild("LeafR");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-12.0F, 4.0F, -12.0F, 24.0F, 8.0F, 24.0F, new CubeDeformation(0.0F)).texOffs(48, 61).addBox(-10.0F, 2.0F, -10.0F, 20.0F, 2.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(0, 72).addBox(-8.0F, -2.0F, -8.0F, 16.0F, 4.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(100, 34).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition MouthL = partdefinition.addOrReplaceChild("MouthL",
				CubeListBuilder.create().texOffs(4, 33).addBox(4.0F, -1.0F, -12.0F, 2.0F, 14.0F, 24.0F, new CubeDeformation(-0.1F)).texOffs(0, 40).addBox(-6.0F, -1.0F, -12.0F, 11.0F, 14.0F, 2.0F, new CubeDeformation(-0.15F)).texOffs(61, 36).addBox(-3.0F, 11.0F, -10.5F, 8.0F, 2.0F, 21.0F, new CubeDeformation(-0.2F)).texOffs(99, 52).addBox(-6.0F, 8.0F, -9.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(99, 52).addBox(-6.0F, 8.0F, -5.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(99, 52).addBox(-6.0F, 8.0F, 7.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(99, 52).addBox(-6.0F, 8.0F, 3.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(99, 52).addBox(-6.0F, 8.0F, 0.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(99, 52).addBox(-6.0F, 8.0F, -2.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(38, 40).addBox(-6.0F, -1.0F, 10.0F, 11.0F, 14.0F, 2.0F, new CubeDeformation(-0.15F)), PartPose.offset(6.0F, 10.0F, 0.0F));

		PartDefinition MouthR = partdefinition.addOrReplaceChild("MouthR",
				CubeListBuilder.create().texOffs(4, 33).mirror().addBox(-6.0F, -1.0F, -12.0F, 2.0F, 14.0F, 24.0F, new CubeDeformation(-0.1F)).mirror(false).texOffs(0, 40).mirror().addBox(-5.0F, -1.0F, -12.0F, 11.0F, 14.0F, 2.0F, new CubeDeformation(-0.15F)).mirror(false).texOffs(61, 36).mirror().addBox(-5.0F, 11.0F, -10.5F, 8.0F, 2.0F, 21.0F, new CubeDeformation(-0.2F)).mirror(false).texOffs(99, 52).mirror().addBox(-5.0F, 8.0F, -9.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(99, 52).mirror().addBox(-5.0F, 8.0F, -5.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(99, 52).mirror().addBox(-5.0F, 8.0F, 7.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(99, 52).mirror().addBox(-5.0F, 8.0F, 3.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(99, 52).mirror().addBox(-5.0F, 8.0F, 0.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(99, 52).mirror().addBox(-5.0F, 8.0F, -2.5F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(38, 40).mirror().addBox(-5.0F, -1.0F, 10.0F, 11.0F, 14.0F, 2.0F, new CubeDeformation(-0.15F)).mirror(false), PartPose.offset(-6.0F, 10.0F, 0.0F));

		PartDefinition LeafL = partdefinition.addOrReplaceChild("LeafL",
				CubeListBuilder.create().texOffs(52, 85).addBox(-1.0F, -0.5F, -7.0F, 24.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -9.5F, 0.0F));

		PartDefinition LeafR = partdefinition.addOrReplaceChild("LeafR",
				CubeListBuilder.create().texOffs(52, 85).mirror().addBox(-23.0F, -0.5F, -7.0F, 24.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-1.0F, -9.5F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityGorgerModelAnimation.ConvertedEntityGorgerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeafL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeafR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
