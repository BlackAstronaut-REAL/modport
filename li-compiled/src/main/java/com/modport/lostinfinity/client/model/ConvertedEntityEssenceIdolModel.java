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

public class ConvertedEntityEssenceIdolModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_essence_idol_model"), "main");
	private final ModelPart bottom;
	private final ModelPart top;
	private final ModelPart cube_r1;
	private final ModelPart cube_r2;
	private final ModelPart bb_main;

	public ConvertedEntityEssenceIdolModel(ModelPart root) {
		this.root = root;
		this.bottom = root.getChild("bottom");
		this.top = root.getChild("top");
		this.cube_r1 = this.top.getChild("cube_r1");
		this.cube_r2 = this.top.getChild("cube_r2");
		this.bb_main = root.getChild("bb_main");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition bottom = partdefinition.addOrReplaceChild("bottom",
				CubeListBuilder.create().texOffs(16, 0).addBox(-8.0F, -7.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.5F)).texOffs(0, 24).addBox(-6.0F, -7.0F, -2.0F, 12.0F, 4.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(32, 16).addBox(-2.0F, -7.0F, -6.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(-1.0F)).texOffs(16, 0).addBox(4.0F, -7.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.5F)).texOffs(16, 0).addBox(-2.0F, -7.0F, 4.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.5F)).texOffs(16, 0).addBox(-2.0F, -7.0F, -8.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition top = partdefinition.addOrReplaceChild("top",
				CubeListBuilder.create().texOffs(16, 12).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(-0.2F)).texOffs(34, 13).addBox(-1.5F, -4.5F, -8.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.2F)).texOffs(34, 13).addBox(0.5F, -4.5F, -8.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition cube_r1 = top.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(28, 18).addBox(-2.0F, 4.0F, -6.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(0.0F, 1.0F, -7.0F, 1.1345F, 0.0F, 0.0F));

		PartDefinition cube_r2 = top.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(28, 18).addBox(-2.0F, 1.0F, -3.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(-0.4F)), PartPose.offsetAndRotation(0.0F, 1.0F, -7.0F, 0.6109F, 0.0F, 0.0F));

		PartDefinition bb_main = partdefinition.addOrReplaceChild("bb_main",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -19.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(33, 0).addBox(-3.0F, -26.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityEssenceIdolModelAnimation.ConvertedEntityEssenceIdolModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.bottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.top.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bb_main.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
