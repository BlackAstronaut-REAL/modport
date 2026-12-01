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
import org.joml.Vector3f;

public class ConvertedEntityWeaverModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_weaver_model"), "main");
	private final ModelPart Body;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Body_r3;
	private final ModelPart Body_r4;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;
	private final ModelPart Body_r7;
	private final ModelPart Body_r8;
	private final ModelPart Body_r9;
	private final ModelPart Body_r10;
	private final ModelPart Body_r11;
	private final ModelPart Body_r12;
	private final ModelPart Body_r13;
	private final ModelPart Body_r14;
	private final ModelPart Head;
	private final ModelPart Body_r15;

	public ConvertedEntityWeaverModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Body_r1 = this.Body.getChild("Body_r1");
		this.Body_r2 = this.Body.getChild("Body_r2");
		this.Body_r3 = root.getChild("Body_r3");
		this.Body_r4 = root.getChild("Body_r4");
		this.Body_r5 = root.getChild("Body_r5");
		this.Body_r6 = root.getChild("Body_r6");
		this.Body_r7 = root.getChild("Body_r7");
		this.Body_r8 = root.getChild("Body_r8");
		this.Body_r9 = root.getChild("Body_r9");
		this.Body_r10 = root.getChild("Body_r10");
		this.Body_r11 = root.getChild("Body_r11");
		this.Body_r12 = root.getChild("Body_r12");
		this.Body_r13 = root.getChild("Body_r13");
		this.Body_r14 = root.getChild("Body_r14");
		this.Head = root.getChild("Head");
		this.Body_r15 = this.Head.getChild("Body_r15");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.25F, -13.25F, -10.75F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(48, 41).addBox(-2.25F, -23.25F, -10.75F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(44, 5).addBox(-1.25F, -23.25F, -6.75F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.25F, 11.25F, 5.75F));

		PartDefinition Body_r1 = Body.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(55, 1).mirror().addBox(-3.5F, -7.0F, -4.5F, 1.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-0.75F, -20.25F, 1.75F, 0.8727F, -0.3491F, 0.0F));

		PartDefinition Body_r2 = Body.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(55, 1).addBox(2.5F, -7.0F, -4.5F, 1.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.25F, -20.25F, 1.75F, 0.8727F, 0.3491F, 0.0F));

		PartDefinition Body_r3 = partdefinition.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(0, 37).addBox(8.0F, 10.5F, -1.0F, 6.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 51).addBox(12.0F, 13.5F, -0.5F, 2.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(5.0F, -2.5F, -1.0F, 3.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r4 = partdefinition.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(15, 40).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(7, 58).addBox(6.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(7, 52).addBox(8.0F, -5.5F, -1.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(7, 52).addBox(8.0F, -5.5F, 0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 30).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body_r5 = partdefinition.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(0, 37).addBox(8.0F, 10.5F, -1.0F, 6.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 51).addBox(12.0F, 13.5F, -0.5F, 2.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(5.0F, -2.5F, -1.0F, 3.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r6 = partdefinition.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(0, 24).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(7, 58).addBox(6.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(7, 52).addBox(8.0F, -5.5F, -1.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(7, 52).addBox(8.0F, -5.5F, 0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 30).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body_r7 = partdefinition.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(0, 37).mirror().addBox(-14.0F, 10.5F, -1.0F, 6.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 51).mirror().addBox(-14.0F, 13.5F, -0.5F, 2.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r8 = partdefinition.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(15, 40).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 58).mirror().addBox(-7.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 52).mirror().addBox(-9.0F, -5.5F, -1.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 52).mirror().addBox(-9.0F, -5.5F, 0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 30).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Body_r9 = partdefinition.addOrReplaceChild("Body_r9",
				CubeListBuilder.create().texOffs(0, 37).mirror().addBox(-14.0F, 10.5F, -1.0F, 6.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 51).mirror().addBox(-14.0F, 13.5F, -0.5F, 2.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r10 = partdefinition.addOrReplaceChild("Body_r10",
				CubeListBuilder.create().texOffs(0, 24).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 58).mirror().addBox(-7.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 52).mirror().addBox(-9.0F, -5.5F, -1.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(7, 52).mirror().addBox(-9.0F, -5.5F, 0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 30).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Body_r11 = partdefinition.addOrReplaceChild("Body_r11",
				CubeListBuilder.create().texOffs(0, 43).addBox(7.5F, -0.5F, -0.25F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 43).addBox(7.5F, -0.5F, -1.75F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(8, 45).addBox(0.0F, -1.5F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.7854F));

		PartDefinition Body_r12 = partdefinition.addOrReplaceChild("Body_r12",
				CubeListBuilder.create().texOffs(0, 43).mirror().addBox(-8.5F, -0.5F, -0.25F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 43).mirror().addBox(-8.5F, -0.5F, -1.75F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(8, 45).mirror().addBox(-8.0F, -1.5F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Body_r13 = partdefinition.addOrReplaceChild("Body_r13",
				CubeListBuilder.create().texOffs(0, 43).addBox(7.5F, -0.5F, -0.25F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 43).addBox(7.5F, -0.5F, -1.75F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(8, 45).addBox(0.0F, -1.5F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.7854F));

		PartDefinition Body_r14 = partdefinition.addOrReplaceChild("Body_r14",
				CubeListBuilder.create().texOffs(0, 43).mirror().addBox(-8.5F, -0.5F, -0.25F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 43).mirror().addBox(-8.5F, -0.5F, -1.75F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(8, 45).mirror().addBox(-8.0F, -1.5F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(27, 24).addBox(-5.0F, -6.0F, -2.0F, 10.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(36, 33).addBox(-5.0F, -6.0F, -2.5F, 10.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 56).addBox(-3.0F, -4.0F, 0.0F, 6.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(15, 34).mirror().addBox(-11.0F, -6.0F, -2.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(15, 34).addBox(5.0F, -6.0F, -2.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(15, 31).addBox(5.0F, -2.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(15, 31).mirror().addBox(-9.0F, -2.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -12.0F, -4.0F));

		PartDefinition Body_r15 = Head.addOrReplaceChild("Body_r15",
				CubeListBuilder.create().texOffs(0, 51).addBox(-8.0F, 0.5F, 0.0F, 16.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.5F, 0.0F, 0.2618F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
