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

public class ConvertedEntityTentaclonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_tentaclon_model"), "main");
	private final ModelPart Mouth1;
	private final ModelPart Mouth2;
	private final ModelPart Mouth3;
	private final ModelPart Mouth4;
	private final ModelPart Mouth5;
	private final ModelPart Mouth6;
	private final ModelPart Mouth7;
	private final ModelPart Mouth8;
	private final ModelPart Tentacle1;
	private final ModelPart body_r1;
	private final ModelPart Tentacle2;
	private final ModelPart body_r2;
	private final ModelPart Tentacle3;
	private final ModelPart body_r3;
	private final ModelPart Tentacle4;
	private final ModelPart body_r4;
	private final ModelPart Tentacle5;
	private final ModelPart body_r5;
	private final ModelPart Tentacle6;
	private final ModelPart body_r6;
	private final ModelPart bb_main;

	public ConvertedEntityTentaclonModel(ModelPart root) {
		this.root = root;
		this.Mouth1 = root.getChild("Mouth1");
		this.Mouth2 = root.getChild("Mouth2");
		this.Mouth3 = root.getChild("Mouth3");
		this.Mouth4 = root.getChild("Mouth4");
		this.Mouth5 = root.getChild("Mouth5");
		this.Mouth6 = root.getChild("Mouth6");
		this.Mouth7 = root.getChild("Mouth7");
		this.Mouth8 = root.getChild("Mouth8");
		this.Tentacle1 = root.getChild("Tentacle1");
		this.body_r1 = this.Tentacle1.getChild("body_r1");
		this.Tentacle2 = root.getChild("Tentacle2");
		this.body_r2 = this.Tentacle2.getChild("body_r2");
		this.Tentacle3 = root.getChild("Tentacle3");
		this.body_r3 = this.Tentacle3.getChild("body_r3");
		this.Tentacle4 = root.getChild("Tentacle4");
		this.body_r4 = this.Tentacle4.getChild("body_r4");
		this.Tentacle5 = root.getChild("Tentacle5");
		this.body_r5 = this.Tentacle5.getChild("body_r5");
		this.Tentacle6 = root.getChild("Tentacle6");
		this.body_r6 = this.Tentacle6.getChild("body_r6");
		this.bb_main = root.getChild("bb_main");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Mouth1 = partdefinition.addOrReplaceChild("Mouth1",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 0.0F, 3.0F, -0.7854F, 0.0F, 0.0F));

		PartDefinition Mouth2 = partdefinition.addOrReplaceChild("Mouth2",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, 4.0F, 3.0F, -0.7854F, 0.0F, 1.5707999F));

		PartDefinition Mouth3 = partdefinition.addOrReplaceChild("Mouth3",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 7.0F, 3.0F, -0.7854F, 0.0F, -3.1415999F));

		PartDefinition Mouth4 = partdefinition.addOrReplaceChild("Mouth4",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, 3.0F, 3.0F, -0.7854F, 0.0F, -1.5707999F));

		PartDefinition Mouth5 = partdefinition.addOrReplaceChild("Mouth5",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, 1.0F, 3.0F, -1.5707999F, 0.0F, 0.7854F));

		PartDefinition Mouth6 = partdefinition.addOrReplaceChild("Mouth6",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, 7.0F, 3.0F, -1.5707999F, 0.0F, 2.3562F));

		PartDefinition Mouth7 = partdefinition.addOrReplaceChild("Mouth7",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, 7.0F, 3.0F, -1.5707999F, 0.0F, -2.3562F));

		PartDefinition Mouth8 = partdefinition.addOrReplaceChild("Mouth8",
				CubeListBuilder.create().texOffs(13, 39).addBox(-4.5F, -6.0F, -11.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 50).addBox(1.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 50).mirror().addBox(-3.5F, -11.0F, -9.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 44).addBox(-2.5F, -5.0F, -12.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-3.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(1.5F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(2, 52).addBox(-1.0F, 0.0F, -10.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 0.0F, 3.0F, -1.5707999F, 0.0F, -0.7854F));

		PartDefinition Tentacle1 = partdefinition.addOrReplaceChild("Tentacle1",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offset(4.0F, 8.0F, 17.5F));

		PartDefinition body_r1 = Tentacle1.addOrReplaceChild("body_r1",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle2 = partdefinition.addOrReplaceChild("Tentacle2",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offset(-5.0F, 8.0F, 17.5F));

		PartDefinition body_r2 = Tentacle2.addOrReplaceChild("body_r2",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle3 = partdefinition.addOrReplaceChild("Tentacle3",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offset(2.0F, 3.0F, 17.5F));

		PartDefinition body_r3 = Tentacle3.addOrReplaceChild("body_r3",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle4 = partdefinition.addOrReplaceChild("Tentacle4",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offset(-3.0F, 3.0F, 17.5F));

		PartDefinition body_r4 = Tentacle4.addOrReplaceChild("body_r4",
				CubeListBuilder.create().texOffs(66, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle5 = partdefinition.addOrReplaceChild("Tentacle5",
				CubeListBuilder.create().texOffs(66, 33).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-5.0F, -1.0F, 17.5F, 0.0F, 0.0F, -3.1415999F));

		PartDefinition body_r5 = Tentacle5.addOrReplaceChild("body_r5",
				CubeListBuilder.create().texOffs(66, 33).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle6 = partdefinition.addOrReplaceChild("Tentacle6",
				CubeListBuilder.create().texOffs(66, 33).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(5.0F, -1.0F, 17.5F, 0.0F, 0.0F, -3.1415999F));

		PartDefinition body_r6 = Tentacle6.addOrReplaceChild("body_r6",
				CubeListBuilder.create().texOffs(66, 33).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition bb_main = partdefinition.addOrReplaceChild("bb_main",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -28.0F, 2.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityTentaclonModelAnimation.ConvertedEntityTentaclonModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Mouth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bb_main.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
