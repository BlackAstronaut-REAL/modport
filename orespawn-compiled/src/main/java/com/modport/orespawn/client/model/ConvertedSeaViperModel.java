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

public class ConvertedSeaViperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_sea_viper_model"), "main");
	private final ModelPart TailTip;
	private final ModelPart Neck;
	private final ModelPart tBase;
	private final ModelPart t2;
	private final ModelPart t3;
	private final ModelPart t4;
	private final ModelPart t5;
	private final ModelPart t6;
	private final ModelPart t7;
	private final ModelPart t8;
	private final ModelPart t9;
	private final ModelPart t10;
	private final ModelPart t12;
	private final ModelPart t11;
	private final ModelPart t13;
	private final ModelPart t14;
	private final ModelPart t15;
	private final ModelPart t16;
	private final ModelPart t17;
	private final ModelPart t18;
	private final ModelPart t19;
	private final ModelPart t20;
	private final ModelPart t21;
	private final ModelPart MouthBottom;
	private final ModelPart ToungBase;
	private final ModelPart MiddleTounge;
	private final ModelPart EyeRight;
	private final ModelPart EyeLeft;
	private final ModelPart MouthTop;
	private final ModelPart Head;
	private final ModelPart FangRight;
	private final ModelPart FangLeft;
	private final ModelPart ForkRight;
	private final ModelPart ForkLeft;

	public ConvertedSeaViperModel(ModelPart root) {
		this.root = root;
		this.TailTip = root.getChild("TailTip");
		this.Neck = root.getChild("Neck");
		this.tBase = root.getChild("tBase");
		this.t2 = root.getChild("t2");
		this.t3 = root.getChild("t3");
		this.t4 = root.getChild("t4");
		this.t5 = root.getChild("t5");
		this.t6 = root.getChild("t6");
		this.t7 = root.getChild("t7");
		this.t8 = root.getChild("t8");
		this.t9 = root.getChild("t9");
		this.t10 = root.getChild("t10");
		this.t12 = root.getChild("t12");
		this.t11 = root.getChild("t11");
		this.t13 = root.getChild("t13");
		this.t14 = root.getChild("t14");
		this.t15 = root.getChild("t15");
		this.t16 = root.getChild("t16");
		this.t17 = root.getChild("t17");
		this.t18 = root.getChild("t18");
		this.t19 = root.getChild("t19");
		this.t20 = root.getChild("t20");
		this.t21 = root.getChild("t21");
		this.MouthBottom = root.getChild("MouthBottom");
		this.ToungBase = root.getChild("ToungBase");
		this.MiddleTounge = root.getChild("MiddleTounge");
		this.EyeRight = root.getChild("EyeRight");
		this.EyeLeft = root.getChild("EyeLeft");
		this.MouthTop = root.getChild("MouthTop");
		this.Head = root.getChild("Head");
		this.FangRight = root.getChild("FangRight");
		this.FangLeft = root.getChild("FangLeft");
		this.ForkRight = root.getChild("ForkRight");
		this.ForkLeft = root.getChild("ForkLeft");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition TailTip = partdefinition.addOrReplaceChild("TailTip",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 20.0F, 152.0F, 0.0F, -0.6981317F, 0.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(60, 60).addBox(-4.0F, -4.0F, -10.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.5F, -1.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition tBase = partdefinition.addOrReplaceChild("tBase",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, -2.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition t2 = partdefinition.addOrReplaceChild("t2",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 5.0F, -1.0471981F, 0.0F, 0.0F));

		PartDefinition t3 = partdefinition.addOrReplaceChild("t3",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 8.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition t4 = partdefinition.addOrReplaceChild("t4",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 19.0F, 15.0F, -0.0872665F, 0.0F, 0.0F));

		PartDefinition t5 = partdefinition.addOrReplaceChild("t5",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 23.0F));

		PartDefinition t6 = partdefinition.addOrReplaceChild("t6",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 31.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition t7 = partdefinition.addOrReplaceChild("t7",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 20.0F, 38.0F, 0.0F, 0.6981317F, 0.0F));

		PartDefinition t8 = partdefinition.addOrReplaceChild("t8",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 20.0F, 44.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition t9 = partdefinition.addOrReplaceChild("t9",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, 20.0F, 52.0F));

		PartDefinition t10 = partdefinition.addOrReplaceChild("t10",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 20.0F, 60.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition t12 = partdefinition.addOrReplaceChild("t12",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 20.0F, 74.0F, 0.0F, -0.6981317F, 0.0F));

		PartDefinition t11 = partdefinition.addOrReplaceChild("t11",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 20.0F, 67.0F, 0.0F, -0.6981317F, 0.0F));

		PartDefinition t13 = partdefinition.addOrReplaceChild("t13",
				CubeListBuilder.create().texOffs(0, 31).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 20.0F, 80.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition t14 = partdefinition.addOrReplaceChild("t14",
				CubeListBuilder.create().texOffs(0, 51).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 7.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 20.0F, 88.0F));

		PartDefinition t15 = partdefinition.addOrReplaceChild("t15",
				CubeListBuilder.create().texOffs(0, 51).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 7.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 20.0F, 97.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition t16 = partdefinition.addOrReplaceChild("t16",
				CubeListBuilder.create().texOffs(0, 51).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 7.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 20.0F, 105.0F, 0.0F, 0.6981317F, 0.0F));

		PartDefinition t17 = partdefinition.addOrReplaceChild("t17",
				CubeListBuilder.create().texOffs(0, 70).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 20.0F, 112.0F, 0.0F, 0.6981317F, 0.0F));

		PartDefinition t18 = partdefinition.addOrReplaceChild("t18",
				CubeListBuilder.create().texOffs(0, 70).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 20.0F, 119.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition t19 = partdefinition.addOrReplaceChild("t19",
				CubeListBuilder.create().texOffs(0, 70).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, 20.0F, 127.0F));

		PartDefinition t20 = partdefinition.addOrReplaceChild("t20",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 20.0F, 136.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition t21 = partdefinition.addOrReplaceChild("t21",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 20.0F, 145.0F, 0.0F, -0.6981317F, 0.0F));

		PartDefinition MouthBottom = partdefinition.addOrReplaceChild("MouthBottom",
				CubeListBuilder.create().texOffs(58, 78).addBox(-4.0F, 0.0F, -12.0F, 8.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, -10.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition ToungBase = partdefinition.addOrReplaceChild("ToungBase",
				CubeListBuilder.create().texOffs(70, 17).addBox(-1.0F, -2.0F, -11.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition MiddleTounge = partdefinition.addOrReplaceChild("MiddleTounge",
				CubeListBuilder.create().texOffs(70, 10).addBox(-1.0F, -1.0F, -17.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition EyeRight = partdefinition.addOrReplaceChild("EyeRight",
				CubeListBuilder.create().texOffs(96, 60).addBox(-7.0F, -7.0F, -3.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition EyeLeft = partdefinition.addOrReplaceChild("EyeLeft",
				CubeListBuilder.create().texOffs(50, 60).addBox(6.0F, -7.0F, -3.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition MouthTop = partdefinition.addOrReplaceChild("MouthTop",
				CubeListBuilder.create().texOffs(52, 24).addBox(-5.0F, -6.0F, -16.0F, 10.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -8.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(60, 46).addBox(-6.0F, -8.0F, -6.0F, 12.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -8.0F));

		PartDefinition FangRight = partdefinition.addOrReplaceChild("FangRight",
				CubeListBuilder.create().texOffs(92, 18).addBox(-4.0F, -3.0F, -15.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition FangLeft = partdefinition.addOrReplaceChild("FangLeft",
				CubeListBuilder.create().texOffs(60, 18).addBox(3.0F, -3.0F, -15.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition ForkRight = partdefinition.addOrReplaceChild("ForkRight",
				CubeListBuilder.create().texOffs(60, 3).addBox(6.0F, 0.6F, -21.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.0872665F, 0.4363323F, 0.0F));

		PartDefinition ForkLeft = partdefinition.addOrReplaceChild("ForkLeft",
				CubeListBuilder.create().texOffs(80, 3).addBox(-8.0F, 0.6F, -21.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -8.0F, 0.0872665F, -0.4363323F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedSeaViperModelAnimation.ConvertedSeaViperModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedSeaViperModelAnimation.ConvertedSeaViperModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.TailTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ToungBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MiddleTounge.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.EyeRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.EyeLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FangRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FangLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ForkRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ForkLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
