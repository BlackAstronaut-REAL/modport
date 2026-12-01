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

public class ConvertedEntityReflectalModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_reflectal_model"), "main");
	private final ModelPart headbar1;
	private final ModelPart legfl;
	private final ModelPart headbar2;
	private final ModelPart body;
	private final ModelPart flap1;
	private final ModelPart flap2;
	private final ModelPart horn2;
	private final ModelPart headbar3;
	private final ModelPart legfr;
	private final ModelPart head;
	private final ModelPart horn1;
	private final ModelPart legbl;
	private final ModelPart legbr;
	private final ModelPart headbar4;

	public ConvertedEntityReflectalModel(ModelPart root) {
		this.root = root;
		this.headbar1 = root.getChild("headbar1");
		this.legfl = root.getChild("legfl");
		this.headbar2 = root.getChild("headbar2");
		this.body = root.getChild("body");
		this.flap1 = root.getChild("flap1");
		this.flap2 = root.getChild("flap2");
		this.horn2 = root.getChild("horn2");
		this.headbar3 = root.getChild("headbar3");
		this.legfr = root.getChild("legfr");
		this.head = root.getChild("head");
		this.horn1 = root.getChild("horn1");
		this.legbl = root.getChild("legbl");
		this.legbr = root.getChild("legbr");
		this.headbar4 = root.getChild("headbar4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition headbar1 = partdefinition.addOrReplaceChild("headbar1",
				CubeListBuilder.create().texOffs(26, 0).addBox(-3.5F, 5.0F, -2.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(0, 36).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 18.0F, -5.0F));

		PartDefinition headbar2 = partdefinition.addOrReplaceChild("headbar2",
				CubeListBuilder.create().texOffs(26, 0).addBox(2.5F, 5.0F, -2.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(28, 8).addBox(-5.0F, -10.0F, -7.0F, 10.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.5F, 1.0F, 1.8325957F, 0.0F, 0.0F));

		PartDefinition flap1 = partdefinition.addOrReplaceChild("flap1",
				CubeListBuilder.create().texOffs(28, 35).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 8.8999996F, -2.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition flap2 = partdefinition.addOrReplaceChild("flap2",
				CubeListBuilder.create().texOffs(28, 35).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, 8.8999996F, -2.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition horn2 = partdefinition.addOrReplaceChild("horn2",
				CubeListBuilder.create().texOffs(0, 50).mirror().addBox(0.5F, -3.5F, -9.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition headbar3 = partdefinition.addOrReplaceChild("headbar3",
				CubeListBuilder.create().texOffs(26, 0).addBox(2.5F, -3.0F, -2.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(0, 36).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 18.0F, -5.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -6.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition horn1 = partdefinition.addOrReplaceChild("horn1",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.5F, -3.5F, -9.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 14.0F, 7.0F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(0, 19).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 14.0F, 7.0F));

		PartDefinition headbar4 = partdefinition.addOrReplaceChild("headbar4",
				CubeListBuilder.create().texOffs(26, 0).addBox(-3.5F, -3.0F, -2.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -6.0F, -0.3490658F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityReflectalModelAnimation.ConvertedEntityReflectalModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.headbar1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
