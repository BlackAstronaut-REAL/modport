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

public class ConvertedCaterKillerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cater_killer_model"), "main");
	private final ModelPart Head;
	private final ModelPart falsehead;
	private final ModelPart seg1;
	private final ModelPart ltusk1;
	private final ModelPart ltusk2;
	private final ModelPart rtusk1;
	private final ModelPart rtusk2;
	private final ModelPart ljaw;
	private final ModelPart rjaw;
	private final ModelPart seg1lspike;
	private final ModelPart seg1rspike;
	private final ModelPart seg1ltopspike;
	private final ModelPart seg1rtopspike;
	private final ModelPart seg1lleg;
	private final ModelPart seg1rleg;
	private final ModelPart seg2;
	private final ModelPart seg2lfoot;
	private final ModelPart seg2rfoot;
	private final ModelPart seg2ltopspike;
	private final ModelPart seg2rtopspike;
	private final ModelPart seg2lspike;
	private final ModelPart seg2rspike;
	private final ModelPart seg3;
	private final ModelPart seg3lfoot;
	private final ModelPart seg3rfoot;
	private final ModelPart seg3lspike;
	private final ModelPart seg3rspike;
	private final ModelPart seg3ltopspike;
	private final ModelPart seg3rtopspike;
	private final ModelPart seg3lbackspike;
	private final ModelPart seg3rbackspike;

	public ConvertedCaterKillerModel(ModelPart root) {
		this.root = root;
		this.Head = root.getChild("Head");
		this.falsehead = root.getChild("falsehead");
		this.seg1 = root.getChild("seg1");
		this.ltusk1 = root.getChild("ltusk1");
		this.ltusk2 = root.getChild("ltusk2");
		this.rtusk1 = root.getChild("rtusk1");
		this.rtusk2 = root.getChild("rtusk2");
		this.ljaw = root.getChild("ljaw");
		this.rjaw = root.getChild("rjaw");
		this.seg1lspike = root.getChild("seg1lspike");
		this.seg1rspike = root.getChild("seg1rspike");
		this.seg1ltopspike = root.getChild("seg1ltopspike");
		this.seg1rtopspike = root.getChild("seg1rtopspike");
		this.seg1lleg = root.getChild("seg1lleg");
		this.seg1rleg = root.getChild("seg1rleg");
		this.seg2 = root.getChild("seg2");
		this.seg2lfoot = root.getChild("seg2lfoot");
		this.seg2rfoot = root.getChild("seg2rfoot");
		this.seg2ltopspike = root.getChild("seg2ltopspike");
		this.seg2rtopspike = root.getChild("seg2rtopspike");
		this.seg2lspike = root.getChild("seg2lspike");
		this.seg2rspike = root.getChild("seg2rspike");
		this.seg3 = root.getChild("seg3");
		this.seg3lfoot = root.getChild("seg3lfoot");
		this.seg3rfoot = root.getChild("seg3rfoot");
		this.seg3lspike = root.getChild("seg3lspike");
		this.seg3rspike = root.getChild("seg3rspike");
		this.seg3ltopspike = root.getChild("seg3ltopspike");
		this.seg3rtopspike = root.getChild("seg3rtopspike");
		this.seg3lbackspike = root.getChild("seg3lbackspike");
		this.seg3rbackspike = root.getChild("seg3rbackspike");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 50).addBox(-8.0F, -8.0F, -8.0F, 16.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -8.0F, -12.0F));

		PartDefinition falsehead = partdefinition.addOrReplaceChild("falsehead",
				CubeListBuilder.create().texOffs(0, 100).addBox(-10.0F, -27.0F, -11.0F, 20.0F, 20.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -8.0F, -12.0F, -0.1570796F, 0.0F, 0.0F));

		PartDefinition seg1 = partdefinition.addOrReplaceChild("seg1",
				CubeListBuilder.create().texOffs(0, 200).addBox(-14.0F, -31.0F, 0.0F, 28.0F, 32.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -8.0F, -12.0F));

		PartDefinition ltusk1 = partdefinition.addOrReplaceChild("ltusk1",
				CubeListBuilder.create().texOffs(0, 140).addBox(-1.0F, -1.0F, -1.0F, 33.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -25.0F, -19.0F, 0.0F, 0.5585054F, 0.0F));

		PartDefinition ltusk2 = partdefinition.addOrReplaceChild("ltusk2",
				CubeListBuilder.create().texOffs(0, 160).addBox(0.0F, 0.0F, 0.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, -25.0F, -36.0F, 0.0F, 0.8028515F, 0.0F));

		PartDefinition rtusk1 = partdefinition.addOrReplaceChild("rtusk1",
				CubeListBuilder.create().texOffs(0, 150).addBox(-33.0F, 0.0F, 0.0F, 33.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -25.0F, -17.0F, 0.0F, -0.5585054F, 0.0F));

		PartDefinition rtusk2 = partdefinition.addOrReplaceChild("rtusk2",
				CubeListBuilder.create().texOffs(0, 170).addBox(-20.0F, 0.0F, 0.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, -24.0F, -34.0F, 0.0F, -0.8028515F, 0.0F));

		PartDefinition ljaw = partdefinition.addOrReplaceChild("ljaw",
				CubeListBuilder.create().texOffs(100, 50).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -1.0F, -18.0F, 0.0F, 0.0F, 0.1396263F));

		PartDefinition rjaw = partdefinition.addOrReplaceChild("rjaw",
				CubeListBuilder.create().texOffs(125, 50).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -1.0F, -18.0F, 0.0F, 0.0F, -0.1396263F));

		PartDefinition seg1lspike = partdefinition.addOrReplaceChild("seg1lspike",
				CubeListBuilder.create().texOffs(0, 260).addBox(-1.0F, -1.0F, -1.0F, 33.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -32.0F, -6.0F, 0.0F, 0.3316126F, -0.122173F));

		PartDefinition seg1rspike = partdefinition.addOrReplaceChild("seg1rspike",
				CubeListBuilder.create().texOffs(0, 270).addBox(-33.0F, -1.0F, -1.0F, 33.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -32.0F, -6.0F, 0.0F, -0.3316126F, 0.122173F));

		PartDefinition seg1ltopspike = partdefinition.addOrReplaceChild("seg1ltopspike",
				CubeListBuilder.create().texOffs(125, 260).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -39.0F, -6.0F, 0.0F, 0.0F, 0.1396263F));

		PartDefinition seg1rtopspike = partdefinition.addOrReplaceChild("seg1rtopspike",
				CubeListBuilder.create().texOffs(150, 260).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -39.0F, -6.0F, 0.0F, 0.0F, -0.1396263F));

		PartDefinition seg1lleg = partdefinition.addOrReplaceChild("seg1lleg",
				CubeListBuilder.create().texOffs(125, 200).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -5.0F, 0.0F, 0.0F, 0.1570796F));

		PartDefinition seg1rleg = partdefinition.addOrReplaceChild("seg1rleg",
				CubeListBuilder.create().texOffs(150, 200).addBox(0.0F, 0.0F, 0.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -8.0F, -5.0F, 0.0F, 0.0F, -0.1570796F));

		PartDefinition seg2 = partdefinition.addOrReplaceChild("seg2",
				CubeListBuilder.create().texOffs(0, 300).addBox(-20.0F, -17.0F, -9.0F, 40.0F, 34.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 32.0F));

		PartDefinition seg2lfoot = partdefinition.addOrReplaceChild("seg2lfoot",
				CubeListBuilder.create().texOffs(125, 300).addBox(-5.0F, 0.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(13.0F, 14.0F, 32.0F));

		PartDefinition seg2rfoot = partdefinition.addOrReplaceChild("seg2rfoot",
				CubeListBuilder.create().texOffs(175, 300).addBox(-5.0F, 0.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-13.0F, 14.0F, 32.0F));

		PartDefinition seg2ltopspike = partdefinition.addOrReplaceChild("seg2ltopspike",
				CubeListBuilder.create().texOffs(100, 360).addBox(-2.0F, -9.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -18.0F, 32.0F, 0.0F, 0.0F, 0.1396263F));

		PartDefinition seg2rtopspike = partdefinition.addOrReplaceChild("seg2rtopspike",
				CubeListBuilder.create().texOffs(125, 360).addBox(-2.0F, -9.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, -18.0F, 32.0F, 0.0F, 0.0F, -0.1396263F));

		PartDefinition seg2lspike = partdefinition.addOrReplaceChild("seg2lspike",
				CubeListBuilder.create().texOffs(0, 360).addBox(0.0F, -1.0F, -1.0F, 20.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, -9.0F, 32.0F, 0.0F, 0.0F, -0.0698132F));

		PartDefinition seg2rspike = partdefinition.addOrReplaceChild("seg2rspike",
				CubeListBuilder.create().texOffs(0, 370).addBox(-20.0F, -1.0F, -1.0F, 20.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, -9.0F, 32.0F, 0.0F, 0.0F, 0.0698132F));

		PartDefinition seg3 = partdefinition.addOrReplaceChild("seg3",
				CubeListBuilder.create().texOffs(0, 400).addBox(-15.0F, -14.0F, -7.0F, 30.0F, 28.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 48.0F));

		PartDefinition seg3lfoot = partdefinition.addOrReplaceChild("seg3lfoot",
				CubeListBuilder.create().texOffs(100, 400).addBox(-4.0F, 0.0F, -6.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, 16.0F, 48.0F));

		PartDefinition seg3rfoot = partdefinition.addOrReplaceChild("seg3rfoot",
				CubeListBuilder.create().texOffs(150, 400).addBox(-4.0F, 0.0F, -6.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, 16.0F, 48.0F));

		PartDefinition seg3lspike = partdefinition.addOrReplaceChild("seg3lspike",
				CubeListBuilder.create().texOffs(0, 450).addBox(0.0F, -1.0F, -1.0F, 14.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -4.0F, 48.0F, 0.0F, 0.0F, -0.0698132F));

		PartDefinition seg3rspike = partdefinition.addOrReplaceChild("seg3rspike",
				CubeListBuilder.create().texOffs(0, 460).addBox(-14.0F, -1.0F, -1.0F, 14.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, -4.0F, 48.0F, 0.0F, 0.0F, 0.0698132F));

		PartDefinition seg3ltopspike = partdefinition.addOrReplaceChild("seg3ltopspike",
				CubeListBuilder.create().texOffs(100, 450).addBox(-2.0F, -13.0F, -2.0F, 3.0F, 13.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, -10.0F, 48.0F, 0.0F, 0.0F, 0.1396263F));

		PartDefinition seg3rtopspike = partdefinition.addOrReplaceChild("seg3rtopspike",
				CubeListBuilder.create().texOffs(120, 450).addBox(-2.0F, -13.0F, -2.0F, 3.0F, 13.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -10.0F, 48.0F, 0.0F, 0.0F, -0.1396263F));

		PartDefinition seg3lbackspike = partdefinition.addOrReplaceChild("seg3lbackspike",
				CubeListBuilder.create().texOffs(50, 450).addBox(-2.0F, -20.0F, -2.0F, 4.0F, 20.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -8.0F, 54.0F, -0.9773844F, 0.2792527F, 0.1396263F));

		PartDefinition seg3rbackspike = partdefinition.addOrReplaceChild("seg3rbackspike",
				CubeListBuilder.create().texOffs(75, 450).addBox(-2.0F, -20.0F, -2.0F, 4.0F, 20.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -8.0F, 54.0F, -0.9773844F, -0.3490659F, 0.1396263F));

		return LayerDefinition.create(meshdefinition, 256, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedCaterKillerModelAnimation.ConvertedCaterKillerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedCaterKillerModelAnimation.ConvertedCaterKillerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.falsehead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltusk1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltusk2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtusk1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtusk2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ljaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rjaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1lspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1rspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1ltopspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1rtopspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1lleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg1rleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2lfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2rfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2ltopspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2rtopspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2lspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg2rspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3lfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3rfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3lspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3rspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3ltopspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3rtopspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3lbackspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.seg3rbackspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
