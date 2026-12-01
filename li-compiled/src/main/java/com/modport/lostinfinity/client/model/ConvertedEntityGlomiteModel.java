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

public class ConvertedEntityGlomiteModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_glomite_model"), "main");
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Body_r3;
	private final ModelPart Body_r4;
	private final ModelPart Body2;
	private final ModelPart Body_r5;
	private final ModelPart Bulbs;
	private final ModelPart Body_r6;

	public ConvertedEntityGlomiteModel(ModelPart root) {
		this.root = root;
		this.Body_r1 = root.getChild("Body_r1");
		this.Body_r2 = root.getChild("Body_r2");
		this.Body_r3 = root.getChild("Body_r3");
		this.Body_r4 = root.getChild("Body_r4");
		this.Body2 = root.getChild("Body2");
		this.Body_r5 = this.Body2.getChild("Body_r5");
		this.Bulbs = root.getChild("Bulbs");
		this.Body_r6 = this.Bulbs.getChild("Body_r6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body_r1 = partdefinition.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(12, 13).mirror().addBox(-8.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 13).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 43).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 6).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Body_r2 = partdefinition.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(12, 13).addBox(7.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(3, 13).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(40, 43).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(3, 6).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body_r3 = partdefinition.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(12, 13).mirror().addBox(-8.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 13).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 43).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 6).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Body_r4 = partdefinition.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(12, 13).addBox(7.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(3, 13).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(40, 43).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(3, 6).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(2, 2).addBox(-6.25F, 3.75F, -10.75F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(2, 2).addBox(-6.25F, 3.75F, -10.75F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(0, 48).addBox(-6.25F, 0.75F, 1.75F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(0, 48).addBox(0.75F, 0.75F, 1.75F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(20, 44).addBox(0.75F, 1.75F, -4.25F, 5.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(20, 44).addBox(-6.25F, 1.75F, -4.25F, 5.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.25F, 11.25F, 5.75F));

		PartDefinition Body_r5 = Body2.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(45, 14).addBox(-5.0F, -6.0F, 7.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(45, 14).addBox(4.0F, -6.0F, 7.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 26).addBox(-5.0F, -7.0F, 3.0F, 10.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.25F, 2.75F, -15.75F, -0.5236F, 0.0F, 0.0F));

		PartDefinition Bulbs = partdefinition.addOrReplaceChild("Bulbs",
				CubeListBuilder.create().texOffs(1, 41).addBox(-5.5F, -3.0F, 12.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(1, 41).addBox(-5.5F, -4.0F, 18.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(1, 41).addBox(1.5F, -4.0F, 18.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(1, 41).addBox(1.5F, -3.0F, 12.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -10.0F));

		PartDefinition Body_r6 = Bulbs.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(30, 26).addBox(-5.0F, -7.0F, -2.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -0.5236F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body_r4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bulbs.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
