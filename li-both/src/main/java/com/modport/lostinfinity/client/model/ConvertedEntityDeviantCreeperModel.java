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

public class ConvertedEntityDeviantCreeperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_creeper_model"), "main");
	private final ModelPart head;
	private final ModelPart legblm;
	private final ModelPart legblt;
	private final ModelPart legflt;
	private final ModelPart body;
	private final ModelPart legbrt;
	private final ModelPart body2;
	private final ModelPart legfl;
	private final ModelPart legflm;
	private final ModelPart legfrm;
	private final ModelPart legbl;
	private final ModelPart legfrt;
	private final ModelPart legfr;
	private final ModelPart head2;
	private final ModelPart legbr;
	private final ModelPart legbrm;

	public ConvertedEntityDeviantCreeperModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.legblm = root.getChild("legblm");
		this.legblt = root.getChild("legblt");
		this.legflt = root.getChild("legflt");
		this.body = root.getChild("body");
		this.legbrt = root.getChild("legbrt");
		this.body2 = root.getChild("body2");
		this.legfl = root.getChild("legfl");
		this.legflm = root.getChild("legflm");
		this.legfrm = root.getChild("legfrm");
		this.legbl = root.getChild("legbl");
		this.legfrt = root.getChild("legfrt");
		this.legfr = root.getChild("legfr");
		this.head2 = root.getChild("head2");
		this.legbr = root.getChild("legbr");
		this.legbrm = root.getChild("legbrm");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, 0.0F));

		PartDefinition legblm = partdefinition.addOrReplaceChild("legblm",
				CubeListBuilder.create().texOffs(45, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.0F, 6.0F));

		PartDefinition legblt = partdefinition.addOrReplaceChild("legblt",
				CubeListBuilder.create().texOffs(40, 0).mirror().addBox(-6.0F, -2.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(8.0F, 13.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition legflt = partdefinition.addOrReplaceChild("legflt",
				CubeListBuilder.create().texOffs(40, 0).mirror().addBox(-6.0F, -2.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(8.0F, 13.0F, -6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, 0.0F));

		PartDefinition legbrt = partdefinition.addOrReplaceChild("legbrt",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.0F, -2.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 13.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(2, 35).addBox(-6.0F, 0.0F, -4.0F, 12.0F, 18.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, 0.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.0F, -6.0F));

		PartDefinition legflm = partdefinition.addOrReplaceChild("legflm",
				CubeListBuilder.create().texOffs(45, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.0F, -6.0F));

		PartDefinition legfrm = partdefinition.addOrReplaceChild("legfrm",
				CubeListBuilder.create().texOffs(45, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 13.0F, -6.0F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.0F, 6.0F));

		PartDefinition legfrt = partdefinition.addOrReplaceChild("legfrt",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.0F, -2.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 13.0F, -6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 13.0F, -6.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(45, 23).addBox(-4.5F, -8.5F, -4.5F, 9.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, 0.0F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 13.0F, 6.0F));

		PartDefinition legbrm = partdefinition.addOrReplaceChild("legbrm",
				CubeListBuilder.create().texOffs(45, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 13.0F, 6.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantCreeperModelAnimation.ConvertedEntityDeviantCreeperModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legblm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legblt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legflt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legflm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfrm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbrm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
