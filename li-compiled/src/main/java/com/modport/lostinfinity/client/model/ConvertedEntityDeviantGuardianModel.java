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

public class ConvertedEntityDeviantGuardianModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_guardian_model"), "main");
	private final ModelPart head;
	private final ModelPart arm1;
	private final ModelPart head_r1;
	private final ModelPart head_r2;
	private final ModelPart arm3;
	private final ModelPart head_r3;
	private final ModelPart head_r4;
	private final ModelPart arm4;
	private final ModelPart head_r5;
	private final ModelPart head_r6;
	private final ModelPart arm2;
	private final ModelPart head_r7;
	private final ModelPart head_r8;
	private final ModelPart eye;
	private final ModelPart tailpart0;
	private final ModelPart tailpart1;
	private final ModelPart tailpart2;
	private final ModelPart spikepart0;
	private final ModelPart spikepart1;
	private final ModelPart spikepart2;
	private final ModelPart spikepart3;
	private final ModelPart spikepart4;
	private final ModelPart spikepart5;
	private final ModelPart spikepart6;
	private final ModelPart spikepart7;
	private final ModelPart spikepart8;
	private final ModelPart spikepart9;
	private final ModelPart spikepart10;
	private final ModelPart spikepart11;

	public ConvertedEntityDeviantGuardianModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.arm1 = this.head.getChild("arm1");
		this.head_r1 = this.arm1.getChild("head_r1");
		this.head_r2 = this.arm1.getChild("head_r2");
		this.arm3 = this.head.getChild("arm3");
		this.head_r3 = this.arm3.getChild("head_r3");
		this.head_r4 = this.arm3.getChild("head_r4");
		this.arm4 = this.head.getChild("arm4");
		this.head_r5 = this.arm4.getChild("head_r5");
		this.head_r6 = this.arm4.getChild("head_r6");
		this.arm2 = this.head.getChild("arm2");
		this.head_r7 = this.arm2.getChild("head_r7");
		this.head_r8 = this.arm2.getChild("head_r8");
		this.eye = this.head.getChild("eye");
		this.tailpart0 = this.head.getChild("tailpart0");
		this.tailpart1 = this.tailpart0.getChild("tailpart1");
		this.tailpart2 = this.tailpart1.getChild("tailpart2");
		this.spikepart0 = this.head.getChild("spikepart0");
		this.spikepart1 = this.head.getChild("spikepart1");
		this.spikepart2 = this.head.getChild("spikepart2");
		this.spikepart3 = this.head.getChild("spikepart3");
		this.spikepart4 = this.head.getChild("spikepart4");
		this.spikepart5 = this.head.getChild("spikepart5");
		this.spikepart6 = this.head.getChild("spikepart6");
		this.spikepart7 = this.head.getChild("spikepart7");
		this.spikepart8 = this.head.getChild("spikepart8");
		this.spikepart9 = this.head.getChild("spikepart9");
		this.spikepart10 = this.head.getChild("spikepart10");
		this.spikepart11 = this.head.getChild("spikepart11");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -14.0F, -8.0F, 12.0F, 12.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 28).addBox(-8.0F, -14.0F, -6.0F, 2.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 28).mirror().addBox(6.0F, -14.0F, -6.0F, 2.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(16, 40).mirror().addBox(-6.0F, -16.0F, -6.0F, 12.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(16, 40).mirror().addBox(-6.0F, -2.0F, -6.0F, 12.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition arm1 = head.addOrReplaceChild("arm1",
				CubeListBuilder.create(), PartPose.offset(5.0F, -13.0F, 8.0F));

		PartDefinition head_r1 = arm1.addOrReplaceChild("head_r1",
				CubeListBuilder.create().texOffs(62, 27).mirror().addBox(-17.0F, 0.0F, -11.0F, 23.0F, 2.0F, 6.0F, new CubeDeformation(-0.2F)).mirror(false).texOffs(65, 13).mirror().addBox(-9.0F, -3.0F, -6.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(16.9855995F, -14.2525997F, -9.1843996F, 0.0F, 0.7854F, -0.6981F));

		PartDefinition head_r2 = arm1.addOrReplaceChild("head_r2",
				CubeListBuilder.create().texOffs(59, 37).mirror().addBox(-2.0F, -3.0F, -3.0F, 2.0F, 6.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(66, 0).mirror().addBox(0.0F, -3.0F, -3.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.3927F, -0.6981F));

		PartDefinition arm3 = head.addOrReplaceChild("arm3",
				CubeListBuilder.create(), PartPose.offsetAndRotation(2.0F, -6.0F, 8.0F, 0.0F, 0.0F, -0.5236F));

		PartDefinition head_r3 = arm3.addOrReplaceChild("head_r3",
				CubeListBuilder.create().texOffs(62, 27).mirror().addBox(-17.0F, -2.0F, -11.0F, 23.0F, 2.0F, 6.0F, new CubeDeformation(-0.2F)).mirror(false).texOffs(65, 13).mirror().addBox(-9.0F, -3.0F, -6.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(16.9855995F, 14.2525997F, -9.1843996F, 0.0F, 0.7854F, 0.6981F));

		PartDefinition head_r4 = arm3.addOrReplaceChild("head_r4",
				CubeListBuilder.create().texOffs(59, 37).mirror().addBox(-2.0F, -3.0F, -3.0F, 2.0F, 6.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(66, 0).mirror().addBox(0.0F, -3.0F, -3.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.3927F, 0.6981F));

		PartDefinition arm4 = head.addOrReplaceChild("arm4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-2.0F, -6.0F, 8.0F, 0.0F, 0.0F, 0.5236F));

		PartDefinition head_r5 = arm4.addOrReplaceChild("head_r5",
				CubeListBuilder.create().texOffs(62, 27).addBox(-6.0F, -2.0F, -11.0F, 23.0F, 2.0F, 6.0F, new CubeDeformation(-0.2F)).texOffs(65, 13).addBox(-7.0F, -3.0F, -6.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(-16.9855995F, 14.2525997F, -9.1843996F, 0.0F, -0.7854F, -0.6981F));

		PartDefinition head_r6 = arm4.addOrReplaceChild("head_r6",
				CubeListBuilder.create().texOffs(59, 37).addBox(0.0F, -3.0F, -3.0F, 2.0F, 6.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(66, 0).addBox(-16.0F, -3.0F, -3.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, -0.3927F, -0.6981F));

		PartDefinition arm2 = head.addOrReplaceChild("arm2",
				CubeListBuilder.create(), PartPose.offset(-5.0F, -13.0F, 8.0F));

		PartDefinition head_r7 = arm2.addOrReplaceChild("head_r7",
				CubeListBuilder.create().texOffs(62, 27).addBox(-6.0F, 0.0F, -11.0F, 23.0F, 2.0F, 6.0F, new CubeDeformation(-0.2F)).texOffs(65, 13).addBox(-7.0F, -3.0F, -6.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(-16.9855995F, -14.2525997F, -9.1843996F, 0.0F, -0.7854F, 0.6981F));

		PartDefinition head_r8 = arm2.addOrReplaceChild("head_r8",
				CubeListBuilder.create().texOffs(59, 37).addBox(0.0F, -3.0F, -3.0F, 2.0F, 6.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(66, 0).addBox(-16.0F, -3.0F, -3.0F, 16.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, -0.3927F, 0.6981F));

		PartDefinition eye = head.addOrReplaceChild("eye",
				CubeListBuilder.create().texOffs(8, 0).addBox(-1.0F, 15.0F, -8.25F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition tailpart0 = head.addOrReplaceChild("tailpart0",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.0F, 14.0F, 8.0F, 4.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition tailpart1 = tailpart0.addOrReplaceChild("tailpart1",
				CubeListBuilder.create().texOffs(0, 54).addBox(-1.5F, -2.0F, 1.0F, 3.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 15.0F));

		PartDefinition tailpart2 = tailpart1.addOrReplaceChild("tailpart2",
				CubeListBuilder.create().texOffs(41, 32).addBox(-1.0F, -2.0F, 1.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(25, 19).addBox(0.0F, -5.5F, 4.0F, 1.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 7.0F));

		PartDefinition spikepart0 = head.addOrReplaceChild("spikepart0",
				CubeListBuilder.create().texOffs(0, 0).addBox(10.25F, -4.5F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 0.0F, 0.0F, 0.7854F));

		PartDefinition spikepart1 = head.addOrReplaceChild("spikepart1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-12.25F, -4.5F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition spikepart2 = head.addOrReplaceChild("spikepart2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -4.5F, -12.25F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 0.7854F, 0.0F, 0.0F));

		PartDefinition spikepart3 = head.addOrReplaceChild("spikepart3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -4.5F, 10.5F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, -0.7854F, 0.0F, 0.0F));

		PartDefinition spikepart4 = head.addOrReplaceChild("spikepart4",
				CubeListBuilder.create().texOffs(0, 0).addBox(10.25F, -27.5F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 0.0F, 0.0F, 2.3562F));

		PartDefinition spikepart5 = head.addOrReplaceChild("spikepart5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-12.25F, -27.5F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 0.0F, 0.0F, -2.3562F));

		PartDefinition spikepart6 = head.addOrReplaceChild("spikepart6",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -28.5F, -12.25F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 2.3562F, 0.0F, 0.0F));

		PartDefinition spikepart7 = head.addOrReplaceChild("spikepart7",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -27.5F, 10.25F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, -2.3562F, 0.0F, 0.0F));

		PartDefinition spikepart8 = head.addOrReplaceChild("spikepart8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -17.5F, -17.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 1.5707999F, -0.7854F, 0.0F));

		PartDefinition spikepart9 = head.addOrReplaceChild("spikepart9",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -17.5F, -17.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 1.5707999F, 0.7854F, 0.0F));

		PartDefinition spikepart10 = head.addOrReplaceChild("spikepart10",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -17.5F, -17.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 1.5707999F, -2.3562F, 0.0F));

		PartDefinition spikepart11 = head.addOrReplaceChild("spikepart11",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -17.5F, -17.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 0.0F, 1.5707999F, 2.3562F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantGuardianModelAnimation.ConvertedEntityDeviantGuardianModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("arm1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
