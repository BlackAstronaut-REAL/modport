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
import org.joml.Vector3f;

public class ConvertedEntityDeviantSlimeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_slime_model"), "main");
	private final ModelPart inner;
	private final ModelPart eye2;
	private final ModelPart outer;
	private final ModelPart mouth;
	private final ModelPart middle;
	private final ModelPart eye1;
	private final ModelPart eye3;

	public ConvertedEntityDeviantSlimeModel(ModelPart root) {
		this.root = root;
		this.inner = root.getChild("inner");
		this.eye2 = root.getChild("eye2");
		this.outer = root.getChild("outer");
		this.mouth = root.getChild("mouth");
		this.middle = root.getChild("middle");
		this.eye1 = root.getChild("eye1");
		this.eye3 = root.getChild("eye3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition inner = partdefinition.addOrReplaceChild("inner",
				CubeListBuilder.create().texOffs(0, 46).addBox(-4.0F, -10.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition eye2 = partdefinition.addOrReplaceChild("eye2",
				CubeListBuilder.create().texOffs(42, 49).addBox(1.5F, -8.5F, -4.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition outer = partdefinition.addOrReplaceChild("outer",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -12.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(42, 56).addBox(0.5F, -5.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition middle = partdefinition.addOrReplaceChild("middle",
				CubeListBuilder.create().texOffs(0, 25).addBox(-5.0F, -11.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition eye1 = partdefinition.addOrReplaceChild("eye1",
				CubeListBuilder.create().texOffs(42, 49).addBox(-3.5F, -8.5F, -4.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition eye3 = partdefinition.addOrReplaceChild("eye3",
				CubeListBuilder.create().texOffs(42, 49).addBox(-1.0F, -9.5F, -4.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.inner.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.outer.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.middle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
