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

public class ConvertedEntityHurlerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_hurler_model"), "main");
	private final ModelPart head2;
	private final ModelPart legr2;
	private final ModelPart head4;
	private final ModelPart legr;
	private final ModelPart headfin3;
	private final ModelPart head3;
	private final ModelPart legl2;
	private final ModelPart legl;
	private final ModelPart headfin4;
	private final ModelPart headfin2;
	private final ModelPart head;
	private final ModelPart headfin1;

	public ConvertedEntityHurlerModel(ModelPart root) {
		this.root = root;
		this.head2 = root.getChild("head2");
		this.legr2 = root.getChild("legr2");
		this.head4 = root.getChild("head4");
		this.legr = root.getChild("legr");
		this.headfin3 = root.getChild("headfin3");
		this.head3 = root.getChild("head3");
		this.legl2 = root.getChild("legl2");
		this.legl = root.getChild("legl");
		this.headfin4 = root.getChild("headfin4");
		this.headfin2 = root.getChild("headfin2");
		this.head = root.getChild("head");
		this.headfin1 = root.getChild("headfin1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 21).addBox(-5.0F, -16.0F, 1.5F, 10.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition legr2 = partdefinition.addOrReplaceChild("legr2",
				CubeListBuilder.create().texOffs(25, 46).addBox(-1.5F, 7.0F, -5.0F, 3.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, 12.0F, 5.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(22, 35).addBox(-2.5F, -21.5F, 5.5F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 1.0471976F, 0.0F, 0.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 46).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, 12.0F, 5.0F));

		PartDefinition headfin3 = partdefinition.addOrReplaceChild("headfin3",
				CubeListBuilder.create().texOffs(44, 21).addBox(-5.0F, -16.0F, 7.5F, 1.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(0, 35).addBox(-2.5F, -18.5F, 5.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 1.0471976F, 0.0F, 0.0F));

		PartDefinition legl2 = partdefinition.addOrReplaceChild("legl2",
				CubeListBuilder.create().texOffs(25, 46).mirror().addBox(-1.5F, 7.0F, -5.0F, 3.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(6.5F, 12.0F, 5.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 46).mirror().addBox(-3.0F, 0.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(6.5F, 12.0F, 5.0F));

		PartDefinition headfin4 = partdefinition.addOrReplaceChild("headfin4",
				CubeListBuilder.create().texOffs(44, 21).mirror().addBox(4.0F, -16.0F, 7.5F, 1.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition headfin2 = partdefinition.addOrReplaceChild("headfin2",
				CubeListBuilder.create().texOffs(47, 0).mirror().addBox(6.0F, -12.0F, 4.0F, 1.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.0F, -12.0F, -4.0F, 14.0F, 12.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition headfin1 = partdefinition.addOrReplaceChild("headfin1",
				CubeListBuilder.create().texOffs(47, 0).addBox(-7.0F, -12.0F, 4.0F, 1.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 4.5F, 0.3490658F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityHurlerModelAnimation.ConvertedEntityHurlerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityHurlerModelAnimation.ConvertedEntityHurlerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
