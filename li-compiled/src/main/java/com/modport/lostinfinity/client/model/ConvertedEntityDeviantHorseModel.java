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

public class ConvertedEntityDeviantHorseModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_horse_model"), "main");
	private final ModelPart Body;
	private final ModelPart TailA;
	private final ModelPart Leg1A;
	private final ModelPart Leg2A;
	private final ModelPart Leg4A;
	private final ModelPart Leg4A2;
	private final ModelPart Leg3A;
	private final ModelPart Leg3A2;
	private final ModelPart Neck;
	private final ModelPart Head;
	private final ModelPart UMouth;
	private final ModelPart Ear1;
	private final ModelPart Ear2;
	private final ModelPart Mane;

	public ConvertedEntityDeviantHorseModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.TailA = this.Body.getChild("TailA");
		this.Leg1A = this.Body.getChild("Leg1A");
		this.Leg2A = this.Body.getChild("Leg2A");
		this.Leg4A = this.Body.getChild("Leg4A");
		this.Leg4A2 = this.Leg4A.getChild("Leg4A2");
		this.Leg3A = this.Body.getChild("Leg3A");
		this.Leg3A2 = this.Leg3A.getChild("Leg3A2");
		this.Neck = this.Body.getChild("Neck");
		this.Head = this.Neck.getChild("Head");
		this.UMouth = this.Head.getChild("UMouth");
		this.Ear1 = this.Head.getChild("Ear1");
		this.Ear2 = this.Head.getChild("Ear2");
		this.Mane = this.Neck.getChild("Mane");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 32).mirror().addBox(-5.0F, -8.0F, -20.0F, 10.0F, 10.0F, 22.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 11.0F, 9.0F, -0.3927F, 0.0F, 0.0F));

		PartDefinition TailA = Body.addOrReplaceChild("TailA",
				CubeListBuilder.create().texOffs(42, 36).mirror().addBox(-1.5F, 0.0F, -2.0F, 3.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -7.0F, 2.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition Leg1A = Body.addOrReplaceChild("Leg1A",
				CubeListBuilder.create().texOffs(48, 21).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 11.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 2.0F, 0.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition Leg2A = Body.addOrReplaceChild("Leg2A",
				CubeListBuilder.create().texOffs(48, 21).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 11.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.0F, 2.0F, 0.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Leg4A = Body.addOrReplaceChild("Leg4A",
				CubeListBuilder.create().texOffs(48, 21).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 11.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.0F, 2.0F, -18.0F, -1.1421F, -0.4011F, -0.1766F));

		PartDefinition Leg4A2 = Leg4A.addOrReplaceChild("Leg4A2",
				CubeListBuilder.create().texOffs(54, 0).mirror().addBox(-1.0F, 1.0F, -1.0F, 2.0F, 18.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 9.0F, 0.0F, 1.3838F, -0.0143F, 0.0116F));

		PartDefinition Leg3A = Body.addOrReplaceChild("Leg3A",
				CubeListBuilder.create().texOffs(48, 21).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 11.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 2.0F, -18.0F, -1.1421F, 0.4011F, 0.1766F));

		PartDefinition Leg3A2 = Leg3A.addOrReplaceChild("Leg3A2",
				CubeListBuilder.create().texOffs(54, 0).addBox(-1.0F, 1.0F, -1.0F, 2.0F, 18.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 0.0F, 1.3838F, 0.0143F, -0.0116F));

		PartDefinition Neck = Body.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(0, 35).mirror().addBox(-2.0F, -11.0F, -3.0F, 4.0F, 12.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -4.0F, -17.0F, 1.1781F, 0.0F, 0.0F));

		PartDefinition Head = Neck.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 13).mirror().addBox(-3.0F, -4.9018998F, -5.8301001F, 6.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -11.0F, 3.0F, 0.0436F, 0.0F, 0.0F));

		PartDefinition UMouth = Head.addOrReplaceChild("UMouth",
				CubeListBuilder.create().texOffs(0, 25).mirror().addBox(-2.0F, -4.9018998F, -10.8301001F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Ear1 = Head.addOrReplaceChild("Ear1",
				CubeListBuilder.create().texOffs(19, 16).addBox(-1.5233999F, -18.8472996F, -1.4011F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 11.0F, 3.0F, 0.1309F, 0.0F, 0.0873F));

		PartDefinition Ear2 = Head.addOrReplaceChild("Ear2",
				CubeListBuilder.create().texOffs(19, 16).mirror().addBox(-0.4766F, -18.8472996F, -1.4011F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 11.0F, 3.0F, 0.1309F, 0.0F, -0.0873F));

		PartDefinition Mane = Neck.addOrReplaceChild("Mane",
				CubeListBuilder.create().texOffs(56, 36).mirror().addBox(-1.0F, -16.0F, 4.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantHorseModelAnimation.ConvertedEntityDeviantHorseModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantHorseModelAnimation.ConvertedEntityDeviantHorseModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
