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

public class ConvertedEntityScreamerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_screamer_model"), "main");
	private final ModelPart Body;
	private final ModelPart WingLeft;
	private final ModelPart WingRight;
	private final ModelPart Pincer1;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Pincer2;
	private final ModelPart Body_r3;
	private final ModelPart Body_r4;
	private final ModelPart Pincer3;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;
	private final ModelPart ArmLeft;
	private final ModelPart Body_r7;
	private final ModelPart Body_r8;
	private final ModelPart Body_r9;
	private final ModelPart ArmRight;
	private final ModelPart Body_r10;
	private final ModelPart Body_r11;
	private final ModelPart Body_r12;

	public ConvertedEntityScreamerModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.WingLeft = this.Body.getChild("WingLeft");
		this.WingRight = this.Body.getChild("WingRight");
		this.Pincer1 = this.Body.getChild("Pincer1");
		this.Body_r1 = this.Pincer1.getChild("Body_r1");
		this.Body_r2 = this.Pincer1.getChild("Body_r2");
		this.Pincer2 = this.Body.getChild("Pincer2");
		this.Body_r3 = this.Pincer2.getChild("Body_r3");
		this.Body_r4 = this.Pincer2.getChild("Body_r4");
		this.Pincer3 = this.Body.getChild("Pincer3");
		this.Body_r5 = this.Pincer3.getChild("Body_r5");
		this.Body_r6 = this.Pincer3.getChild("Body_r6");
		this.ArmLeft = this.Body.getChild("ArmLeft");
		this.Body_r7 = this.ArmLeft.getChild("Body_r7");
		this.Body_r8 = this.ArmLeft.getChild("Body_r8");
		this.Body_r9 = this.ArmLeft.getChild("Body_r9");
		this.ArmRight = this.Body.getChild("ArmRight");
		this.Body_r10 = this.ArmRight.getChild("Body_r10");
		this.Body_r11 = this.ArmRight.getChild("Body_r11");
		this.Body_r12 = this.ArmRight.getChild("Body_r12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -10.0F, 12.0F, 9.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 5.0F));

		PartDefinition WingLeft = Body.addOrReplaceChild("WingLeft",
				CubeListBuilder.create().texOffs(22, 43).addBox(0.0F, 0.0F, -10.0F, 33.0F, 1.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 1.0F, 0.0F));

		PartDefinition WingRight = Body.addOrReplaceChild("WingRight",
				CubeListBuilder.create().texOffs(22, 43).mirror().addBox(-33.0F, 0.0F, -10.0F, 33.0F, 1.0F, 20.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-6.0F, 1.0F, 0.0F));

		PartDefinition Pincer1 = Body.addOrReplaceChild("Pincer1",
				CubeListBuilder.create().texOffs(96, 0).addBox(-4.0F, -9.0F, -4.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 5.0F));

		PartDefinition Body_r1 = Pincer1.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(46, 0).addBox(-4.0F, -4.5F, -7.0F, 8.0F, 11.0F, 8.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, -13.5F, 0.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition Body_r2 = Pincer1.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(118, 18).addBox(-4.0F, -32.0F, 6.0F, 3.0F, 12.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(118, 18).addBox(1.0F, -32.0F, 6.0F, 3.0F, 12.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(71, 12).addBox(-4.0F, -21.0F, 0.0F, 8.0F, 12.0F, 8.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, -5.5F, 0.0F, 0.7854F, 0.0F, 0.0F));

		PartDefinition Pincer2 = Body.addOrReplaceChild("Pincer2",
				CubeListBuilder.create().texOffs(96, 0).addBox(-4.0F, -9.0F, -4.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -3.0F, 4.0F, 0.0F, 0.0F, -0.9599F));

		PartDefinition Body_r3 = Pincer2.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(46, 0).addBox(-4.0F, -4.5F, -7.0F, 8.0F, 11.0F, 8.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, -13.5F, 0.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition Body_r4 = Pincer2.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(118, 18).addBox(-4.0F, -32.0F, 6.0F, 3.0F, 12.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(118, 18).addBox(1.0F, -32.0F, 6.0F, 3.0F, 12.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(71, 12).addBox(-4.0F, -21.0F, 0.0F, 8.0F, 12.0F, 8.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, -5.5F, 0.0F, 0.7854F, 0.0F, 0.0F));

		PartDefinition Pincer3 = Body.addOrReplaceChild("Pincer3",
				CubeListBuilder.create().texOffs(96, 0).mirror().addBox(-4.0F, -9.0F, -4.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.0F, -3.0F, 4.0F, 0.0F, 0.0F, 0.9599F));

		PartDefinition Body_r5 = Pincer3.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(46, 0).mirror().addBox(-4.0F, -4.5F, -7.0F, 8.0F, 11.0F, 8.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(0.0F, -13.5F, 0.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition Body_r6 = Pincer3.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(118, 18).mirror().addBox(1.0F, -32.0F, 6.0F, 3.0F, 12.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(118, 18).mirror().addBox(-4.0F, -32.0F, 6.0F, 3.0F, 12.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(71, 12).mirror().addBox(-4.0F, -21.0F, 0.0F, 8.0F, 12.0F, 8.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(0.0F, -5.5F, 0.0F, 0.7854F, 0.0F, 0.0F));

		PartDefinition ArmLeft = Body.addOrReplaceChild("ArmLeft",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 2.5F, 0.0F, -1.7453001F, 0.0F, 0.6109F));

		PartDefinition Body_r7 = ArmLeft.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(0, 34).addBox(8.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2182F));

		PartDefinition Body_r8 = ArmLeft.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(11, 35).addBox(5.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r9 = ArmLeft.addOrReplaceChild("Body_r9",
				CubeListBuilder.create().texOffs(15, 30).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(40, 29).addBox(4.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition ArmRight = Body.addOrReplaceChild("ArmRight",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-4.5F, 2.5F, 0.0F, -1.7453001F, 0.0F, -0.6109F));

		PartDefinition Body_r10 = ArmRight.addOrReplaceChild("Body_r10",
				CubeListBuilder.create().texOffs(0, 34).mirror().addBox(-11.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2182F));

		PartDefinition Body_r11 = ArmRight.addOrReplaceChild("Body_r11",
				CubeListBuilder.create().texOffs(11, 35).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r12 = ArmRight.addOrReplaceChild("Body_r12",
				CubeListBuilder.create().texOffs(15, 30).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 29).mirror().addBox(-11.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityScreamerModelAnimation.ConvertedEntityScreamerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("ArmLeft").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
