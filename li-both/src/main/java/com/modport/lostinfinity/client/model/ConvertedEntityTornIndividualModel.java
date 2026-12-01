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

public class ConvertedEntityTornIndividualModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_torn_individual_model"), "main");
	private final ModelPart Form1;
	private final ModelPart LeftLeg;
	private final ModelPart RightLeg;
	private final ModelPart LeftArm;
	private final ModelPart RightArm;
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart Form2;
	private final ModelPart LeftLeg2;
	private final ModelPart RightLeg2;
	private final ModelPart LeftArm2;
	private final ModelPart RightArm2;
	private final ModelPart Head2;
	private final ModelPart Body2;
	private final ModelPart Form3;
	private final ModelPart LeftLeg3;
	private final ModelPart RightLeg3;
	private final ModelPart LeftArm3;
	private final ModelPart RightArm3;
	private final ModelPart Head3;
	private final ModelPart Body3;
	private final ModelPart Form4;
	private final ModelPart LeftLeg4;
	private final ModelPart RightLeg4;
	private final ModelPart LeftArm4;
	private final ModelPart RightArm4;
	private final ModelPart Head4;
	private final ModelPart Body4;

	public ConvertedEntityTornIndividualModel(ModelPart root) {
		this.root = root;
		this.Form1 = root.getChild("Form1");
		this.LeftLeg = this.Form1.getChild("LeftLeg");
		this.RightLeg = this.Form1.getChild("RightLeg");
		this.LeftArm = this.Form1.getChild("LeftArm");
		this.RightArm = this.Form1.getChild("RightArm");
		this.Head = this.Form1.getChild("Head");
		this.Body = this.Form1.getChild("Body");
		this.Form2 = root.getChild("Form2");
		this.LeftLeg2 = this.Form2.getChild("LeftLeg2");
		this.RightLeg2 = this.Form2.getChild("RightLeg2");
		this.LeftArm2 = this.Form2.getChild("LeftArm2");
		this.RightArm2 = this.Form2.getChild("RightArm2");
		this.Head2 = this.Form2.getChild("Head2");
		this.Body2 = this.Form2.getChild("Body2");
		this.Form3 = root.getChild("Form3");
		this.LeftLeg3 = this.Form3.getChild("LeftLeg3");
		this.RightLeg3 = this.Form3.getChild("RightLeg3");
		this.LeftArm3 = this.Form3.getChild("LeftArm3");
		this.RightArm3 = this.Form3.getChild("RightArm3");
		this.Head3 = this.Form3.getChild("Head3");
		this.Body3 = this.Form3.getChild("Body3");
		this.Form4 = root.getChild("Form4");
		this.LeftLeg4 = this.Form4.getChild("LeftLeg4");
		this.RightLeg4 = this.Form4.getChild("RightLeg4");
		this.LeftArm4 = this.Form4.getChild("LeftArm4");
		this.RightArm4 = this.Form4.getChild("RightArm4");
		this.Head4 = this.Form4.getChild("Head4");
		this.Body4 = this.Form4.getChild("Body4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Form1 = partdefinition.addOrReplaceChild("Form1",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg = Form1.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg = Form1.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm = Form1.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm = Form1.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head = Form1.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body = Form1.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Form2 = partdefinition.addOrReplaceChild("Form2",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg2 = Form2.addOrReplaceChild("LeftLeg2",
				CubeListBuilder.create().texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg2 = Form2.addOrReplaceChild("RightLeg2",
				CubeListBuilder.create().texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm2 = Form2.addOrReplaceChild("LeftArm2",
				CubeListBuilder.create().texOffs(40, 48).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm2 = Form2.addOrReplaceChild("RightArm2",
				CubeListBuilder.create().texOffs(40, 48).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head2 = Form2.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(0, 32).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body2 = Form2.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(16, 48).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Form3 = partdefinition.addOrReplaceChild("Form3",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg3 = Form3.addOrReplaceChild("LeftLeg3",
				CubeListBuilder.create().texOffs(60, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg3 = Form3.addOrReplaceChild("RightLeg3",
				CubeListBuilder.create().texOffs(60, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm3 = Form3.addOrReplaceChild("LeftArm3",
				CubeListBuilder.create().texOffs(100, 16).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm3 = Form3.addOrReplaceChild("RightArm3",
				CubeListBuilder.create().texOffs(100, 16).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head3 = Form3.addOrReplaceChild("Head3",
				CubeListBuilder.create().texOffs(60, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body3 = Form3.addOrReplaceChild("Body3",
				CubeListBuilder.create().texOffs(76, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Form4 = partdefinition.addOrReplaceChild("Form4",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg4 = Form4.addOrReplaceChild("LeftLeg4",
				CubeListBuilder.create().texOffs(60, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg4 = Form4.addOrReplaceChild("RightLeg4",
				CubeListBuilder.create().texOffs(60, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm4 = Form4.addOrReplaceChild("LeftArm4",
				CubeListBuilder.create().texOffs(100, 48).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm4 = Form4.addOrReplaceChild("RightArm4",
				CubeListBuilder.create().texOffs(100, 48).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head4 = Form4.addOrReplaceChild("Head4",
				CubeListBuilder.create().texOffs(60, 32).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.15F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body4 = Form4.addOrReplaceChild("Body4",
				CubeListBuilder.create().texOffs(76, 48).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityTornIndividualModelAnimation.ConvertedEntityTornIndividualModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityTornIndividualModelAnimation.ConvertedEntityTornIndividualModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Form1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Form2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Form3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Form4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
