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

public class ConvertedEntityDeviantSheepModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_sheep_model"), "main");
	private final ModelPart body2;
	private final ModelPart body;
	private final ModelPart head2;
	private final ModelPart head;
	private final ModelPart leg4;
	private final ModelPart leg0;
	private final ModelPart leg5;
	private final ModelPart leg1;
	private final ModelPart leg6;
	private final ModelPart leg2;
	private final ModelPart leg7;
	private final ModelPart leg3;

	public ConvertedEntityDeviantSheepModel(ModelPart root) {
		this.root = root;
		this.body2 = root.getChild("body2");
		this.body = this.body2.getChild("body");
		this.head2 = this.body2.getChild("head2");
		this.head = this.head2.getChild("head");
		this.leg4 = this.body2.getChild("leg4");
		this.leg0 = this.leg4.getChild("leg0");
		this.leg5 = this.body2.getChild("leg5");
		this.leg1 = this.leg5.getChild("leg1");
		this.leg6 = this.body2.getChild("leg6");
		this.leg2 = this.leg6.getChild("leg2");
		this.leg7 = this.body2.getChild("leg7");
		this.leg3 = this.leg7.getChild("leg3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(28, 8).mirror().addBox(-4.0F, -7.0F, 1.0F, 8.0F, 16.0F, 6.0F, new CubeDeformation(1.75F)).mirror(false), PartPose.offsetAndRotation(0.0F, 6.0F, 2.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition body = body2.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(28, 40).mirror().addBox(-4.0F, -10.0F, 2.0F, 8.0F, 16.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -2.0F, 9.0F, 3.1415999F, 0.0F, 0.0F));

		PartDefinition head2 = body2.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-3.0F, -4.0F, -4.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.6F)).mirror(false), PartPose.offsetAndRotation(0.0F, 11.0F, 1.0F, 1.1781F, 0.0F, 0.0F));

		PartDefinition head = head2.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 32).mirror().addBox(-3.0F, -3.0F, -7.0F, 6.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -1.0F, -4.0F, 0.3927F, 0.0F, 0.0F));

		PartDefinition leg4 = body2.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, 7.0F, 6.0F, 1.5707999F, 0.0F, 0.0F));

		PartDefinition leg0 = leg4.addOrReplaceChild("leg0",
				CubeListBuilder.create().texOffs(0, 48).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leg5 = body2.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(-3.0F, 7.0F, 6.0F, 1.5707999F, 0.0F, 0.0F));

		PartDefinition leg1 = leg5.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(0, 48).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leg6 = body2.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, -5.0F, 6.0F, 1.5707999F, 0.0F, 0.0F));

		PartDefinition leg2 = leg6.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(0, 48).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leg7 = body2.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -5.0F, 6.0F, 1.5707999F, 0.0F, 0.0F));

		PartDefinition leg3 = leg7.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(0, 48).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantSheepModelAnimation.ConvertedEntityDeviantSheepModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
