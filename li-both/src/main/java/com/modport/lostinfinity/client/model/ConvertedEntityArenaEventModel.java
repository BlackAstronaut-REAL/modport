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

public class ConvertedEntityArenaEventModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_arena_event_model"), "main");
	private final ModelPart bar2p1;
	private final ModelPart bar1p1;
	private final ModelPart bar2p2;
	private final ModelPart bar1p2;
	private final ModelPart bar2p3;
	private final ModelPart bar3p1;
	private final ModelPart bar1p3;
	private final ModelPart bar3p2;
	private final ModelPart bar3p3;

	public ConvertedEntityArenaEventModel(ModelPart root) {
		this.root = root;
		this.bar2p1 = root.getChild("bar2p1");
		this.bar1p1 = root.getChild("bar1p1");
		this.bar2p2 = root.getChild("bar2p2");
		this.bar1p2 = root.getChild("bar1p2");
		this.bar2p3 = root.getChild("bar2p3");
		this.bar3p1 = root.getChild("bar3p1");
		this.bar1p3 = root.getChild("bar1p3");
		this.bar3p2 = root.getChild("bar3p2");
		this.bar3p3 = root.getChild("bar3p3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition bar2p1 = partdefinition.addOrReplaceChild("bar2p1",
				CubeListBuilder.create().texOffs(0, 38).addBox(-11.0F, -2.0F, -2.0F, 22.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar1p1 = partdefinition.addOrReplaceChild("bar1p1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -16.0F, -2.0F, 4.0F, 32.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar2p2 = partdefinition.addOrReplaceChild("bar2p2",
				CubeListBuilder.create().texOffs(0, 48).addBox(-17.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar1p2 = partdefinition.addOrReplaceChild("bar1p2",
				CubeListBuilder.create().texOffs(18, 0).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar2p3 = partdefinition.addOrReplaceChild("bar2p3",
				CubeListBuilder.create().texOffs(0, 48).addBox(11.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar3p1 = partdefinition.addOrReplaceChild("bar3p1",
				CubeListBuilder.create().texOffs(18, 14).addBox(-2.0F, -2.0F, -6.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar1p3 = partdefinition.addOrReplaceChild("bar1p3",
				CubeListBuilder.create().texOffs(18, 0).addBox(-3.0F, 16.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar3p2 = partdefinition.addOrReplaceChild("bar3p2",
				CubeListBuilder.create().texOffs(27, 48).addBox(-3.0F, -3.0F, -12.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bar3p3 = partdefinition.addOrReplaceChild("bar3p3",
				CubeListBuilder.create().texOffs(27, 48).addBox(-3.0F, -3.0F, 6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityArenaEventModelAnimation.ConvertedEntityArenaEventModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.bar2p1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar1p1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar2p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar1p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar2p3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar3p1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar1p3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar3p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bar3p3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
