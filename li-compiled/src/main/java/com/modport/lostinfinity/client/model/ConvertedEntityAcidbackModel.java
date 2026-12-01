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

public class ConvertedEntityAcidbackModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_acidback_model"), "main");
	private final ModelPart antenna2;
	private final ModelPart legfr;
	private final ModelPart antenna;
	private final ModelPart legbl;
	private final ModelPart legbr;
	private final ModelPart antenna4;
	private final ModelPart head;
	private final ModelPart backinside;
	private final ModelPart legml;
	private final ModelPart legmr;
	private final ModelPart antenna3;
	private final ModelPart back;
	private final ModelPart legfl;
	private final ModelPart headbelow;
	private final ModelPart body;

	public ConvertedEntityAcidbackModel(ModelPart root) {
		this.root = root;
		this.antenna2 = root.getChild("antenna2");
		this.legfr = root.getChild("legfr");
		this.antenna = root.getChild("antenna");
		this.legbl = root.getChild("legbl");
		this.legbr = root.getChild("legbr");
		this.antenna4 = root.getChild("antenna4");
		this.head = root.getChild("head");
		this.backinside = root.getChild("backinside");
		this.legml = root.getChild("legml");
		this.legmr = root.getChild("legmr");
		this.antenna3 = root.getChild("antenna3");
		this.back = root.getChild("back");
		this.legfl = root.getChild("legfl");
		this.headbelow = root.getChild("headbelow");
		this.body = root.getChild("body");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition antenna2 = partdefinition.addOrReplaceChild("antenna2",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.5F, -9.5F, -2.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, -6.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 14.0F, -4.5F));

		PartDefinition antenna = partdefinition.addOrReplaceChild("antenna",
				CubeListBuilder.create().texOffs(32, 0).addBox(2.5F, -9.5F, -2.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, -6.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 14.0F, 10.5F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 14.0F, 10.5F));

		PartDefinition antenna4 = partdefinition.addOrReplaceChild("antenna4",
				CubeListBuilder.create().texOffs(40, 0).addBox(2.0F, -11.0F, -2.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, -6.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.5F, -6.0F));

		PartDefinition backinside = partdefinition.addOrReplaceChild("backinside",
				CubeListBuilder.create().texOffs(48, 40).addBox(-3.5F, -7.0F, -5.5F, 7.0F, 4.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 2.0F));

		PartDefinition legml = partdefinition.addOrReplaceChild("legml",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 14.0F, 3.0F));

		PartDefinition legmr = partdefinition.addOrReplaceChild("legmr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 14.0F, 3.0F));

		PartDefinition antenna3 = partdefinition.addOrReplaceChild("antenna3",
				CubeListBuilder.create().texOffs(40, 0).addBox(-4.0F, -11.0F, -2.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, -6.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition back = partdefinition.addOrReplaceChild("back",
				CubeListBuilder.create().texOffs(42, 17).addBox(-4.0F, -7.5F, -6.0F, 8.0F, 4.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 2.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 14.0F, -4.5F));

		PartDefinition headbelow = partdefinition.addOrReplaceChild("headbelow",
				CubeListBuilder.create().texOffs(50, 0).addBox(-4.0F, 4.0F, -4.0F, 8.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.5F, -6.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 19).addBox(-5.0F, -4.0F, -8.0F, 10.0F, 6.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 2.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityAcidbackModelAnimation.ConvertedEntityAcidbackModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.antenna2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.backinside.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legmr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbelow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
