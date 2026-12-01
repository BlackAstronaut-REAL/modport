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

public class ConvertedEntityPickleManModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_pickle_man_model"), "main");
	private final ModelPart Body;
	private final ModelPart Body_r1;
	private final ModelPart LeftArm;
	private final ModelPart LeftArm_r1;
	private final ModelPart LeftArm_r2;
	private final ModelPart LeftLeg;
	private final ModelPart RightLeg;
	private final ModelPart RightArm;
	private final ModelPart LeftArm_r3;
	private final ModelPart LeftArm_r4;

	public ConvertedEntityPickleManModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Body_r1 = this.Body.getChild("Body_r1");
		this.LeftArm = root.getChild("LeftArm");
		this.LeftArm_r1 = this.LeftArm.getChild("LeftArm_r1");
		this.LeftArm_r2 = this.LeftArm.getChild("LeftArm_r2");
		this.LeftLeg = root.getChild("LeftLeg");
		this.RightLeg = root.getChild("RightLeg");
		this.RightArm = root.getChild("RightArm");
		this.LeftArm_r3 = this.RightArm.getChild("LeftArm_r3");
		this.LeftArm_r4 = this.RightArm.getChild("LeftArm_r4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -13.0F, -3.0F, 8.0F, 12.0F, 8.0F, new CubeDeformation(-0.1F)).texOffs(36, 0).addBox(-3.5F, -14.0F, -2.5F, 7.0F, 2.0F, 7.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.0F, -1.0F, 0.0F));

		PartDefinition Body_r1 = Body.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(36, 9).addBox(-3.5F, 9.0F, -3.5F, 7.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 45).addBox(-4.0F, -4.0F, -3.9000001F, 8.0F, 10.0F, 7.0F, new CubeDeformation(1.0F)).texOffs(0, 21).addBox(-4.0F, -5.0F, -4.0F, 8.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(46, 25).mirror().addBox(-2.0F, -2.0F, -2.5F, 4.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, -3.0F, 0.0F));

		PartDefinition LeftArm_r1 = LeftArm.addOrReplaceChild("LeftArm_r1",
				CubeListBuilder.create().texOffs(32, 52).mirror().addBox(0.0F, 6.0F, 1.5F, 3.0F, 9.0F, 3.0F, new CubeDeformation(-0.3F)).mirror(false), PartPose.offsetAndRotation(0.5F, 4.0F, 0.0F, -0.4363F, 0.0F, -0.7854F));

		PartDefinition LeftArm_r2 = LeftArm.addOrReplaceChild("LeftArm_r2",
				CubeListBuilder.create().texOffs(52, 33).mirror().addBox(0.0F, -4.0F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.5F, 4.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(24, 0).mirror().addBox(-1.0F, -1.0F, -1.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(32, 17).mirror().addBox(-1.0F, 4.0F, -1.5F, 3.0F, 11.0F, 3.0F, new CubeDeformation(-0.2F)).mirror(false).texOffs(44, 17).mirror().addBox(-1.0F, 14.0F, -6.5F, 3.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.9000001F, 9.0F, 0.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(42, 46).addBox(-2.0F, -1.0F, -1.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.2F)).texOffs(52, 33).addBox(-2.0F, 4.0F, -1.5F, 3.0F, 11.0F, 3.0F, new CubeDeformation(-0.2F)).texOffs(44, 17).addBox(-2.0F, 14.0F, -6.5F, 3.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.9000001F, 9.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(46, 56).addBox(-2.0F, -2.0F, -2.5F, 4.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -3.0F, 0.0F));

		PartDefinition LeftArm_r3 = RightArm.addOrReplaceChild("LeftArm_r3",
				CubeListBuilder.create().texOffs(32, 52).addBox(-3.0F, 6.0F, 1.5F, 3.0F, 9.0F, 3.0F, new CubeDeformation(-0.3F)), PartPose.offsetAndRotation(-0.5F, 4.0F, 0.0F, -0.4363F, 0.0F, 0.7854F));

		PartDefinition LeftArm_r4 = RightArm.addOrReplaceChild("LeftArm_r4",
				CubeListBuilder.create().texOffs(32, 31).addBox(-3.0F, -4.0F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 4.0F, 0.0F, 0.0F, 0.0F, 0.7854F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityPickleManModelAnimation.ConvertedEntityPickleManModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
