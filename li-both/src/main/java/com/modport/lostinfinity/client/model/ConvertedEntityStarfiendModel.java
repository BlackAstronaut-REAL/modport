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

public class ConvertedEntityStarfiendModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_starfiend_model"), "main");
	private final ModelPart head2;
	private final ModelPart head5;
	private final ModelPart head1;
	private final ModelPart body2;
	private final ModelPart legr;
	private final ModelPart arml;
	private final ModelPart star;
	private final ModelPart legr2;
	private final ModelPart legl;
	private final ModelPart head3;
	private final ModelPart body3;
	private final ModelPart body;
	private final ModelPart star3;
	private final ModelPart arml2;
	private final ModelPart star2;
	private final ModelPart armr2;
	private final ModelPart legl2;
	private final ModelPart head4;
	private final ModelPart armr;

	public ConvertedEntityStarfiendModel(ModelPart root) {
		this.root = root;
		this.head2 = root.getChild("head2");
		this.head5 = root.getChild("head5");
		this.head1 = root.getChild("head1");
		this.body2 = root.getChild("body2");
		this.legr = root.getChild("legr");
		this.arml = root.getChild("arml");
		this.star = root.getChild("star");
		this.legr2 = root.getChild("legr2");
		this.legl = root.getChild("legl");
		this.head3 = root.getChild("head3");
		this.body3 = root.getChild("body3");
		this.body = root.getChild("body");
		this.star3 = root.getChild("star3");
		this.arml2 = root.getChild("arml2");
		this.star2 = root.getChild("star2");
		this.armr2 = root.getChild("armr2");
		this.legl2 = root.getChild("legl2");
		this.head4 = root.getChild("head4");
		this.armr = root.getChild("armr");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.5F, -7.0F, -3.5F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(3, 0).addBox(-4.0F, -3.0F, -4.0F, 8.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, -7.0F, 1.5F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(16, 16).mirror().addBox(2.5F, 4.0F, -2.0F, 2.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -1.0F, 1.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 12.0F, 4.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(40, 0).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 2.0F, 1.5F));

		PartDefinition star = partdefinition.addOrReplaceChild("star",
				CubeListBuilder.create().texOffs(16, 48).addBox(-2.5F, -2.5F, -0.5F, 5.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.5F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition legr2 = partdefinition.addOrReplaceChild("legr2",
				CubeListBuilder.create().texOffs(0, 35).addBox(-2.0F, 9.0F, -8.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 12.0F, 4.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.0F, 12.0F, 4.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(1.5F, -7.0F, -3.5F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(22, 35).addBox(-6.0F, 0.0F, -2.5F, 12.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, 1.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.5F, 4.0F, -2.0F, 2.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, 1.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition star3 = partdefinition.addOrReplaceChild("star3",
				CubeListBuilder.create().texOffs(16, 48).addBox(-2.5F, -2.5F, -0.5F, 5.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.5F, 0.3490658F, 0.0F, 4.1887903F));

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, 10.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 2.0F, 1.5F));

		PartDefinition star2 = partdefinition.addOrReplaceChild("star2",
				CubeListBuilder.create().texOffs(16, 48).addBox(-2.5F, -2.5F, -0.5F, 5.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.5F, 0.3490658F, 0.0F, 2.0943952F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, 10.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 2.0F, 1.5F));

		PartDefinition legl2 = partdefinition.addOrReplaceChild("legl2",
				CubeListBuilder.create().texOffs(0, 35).mirror().addBox(-2.0F, 9.0F, -8.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.0F, 12.0F, 4.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-3.5F, -7.0F, 1.5F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(40, 0).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 2.0F, 1.5F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityStarfiendModelAnimation.ConvertedEntityStarfiendModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityStarfiendModelAnimation.ConvertedEntityStarfiendModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.star.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.star3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.star2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
