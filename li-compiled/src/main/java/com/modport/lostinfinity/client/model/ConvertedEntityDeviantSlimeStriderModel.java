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

public class ConvertedEntityDeviantSlimeStriderModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_slime_strider_model"), "main");
	private final ModelPart arml3;
	private final ModelPart arml1;
	private final ModelPart armr2;
	private final ModelPart arml11;
	private final ModelPart arml8;
	private final ModelPart arml6;
	private final ModelPart armr3;
	private final ModelPart armr11;
	private final ModelPart armr12;
	private final ModelPart armr6;
	private final ModelPart tail3;
	private final ModelPart armr9;
	private final ModelPart armr5;
	private final ModelPart head2;
	private final ModelPart arml2;
	private final ModelPart armr4;
	private final ModelPart arml4;
	private final ModelPart arml12;
	private final ModelPart armr7;
	private final ModelPart arml5;
	private final ModelPart arml7;
	private final ModelPart tail2;
	private final ModelPart arml10;
	private final ModelPart armr10;
	private final ModelPart body;
	private final ModelPart armr1;
	private final ModelPart body2;
	private final ModelPart tail1;
	private final ModelPart arml9;
	private final ModelPart head1;
	private final ModelPart armr8;

	public ConvertedEntityDeviantSlimeStriderModel(ModelPart root) {
		this.root = root;
		this.arml3 = root.getChild("arml3");
		this.arml1 = root.getChild("arml1");
		this.armr2 = root.getChild("armr2");
		this.arml11 = root.getChild("arml11");
		this.arml8 = root.getChild("arml8");
		this.arml6 = root.getChild("arml6");
		this.armr3 = root.getChild("armr3");
		this.armr11 = root.getChild("armr11");
		this.armr12 = root.getChild("armr12");
		this.armr6 = root.getChild("armr6");
		this.tail3 = root.getChild("tail3");
		this.armr9 = root.getChild("armr9");
		this.armr5 = root.getChild("armr5");
		this.head2 = root.getChild("head2");
		this.arml2 = root.getChild("arml2");
		this.armr4 = root.getChild("armr4");
		this.arml4 = root.getChild("arml4");
		this.arml12 = root.getChild("arml12");
		this.armr7 = root.getChild("armr7");
		this.arml5 = root.getChild("arml5");
		this.arml7 = root.getChild("arml7");
		this.tail2 = root.getChild("tail2");
		this.arml10 = root.getChild("arml10");
		this.armr10 = root.getChild("armr10");
		this.body = root.getChild("body");
		this.armr1 = root.getChild("armr1");
		this.body2 = root.getChild("body2");
		this.tail1 = root.getChild("tail1");
		this.arml9 = root.getChild("arml9");
		this.head1 = root.getChild("head1");
		this.armr8 = root.getChild("armr8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition arml3 = partdefinition.addOrReplaceChild("arml3",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 5.5F));

		PartDefinition arml1 = partdefinition.addOrReplaceChild("arml1",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, -0.5F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(0, 38).addBox(-8.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, -0.5F));

		PartDefinition arml11 = partdefinition.addOrReplaceChild("arml11",
				CubeListBuilder.create().texOffs(32, 48).addBox(3.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 11.5F));

		PartDefinition arml8 = partdefinition.addOrReplaceChild("arml8",
				CubeListBuilder.create().texOffs(0, 38).addBox(3.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 17.5F));

		PartDefinition arml6 = partdefinition.addOrReplaceChild("arml6",
				CubeListBuilder.create().texOffs(0, 38).addBox(3.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 11.5F));

		PartDefinition armr3 = partdefinition.addOrReplaceChild("armr3",
				CubeListBuilder.create().texOffs(0, 32).addBox(-3.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 5.5F));

		PartDefinition armr11 = partdefinition.addOrReplaceChild("armr11",
				CubeListBuilder.create().texOffs(0, 48).addBox(-4.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 11.5F));

		PartDefinition armr12 = partdefinition.addOrReplaceChild("armr12",
				CubeListBuilder.create().texOffs(0, 48).addBox(-4.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 17.5F));

		PartDefinition armr6 = partdefinition.addOrReplaceChild("armr6",
				CubeListBuilder.create().texOffs(0, 38).addBox(-8.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 11.5F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(35, 40).addBox(-4.0F, 1.5F, 25.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -2.0F));

		PartDefinition armr9 = partdefinition.addOrReplaceChild("armr9",
				CubeListBuilder.create().texOffs(0, 48).addBox(-4.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, -0.5F));

		PartDefinition armr5 = partdefinition.addOrReplaceChild("armr5",
				CubeListBuilder.create().texOffs(0, 32).addBox(-3.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 11.5F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-3.0F, -1.5F, -8.5F, 4.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.2F, 19.0F, -2.0F));

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(0, 38).addBox(3.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, -0.5F));

		PartDefinition armr4 = partdefinition.addOrReplaceChild("armr4",
				CubeListBuilder.create().texOffs(0, 38).addBox(-8.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 5.5F));

		PartDefinition arml4 = partdefinition.addOrReplaceChild("arml4",
				CubeListBuilder.create().texOffs(0, 38).addBox(3.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 5.5F));

		PartDefinition arml12 = partdefinition.addOrReplaceChild("arml12",
				CubeListBuilder.create().texOffs(32, 48).addBox(3.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 17.5F));

		PartDefinition armr7 = partdefinition.addOrReplaceChild("armr7",
				CubeListBuilder.create().texOffs(0, 32).addBox(-3.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 17.5F));

		PartDefinition arml5 = partdefinition.addOrReplaceChild("arml5",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 11.5F));

		PartDefinition arml7 = partdefinition.addOrReplaceChild("arml7",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 17.5F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(35, 40).addBox(-4.0F, 1.5F, 22.5F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -2.0F));

		PartDefinition arml10 = partdefinition.addOrReplaceChild("arml10",
				CubeListBuilder.create().texOffs(32, 48).addBox(3.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 5.5F));

		PartDefinition armr10 = partdefinition.addOrReplaceChild("armr10",
				CubeListBuilder.create().texOffs(0, 48).addBox(-4.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 5.5F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(7, 38).addBox(-1.0F, -4.0F, -0.5F, 1.0F, 4.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -2.0F));

		PartDefinition armr1 = partdefinition.addOrReplaceChild("armr1",
				CubeListBuilder.create().texOffs(0, 32).addBox(-3.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, -0.5F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(6, 0).addBox(-3.0F, 0.0F, -0.5F, 6.0F, 4.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -2.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(18, 28).addBox(-2.0F, 0.5F, 21.5F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -2.0F));

		PartDefinition arml9 = partdefinition.addOrReplaceChild("arml9",
				CubeListBuilder.create().texOffs(32, 48).addBox(3.0F, -4.5F, -2.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, -0.5F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -1.5F, -8.5F, 4.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 19.0F, -2.0F));

		PartDefinition armr8 = partdefinition.addOrReplaceChild("armr8",
				CubeListBuilder.create().texOffs(0, 38).addBox(-8.0F, -1.5F, -2.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 17.5F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantSlimeStriderModelAnimation.ConvertedEntityDeviantSlimeStriderModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantSlimeStriderModelAnimation.ConvertedEntityDeviantSlimeStriderModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.arml3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
