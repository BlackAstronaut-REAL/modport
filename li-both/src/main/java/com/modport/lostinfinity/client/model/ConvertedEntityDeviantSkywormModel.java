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

public class ConvertedEntityDeviantSkywormModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_skyworm_model"), "main");
	private final ModelPart b3;
	private final ModelPart b1finl;
	private final ModelPart head;
	private final ModelPart b1finr;
	private final ModelPart tailfin1;
	private final ModelPart head2;
	private final ModelPart b1;
	private final ModelPart b2finl;
	private final ModelPart tailfin2;
	private final ModelPart head3;
	private final ModelPart b2;
	private final ModelPart s1;
	private final ModelPart s2;
	private final ModelPart b2finr;

	public ConvertedEntityDeviantSkywormModel(ModelPart root) {
		this.root = root;
		this.b3 = root.getChild("b3");
		this.b1finl = root.getChild("b1finl");
		this.head = root.getChild("head");
		this.b1finr = root.getChild("b1finr");
		this.tailfin1 = root.getChild("tailfin1");
		this.head2 = root.getChild("head2");
		this.b1 = root.getChild("b1");
		this.b2finl = root.getChild("b2finl");
		this.tailfin2 = root.getChild("tailfin2");
		this.head3 = root.getChild("head3");
		this.b2 = root.getChild("b2");
		this.s1 = root.getChild("s1");
		this.s2 = root.getChild("s2");
		this.b2finr = root.getChild("b2finr");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition b3 = partdefinition.addOrReplaceChild("b3",
				CubeListBuilder.create().texOffs(69, 0).addBox(-5.0F, -5.0F, 36.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition b1finl = partdefinition.addOrReplaceChild("b1finl",
				CubeListBuilder.create().texOffs(40, 21).addBox(5.0F, 0.0F, 0.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(85, 20).addBox(-3.0F, -3.0F, -6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition b1finr = partdefinition.addOrReplaceChild("b1finr",
				CubeListBuilder.create().texOffs(40, 21).mirror().addBox(-15.0F, 0.0F, 0.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition tailfin1 = partdefinition.addOrReplaceChild("tailfin1",
				CubeListBuilder.create().texOffs(0, 21).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, 46.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(85, 21).addBox(-2.0F, 3.0F, -6.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition b1 = partdefinition.addOrReplaceChild("b1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -5.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition b2finl = partdefinition.addOrReplaceChild("b2finl",
				CubeListBuilder.create().texOffs(40, 21).addBox(5.0F, 0.0F, 18.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition tailfin2 = partdefinition.addOrReplaceChild("tailfin2",
				CubeListBuilder.create().texOffs(0, 21).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 46.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(85, 21).addBox(1.0F, 3.0F, -6.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition b2 = partdefinition.addOrReplaceChild("b2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -5.0F, 18.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition s1 = partdefinition.addOrReplaceChild("s1",
				CubeListBuilder.create().texOffs(40, 0).addBox(-3.0F, -3.0F, 10.0F, 6.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition s2 = partdefinition.addOrReplaceChild("s2",
				CubeListBuilder.create().texOffs(40, 0).addBox(-3.0F, -3.0F, 28.0F, 6.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition b2finr = partdefinition.addOrReplaceChild("b2finr",
				CubeListBuilder.create().texOffs(40, 21).mirror().addBox(-15.0F, 0.0F, 18.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 15.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantSkywormModelAnimation.ConvertedEntityDeviantSkywormModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.b3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b1finl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b1finr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b2finl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.s2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b2finr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
