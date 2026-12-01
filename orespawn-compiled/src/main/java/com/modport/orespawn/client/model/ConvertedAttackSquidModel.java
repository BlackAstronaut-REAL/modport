package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedAttackSquidModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_attack_squid_model"), "main");
	private final ModelPart tent1;
	private final ModelPart tent2;
	private final ModelPart tent3;
	private final ModelPart tent4;
	private final ModelPart tent5;
	private final ModelPart tent6;
	private final ModelPart tent7;
	private final ModelPart body;
	private final ModelPart tent8;

	public ConvertedAttackSquidModel(ModelPart root) {
		this.root = root;
		this.tent1 = root.getChild("tent1");
		this.tent2 = root.getChild("tent2");
		this.tent3 = root.getChild("tent3");
		this.tent4 = root.getChild("tent4");
		this.tent5 = root.getChild("tent5");
		this.tent6 = root.getChild("tent6");
		this.tent7 = root.getChild("tent7");
		this.body = root.getChild("body");
		this.tent8 = root.getChild("tent8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition tent1 = partdefinition.addOrReplaceChild("tent1",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, -1.0F, -0.9250245F, -1.745329F, 0.0F));

		PartDefinition tent2 = partdefinition.addOrReplaceChild("tent2",
				CubeListBuilder.create().texOffs(0, 18).addBox(-8.0F, -1.0F, -1.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, -3.0F, -0.1745329F, -0.6632251F, -0.2443461F));

		PartDefinition tent3 = partdefinition.addOrReplaceChild("tent3",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 15.0F, -4.0F, -1.134464F, 0.3316126F, 0.0F));

		PartDefinition tent4 = partdefinition.addOrReplaceChild("tent4",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 15.0F, -1.0F, 0.5585054F, -1.692969F, 0.0F));

		PartDefinition tent5 = partdefinition.addOrReplaceChild("tent5",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 15.0F, 3.0F, 0.5410521F, 0.2268928F, 0.0F));

		PartDefinition tent6 = partdefinition.addOrReplaceChild("tent6",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, 2.0F, -0.418879F, -0.6806784F, 0.0F));

		PartDefinition tent7 = partdefinition.addOrReplaceChild("tent7",
				CubeListBuilder.create().texOffs(0, 18).addBox(0.0F, -1.0F, -1.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 15.0F, 1.0F, -0.1919862F, -0.6632251F, 0.418879F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -10.0F, -4.0F, 8.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -1.0F, -0.1919862F, -0.6806784F, 0.0F));

		PartDefinition tent8 = partdefinition.addOrReplaceChild("tent8",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, -1.0F, -8.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 15.0F, -4.0F, 0.1919862F, -0.6806784F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedAttackSquidModelAnimation.ConvertedAttackSquidModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.tent1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tent8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
