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

public class ConvertedEntitySpykerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_spyker_model"), "main");
	private final ModelPart spike9;
	private final ModelPart head;
	private final ModelPart spike2;
	private final ModelPart spike8;
	private final ModelPart legbl;
	private final ModelPart legfl;
	private final ModelPart legfr;
	private final ModelPart head4;
	private final ModelPart spike6;
	private final ModelPart spike10;
	private final ModelPart head3;
	private final ModelPart head2;
	private final ModelPart spike;
	private final ModelPart spike5;
	private final ModelPart head5;
	private final ModelPart spike3;
	private final ModelPart spike4;
	private final ModelPart legbr;
	private final ModelPart body;
	private final ModelPart spike7;

	public ConvertedEntitySpykerModel(ModelPart root) {
		this.root = root;
		this.spike9 = root.getChild("spike9");
		this.head = root.getChild("head");
		this.spike2 = root.getChild("spike2");
		this.spike8 = root.getChild("spike8");
		this.legbl = root.getChild("legbl");
		this.legfl = root.getChild("legfl");
		this.legfr = root.getChild("legfr");
		this.head4 = root.getChild("head4");
		this.spike6 = root.getChild("spike6");
		this.spike10 = root.getChild("spike10");
		this.head3 = root.getChild("head3");
		this.head2 = root.getChild("head2");
		this.spike = root.getChild("spike");
		this.spike5 = root.getChild("spike5");
		this.head5 = root.getChild("head5");
		this.spike3 = root.getChild("spike3");
		this.spike4 = root.getChild("spike4");
		this.legbr = root.getChild("legbr");
		this.body = root.getChild("body");
		this.spike7 = root.getChild("spike7");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition spike9 = partdefinition.addOrReplaceChild("spike9",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -3.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -6.0F, 8.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition spike2 = partdefinition.addOrReplaceChild("spike2",
				CubeListBuilder.create().texOffs(18, 27).addBox(-1.0F, -12.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, 0.0F));

		PartDefinition spike8 = partdefinition.addOrReplaceChild("spike8",
				CubeListBuilder.create().texOffs(18, 27).addBox(-1.0F, -12.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 3.0F, 0.0F, 0.0F, 0.8726646F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(0, 11).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 14.0F, 7.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(0, 11).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 14.0F, -5.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(0, 11).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 14.0F, -5.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(28, 0).addBox(-4.0F, -4.0F, -9.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition spike6 = partdefinition.addOrReplaceChild("spike6",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 1.5F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition spike10 = partdefinition.addOrReplaceChild("spike10",
				CubeListBuilder.create().texOffs(18, 27).addBox(-1.0F, -12.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -3.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(41, 0).addBox(3.0F, -4.0F, -13.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(41, 0).addBox(-4.0F, -4.0F, -13.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition spike = partdefinition.addOrReplaceChild("spike",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, 0.0F));

		PartDefinition spike5 = partdefinition.addOrReplaceChild("spike5",
				CubeListBuilder.create().texOffs(18, 27).addBox(-1.0F, -12.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 1.5F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(28, 0).addBox(2.0F, -4.0F, -9.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition spike3 = partdefinition.addOrReplaceChild("spike3",
				CubeListBuilder.create().texOffs(18, 27).addBox(-1.0F, -12.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -1.5F, 0.0F, 0.0F, -0.4363323F));

		PartDefinition spike4 = partdefinition.addOrReplaceChild("spike4",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -1.5F, 0.0F, 0.0F, -0.4363323F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(0, 11).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 14.0F, 7.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(28, 8).addBox(-5.0F, -10.0F, -7.0F, 10.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.5F, 1.0F, 1.5707964F, 0.0F, 0.0F));

		PartDefinition spike7 = partdefinition.addOrReplaceChild("spike7",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 3.0F, 0.0F, 0.0F, 0.8726646F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntitySpykerModelAnimation.ConvertedEntitySpykerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntitySpykerModelAnimation.ConvertedEntitySpykerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.spike9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
