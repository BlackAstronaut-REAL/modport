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

public class ConvertedEntityEelSharkModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_eel_shark_model"), "main");
	private final ModelPart BodyFront;
	private final ModelPart BodyMiddle;
	private final ModelPart FinLeft;
	private final ModelPart FinRight;
	private final ModelPart BodyEnd;
	private final ModelPart Tail;
	private final ModelPart TailfinLeft;
	private final ModelPart TailfinRight;

	public ConvertedEntityEelSharkModel(ModelPart root) {
		this.root = root;
		this.BodyFront = root.getChild("BodyFront");
		this.BodyMiddle = this.BodyFront.getChild("BodyMiddle");
		this.FinLeft = this.BodyMiddle.getChild("FinLeft");
		this.FinRight = this.BodyMiddle.getChild("FinRight");
		this.BodyEnd = this.BodyMiddle.getChild("BodyEnd");
		this.Tail = this.BodyEnd.getChild("Tail");
		this.TailfinLeft = this.BodyEnd.getChild("TailfinLeft");
		this.TailfinRight = this.BodyEnd.getChild("TailfinRight");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyFront = partdefinition.addOrReplaceChild("BodyFront",
				CubeListBuilder.create().texOffs(0, 12).addBox(-6.0F, 4.0F, -1.0F, 12.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(35, 4).addBox(4.0F, -4.0F, -1.0F, 2.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(35, 4).mirror().addBox(-6.0F, -4.0F, -1.0F, 2.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 4).addBox(-6.0F, -6.0F, -1.0F, 12.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, -7.0F));

		PartDefinition BodyMiddle = BodyFront.addOrReplaceChild("BodyMiddle",
				CubeListBuilder.create().texOffs(58, 29).addBox(-6.0F, -5.0F, 0.0F, 12.0F, 12.0F, 23.0F, new CubeDeformation(0.0F)).texOffs(36, 25).addBox(-1.0F, -10.0F, 1.0F, 1.0F, 5.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.0F, 4.0F));

		PartDefinition FinLeft = BodyMiddle.addOrReplaceChild("FinLeft",
				CubeListBuilder.create().texOffs(0, 51).addBox(0.0F, -0.5F, -6.0F, 14.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 0.5F, 8.0F));

		PartDefinition FinRight = BodyMiddle.addOrReplaceChild("FinRight",
				CubeListBuilder.create().texOffs(0, 51).mirror().addBox(-14.0F, -0.5F, -6.0F, 14.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-6.0F, 0.5F, 8.0F));

		PartDefinition BodyEnd = BodyMiddle.addOrReplaceChild("BodyEnd",
				CubeListBuilder.create().texOffs(76, 2).addBox(-5.0F, -5.0F, 0.0F, 10.0F, 10.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(51, 0).addBox(-1.0F, -9.0F, 1.0F, 1.0F, 4.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 23.0F));

		PartDefinition Tail = BodyEnd.addOrReplaceChild("Tail",
				CubeListBuilder.create().texOffs(0, 22).addBox(1.0F, -5.0F, 0.0F, 4.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(60, 31).addBox(1.0F, -13.0F, 2.0F, 4.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(38, 23).addBox(1.0F, 5.0F, 3.0F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(24, 20).addBox(1.0F, 10.0F, 5.0F, 4.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(25, 30).addBox(1.0F, -19.0F, 4.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, -2.0F, 16.0F));

		PartDefinition TailfinLeft = BodyEnd.addOrReplaceChild("TailfinLeft",
				CubeListBuilder.create().texOffs(0, 41).addBox(0.0F, -0.5F, -4.0F, 10.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -0.5F, 8.0F));

		PartDefinition TailfinRight = BodyEnd.addOrReplaceChild("TailfinRight",
				CubeListBuilder.create().texOffs(0, 41).mirror().addBox(-10.0F, -0.5F, -4.0F, 10.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, -0.5F, 8.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityEelSharkModelAnimation.ConvertedEntityEelSharkModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Tail").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
