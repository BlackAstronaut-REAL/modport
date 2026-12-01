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

public class ConvertedEntityDoomsdayModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_doomsday_model"), "main");
	private final ModelPart Head2;
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart Strand1;
	private final ModelPart Strand8;
	private final ModelPart Strand9;
	private final ModelPart Strand10;
	private final ModelPart Strand11;
	private final ModelPart Strand7;
	private final ModelPart Strand4;
	private final ModelPart Strand5;
	private final ModelPart Strand6;
	private final ModelPart Strand2;
	private final ModelPart Strand3;
	private final ModelPart LeftArm;
	private final ModelPart LeftArm2;
	private final ModelPart LeftArm3;
	private final ModelPart LeftArm4;
	private final ModelPart RightArm;
	private final ModelPart RightArm2;
	private final ModelPart RightArm3;
	private final ModelPart RightArm4;

	public ConvertedEntityDoomsdayModel(ModelPart root) {
		this.root = root;
		this.Head2 = root.getChild("Head2");
		this.Head = root.getChild("Head");
		this.Body = root.getChild("Body");
		this.Strand1 = this.Body.getChild("Strand1");
		this.Strand8 = this.Body.getChild("Strand8");
		this.Strand9 = this.Body.getChild("Strand9");
		this.Strand10 = this.Body.getChild("Strand10");
		this.Strand11 = this.Body.getChild("Strand11");
		this.Strand7 = this.Body.getChild("Strand7");
		this.Strand4 = this.Body.getChild("Strand4");
		this.Strand5 = this.Body.getChild("Strand5");
		this.Strand6 = this.Body.getChild("Strand6");
		this.Strand2 = this.Body.getChild("Strand2");
		this.Strand3 = this.Body.getChild("Strand3");
		this.LeftArm = root.getChild("LeftArm");
		this.LeftArm2 = root.getChild("LeftArm2");
		this.LeftArm3 = root.getChild("LeftArm3");
		this.LeftArm4 = root.getChild("LeftArm4");
		this.RightArm = root.getChild("RightArm");
		this.RightArm2 = root.getChild("RightArm2");
		this.RightArm3 = root.getChild("RightArm3");
		this.RightArm4 = root.getChild("RightArm4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head2 = partdefinition.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(32, 17).addBox(-4.0F, -13.0F, -4.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -13.0F, -4.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(32, 0).addBox(-4.0F, -13.0F, -4.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.2F)).texOffs(36, 34).addBox(-3.5F, -15.0F, -3.5F, 7.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(13, 47).addBox(-3.0F, -17.0F, -3.0F, 6.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(32, 45).addBox(-2.5F, -19.0F, -2.5F, 5.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 17).addBox(-4.0F, 0.5F, -3.0F, 8.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 38).addBox(-5.0F, -2.5F, -3.0F, 10.0F, 3.0F, 6.0F, new CubeDeformation(0.3F)).texOffs(14, 55).addBox(-6.0F, -5.5F, -3.0F, 12.0F, 3.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, -0.5F, 0.0F));

		PartDefinition Strand1 = Body.addOrReplaceChild("Strand1",
				CubeListBuilder.create().texOffs(0, 52).addBox(-1.0F, -1.5F, -0.5F, 2.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 15.0F, 3.0F));

		PartDefinition Strand8 = Body.addOrReplaceChild("Strand8",
				CubeListBuilder.create().texOffs(7, 51).addBox(-0.5F, -1.5F, -1.0F, 1.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 15.0F, 1.5F));

		PartDefinition Strand9 = Body.addOrReplaceChild("Strand9",
				CubeListBuilder.create().texOffs(7, 51).mirror().addBox(-0.5F, -1.5F, -1.0F, 1.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, 15.0F, 1.5F));

		PartDefinition Strand10 = Body.addOrReplaceChild("Strand10",
				CubeListBuilder.create().texOffs(7, 51).addBox(-0.5F, -1.5F, -1.0F, 1.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 15.0F, -1.5F));

		PartDefinition Strand11 = Body.addOrReplaceChild("Strand11",
				CubeListBuilder.create().texOffs(7, 51).mirror().addBox(-0.5F, -1.5F, -1.0F, 1.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, 15.0F, -1.5F));

		PartDefinition Strand7 = Body.addOrReplaceChild("Strand7",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-3.5F, 14.0F, -2.0F, 0.0F, -1.5708F, 0.0F));

		PartDefinition Strand4 = Body.addOrReplaceChild("Strand4",
				CubeListBuilder.create().texOffs(0, 52).addBox(-1.0F, -1.5F, -0.5F, 2.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 15.0F, -3.0F, 0.0F, 3.1416F, 0.0F));

		PartDefinition Strand5 = Body.addOrReplaceChild("Strand5",
				CubeListBuilder.create().texOffs(0, 52).addBox(-1.0F, -1.5F, -0.5F, 2.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, 15.0F, -3.0F, 0.0F, 3.1416F, 0.0F));

		PartDefinition Strand6 = Body.addOrReplaceChild("Strand6",
				CubeListBuilder.create().texOffs(0, 52).addBox(-1.5F, -1.5F, -0.5F, 2.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 15.0F, -3.0F, 0.0F, 3.1416F, 0.0F));

		PartDefinition Strand2 = Body.addOrReplaceChild("Strand2",
				CubeListBuilder.create().texOffs(0, 52).addBox(-1.0F, -1.5F, -0.5F, 2.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 3.0F));

		PartDefinition Strand3 = Body.addOrReplaceChild("Strand3",
				CubeListBuilder.create().texOffs(0, 52).addBox(-1.0F, -1.5F, -0.5F, 2.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, 15.0F, 3.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(52, 43).mirror().addBox(0.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 34).mirror().addBox(0.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(5.0F, -4.0F, 0.0F, -1.1345F, 0.3491F, -0.1745F));

		PartDefinition LeftArm2 = partdefinition.addOrReplaceChild("LeftArm2",
				CubeListBuilder.create().texOffs(52, 43).mirror().addBox(0.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 34).mirror().addBox(0.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(4.0F, -3.0F, 4.0F, 0.0F, 1.5708F, -2.3562F));

		PartDefinition LeftArm3 = partdefinition.addOrReplaceChild("LeftArm3",
				CubeListBuilder.create().texOffs(52, 43).mirror().addBox(0.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 34).mirror().addBox(0.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, -1.0F, 3.0F, 0.0F, 1.5708F, -1.5708F));

		PartDefinition LeftArm4 = partdefinition.addOrReplaceChild("LeftArm4",
				CubeListBuilder.create().texOffs(52, 43).mirror().addBox(0.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 17).mirror().addBox(0.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false).texOffs(29, 34).mirror().addBox(0.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(2.0F, 0.0F, 4.0F, 0.0F, 1.5708F, -1.0472F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(52, 43).addBox(-3.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 34).addBox(-3.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(-5.0F, -4.0F, 0.0F, -1.1345F, -0.3491F, 0.1745F));

		PartDefinition RightArm2 = partdefinition.addOrReplaceChild("RightArm2",
				CubeListBuilder.create().texOffs(52, 43).addBox(-3.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 34).addBox(-3.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(-4.0F, -3.0F, 4.0F, 0.0F, -1.5708F, 2.3562F));

		PartDefinition RightArm3 = partdefinition.addOrReplaceChild("RightArm3",
				CubeListBuilder.create().texOffs(52, 43).addBox(-3.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 34).addBox(-3.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(-3.0F, -1.0F, 3.0F, 0.0F, -1.5708F, 1.5708F));

		PartDefinition RightArm4 = partdefinition.addOrReplaceChild("RightArm4",
				CubeListBuilder.create().texOffs(52, 43).addBox(-3.0F, 2.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -2.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 17).addBox(-1.8F, 17.0F, -0.5F, 1.0F, 5.0F, 3.0F, new CubeDeformation(-0.75F)).texOffs(29, 34).addBox(-3.0F, -1.0F, -1.5F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 4.0F, 0.0F, -1.5708F, 1.0472F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDoomsdayModelAnimation.ConvertedEntityDoomsdayModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("LeftArm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("LeftArm2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("LeftArm3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("LeftArm4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("RightArm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("RightArm2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("RightArm3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("RightArm4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
