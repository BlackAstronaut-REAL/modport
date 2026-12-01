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

public class ConvertedCryolophosaurusModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cryolophosaurus_model"), "main");
	private final ModelPart Shape1;
	private final ModelPart Shape2;
	private final ModelPart Shape3;
	private final ModelPart jaw;
	private final ModelPart Shape5;
	private final ModelPart Shape6;
	private final ModelPart Shape7;
	private final ModelPart Shape8;
	private final ModelPart Shape9;
	private final ModelPart rightleg;
	private final ModelPart Shape11;
	private final ModelPart rightleg2;
	private final ModelPart rightleg3;
	private final ModelPart rightleg4;
	private final ModelPart leftleg;
	private final ModelPart Shape16;
	private final ModelPart Shape17;
	private final ModelPart leftleg2;
	private final ModelPart leftleg3;
	private final ModelPart leftleg4;

	public ConvertedCryolophosaurusModel(ModelPart root) {
		this.root = root;
		this.Shape1 = root.getChild("Shape1");
		this.Shape2 = root.getChild("Shape2");
		this.Shape3 = root.getChild("Shape3");
		this.jaw = root.getChild("jaw");
		this.Shape5 = root.getChild("Shape5");
		this.Shape6 = root.getChild("Shape6");
		this.Shape7 = root.getChild("Shape7");
		this.Shape8 = root.getChild("Shape8");
		this.Shape9 = root.getChild("Shape9");
		this.rightleg = root.getChild("rightleg");
		this.Shape11 = root.getChild("Shape11");
		this.rightleg2 = root.getChild("rightleg2");
		this.rightleg3 = root.getChild("rightleg3");
		this.rightleg4 = root.getChild("rightleg4");
		this.leftleg = root.getChild("leftleg");
		this.Shape16 = root.getChild("Shape16");
		this.Shape17 = root.getChild("Shape17");
		this.leftleg2 = root.getChild("leftleg2");
		this.leftleg3 = root.getChild("leftleg3");
		this.leftleg4 = root.getChild("leftleg4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Shape1 = partdefinition.addOrReplaceChild("Shape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 9.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Shape2 = partdefinition.addOrReplaceChild("Shape2",
				CubeListBuilder.create().texOffs(53, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -2.0F, -7.0F, -0.2268928F, 0.0F, 0.0F));

		PartDefinition Shape3 = partdefinition.addOrReplaceChild("Shape3",
				CubeListBuilder.create().texOffs(0, 41).addBox(0.0F, 0.0F, 0.0F, 6.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -2.0F, -15.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(0, 30).addBox(0.0F, 0.0F, 0.0F, 4.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 1.0F, -8.0F, -1.256637F, 0.0F, 0.0F));

		PartDefinition Shape5 = partdefinition.addOrReplaceChild("Shape5",
				CubeListBuilder.create().texOffs(91, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 0.0F, 18.0F));

		PartDefinition Shape6 = partdefinition.addOrReplaceChild("Shape6",
				CubeListBuilder.create().texOffs(36, 31).addBox(0.0F, 0.0F, 0.0F, 4.0F, 4.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 0.0F, 25.0F));

		PartDefinition Shape7 = partdefinition.addOrReplaceChild("Shape7",
				CubeListBuilder.create().texOffs(43, 8).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 8.0F, 0.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition Shape8 = partdefinition.addOrReplaceChild("Shape8",
				CubeListBuilder.create().texOffs(9, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 11.0F, 1.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition Shape9 = partdefinition.addOrReplaceChild("Shape9",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -4.0F, -9.0F, -0.9424778F, 0.0F, 0.0F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(0, 58).addBox(0.0F, 0.0F, 0.0F, 2.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 2.0F, 12.0F, -0.2792527F, 0.0F, 0.0F));

		PartDefinition Shape11 = partdefinition.addOrReplaceChild("Shape11",
				CubeListBuilder.create().texOffs(39, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, -1.0F, -18.0F));

		PartDefinition rightleg2 = partdefinition.addOrReplaceChild("rightleg2",
				CubeListBuilder.create().texOffs(0, 77).addBox(0.0F, 7.0F, -5.0F, 2.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 2.0F, 12.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition rightleg3 = partdefinition.addOrReplaceChild("rightleg3",
				CubeListBuilder.create().texOffs(35, 31).addBox(0.0F, 10.0F, 12.0F, 2.0F, 7.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 2.0F, 12.0F, -0.6806784F, 0.0F, 0.0F));

		PartDefinition rightleg4 = partdefinition.addOrReplaceChild("rightleg4",
				CubeListBuilder.create().texOffs(68, 55).addBox(0.0F, 20.0F, -5.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 2.0F, 12.0F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(22, 58).addBox(0.0F, 0.0F, 0.0F, 2.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 2.0F, 12.0F, -0.2792527F, 0.0F, 0.0F));

		PartDefinition Shape16 = partdefinition.addOrReplaceChild("Shape16",
				CubeListBuilder.create().texOffs(0, 8).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 8.0F, 0.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition Shape17 = partdefinition.addOrReplaceChild("Shape17",
				CubeListBuilder.create().texOffs(9, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 11.0F, 1.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition leftleg2 = partdefinition.addOrReplaceChild("leftleg2",
				CubeListBuilder.create().texOffs(16, 77).addBox(0.0F, 7.0F, -5.0F, 2.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 2.0F, 12.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition leftleg3 = partdefinition.addOrReplaceChild("leftleg3",
				CubeListBuilder.create().texOffs(67, 31).addBox(0.0F, 10.0F, 12.0F, 2.0F, 7.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 2.0F, 12.0F, -0.6806784F, 0.0F, 0.0F));

		PartDefinition leftleg4 = partdefinition.addOrReplaceChild("leftleg4",
				CubeListBuilder.create().texOffs(47, 56).addBox(0.0F, 20.0F, -5.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 2.0F, 12.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedCryolophosaurusModelAnimation.ConvertedCryolophosaurusModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedCryolophosaurusModelAnimation.ConvertedCryolophosaurusModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Shape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
