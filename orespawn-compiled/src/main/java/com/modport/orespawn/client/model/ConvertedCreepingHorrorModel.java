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

public class ConvertedCreepingHorrorModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_creeping_horror_model"), "main");
	private final ModelPart body;
	private final ModelPart leg1;
	private final ModelPart leg1part2;
	private final ModelPart leg2;
	private final ModelPart leg2part2;
	private final ModelPart leg3;
	private final ModelPart leg3part2;
	private final ModelPart leg4;
	private final ModelPart leg4part2;
	private final ModelPart tailseg1;
	private final ModelPart tailseg2;
	private final ModelPart tailseg3;
	private final ModelPart pincer1;
	private final ModelPart pincer1part2;
	private final ModelPart pincer2;
	private final ModelPart pincer2part2;
	private final ModelPart spike1;
	private final ModelPart spike2;
	private final ModelPart spike3;
	private final ModelPart spike4;
	private final ModelPart spike5;
	private final ModelPart insides1;
	private final ModelPart insides2;
	private final ModelPart insides3;
	private final ModelPart insides4;
	private final ModelPart insides5;

	public ConvertedCreepingHorrorModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.leg1 = root.getChild("leg1");
		this.leg1part2 = root.getChild("leg1part2");
		this.leg2 = root.getChild("leg2");
		this.leg2part2 = root.getChild("leg2part2");
		this.leg3 = root.getChild("leg3");
		this.leg3part2 = root.getChild("leg3part2");
		this.leg4 = root.getChild("leg4");
		this.leg4part2 = root.getChild("leg4part2");
		this.tailseg1 = root.getChild("tailseg1");
		this.tailseg2 = root.getChild("tailseg2");
		this.tailseg3 = root.getChild("tailseg3");
		this.pincer1 = root.getChild("pincer1");
		this.pincer1part2 = root.getChild("pincer1part2");
		this.pincer2 = root.getChild("pincer2");
		this.pincer2part2 = root.getChild("pincer2part2");
		this.spike1 = root.getChild("spike1");
		this.spike2 = root.getChild("spike2");
		this.spike3 = root.getChild("spike3");
		this.spike4 = root.getChild("spike4");
		this.spike5 = root.getChild("spike5");
		this.insides1 = root.getChild("insides1");
		this.insides2 = root.getChild("insides2");
		this.insides3 = root.getChild("insides3");
		this.insides4 = root.getChild("insides4");
		this.insides5 = root.getChild("insides5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 30).addBox(-4.0F, -5.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(65, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 18.0F, -2.0F, 0.0F, 0.5759587F, 0.1919862F));

		PartDefinition leg1part2 = partdefinition.addOrReplaceChild("leg1part2",
				CubeListBuilder.create().texOffs(37, 5).addBox(13.0100002F, -1.01F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 18.0F, -2.0F, 0.0F, 0.5759587F, 0.1919862F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(65, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 18.0F, 2.0F, 0.0F, -0.5759587F, 0.1919862F));

		PartDefinition leg2part2 = partdefinition.addOrReplaceChild("leg2part2",
				CubeListBuilder.create().texOffs(37, 5).addBox(13.0100002F, -1.01F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 18.0F, 2.0F, 0.0F, -0.5759587F, 0.1919862F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(28, 0).addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 18.0F, -2.0F, 0.0F, -0.5759587F, -0.1919862F));

		PartDefinition leg3part2 = partdefinition.addOrReplaceChild("leg3part2",
				CubeListBuilder.create().texOffs(28, 5).addBox(-15.0100002F, -1.01F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 18.0F, -2.0F, 0.0F, -0.5759587F, -0.1919862F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(28, 0).addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 18.0F, 2.0F, 0.0F, 0.5759587F, -0.1919862F));

		PartDefinition leg4part2 = partdefinition.addOrReplaceChild("leg4part2",
				CubeListBuilder.create().texOffs(28, 5).addBox(-15.0100002F, -1.01F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 18.0F, 2.0F, 0.0F, 0.5759587F, -0.1919862F));

		PartDefinition tailseg1 = partdefinition.addOrReplaceChild("tailseg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(-2.0F, -1.0F, 0.0F, 4.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 3.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition tailseg2 = partdefinition.addOrReplaceChild("tailseg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 3.0F, 7.0F, 2.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 3.0F, -0.0349066F, 0.0F, 0.0F));

		PartDefinition tailseg3 = partdefinition.addOrReplaceChild("tailseg3",
				CubeListBuilder.create().texOffs(0, 24).addBox(-1.5F, 1.0F, 6.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 3.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition pincer1 = partdefinition.addOrReplaceChild("pincer1",
				CubeListBuilder.create().texOffs(26, 30).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 19.0F, -3.0F, 0.0F, -0.2230717F, 0.0F));

		PartDefinition pincer1part2 = partdefinition.addOrReplaceChild("pincer1part2",
				CubeListBuilder.create().texOffs(26, 30).addBox(-0.5F, -0.5F, -5.0100002F, 2.0F, 1.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 19.0F, -3.0F, 0.0F, -0.2230717F, 0.0F));

		PartDefinition pincer2 = partdefinition.addOrReplaceChild("pincer2",
				CubeListBuilder.create().texOffs(26, 30).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 19.0F, -3.0F, 0.0F, 0.2230705F, 0.0F));

		PartDefinition pincer2part2 = partdefinition.addOrReplaceChild("pincer2part2",
				CubeListBuilder.create().texOffs(26, 28).addBox(-1.5F, -0.5F, -5.0100002F, 2.0F, 1.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 19.0F, -3.0F, 0.0F, 0.2230705F, 0.0F));

		PartDefinition spike1 = partdefinition.addOrReplaceChild("spike1",
				CubeListBuilder.create().texOffs(26, 13).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 16.0F, -2.0F, 0.7063936F, -0.2602503F, 0.0F));

		PartDefinition spike2 = partdefinition.addOrReplaceChild("spike2",
				CubeListBuilder.create().texOffs(26, 13).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 16.0F, 1.0F, 0.7063936F, -0.111544F, 0.0F));

		PartDefinition spike3 = partdefinition.addOrReplaceChild("spike3",
				CubeListBuilder.create().texOffs(26, 13).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, 1.0F, 0.7063936F, 0.1115358F, 0.0F));

		PartDefinition spike4 = partdefinition.addOrReplaceChild("spike4",
				CubeListBuilder.create().texOffs(26, 13).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 16.0F, -2.0F, 0.7063936F, 0.260246F, 0.0F));

		PartDefinition spike5 = partdefinition.addOrReplaceChild("spike5",
				CubeListBuilder.create().texOffs(26, 13).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -3.0F, 0.7063936F, 0.0F, 0.0F));

		PartDefinition insides1 = partdefinition.addOrReplaceChild("insides1",
				CubeListBuilder.create().texOffs(0, 30).addBox(-2.0F, -3.0F, -3.0F, 4.0F, 4.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition insides2 = partdefinition.addOrReplaceChild("insides2",
				CubeListBuilder.create().texOffs(-1, 29).addBox(-2.0F, -3.0F, -4.0F, 4.0F, 0.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition insides3 = partdefinition.addOrReplaceChild("insides3",
				CubeListBuilder.create().texOffs(-1, 29).addBox(-2.0F, 1.0F, -4.0F, 4.0F, 0.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition insides4 = partdefinition.addOrReplaceChild("insides4",
				CubeListBuilder.create().texOffs(0, 29).addBox(-2.0F, -3.0F, -4.0F, 0.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition insides5 = partdefinition.addOrReplaceChild("insides5",
				CubeListBuilder.create().texOffs(0, 29).addBox(2.0F, -3.0F, -4.0F, 0.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedCreepingHorrorModelAnimation.ConvertedCreepingHorrorModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedCreepingHorrorModelAnimation.ConvertedCreepingHorrorModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailseg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailseg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailseg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.insides1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.insides2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.insides3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.insides4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.insides5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
