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

public class ConvertedEntityWhisperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_whisper_model"), "main");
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

	public ConvertedEntityWhisperModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Body_r1 = root.getChild("Body_r1");
		this.Body_r2 = root.getChild("Body_r2");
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
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.25F, -12.25F, -10.75F, 12.0F, 9.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(22, 38).addBox(-6.25F, -6.25F, -10.75F, 12.0F, 4.0F, 9.0F, new CubeDeformation(-0.1F)).texOffs(22, 51).addBox(-6.25F, -6.25F, 0.25F, 12.0F, 4.0F, 9.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.25F, 11.25F, 5.75F));

		PartDefinition Body_r1 = partdefinition.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(0, 34).addBox(8.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2182F));

		PartDefinition Body_r2 = partdefinition.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(11, 35).addBox(5.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r3 = partdefinition.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(15, 30).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(40, 29).addBox(4.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body_r4 = partdefinition.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(0, 34).mirror().addBox(-11.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2182F));

		PartDefinition Body_r5 = partdefinition.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(11, 35).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r6 = partdefinition.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(15, 30).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 29).mirror().addBox(-11.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Body_r7 = partdefinition.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(0, 34).addBox(8.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2182F));

		PartDefinition Body_r8 = partdefinition.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(11, 35).addBox(5.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r9 = partdefinition.addOrReplaceChild("Body_r9",
				CubeListBuilder.create().texOffs(15, 30).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(40, 29).addBox(4.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body_r10 = partdefinition.addOrReplaceChild("Body_r10",
				CubeListBuilder.create().texOffs(0, 34).mirror().addBox(-11.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2182F));

		PartDefinition Body_r11 = partdefinition.addOrReplaceChild("Body_r11",
				CubeListBuilder.create().texOffs(11, 35).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r12 = partdefinition.addOrReplaceChild("Body_r12",
				CubeListBuilder.create().texOffs(15, 30).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 29).mirror().addBox(-11.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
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
	}
}
