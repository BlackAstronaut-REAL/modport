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

public class ConvertedTRexModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_trex_model"), "main");
	private final ModelPart Shape18;
	private final ModelPart Shape19;
	private final ModelPart Shape20;
	private final ModelPart Shape21;
	private final ModelPart Shape1;
	private final ModelPart Shape2;
	private final ModelPart Shape3;
	private final ModelPart Shape4;
	private final ModelPart Shape5;
	private final ModelPart Shape6;
	private final ModelPart jaw;
	private final ModelPart leftleg;
	private final ModelPart leftleg2;
	private final ModelPart leftleg3;
	private final ModelPart Shape11;
	private final ModelPart rightleg;
	private final ModelPart rightleg2;
	private final ModelPart rightleg3;
	private final ModelPart leftleg4;
	private final ModelPart rightleg4;
	private final ModelPart Shape17;
	private final ModelPart TailExtension;
	private final ModelPart Spine1;
	private final ModelPart Spine2;
	private final ModelPart Spine3;
	private final ModelPart Spine4;
	private final ModelPart Spine5;

	public ConvertedTRexModel(ModelPart root) {
		this.root = root;
		this.Shape18 = root.getChild("Shape18");
		this.Shape19 = root.getChild("Shape19");
		this.Shape20 = root.getChild("Shape20");
		this.Shape21 = root.getChild("Shape21");
		this.Shape1 = root.getChild("Shape1");
		this.Shape2 = root.getChild("Shape2");
		this.Shape3 = root.getChild("Shape3");
		this.Shape4 = root.getChild("Shape4");
		this.Shape5 = root.getChild("Shape5");
		this.Shape6 = root.getChild("Shape6");
		this.jaw = root.getChild("jaw");
		this.leftleg = root.getChild("leftleg");
		this.leftleg2 = root.getChild("leftleg2");
		this.leftleg3 = root.getChild("leftleg3");
		this.Shape11 = root.getChild("Shape11");
		this.rightleg = root.getChild("rightleg");
		this.rightleg2 = root.getChild("rightleg2");
		this.rightleg3 = root.getChild("rightleg3");
		this.leftleg4 = root.getChild("leftleg4");
		this.rightleg4 = root.getChild("rightleg4");
		this.Shape17 = root.getChild("Shape17");
		this.TailExtension = root.getChild("TailExtension");
		this.Spine1 = root.getChild("Spine1");
		this.Spine2 = root.getChild("Spine2");
		this.Spine3 = root.getChild("Spine3");
		this.Spine4 = root.getChild("Spine4");
		this.Spine5 = root.getChild("Spine5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Shape18 = partdefinition.addOrReplaceChild("Shape18",
				CubeListBuilder.create().texOffs(91, 114).addBox(0.0F, 0.0F, 0.0F, 2.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.3F, -25.0F, -23.0F, 0.5759587F, 0.0F, 0.5585054F));

		PartDefinition Shape19 = partdefinition.addOrReplaceChild("Shape19",
				CubeListBuilder.create().texOffs(71, 114).addBox(0.0F, 0.0F, 0.0F, 2.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -24.0F, -23.0F, 0.5759587F, 0.0F, -0.5585054F));

		PartDefinition Shape20 = partdefinition.addOrReplaceChild("Shape20",
				CubeListBuilder.create().texOffs(91, 30).addBox(0.0F, 0.0F, 0.0F, 2.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -8.0F, -6.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition Shape21 = partdefinition.addOrReplaceChild("Shape21",
				CubeListBuilder.create().texOffs(93, 46).addBox(-2.0F, 0.0F, 0.0F, 2.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -8.0F, -6.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition Shape1 = partdefinition.addOrReplaceChild("Shape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.0F, 0.0F, 0.0F, 10.0F, 18.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, -19.0F, -8.0F));

		PartDefinition Shape2 = partdefinition.addOrReplaceChild("Shape2",
				CubeListBuilder.create().texOffs(62, 0).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 11.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, -19.0F, 23.0F));

		PartDefinition Shape3 = partdefinition.addOrReplaceChild("Shape3",
				CubeListBuilder.create().texOffs(10, 54).addBox(-3.0F, 0.0F, 0.0F, 7.0F, 7.0F, 25.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -19.0F, 34.0F));

		PartDefinition Shape4 = partdefinition.addOrReplaceChild("Shape4",
				CubeListBuilder.create().texOffs(68, 88).addBox(-5.0F, 0.0F, 0.0F, 8.0F, 9.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.5F, -25.0F, -16.0F, -0.4014257F, 0.0F, 0.0F));

		PartDefinition Shape5 = partdefinition.addOrReplaceChild("Shape5",
				CubeListBuilder.create().texOffs(75, 65).addBox(0.0F, 0.0F, 0.0F, 9.0F, 9.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -25.0F, -27.0F));

		PartDefinition Shape6 = partdefinition.addOrReplaceChild("Shape6",
				CubeListBuilder.create().texOffs(0, 50).addBox(0.0F, 0.0F, 0.0F, 7.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, -25.0F, -36.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(0, 86).addBox(-5.0F, 0.0F, -10.0F, 7.0F, 1.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -15.0F, -24.0F, 0.5201081F, 0.0F, 0.0F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 16.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -10.0F, 11.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition leftleg2 = partdefinition.addOrReplaceChild("leftleg2",
				CubeListBuilder.create().texOffs(0, 106).addBox(-1.0F, 12.0F, -8.0F, 3.0F, 15.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -10.0F, 11.0F, 0.5061455F, 0.0F, 0.0F));

		PartDefinition leftleg3 = partdefinition.addOrReplaceChild("leftleg3",
				CubeListBuilder.create().texOffs(112, 89).addBox(-1.0F, 19.0F, 16.0F, 3.0F, 9.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -10.0F, 11.0F, -0.4014257F, 0.0F, 0.0F));

		PartDefinition Shape11 = partdefinition.addOrReplaceChild("Shape11",
				CubeListBuilder.create().texOffs(0, 72).addBox(0.0F, 0.0F, 0.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -5.0F, -3.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(54, 51).addBox(0.0F, 0.0F, 0.0F, 3.0F, 16.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -10.0F, 11.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition rightleg2 = partdefinition.addOrReplaceChild("rightleg2",
				CubeListBuilder.create().texOffs(23, 106).addBox(0.0F, 12.0F, -8.0F, 3.0F, 15.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -10.0F, 11.0F, 0.5061455F, 0.0F, 0.0F));

		PartDefinition rightleg3 = partdefinition.addOrReplaceChild("rightleg3",
				CubeListBuilder.create().texOffs(70, 90).addBox(0.0F, 19.0F, 16.0F, 3.0F, 9.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -10.0F, 11.0F, -0.4014257F, 0.0F, 0.0F));

		PartDefinition leftleg4 = partdefinition.addOrReplaceChild("leftleg4",
				CubeListBuilder.create().texOffs(42, 113).addBox(-1.0F, 31.0F, -1.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -10.0F, 11.0F));

		PartDefinition rightleg4 = partdefinition.addOrReplaceChild("rightleg4",
				CubeListBuilder.create().texOffs(44, 93).addBox(0.0F, 31.0F, -1.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, -10.0F, 11.0F));

		PartDefinition Shape17 = partdefinition.addOrReplaceChild("Shape17",
				CubeListBuilder.create().texOffs(112, 60).addBox(-2.0F, 0.0F, 0.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -3.5333331F, -3.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition TailExtension = partdefinition.addOrReplaceChild("TailExtension",
				CubeListBuilder.create().texOffs(0, 10).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -19.0F, 59.0F));

		PartDefinition Spine1 = partdefinition.addOrReplaceChild("Spine1",
				CubeListBuilder.create().texOffs(73, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -21.0F, 0.0F));

		PartDefinition Spine2 = partdefinition.addOrReplaceChild("Spine2",
				CubeListBuilder.create().texOffs(73, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, -21.0F, 6.0F));

		PartDefinition Spine3 = partdefinition.addOrReplaceChild("Spine3",
				CubeListBuilder.create().texOffs(73, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, -21.0F, 12.0F));

		PartDefinition Spine4 = partdefinition.addOrReplaceChild("Spine4",
				CubeListBuilder.create().texOffs(73, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, -24.0F, -9.0F, -0.4014257F, 0.0F, 0.0F));

		PartDefinition Spine5 = partdefinition.addOrReplaceChild("Spine5",
				CubeListBuilder.create().texOffs(73, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, -26.0F, -14.0F, -0.4014257F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedTRexModelAnimation.ConvertedTRexModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedTRexModelAnimation.ConvertedTRexModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Shape18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailExtension.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
