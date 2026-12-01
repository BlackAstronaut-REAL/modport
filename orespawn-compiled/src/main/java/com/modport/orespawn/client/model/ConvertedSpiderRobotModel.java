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
import org.joml.Vector3f;

public class ConvertedSpiderRobotModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_spider_robot_model"), "main");
	private final ModelPart Leg1p1;
	private final ModelPart Leg1p2;
	private final ModelPart Leg1p3;
	private final ModelPart Foot;
	private final ModelPart FootSpike1;
	private final ModelPart FootSpike2;
	private final ModelPart FootSpike3;
	private final ModelPart FootSpike4;
	private final ModelPart AnkleSpike1;
	private final ModelPart AnkleSpike2;
	private final ModelPart AnkleSpike3;
	private final ModelPart AnkleSpike4;
	private final ModelPart LowerKnee;
	private final ModelPart UpperKnee;
	private final ModelPart LegBump1;
	private final ModelPart LegBump2;
	private final ModelPart LowerKnee2;
	private final ModelPart UpperKnee2;
	private final ModelPart HipJoint;
	private final ModelPart BodyCenter;
	private final ModelPart Abdomen;
	private final ModelPart Head;
	private final ModelPart Ljaw1;
	private final ModelPart Rjaw1;
	private final ModelPart Ljaw2;
	private final ModelPart Rjaw2;
	private final ModelPart Ljaw3;
	private final ModelPart Rjaw3;
	private final ModelPart Tail;
	private final ModelPart HeadSpike1;
	private final ModelPart HeadSpike2;
	private final ModelPart Hip1;
	private final ModelPart Hip2;
	private final ModelPart Hip3;
	private final ModelPart Hip4;
	private final ModelPart Hip5;
	private final ModelPart Hip6;
	private final ModelPart Hip7;
	private final ModelPart Hip8;

	public ConvertedSpiderRobotModel(ModelPart root) {
		this.root = root;
		this.Leg1p1 = root.getChild("Leg1p1");
		this.Leg1p2 = root.getChild("Leg1p2");
		this.Leg1p3 = root.getChild("Leg1p3");
		this.Foot = root.getChild("Foot");
		this.FootSpike1 = root.getChild("FootSpike1");
		this.FootSpike2 = root.getChild("FootSpike2");
		this.FootSpike3 = root.getChild("FootSpike3");
		this.FootSpike4 = root.getChild("FootSpike4");
		this.AnkleSpike1 = root.getChild("AnkleSpike1");
		this.AnkleSpike2 = root.getChild("AnkleSpike2");
		this.AnkleSpike3 = root.getChild("AnkleSpike3");
		this.AnkleSpike4 = root.getChild("AnkleSpike4");
		this.LowerKnee = root.getChild("LowerKnee");
		this.UpperKnee = root.getChild("UpperKnee");
		this.LegBump1 = root.getChild("LegBump1");
		this.LegBump2 = root.getChild("LegBump2");
		this.LowerKnee2 = root.getChild("LowerKnee2");
		this.UpperKnee2 = root.getChild("UpperKnee2");
		this.HipJoint = root.getChild("HipJoint");
		this.BodyCenter = root.getChild("BodyCenter");
		this.Abdomen = root.getChild("Abdomen");
		this.Head = root.getChild("Head");
		this.Ljaw1 = root.getChild("Ljaw1");
		this.Rjaw1 = root.getChild("Rjaw1");
		this.Ljaw2 = root.getChild("Ljaw2");
		this.Rjaw2 = root.getChild("Rjaw2");
		this.Ljaw3 = root.getChild("Ljaw3");
		this.Rjaw3 = root.getChild("Rjaw3");
		this.Tail = root.getChild("Tail");
		this.HeadSpike1 = root.getChild("HeadSpike1");
		this.HeadSpike2 = root.getChild("HeadSpike2");
		this.Hip1 = root.getChild("Hip1");
		this.Hip2 = root.getChild("Hip2");
		this.Hip3 = root.getChild("Hip3");
		this.Hip4 = root.getChild("Hip4");
		this.Hip5 = root.getChild("Hip5");
		this.Hip6 = root.getChild("Hip6");
		this.Hip7 = root.getChild("Hip7");
		this.Hip8 = root.getChild("Hip8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Leg1p1 = partdefinition.addOrReplaceChild("Leg1p1",
				CubeListBuilder.create().texOffs(0, 149).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 100.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition Leg1p2 = partdefinition.addOrReplaceChild("Leg1p2",
				CubeListBuilder.create().texOffs(0, 149).addBox(-1.5F, -1.5F, 0.0F, 3.0F, 3.0F, 100.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -70.0F, 70.0F));

		PartDefinition Leg1p3 = partdefinition.addOrReplaceChild("Leg1p3",
				CubeListBuilder.create().texOffs(0, 149).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 100.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot = partdefinition.addOrReplaceChild("Foot",
				CubeListBuilder.create().texOffs(0, 28).addBox(-3.0F, -3.0F, 93.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition FootSpike1 = partdefinition.addOrReplaceChild("FootSpike1",
				CubeListBuilder.create().texOffs(29, 27).addBox(2.0F, 2.0F, 99.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition FootSpike2 = partdefinition.addOrReplaceChild("FootSpike2",
				CubeListBuilder.create().texOffs(29, 34).addBox(-3.0F, 2.0F, 99.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition FootSpike3 = partdefinition.addOrReplaceChild("FootSpike3",
				CubeListBuilder.create().texOffs(43, 27).addBox(2.0F, -3.0F, 99.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition FootSpike4 = partdefinition.addOrReplaceChild("FootSpike4",
				CubeListBuilder.create().texOffs(43, 34).addBox(-3.0F, -3.0F, 99.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition AnkleSpike1 = partdefinition.addOrReplaceChild("AnkleSpike1",
				CubeListBuilder.create().texOffs(1, 42).addBox(3.0F, -10.0F, 92.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition AnkleSpike2 = partdefinition.addOrReplaceChild("AnkleSpike2",
				CubeListBuilder.create().texOffs(7, 42).addBox(-4.0F, -10.0F, 92.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition AnkleSpike3 = partdefinition.addOrReplaceChild("AnkleSpike3",
				CubeListBuilder.create().texOffs(14, 42).addBox(-10.0F, 3.0F, 92.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition AnkleSpike4 = partdefinition.addOrReplaceChild("AnkleSpike4",
				CubeListBuilder.create().texOffs(14, 46).addBox(-10.0F, -4.0F, 92.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition LowerKnee = partdefinition.addOrReplaceChild("LowerKnee",
				CubeListBuilder.create().texOffs(14, 49).addBox(-1.5F, -1.5F, -1.0F, 3.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition UpperKnee = partdefinition.addOrReplaceChild("UpperKnee",
				CubeListBuilder.create().texOffs(0, 69).addBox(-2.5F, -2.5F, 81.0F, 5.0F, 5.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -70.0F, 70.0F));

		PartDefinition LegBump1 = partdefinition.addOrReplaceChild("LegBump1",
				CubeListBuilder.create().texOffs(52, 50).addBox(-0.5F, -2.0F, 80.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition LegBump2 = partdefinition.addOrReplaceChild("LegBump2",
				CubeListBuilder.create().texOffs(52, 54).addBox(-0.5F, -2.0F, 70.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -70.0F, 169.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition LowerKnee2 = partdefinition.addOrReplaceChild("LowerKnee2",
				CubeListBuilder.create().texOffs(0, 96).addBox(-2.5F, -2.5F, -1.0F, 5.0F, 5.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -70.0F, 70.0F));

		PartDefinition UpperKnee2 = partdefinition.addOrReplaceChild("UpperKnee2",
				CubeListBuilder.create().texOffs(0, 119).addBox(-3.0F, -3.0F, 81.0F, 6.0F, 6.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition HipJoint = partdefinition.addOrReplaceChild("HipJoint",
				CubeListBuilder.create().texOffs(0, 149).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition BodyCenter = partdefinition.addOrReplaceChild("BodyCenter",
				CubeListBuilder.create().texOffs(0, 321).addBox(-18.0F, -12.0F, -21.0F, 36.0F, 24.0F, 51.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition Abdomen = partdefinition.addOrReplaceChild("Abdomen",
				CubeListBuilder.create().texOffs(0, 398).addBox(-24.0F, -30.0F, 29.0F, 48.0F, 40.0F, 73.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 256).addBox(-15.0F, -16.0F, -57.0F, 30.0F, 26.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition Ljaw1 = partdefinition.addOrReplaceChild("Ljaw1",
				CubeListBuilder.create().texOffs(75, 26).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(14.0F, -3.0F, -56.0F));

		PartDefinition Rjaw1 = partdefinition.addOrReplaceChild("Rjaw1",
				CubeListBuilder.create().texOffs(75, 26).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-14.0F, -3.0F, -56.0F));

		PartDefinition Ljaw2 = partdefinition.addOrReplaceChild("Ljaw2",
				CubeListBuilder.create().texOffs(63, 40).addBox(0.0F, 1.0F, -3.0F, 21.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -3.0F, -56.0F, 0.0F, 0.7504916F, 0.0F));

		PartDefinition Rjaw2 = partdefinition.addOrReplaceChild("Rjaw2",
				CubeListBuilder.create().texOffs(63, 40).addBox(0.0F, 1.0F, -3.0F, 21.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, -3.0F, -56.0F, 0.0F, 2.3038349F, 0.0F));

		PartDefinition Ljaw3 = partdefinition.addOrReplaceChild("Ljaw3",
				CubeListBuilder.create().texOffs(0, 18).addBox(11.0F, 2.0F, 14.0F, 23.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -3.0F, -56.0F, 0.0F, 1.710423F, 0.0F));

		PartDefinition Rjaw3 = partdefinition.addOrReplaceChild("Rjaw3",
				CubeListBuilder.create().texOffs(0, 18).addBox(11.0F, 2.0F, -17.0F, 23.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, -3.0F, -56.0F, 0.0F, 1.413717F, 0.0F));

		PartDefinition Tail = partdefinition.addOrReplaceChild("Tail",
				CubeListBuilder.create().texOffs(130, 0).addBox(-5.0F, -5.0F, -5.0F, 10.0F, 10.0F, 49.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -32.0F, 69.0F));

		PartDefinition HeadSpike1 = partdefinition.addOrReplaceChild("HeadSpike1",
				CubeListBuilder.create().texOffs(74, 0).addBox(-1.0F, -1.0F, -10.0F, 2.0F, 2.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -20.0F, -60.0F));

		PartDefinition HeadSpike2 = partdefinition.addOrReplaceChild("HeadSpike2",
				CubeListBuilder.create().texOffs(74, 0).addBox(-1.0F, -1.0F, -10.0F, 2.0F, 2.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -20.0F, -60.0F));

		PartDefinition Hip1 = partdefinition.addOrReplaceChild("Hip1",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(22.0F, -3.0F, 44.0F));

		PartDefinition Hip2 = partdefinition.addOrReplaceChild("Hip2",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-32.0F, -3.0F, 44.0F));

		PartDefinition Hip3 = partdefinition.addOrReplaceChild("Hip3",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(16.0F, -1.0F, 12.0F));

		PartDefinition Hip4 = partdefinition.addOrReplaceChild("Hip4",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, -1.0F, 12.0F));

		PartDefinition Hip5 = partdefinition.addOrReplaceChild("Hip5",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(16.0F, -1.0F, -11.0F));

		PartDefinition Hip6 = partdefinition.addOrReplaceChild("Hip6",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, -1.0F, -11.0F));

		PartDefinition Hip7 = partdefinition.addOrReplaceChild("Hip7",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(13.0F, -3.0F, -33.0F));

		PartDefinition Hip8 = partdefinition.addOrReplaceChild("Hip8",
				CubeListBuilder.create().texOffs(70, 60).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-23.0F, -3.0F, -33.0F));

		return LayerDefinition.create(meshdefinition, 256, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg1p1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg1p2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg1p3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("FootSpike1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("FootSpike2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("FootSpike3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("FootSpike4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LegBump1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LegBump2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Tail").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 0.0F * 0.5F) * 0.12F; part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Leg1p1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1p3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FootSpike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FootSpike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FootSpike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FootSpike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.AnkleSpike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.AnkleSpike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.AnkleSpike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.AnkleSpike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LowerKnee.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.UpperKnee.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegBump1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegBump2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LowerKnee2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.UpperKnee2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HipJoint.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyCenter.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ljaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rjaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ljaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rjaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ljaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rjaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadSpike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadSpike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
