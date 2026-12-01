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

public class ConvertedEntitySentryModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_sentry_model"), "main");
	private final ModelPart Leg4;
	private final ModelPart Body_r1;
	private final ModelPart Leg2;
	private final ModelPart Body_r2;
	private final ModelPart Leg3;
	private final ModelPart Body_r3;
	private final ModelPart Leg1;
	private final ModelPart Body_r4;
	private final ModelPart Body;
	private final ModelPart Tower;

	public ConvertedEntitySentryModel(ModelPart root) {
		this.root = root;
		this.Leg4 = root.getChild("Leg4");
		this.Body_r1 = this.Leg4.getChild("Body_r1");
		this.Leg2 = root.getChild("Leg2");
		this.Body_r2 = this.Leg2.getChild("Body_r2");
		this.Leg3 = root.getChild("Leg3");
		this.Body_r3 = this.Leg3.getChild("Body_r3");
		this.Leg1 = root.getChild("Leg1");
		this.Body_r4 = this.Leg1.getChild("Body_r4");
		this.Body = root.getChild("Body");
		this.Tower = root.getChild("Tower");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, 18.5F, -1.0F, 0.0F, -0.4363F, 0.0F));

		PartDefinition Body_r1 = Leg4.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(10, 5).mirror().addBox(-8.5F, 0.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.3F)).mirror(false).texOffs(0, 7).mirror().addBox(-8.5F, 6.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 24).mirror().addBox(-9.0F, -1.5F, -1.5F, 13.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 18.5F, -1.0F, 0.0F, 0.4363F, 0.0F));

		PartDefinition Body_r2 = Leg2.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(10, 5).addBox(6.5F, 0.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.3F)).texOffs(0, 7).addBox(6.5F, 6.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 24).addBox(-4.0F, -1.5F, -1.5F, 13.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, 18.5F, 10.0F, 0.0F, 0.3491F, 0.0F));

		PartDefinition Body_r3 = Leg3.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(10, 5).mirror().addBox(-8.5F, 0.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.3F)).mirror(false).texOffs(0, 7).mirror().addBox(-8.5F, 6.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 24).mirror().addBox(-9.0F, -1.5F, -1.5F, 13.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 18.5F, 10.0F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Body_r4 = Leg1.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(10, 5).addBox(6.5F, 0.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.3F)).texOffs(0, 7).addBox(6.5F, 6.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 24).addBox(-4.0F, -1.5F, -1.5F, 13.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(2, 0).addBox(-6.0F, -2.0F, -9.0F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(0, 29).addBox(-5.0F, -4.0F, -5.0F, 10.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(2, 0).addBox(-6.0F, -2.0F, -9.0F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 4.0F));

		PartDefinition Tower = partdefinition.addOrReplaceChild("Tower",
				CubeListBuilder.create().texOffs(0, 56).addBox(-6.0F, -1.0F, -3.0F, 12.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(38, 26).addBox(-6.0F, -12.0F, 0.0F, 12.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 47).addBox(-6.0F, -14.0F, -3.0F, 12.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(38, 43).addBox(6.0F, -14.0F, -3.0F, 2.0F, 15.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(38, 43).mirror().addBox(-8.0F, -14.0F, -3.0F, 2.0F, 15.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 12.0F, 4.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntitySentryModelAnimation.ConvertedEntitySentryModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntitySentryModelAnimation.ConvertedEntitySentryModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
