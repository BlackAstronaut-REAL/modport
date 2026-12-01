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

public class ConvertedEntityParticleTrojanModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_particle_trojan_model"), "main");
	private final ModelPart armr;
	private final ModelPart head3;
	private final ModelPart head10;
	private final ModelPart head11;
	private final ModelPart head4;
	private final ModelPart legl;
	private final ModelPart head2;
	private final ModelPart arml4;
	private final ModelPart legr;
	private final ModelPart head7;
	private final ModelPart arml;
	private final ModelPart armr2;
	private final ModelPart armr3;
	private final ModelPart head8;
	private final ModelPart head5;
	private final ModelPart arml2;
	private final ModelPart head9;
	private final ModelPart body;
	private final ModelPart arml3;
	private final ModelPart armr4;
	private final ModelPart head;
	private final ModelPart head6;
	private final ModelPart head12;

	public ConvertedEntityParticleTrojanModel(ModelPart root) {
		this.root = root;
		this.armr = root.getChild("armr");
		this.head3 = root.getChild("head3");
		this.head10 = root.getChild("head10");
		this.head11 = root.getChild("head11");
		this.head4 = root.getChild("head4");
		this.legl = root.getChild("legl");
		this.head2 = root.getChild("head2");
		this.arml4 = root.getChild("arml4");
		this.legr = root.getChild("legr");
		this.head7 = root.getChild("head7");
		this.arml = root.getChild("arml");
		this.armr2 = root.getChild("armr2");
		this.armr3 = root.getChild("armr3");
		this.head8 = root.getChild("head8");
		this.head5 = root.getChild("head5");
		this.arml2 = root.getChild("arml2");
		this.head9 = root.getChild("head9");
		this.body = root.getChild("body");
		this.arml3 = root.getChild("arml3");
		this.armr4 = root.getChild("armr4");
		this.head = root.getChild("head");
		this.head6 = root.getChild("head6");
		this.head12 = root.getChild("head12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, -1.3962634F, -0.1000074F, 0.1000074F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(27, 0).addBox(-6.0F, -7.5F, -0.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.0872665F));

		PartDefinition head10 = partdefinition.addOrReplaceChild("head10",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -9.5F, -1.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head11 = partdefinition.addOrReplaceChild("head11",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -10.0F, -2.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(27, 0).addBox(-6.0F, -7.5F, -3.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.1221731F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 0.1F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(27, 0).addBox(-6.0F, -7.5F, 2.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.0698132F));

		PartDefinition arml4 = partdefinition.addOrReplaceChild("arml4",
				CubeListBuilder.create().texOffs(40, 36).mirror().addBox(0.0F, 7.0F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(5.0F, 2.0F, 0.0F, -1.3962634F, 0.1000074F, -0.1000074F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.1F));

		PartDefinition head7 = partdefinition.addOrReplaceChild("head7",
				CubeListBuilder.create().texOffs(27, 0).addBox(-6.0F, -3.5F, 2.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.0523599F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(5.0F, 2.0F, 0.0F, -1.3962634F, 0.1000074F, -0.1000074F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(40, 36).addBox(-2.5F, -1.0F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, -1.3962634F, -0.1000074F, 0.1000074F));

		PartDefinition armr3 = partdefinition.addOrReplaceChild("armr3",
				CubeListBuilder.create().texOffs(40, 36).addBox(-1.0F, 3.0F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, -1.3962634F, -0.1000074F, 0.1000074F));

		PartDefinition head8 = partdefinition.addOrReplaceChild("head8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -9.5F, -3.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(27, 0).addBox(-6.0F, -3.5F, -3.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.1745329F));

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(40, 36).mirror().addBox(0.5F, -1.0F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(5.0F, 2.0F, 0.0F, -1.3962634F, 0.1000074F, -0.1000074F));

		PartDefinition head9 = partdefinition.addOrReplaceChild("head9",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, -10.0F, 2.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition arml3 = partdefinition.addOrReplaceChild("arml3",
				CubeListBuilder.create().texOffs(40, 36).mirror().addBox(1.5F, 3.0F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(5.0F, 2.0F, 0.0F, -1.3962634F, 0.1000074F, -0.1000074F));

		PartDefinition armr4 = partdefinition.addOrReplaceChild("armr4",
				CubeListBuilder.create().texOffs(40, 36).addBox(-1.5F, 6.0F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, -1.3962634F, -0.1000074F, 0.1000074F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head6 = partdefinition.addOrReplaceChild("head6",
				CubeListBuilder.create().texOffs(27, 0).addBox(-6.0F, -3.5F, -0.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.0698132F));

		PartDefinition head12 = partdefinition.addOrReplaceChild("head12",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.5F, -10.0F, 2.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityParticleTrojanModelAnimation.ConvertedEntityParticleTrojanModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head3").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
