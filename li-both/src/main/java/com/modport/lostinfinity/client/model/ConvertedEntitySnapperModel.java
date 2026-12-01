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

public class ConvertedEntitySnapperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_snapper_model"), "main");
	private final ModelPart Body;
	private final ModelPart Mouth1;
	private final ModelPart Mouth2;
	private final ModelPart Mouth3;
	private final ModelPart Mouth4;
	private final ModelPart Leg2;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Leg1;
	private final ModelPart Body_r3;
	private final ModelPart Body_r4;
	private final ModelPart Leg3;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;
	private final ModelPart Leg4;
	private final ModelPart Body_r7;
	private final ModelPart Body_r8;

	public ConvertedEntitySnapperModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Mouth1 = this.Body.getChild("Mouth1");
		this.Mouth2 = this.Body.getChild("Mouth2");
		this.Mouth3 = this.Body.getChild("Mouth3");
		this.Mouth4 = this.Body.getChild("Mouth4");
		this.Leg2 = root.getChild("Leg2");
		this.Body_r1 = this.Leg2.getChild("Body_r1");
		this.Body_r2 = this.Leg2.getChild("Body_r2");
		this.Leg1 = root.getChild("Leg1");
		this.Body_r3 = this.Leg1.getChild("Body_r3");
		this.Body_r4 = this.Leg1.getChild("Body_r4");
		this.Leg3 = root.getChild("Leg3");
		this.Body_r5 = this.Leg3.getChild("Body_r5");
		this.Body_r6 = this.Leg3.getChild("Body_r6");
		this.Leg4 = root.getChild("Leg4");
		this.Body_r7 = this.Leg4.getChild("Body_r7");
		this.Body_r8 = this.Leg4.getChild("Body_r8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -2.5F, -8.0F, 16.0F, 5.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 22).addBox(-3.0F, -5.5F, -3.0F, 6.0F, 3.0F, 6.0F, new CubeDeformation(0.2F)), PartPose.offset(0.0F, 17.5F, 0.0F));

		PartDefinition Mouth1 = Body.addOrReplaceChild("Mouth1",
				CubeListBuilder.create().texOffs(25, 22).addBox(-3.0F, -10.4645F, -0.5355F, 6.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(1.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(-2.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.5F, -3.0F));

		PartDefinition Mouth2 = Body.addOrReplaceChild("Mouth2",
				CubeListBuilder.create().texOffs(25, 22).addBox(-3.0F, -10.4645F, -0.5355F, 6.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(1.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(-2.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -5.5F, 0.0F, 0.0F, -1.5708F, 0.0F));

		PartDefinition Mouth3 = Body.addOrReplaceChild("Mouth3",
				CubeListBuilder.create().texOffs(25, 22).addBox(-3.0F, -10.4645F, -0.5355F, 6.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(1.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(-2.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -5.5F, 3.0F, 0.0F, 3.1416F, 0.0F));

		PartDefinition Mouth4 = Body.addOrReplaceChild("Mouth4",
				CubeListBuilder.create().texOffs(25, 22).addBox(-3.0F, -10.4645F, -0.5355F, 6.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(1.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 8).addBox(-2.0F, -9.4645F, 0.4645F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -5.5F, 0.0F, 0.0F, 1.5708F, 0.0F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 18.5F, -5.0F, 0.0F, 0.4363F, 0.0F));

		PartDefinition Body_r1 = Leg2.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(53, 3).addBox(5.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition Body_r2 = Leg2.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(40, 22).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 1).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 18.5F, 5.0F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Body_r3 = Leg1.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(53, 3).addBox(5.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition Body_r4 = Leg1.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(40, 22).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 1).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, 18.5F, 5.0F, 0.0F, 0.3491F, 0.0F));

		PartDefinition Body_r5 = Leg3.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(53, 3).mirror().addBox(-7.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.4363F));

		PartDefinition Body_r6 = Leg3.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(40, 22).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 1).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, 18.5F, -5.0F, 0.0F, -0.4363F, 0.0F));

		PartDefinition Body_r7 = Leg4.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(53, 3).mirror().addBox(-7.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.4363F));

		PartDefinition Body_r8 = Leg4.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(40, 22).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 1).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntitySnapperModelAnimation.ConvertedEntitySnapperModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntitySnapperModelAnimation.ConvertedEntitySnapperModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
