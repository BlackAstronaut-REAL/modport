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

public class ConvertedEntityUnderfinModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_underfin_model"), "main");
	private final ModelPart BodyFront;
	private final ModelPart BodyMiddle;
	private final ModelPart FinLeft;
	private final ModelPart FinLeft2;
	private final ModelPart FinRight1;
	private final ModelPart FinRight2;
	private final ModelPart Underfin1;
	private final ModelPart Underfin3;
	private final ModelPart Underfin2;
	private final ModelPart BodyEndTop;
	private final ModelPart BodyEndBottom;

	public ConvertedEntityUnderfinModel(ModelPart root) {
		this.root = root;
		this.BodyFront = root.getChild("BodyFront");
		this.BodyMiddle = this.BodyFront.getChild("BodyMiddle");
		this.FinLeft = this.BodyMiddle.getChild("FinLeft");
		this.FinLeft2 = this.BodyMiddle.getChild("FinLeft2");
		this.FinRight1 = this.BodyMiddle.getChild("FinRight1");
		this.FinRight2 = this.BodyMiddle.getChild("FinRight2");
		this.Underfin1 = this.BodyMiddle.getChild("Underfin1");
		this.Underfin3 = this.BodyMiddle.getChild("Underfin3");
		this.Underfin2 = this.BodyMiddle.getChild("Underfin2");
		this.BodyEndTop = this.BodyMiddle.getChild("BodyEndTop");
		this.BodyEndBottom = this.BodyMiddle.getChild("BodyEndBottom");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyFront = partdefinition.addOrReplaceChild("BodyFront",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -5.0F, -4.0F, 4.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(25, 2).addBox(0.5F, -5.0F, -4.0F, 3.0F, 8.0F, 8.0F, new CubeDeformation(-1.0F)).texOffs(25, 2).mirror().addBox(-3.5F, -5.0F, -4.0F, 3.0F, 8.0F, 8.0F, new CubeDeformation(-1.0F)).mirror(false), PartPose.offset(0.0F, 12.0F, -4.0F));

		PartDefinition BodyMiddle = BodyFront.addOrReplaceChild("BodyMiddle",
				CubeListBuilder.create().texOffs(0, 29).addBox(-2.0F, -5.0F, 0.0F, 4.0F, 12.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.0F, 4.0F));

		PartDefinition FinLeft = BodyMiddle.addOrReplaceChild("FinLeft",
				CubeListBuilder.create().texOffs(0, 19).addBox(0.0F, -4.0F, 0.0F, 18.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 0.0F, 3.0F));

		PartDefinition FinLeft2 = BodyMiddle.addOrReplaceChild("FinLeft2",
				CubeListBuilder.create().texOffs(0, 19).addBox(0.0F, -4.0F, 0.0F, 18.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 2.0F, 17.0F));

		PartDefinition FinRight1 = BodyMiddle.addOrReplaceChild("FinRight1",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-18.0F, -4.0F, 0.0F, 18.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-2.0F, 0.0F, 3.0F));

		PartDefinition FinRight2 = BodyMiddle.addOrReplaceChild("FinRight2",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-18.0F, -4.0F, 0.0F, 18.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-2.0F, 2.0F, 17.0F));

		PartDefinition Underfin1 = BodyMiddle.addOrReplaceChild("Underfin1",
				CubeListBuilder.create().texOffs(52, 25).addBox(-0.5F, 0.0F, -3.5F, 1.0F, 12.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 6.0F, 4.5F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Underfin3 = BodyMiddle.addOrReplaceChild("Underfin3",
				CubeListBuilder.create().texOffs(69, 24).addBox(-0.5F, 0.0F, -3.5F, 1.0F, 12.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 5.0F, 15.5F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Underfin2 = BodyMiddle.addOrReplaceChild("Underfin2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-0.5F, 6.0F, 13.5F, 0.2618F, 0.0F, 0.0F));

		PartDefinition BodyEndTop = BodyMiddle.addOrReplaceChild("BodyEndTop",
				CubeListBuilder.create().texOffs(32, 34).addBox(-1.5F, -3.0F, 0.0F, 3.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(69, 27).addBox(-1.0F, -8.0F, 2.0F, 1.0F, 9.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.5F, 22.0F));

		PartDefinition BodyEndBottom = BodyMiddle.addOrReplaceChild("BodyEndBottom",
				CubeListBuilder.create().texOffs(49, 6).addBox(-1.5F, -3.0F, 0.0F, 3.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(90, 37).addBox(-1.0F, -2.0F, 2.0F, 1.0F, 9.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.5F, 22.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityUnderfinModelAnimation.ConvertedEntityUnderfinModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityUnderfinModelAnimation.ConvertedEntityUnderfinModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
