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

public class ConvertedEntityXScreacherModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_xscreacher_model"), "main");
	private final ModelPart mouth;
	private final ModelPart body;
	private final ModelPart eyesocket1;
	private final ModelPart eye1;
	private final ModelPart eye2;
	private final ModelPart eyesocket2;
	private final ModelPart eyesocket3;
	private final ModelPart eyesocket4;
	private final ModelPart eye3;
	private final ModelPart eye4;
	private final ModelPart wingl1;
	private final ModelPart wingl2;
	private final ModelPart wingl3;
	private final ModelPart wingr3;
	private final ModelPart wingr2;
	private final ModelPart wingr1;
	private final ModelPart body3;
	private final ModelPart body2;

	public ConvertedEntityXScreacherModel(ModelPart root) {
		this.root = root;
		this.mouth = root.getChild("mouth");
		this.body = root.getChild("body");
		this.eyesocket1 = root.getChild("eyesocket1");
		this.eye1 = root.getChild("eye1");
		this.eye2 = root.getChild("eye2");
		this.eyesocket2 = root.getChild("eyesocket2");
		this.eyesocket3 = root.getChild("eyesocket3");
		this.eyesocket4 = root.getChild("eyesocket4");
		this.eye3 = root.getChild("eye3");
		this.eye4 = root.getChild("eye4");
		this.wingl1 = root.getChild("wingl1");
		this.wingl2 = root.getChild("wingl2");
		this.wingl3 = root.getChild("wingl3");
		this.wingr3 = root.getChild("wingr3");
		this.wingr2 = root.getChild("wingr2");
		this.wingr1 = root.getChild("wingr1");
		this.body3 = root.getChild("body3");
		this.body2 = root.getChild("body2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(0, 32).addBox(-5.0F, -5.0F, -3.0F, 10.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -3.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -5.0F, 0.0F, 10.0F, 10.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(20, 52).addBox(-5.0F, -6.0F, 4.0F, 10.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(28, 45).addBox(-4.0F, -6.0F, 0.0F, 3.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(28, 45).addBox(1.0F, -6.0F, 0.0F, 3.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(10, 1).addBox(-6.0F, -6.0F, 5.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 1).addBox(-6.0F, -6.0F, 13.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 1).addBox(5.0F, -6.0F, 13.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 1).addBox(5.0F, -6.0F, 5.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(41, 14).addBox(6.0F, -5.0F, 2.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 15).addBox(5.0F, -5.0F, 1.0F, 4.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 15).mirror().addBox(-9.0F, -5.0F, 1.0F, 4.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 15).addBox(5.0F, 2.0F, 1.0F, 4.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 15).mirror().addBox(-9.0F, 2.0F, 1.0F, 4.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(41, 14).mirror().addBox(-7.0F, -5.0F, 2.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(28, 32).addBox(-5.0F, -16.0F, 14.0F, 10.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -3.0F));

		PartDefinition eyesocket1 = partdefinition.addOrReplaceChild("eyesocket1",
				CubeListBuilder.create().texOffs(0, 7).addBox(-2.0F, -3.5F, 0.5F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, 11.0F, -3.0F));

		PartDefinition eye1 = partdefinition.addOrReplaceChild("eye1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -3.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(6.5F, 11.0F, -3.0F));

		PartDefinition eye2 = partdefinition.addOrReplaceChild("eye2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -3.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, 11.0F, -3.0F));

		PartDefinition eyesocket2 = partdefinition.addOrReplaceChild("eyesocket2",
				CubeListBuilder.create().texOffs(0, 7).mirror().addBox(-2.0F, -3.5F, 0.5F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(6.5F, 11.0F, -3.0F));

		PartDefinition eyesocket3 = partdefinition.addOrReplaceChild("eyesocket3",
				CubeListBuilder.create().texOffs(0, 7).mirror().addBox(-2.0F, -3.5F, 0.5F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(6.5F, 16.0F, -3.0F));

		PartDefinition eyesocket4 = partdefinition.addOrReplaceChild("eyesocket4",
				CubeListBuilder.create().texOffs(0, 7).addBox(-2.0F, -3.5F, 0.5F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, 16.0F, -3.0F));

		PartDefinition eye3 = partdefinition.addOrReplaceChild("eye3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -3.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, 16.0F, -3.0F));

		PartDefinition eye4 = partdefinition.addOrReplaceChild("eye4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -3.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(6.5F, 16.0F, -3.0F));

		PartDefinition wingl1 = partdefinition.addOrReplaceChild("wingl1",
				CubeListBuilder.create().texOffs(51, 0).addBox(0.0F, 0.0F, -5.0F, 12.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 15.0F, 5.0F));

		PartDefinition wingl2 = partdefinition.addOrReplaceChild("wingl2",
				CubeListBuilder.create().texOffs(51, 20).addBox(0.0F, 0.0F, -5.0F, 9.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 12.0F, 5.0F));

		PartDefinition wingl3 = partdefinition.addOrReplaceChild("wingl3",
				CubeListBuilder.create().texOffs(52, 39).addBox(0.0F, 0.0F, -5.0F, 6.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 9.0F, 5.0F));

		PartDefinition wingr3 = partdefinition.addOrReplaceChild("wingr3",
				CubeListBuilder.create().texOffs(52, 39).mirror().addBox(-6.0F, 0.0F, -5.0F, 6.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.5F, 9.0F, 5.0F));

		PartDefinition wingr2 = partdefinition.addOrReplaceChild("wingr2",
				CubeListBuilder.create().texOffs(51, 20).mirror().addBox(-9.0F, 0.0F, -5.0F, 9.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.5F, 12.0F, 5.0F));

		PartDefinition wingr1 = partdefinition.addOrReplaceChild("wingr1",
				CubeListBuilder.create().texOffs(51, 0).mirror().addBox(-12.0F, 0.0F, -5.0F, 12.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.5F, 15.0F, 5.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(45, 1).addBox(-3.0F, -3.0F, 26.0F, 6.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -3.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 46).addBox(-4.0F, -4.0F, 20.0F, 8.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 46).addBox(2.0F, -8.0F, 22.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 41).addBox(2.0F, -9.0F, 15.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(45, 41).addBox(-3.0F, -9.0F, 15.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(107, 20).addBox(-6.0F, -5.0F, 14.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(103, 35).addBox(-7.0F, -6.0F, 20.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(103, 35).addBox(4.0F, -6.0F, 20.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(107, 20).addBox(5.0F, -5.0F, 14.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 46).addBox(-3.0F, -8.0F, 22.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 46).addBox(-3.0F, -11.0F, 15.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(0, 46).addBox(2.0F, -11.0F, 15.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(92, 3).addBox(-4.0F, -4.0F, 21.0F, 8.0F, 9.0F, 3.0F, new CubeDeformation(0.2F)), PartPose.offset(0.0F, 12.0F, -3.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityXScreacherModelAnimation.ConvertedEntityXScreacherModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyesocket1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyesocket2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyesocket3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyesocket4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
