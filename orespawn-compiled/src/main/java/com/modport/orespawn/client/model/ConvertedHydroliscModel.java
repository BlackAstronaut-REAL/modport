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

public class ConvertedHydroliscModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_hydrolisc_model"), "main");
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart body2;
	private final ModelPart lb2;
	private final ModelPart lb1;
	private final ModelPart spine3;
	private final ModelPart spine4;
	private final ModelPart rb1;
	private final ModelPart rb2;
	private final ModelPart spine1;
	private final ModelPart spine2;
	private final ModelPart lb3;
	private final ModelPart rb3;
	private final ModelPart body1;
	private final ModelPart body0;
	private final ModelPart lf1;
	private final ModelPart rf1;
	private final ModelPart rb6;
	private final ModelPart rb4;
	private final ModelPart rb5;
	private final ModelPart lb6;
	private final ModelPart lb5;
	private final ModelPart lb4;
	private final ModelPart head3;
	private final ModelPart feather3;
	private final ModelPart feather1;
	private final ModelPart feather2;
	private final ModelPart head1;
	private final ModelPart rf2;
	private final ModelPart rf3;
	private final ModelPart rf4;
	private final ModelPart rf5;
	private final ModelPart rf6;
	private final ModelPart lf2;
	private final ModelPart lf3;
	private final ModelPart lf4;
	private final ModelPart lf5;
	private final ModelPart lf6;
	private final ModelPart head2;
	private final ModelPart tail1;

	public ConvertedHydroliscModel(ModelPart root) {
		this.root = root;
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.body2 = root.getChild("body2");
		this.lb2 = root.getChild("lb2");
		this.lb1 = root.getChild("lb1");
		this.spine3 = root.getChild("spine3");
		this.spine4 = root.getChild("spine4");
		this.rb1 = root.getChild("rb1");
		this.rb2 = root.getChild("rb2");
		this.spine1 = root.getChild("spine1");
		this.spine2 = root.getChild("spine2");
		this.lb3 = root.getChild("lb3");
		this.rb3 = root.getChild("rb3");
		this.body1 = root.getChild("body1");
		this.body0 = root.getChild("body0");
		this.lf1 = root.getChild("lf1");
		this.rf1 = root.getChild("rf1");
		this.rb6 = root.getChild("rb6");
		this.rb4 = root.getChild("rb4");
		this.rb5 = root.getChild("rb5");
		this.lb6 = root.getChild("lb6");
		this.lb5 = root.getChild("lb5");
		this.lb4 = root.getChild("lb4");
		this.head3 = root.getChild("head3");
		this.feather3 = root.getChild("feather3");
		this.feather1 = root.getChild("feather1");
		this.feather2 = root.getChild("feather2");
		this.head1 = root.getChild("head1");
		this.rf2 = root.getChild("rf2");
		this.rf3 = root.getChild("rf3");
		this.rf4 = root.getChild("rf4");
		this.rf5 = root.getChild("rf5");
		this.rf6 = root.getChild("rf6");
		this.lf2 = root.getChild("lf2");
		this.lf3 = root.getChild("lf3");
		this.lf4 = root.getChild("lf4");
		this.lf5 = root.getChild("lf5");
		this.lf6 = root.getChild("lf6");
		this.head2 = root.getChild("head2");
		this.tail1 = root.getChild("tail1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(29, 3).addBox(-1.0F, 0.0F, -0.8F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 20.0F, 13.53333F, 1.392442F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(39, 0).addBox(-1.0F, -1.0F, -2.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 20.0F, 21.0F, 1.7270499F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 99).addBox(-2.0F, 14.0F, 0.0F, 6.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -0.0523599F, 0.0F, 0.0F));

		PartDefinition lb2 = partdefinition.addOrReplaceChild("lb2",
				CubeListBuilder.create().texOffs(45, 13).addBox(0.0F, 0.0F, 3.0F, 3.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, -0.4886922F, 0.0F, 0.0F));

		PartDefinition lb1 = partdefinition.addOrReplaceChild("lb1",
				CubeListBuilder.create().texOffs(46, 22).addBox(-1.0F, 0.0F, 0.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 15.0F, 0.0F));

		PartDefinition spine3 = partdefinition.addOrReplaceChild("spine3",
				CubeListBuilder.create().texOffs(11, 31).addBox(-1.0F, -5.0F, 0.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 14.0F, 6.0F, -1.117011F, 0.0F, 0.0F));

		PartDefinition spine4 = partdefinition.addOrReplaceChild("spine4",
				CubeListBuilder.create().texOffs(0, 30).addBox(-1.0F, -10.5F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 14.0F, 6.0F, -1.343904F, 0.0F, 0.0F));

		PartDefinition rb1 = partdefinition.addOrReplaceChild("rb1",
				CubeListBuilder.create().texOffs(46, 22).addBox(-4.0F, 0.0F, 0.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 15.0F, 0.0F));

		PartDefinition rb2 = partdefinition.addOrReplaceChild("rb2",
				CubeListBuilder.create().texOffs(45, 13).addBox(-4.0F, 0.0F, 2.0F, 3.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, 0.0F, -0.4886922F, 0.0F, 0.0F));

		PartDefinition spine1 = partdefinition.addOrReplaceChild("spine1",
				CubeListBuilder.create().texOffs(33, 19).addBox(-1.0F, -5.0F, 0.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 14.0F, 0.0F, -0.8552113F, 0.0F, 0.0F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create().texOffs(21, 19).addBox(-1.0F, -10.5F, -1.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 14.0F, 0.0F, -1.169371F, 0.0F, 0.0F));

		PartDefinition lb3 = partdefinition.addOrReplaceChild("lb3",
				CubeListBuilder.create().texOffs(0, 58).addBox(0.0F, -8.0F, -2.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, -2.3476231F, 0.0F, 0.0F));

		PartDefinition rb3 = partdefinition.addOrReplaceChild("rb3",
				CubeListBuilder.create().texOffs(0, 58).addBox(-4.0F, -8.0F, -2.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, 0.0F, -2.3476231F, 0.0F, 0.0F));

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 79).addBox(-2.0F, 16.0F, -7.0F, 4.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -1.0F, 2.0F));

		PartDefinition body0 = partdefinition.addOrReplaceChild("body0",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 14.0F, -13.0F, 4.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0523599F, 0.0F, 0.0F));

		PartDefinition lf1 = partdefinition.addOrReplaceChild("lf1",
				CubeListBuilder.create().texOffs(45, 32).addBox(-1.0F, 0.0F, -2.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 14.0F, -7.0F));

		PartDefinition rf1 = partdefinition.addOrReplaceChild("rf1",
				CubeListBuilder.create().texOffs(45, 32).addBox(-3.0F, 0.0F, -2.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 14.0F, -7.0F));

		PartDefinition rb6 = partdefinition.addOrReplaceChild("rb6",
				CubeListBuilder.create().texOffs(30, 39).addBox(-3.5F, 7.0F, 2.0F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, 0.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition rb4 = partdefinition.addOrReplaceChild("rb4",
				CubeListBuilder.create().texOffs(20, 39).addBox(-2.0F, 3.0F, 6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, 0.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition rb5 = partdefinition.addOrReplaceChild("rb5",
				CubeListBuilder.create().texOffs(20, 39).addBox(-4.0F, 3.0F, 6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 15.0F, 0.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition lb6 = partdefinition.addOrReplaceChild("lb6",
				CubeListBuilder.create().texOffs(30, 39).addBox(0.5F, 7.0F, 2.0F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition lb5 = partdefinition.addOrReplaceChild("lb5",
				CubeListBuilder.create().texOffs(20, 39).addBox(2.0F, 3.0F, 6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition lb4 = partdefinition.addOrReplaceChild("lb4",
				CubeListBuilder.create().texOffs(20, 39).addBox(0.0F, 3.0F, 6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(38, 50).addBox(0.0F, 0.0F, 0.0F, 4.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, -13.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition feather3 = partdefinition.addOrReplaceChild("feather3",
				CubeListBuilder.create().texOffs(25, 117).addBox(0.0F, 0.0F, 1.0F, 1.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 12.0F, -8.0F, 0.3490659F, 0.2617994F, 0.0F));

		PartDefinition feather1 = partdefinition.addOrReplaceChild("feather1",
				CubeListBuilder.create().texOffs(34, 100).addBox(0.0F, 0.0F, 1.0F, 1.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.3490659F, -0.2617994F, 0.0F));

		PartDefinition feather2 = partdefinition.addOrReplaceChild("feather2",
				CubeListBuilder.create().texOffs(0, 116).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 11.0F, -6.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(38, 41).addBox(0.0F, 0.0F, 0.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, -15.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition rf2 = partdefinition.addOrReplaceChild("rf2",
				CubeListBuilder.create().texOffs(19, 58).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, -7.0F, -0.4886922F, 0.0F, 0.0F));

		PartDefinition rf3 = partdefinition.addOrReplaceChild("rf3",
				CubeListBuilder.create().texOffs(19, 47).addBox(-3.0F, -7.0F, 0.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, -7.0F, -2.3476231F, 0.0F, 0.0F));

		PartDefinition rf4 = partdefinition.addOrReplaceChild("rf4",
				CubeListBuilder.create().texOffs(20, 39).addBox(0.0F, 6.0F, 4.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 14.0F, -7.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition rf5 = partdefinition.addOrReplaceChild("rf5",
				CubeListBuilder.create().texOffs(20, 39).addBox(-2.0F, 6.0F, 4.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 14.0F, -7.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition rf6 = partdefinition.addOrReplaceChild("rf6",
				CubeListBuilder.create().texOffs(30, 39).addBox(-2.5F, 6.0F, 0.0F, 2.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, -7.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition lf2 = partdefinition.addOrReplaceChild("lf2",
				CubeListBuilder.create().texOffs(19, 58).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 14.0F, -7.0F, -0.4886922F, 0.0F, 0.0F));

		PartDefinition lf3 = partdefinition.addOrReplaceChild("lf3",
				CubeListBuilder.create().texOffs(19, 47).addBox(0.0F, -7.0F, 0.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 14.0F, -7.0F, -2.3476231F, 0.0F, 0.0F));

		PartDefinition lf4 = partdefinition.addOrReplaceChild("lf4",
				CubeListBuilder.create().texOffs(20, 39).addBox(0.0F, 6.0F, 4.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 14.0F, -7.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition lf5 = partdefinition.addOrReplaceChild("lf5",
				CubeListBuilder.create().texOffs(20, 39).addBox(2.0F, 6.0F, 4.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 14.0F, -7.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition lf6 = partdefinition.addOrReplaceChild("lf6",
				CubeListBuilder.create().texOffs(30, 39).addBox(0.5F, 6.0F, -2.0F, 2.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 14.0F, -5.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(19, 80).addBox(-1.0F, 16.0F, -16.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.1047198F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(9, 18).addBox(-1.0F, -1.0F, -3.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 15.0F, 9.0F, 1.095163F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedHydroliscModelAnimation.ConvertedHydroliscModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedHydroliscModelAnimation.ConvertedHydroliscModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head3").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lb2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lb1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rb1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rb2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lb3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rb3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rb6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rb4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rb5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lb6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lb5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lb4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feather3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feather1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feather2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
