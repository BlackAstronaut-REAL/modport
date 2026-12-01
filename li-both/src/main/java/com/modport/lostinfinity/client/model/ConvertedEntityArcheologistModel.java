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

public class ConvertedEntityArcheologistModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_archeologist_model"), "main");
	private final ModelPart root_2;
	private final ModelPart head;
	private final ModelPart armr;
	private final ModelPart arml;
	private final ModelPart legl;
	private final ModelPart bodytop;
	private final ModelPart coat;
	private final ModelPart legr;

	public ConvertedEntityArcheologistModel(ModelPart root) {
		this.root = root;
		this.root_2 = root.getChild("root");
		this.head = this.root_2.getChild("head");
		this.armr = this.root_2.getChild("armr");
		this.arml = this.root_2.getChild("arml");
		this.legl = this.root_2.getChild("legl");
		this.bodytop = this.root_2.getChild("bodytop");
		this.coat = this.root_2.getChild("coat");
		this.legr = this.root_2.getChild("legr");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition root_2 = partdefinition.addOrReplaceChild("root",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = root_2.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(24, 53).addBox(-5.0F, -9.0F, -5.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(24, 8).addBox(-5.0F, -10.0F, -5.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(33, 40).addBox(-3.0F, -13.0F, -3.0F, 6.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(26, 1).addBox(-0.5F, -5.5F, -4.6F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(26, 4).addBox(-0.5F, -2.5F, -4.6F, 4.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 1).addBox(2.0F, -2.0F, -4.6F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(47, 1).addBox(2.0F, 0.5F, -4.6F, 1.0F, 1.0F, 1.0F, new CubeDeformation(-0.15F)).texOffs(47, 1).addBox(2.0F, -0.5F, -4.6F, 1.0F, 1.0F, 1.0F, new CubeDeformation(-0.15F)).texOffs(47, 1).addBox(2.0F, -1.5F, -4.6F, 1.0F, 1.0F, 1.0F, new CubeDeformation(-0.15F)).texOffs(37, 1).addBox(2.5F, -5.0F, -4.6F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(37, 1).mirror().addBox(-0.5F, -5.0F, -4.6F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(49, 1).addBox(0.0F, -5.0F, -4.25F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition armr = root_2.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(44, 22).mirror().addBox(4.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 3.0F, 0.0F));

		PartDefinition arml = root_2.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(44, 22).addBox(-8.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 0.0F));

		PartDefinition legl = root_2.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 22).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-2.0F, 12.0F, 0.0F));

		PartDefinition bodytop = root_2.addOrReplaceChild("bodytop",
				CubeListBuilder.create().texOffs(16, 20).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 12.0F, 6.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition coat = root_2.addOrReplaceChild("coat",
				CubeListBuilder.create().texOffs(0, 38).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 18.0F, 6.0F, new CubeDeformation(0.2F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition legr = root_2.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 22).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityArcheologistModelAnimation.ConvertedEntityArcheologistModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.root_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
