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

public class ConvertedEntityGloopMotherModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_gloop_mother_model"), "main");
	private final ModelPart middle;
	private final ModelPart top1;
	private final ModelPart top2;
	private final ModelPart bottom;
	private final ModelPart top4;
	private final ModelPart top3;

	public ConvertedEntityGloopMotherModel(ModelPart root) {
		this.root = root;
		this.middle = root.getChild("middle");
		this.top1 = root.getChild("top1");
		this.top2 = root.getChild("top2");
		this.bottom = root.getChild("bottom");
		this.top4 = root.getChild("top4");
		this.top3 = root.getChild("top3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition middle = partdefinition.addOrReplaceChild("middle",
				CubeListBuilder.create().texOffs(0, 21).addBox(-7.0F, -6.0F, -7.0F, 14.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition top1 = partdefinition.addOrReplaceChild("top1",
				CubeListBuilder.create().texOffs(0, 42).addBox(-7.0F, -12.0F, -7.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition top2 = partdefinition.addOrReplaceChild("top2",
				CubeListBuilder.create().texOffs(0, 42).addBox(1.0F, -12.0F, -7.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition bottom = partdefinition.addOrReplaceChild("bottom",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 0.0F, -8.0F, 16.0F, 4.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition top4 = partdefinition.addOrReplaceChild("top4",
				CubeListBuilder.create().texOffs(0, 42).addBox(-7.0F, -12.0F, 1.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition top3 = partdefinition.addOrReplaceChild("top3",
				CubeListBuilder.create().texOffs(0, 42).addBox(1.0F, -12.0F, 1.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.middle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.top1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.top2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.top4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.top3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
