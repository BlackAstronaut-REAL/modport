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

public class ConvertedEntityRibrexModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_ribrex_model"), "main");
	private final ModelPart rib1;
	private final ModelPart legl;
	private final ModelPart legr;
	private final ModelPart rib3_1;
	private final ModelPart ribarmR3;
	private final ModelPart ribarmR1;
	private final ModelPart ribarmL1;
	private final ModelPart bodyrib2;
	private final ModelPart rib3;
	private final ModelPart bodyrib3;
	private final ModelPart body;
	private final ModelPart rib2;
	private final ModelPart ribarmL2;
	private final ModelPart bodyrib1;
	private final ModelPart rib1_1;
	private final ModelPart rib2_1;
	private final ModelPart ribarmL3;
	private final ModelPart ribarmR2;

	public ConvertedEntityRibrexModel(ModelPart root) {
		this.root = root;
		this.rib1 = root.getChild("rib1");
		this.legl = root.getChild("legl");
		this.legr = root.getChild("legr");
		this.rib3_1 = root.getChild("rib3_1");
		this.ribarmR3 = root.getChild("ribarmR3");
		this.ribarmR1 = root.getChild("ribarmR1");
		this.ribarmL1 = root.getChild("ribarmL1");
		this.bodyrib2 = root.getChild("bodyrib2");
		this.rib3 = root.getChild("rib3");
		this.bodyrib3 = root.getChild("bodyrib3");
		this.body = root.getChild("body");
		this.rib2 = root.getChild("rib2");
		this.ribarmL2 = root.getChild("ribarmL2");
		this.bodyrib1 = root.getChild("bodyrib1");
		this.rib1_1 = root.getChild("rib1_1");
		this.rib2_1 = root.getChild("rib2_1");
		this.ribarmL3 = root.getChild("ribarmL3");
		this.ribarmR2 = root.getChild("ribarmR2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rib1 = partdefinition.addOrReplaceChild("rib1",
				CubeListBuilder.create().texOffs(35, 0).addBox(-3.0F, -2.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 4.0F, 0.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.5F, 12.0F, 4.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 12.0F, 4.0F));

		PartDefinition rib3_1 = partdefinition.addOrReplaceChild("rib3_1",
				CubeListBuilder.create().texOffs(35, 0).addBox(-3.0F, -2.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 11.5F, 3.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition ribarmR3 = partdefinition.addOrReplaceChild("ribarmR3",
				CubeListBuilder.create().texOffs(35, 10).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 11.5F, -1.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition ribarmR1 = partdefinition.addOrReplaceChild("ribarmR1",
				CubeListBuilder.create().texOffs(35, 10).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 4.0F, -4.5F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition ribarmL1 = partdefinition.addOrReplaceChild("ribarmL1",
				CubeListBuilder.create().texOffs(35, 10).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 4.0F, -4.5F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition bodyrib2 = partdefinition.addOrReplaceChild("bodyrib2",
				CubeListBuilder.create().texOffs(0, 18).addBox(-6.0F, -1.5F, -1.5F, 12.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.5F, 2.0F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition rib3 = partdefinition.addOrReplaceChild("rib3",
				CubeListBuilder.create().texOffs(35, 0).addBox(-3.0F, -2.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 11.5F, 3.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition bodyrib3 = partdefinition.addOrReplaceChild("bodyrib3",
				CubeListBuilder.create().texOffs(0, 18).addBox(-6.0F, -1.5F, -1.5F, 12.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 3.5F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 0).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 0.0F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition rib2 = partdefinition.addOrReplaceChild("rib2",
				CubeListBuilder.create().texOffs(35, 0).addBox(-3.0F, -2.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 7.5F, 1.5F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition ribarmL2 = partdefinition.addOrReplaceChild("ribarmL2",
				CubeListBuilder.create().texOffs(35, 10).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 7.5F, -3.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition bodyrib1 = partdefinition.addOrReplaceChild("bodyrib1",
				CubeListBuilder.create().texOffs(0, 18).addBox(-6.0F, -1.5F, -1.5F, 12.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.8F, 0.5F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition rib1_1 = partdefinition.addOrReplaceChild("rib1_1",
				CubeListBuilder.create().texOffs(35, 0).addBox(-3.0F, -2.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 4.0F, 0.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition rib2_1 = partdefinition.addOrReplaceChild("rib2_1",
				CubeListBuilder.create().texOffs(35, 0).addBox(-3.0F, -2.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 7.5F, 1.5F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition ribarmL3 = partdefinition.addOrReplaceChild("ribarmL3",
				CubeListBuilder.create().texOffs(35, 10).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 11.5F, -1.0F, -1.2217305F, 0.0F, 0.0F));

		PartDefinition ribarmR2 = partdefinition.addOrReplaceChild("ribarmR2",
				CubeListBuilder.create().texOffs(35, 10).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 7.5F, -3.0F, -1.2217305F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityRibrexModelAnimation.ConvertedEntityRibrexModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityRibrexModelAnimation.ConvertedEntityRibrexModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rib1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib3_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ribarmR3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ribarmR1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ribarmL1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyrib2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyrib3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ribarmL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyrib1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib1_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib2_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ribarmL3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ribarmR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
