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

public class ConvertedEntityWhisperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_whisper_model"), "main");
	private final ModelPart Body;
	private final ModelPart Leg1;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Body_r3;
	private final ModelPart Leg2;
	private final ModelPart Body_r4;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;
	private final ModelPart Leg3;
	private final ModelPart Body_r7;
	private final ModelPart Body_r8;
	private final ModelPart Body_r9;
	private final ModelPart Leg4;
	private final ModelPart Body_r10;
	private final ModelPart Body_r11;
	private final ModelPart Body_r12;

	public ConvertedEntityWhisperModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Leg1 = root.getChild("Leg1");
		this.Body_r1 = this.Leg1.getChild("Body_r1");
		this.Body_r2 = this.Leg1.getChild("Body_r2");
		this.Body_r3 = this.Leg1.getChild("Body_r3");
		this.Leg2 = root.getChild("Leg2");
		this.Body_r4 = this.Leg2.getChild("Body_r4");
		this.Body_r5 = this.Leg2.getChild("Body_r5");
		this.Body_r6 = this.Leg2.getChild("Body_r6");
		this.Leg3 = root.getChild("Leg3");
		this.Body_r7 = this.Leg3.getChild("Body_r7");
		this.Body_r8 = this.Leg3.getChild("Body_r8");
		this.Body_r9 = this.Leg3.getChild("Body_r9");
		this.Leg4 = root.getChild("Leg4");
		this.Body_r10 = this.Leg4.getChild("Body_r10");
		this.Body_r11 = this.Leg4.getChild("Body_r11");
		this.Body_r12 = this.Leg4.getChild("Body_r12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.25F, -12.25F, -10.75F, 12.0F, 9.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(22, 38).addBox(-6.25F, -6.25F, -10.75F, 12.0F, 4.0F, 9.0F, new CubeDeformation(-0.1F)).texOffs(22, 51).addBox(-6.25F, -6.25F, 0.25F, 12.0F, 4.0F, 9.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.25F, 11.25F, 5.75F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(4.5F, 0.5F, -2.0F, 0.0F, 0.3491F, 0.0F));

		PartDefinition Body_r1 = Leg1.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(0, 34).addBox(8.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2182F));

		PartDefinition Body_r2 = Leg1.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(11, 35).addBox(5.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r3 = Leg1.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(15, 30).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(40, 29).addBox(4.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-4.5F, 0.5F, -2.0F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Body_r4 = Leg2.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(0, 34).mirror().addBox(-11.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2182F));

		PartDefinition Body_r5 = Leg2.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(11, 35).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r6 = Leg2.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(15, 30).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 29).mirror().addBox(-11.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create(), PartPose.offsetAndRotation(4.5F, 0.5F, 12.0F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Body_r7 = Leg3.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(0, 34).addBox(8.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2182F));

		PartDefinition Body_r8 = Leg3.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(11, 35).addBox(5.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition Body_r9 = Leg3.addOrReplaceChild("Body_r9",
				CubeListBuilder.create().texOffs(15, 30).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(40, 29).addBox(4.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-4.5F, 0.5F, 12.0F, 0.0F, 0.3491F, 0.0F));

		PartDefinition Body_r10 = Leg4.addOrReplaceChild("Body_r10",
				CubeListBuilder.create().texOffs(0, 34).mirror().addBox(-11.0F, 0.5F, -1.0F, 3.0F, 28.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2182F));

		PartDefinition Body_r11 = Leg4.addOrReplaceChild("Body_r11",
				CubeListBuilder.create().texOffs(11, 35).mirror().addBox(-8.0F, -2.5F, -1.0F, 3.0F, 27.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition Body_r12 = Leg4.addOrReplaceChild("Body_r12",
				CubeListBuilder.create().texOffs(15, 30).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 29).mirror().addBox(-11.0F, -2.5F, -2.5F, 7.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityWhisperModelAnimation.ConvertedEntityWhisperModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityWhisperModelAnimation.ConvertedEntityWhisperModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
