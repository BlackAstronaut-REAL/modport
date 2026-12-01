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

public class ConvertedEntityRayfishModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_rayfish_model"), "main");
	private final ModelPart BodyFront;
	private final ModelPart BodyMiddle;
	private final ModelPart TopFin;
	private final ModelPart TopFin2;
	private final ModelPart TopFin3;
	private final ModelPart BottomFin;
	private final ModelPart BottomFin2;
	private final ModelPart BottomFin3;
	private final ModelPart TailFin1;
	private final ModelPart TailFin2;

	public ConvertedEntityRayfishModel(ModelPart root) {
		this.root = root;
		this.BodyFront = root.getChild("BodyFront");
		this.BodyMiddle = this.BodyFront.getChild("BodyMiddle");
		this.TopFin = this.BodyMiddle.getChild("TopFin");
		this.TopFin2 = this.TopFin.getChild("TopFin2");
		this.TopFin3 = this.TopFin2.getChild("TopFin3");
		this.BottomFin = this.BodyMiddle.getChild("BottomFin");
		this.BottomFin2 = this.BottomFin.getChild("BottomFin2");
		this.BottomFin3 = this.BottomFin2.getChild("BottomFin3");
		this.TailFin1 = this.BodyMiddle.getChild("TailFin1");
		this.TailFin2 = this.BodyMiddle.getChild("TailFin2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyFront = partdefinition.addOrReplaceChild("BodyFront",
				CubeListBuilder.create().texOffs(0, 29).addBox(-2.0F, -5.0F, -4.0F, 4.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -4.0F));

		PartDefinition BodyMiddle = BodyFront.addOrReplaceChild("BodyMiddle",
				CubeListBuilder.create().texOffs(29, 15).addBox(-2.0F, -5.0F, 0.0F, 4.0F, 12.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.0F, 4.0F));

		PartDefinition TopFin = BodyMiddle.addOrReplaceChild("TopFin",
				CubeListBuilder.create().texOffs(68, 0).addBox(-2.0F, -3.0F, -1.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, -3.0F, 3.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition TopFin2 = TopFin.addOrReplaceChild("TopFin2",
				CubeListBuilder.create().texOffs(92, 7).addBox(-2.0F, -3.0F, -1.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(0.0F, 0.0F, 12.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition TopFin3 = TopFin2.addOrReplaceChild("TopFin3",
				CubeListBuilder.create().texOffs(85, 28).addBox(-2.0F, -3.0F, -1.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(-0.7F)).texOffs(0, 23).addBox(-1.0F, -7.0F, -1.0F, 1.0F, 15.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 11.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition BottomFin = BodyMiddle.addOrReplaceChild("BottomFin",
				CubeListBuilder.create().texOffs(68, 0).addBox(-2.0F, -3.0F, -1.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 5.0F, 3.0F, -0.6981F, 0.0F, 0.0F));

		PartDefinition BottomFin2 = BottomFin.addOrReplaceChild("BottomFin2",
				CubeListBuilder.create().texOffs(92, 7).addBox(-2.0F, -3.0F, -1.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(0.0F, 0.0F, 12.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition BottomFin3 = BottomFin2.addOrReplaceChild("BottomFin3",
				CubeListBuilder.create().texOffs(85, 28).addBox(-2.0F, -3.0F, -1.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(-0.7F)).texOffs(55, 23).addBox(-1.0F, -7.0F, -1.0F, 1.0F, 15.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 11.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition TailFin1 = BodyMiddle.addOrReplaceChild("TailFin1",
				CubeListBuilder.create().texOffs(0, 2).addBox(-0.5F, -2.5F, 0.0F, 1.0F, 5.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, -2.0F, 21.0F));

		PartDefinition TailFin2 = BodyMiddle.addOrReplaceChild("TailFin2",
				CubeListBuilder.create().texOffs(0, 2).addBox(-0.5F, -2.5F, 0.0F, 1.0F, 5.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 4.0F, 21.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityRayfishModelAnimation.ConvertedEntityRayfishModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityRayfishModelAnimation.ConvertedEntityRayfishModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
