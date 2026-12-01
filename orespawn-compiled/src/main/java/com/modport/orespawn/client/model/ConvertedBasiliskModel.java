package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedBasiliskModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_basilisk_model"), "main");
	private final ModelPart body3;
	private final ModelPart body2;
	private final ModelPart body1;
	private final ModelPart body4;
	private final ModelPart body5;
	private final ModelPart body6;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart neck2;
	private final ModelPart neck1;
	private final ModelPart head;
	private final ModelPart rog_1;
	private final ModelPart rog_2;
	private final ModelPart rog_3;
	private final ModelPart rog_4;
	private final ModelPart rog_5;
	private final ModelPart rog_6;
	private final ModelPart snout;
	private final ModelPart jaw;

	public ConvertedBasiliskModel(ModelPart root) {
		this.root = root;
		this.body3 = root.getChild("body3");
		this.body2 = root.getChild("body2");
		this.body1 = root.getChild("body1");
		this.body4 = root.getChild("body4");
		this.body5 = root.getChild("body5");
		this.body6 = root.getChild("body6");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.neck2 = root.getChild("neck2");
		this.neck1 = root.getChild("neck1");
		this.head = root.getChild("head");
		this.rog_1 = root.getChild("rog_1");
		this.rog_2 = root.getChild("rog_2");
		this.rog_3 = root.getChild("rog_3");
		this.rog_4 = root.getChild("rog_4");
		this.rog_5 = root.getChild("rog_5");
		this.rog_6 = root.getChild("rog_6");
		this.snout = root.getChild("snout");
		this.jaw = root.getChild("jaw");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 8.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 4.0F, -10.0F, -0.2974289F, 0.0F, 0.0F));

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 2.0F, -25.0F, -0.1487144F, 0.0F, 0.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 8.0F, 13.0F, 0.1487144F, 0.0F, 0.0F));

		PartDefinition body5 = partdefinition.addOrReplaceChild("body5",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 5.8000002F, 28.7999992F));

		PartDefinition body6 = partdefinition.addOrReplaceChild("body6",
				CubeListBuilder.create().texOffs(148, 4).addBox(0.0F, 0.0F, 0.0F, 15.0F, 15.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.5F, 6.166667F, 44.0F, -0.1115358F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(140, 36).addBox(0.0F, 0.0F, 0.0F, 13.0F, 13.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 9.0F, 58.0F, 0.1115358F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(64, 41).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 10.0F, 70.0F, 0.4089647F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(64, 20).addBox(0.0F, 0.0F, 0.0F, 8.0F, 8.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 6.0F, 82.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(64, 1).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 4.0F, 95.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -4.9000001F, -26.0F, -0.8464847F, 0.0F, 0.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -15.0F, -29.0F, -1.181092F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 16.0F, 18.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -21.0F, -30.0F, -1.404164F, 0.0F, 0.0F));

		PartDefinition rog_1 = partdefinition.addOrReplaceChild("rog_1",
				CubeListBuilder.create().texOffs(110, 45).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -21.0F, -32.0F, 0.6320364F, 0.2230717F, 0.0F));

		PartDefinition rog_2 = partdefinition.addOrReplaceChild("rog_2",
				CubeListBuilder.create().texOffs(110, 45).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -21.0F, -32.7999992F, 0.6320364F, -0.2230705F, 0.0F));

		PartDefinition rog_3 = partdefinition.addOrReplaceChild("rog_3",
				CubeListBuilder.create().texOffs(52, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.4666667F, -21.0F, -31.0F, 0.6320364F, 0.2230717F, 0.0F));

		PartDefinition rog_4 = partdefinition.addOrReplaceChild("rog_4",
				CubeListBuilder.create().texOffs(52, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.4666669F, -21.0F, -31.4666691F, 0.6320364F, -0.2230705F, 0.0F));

		PartDefinition rog_5 = partdefinition.addOrReplaceChild("rog_5",
				CubeListBuilder.create().texOffs(52, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -17.0F, -32.0F, 0.6320364F, -0.6692139F, 0.0F));

		PartDefinition rog_6 = partdefinition.addOrReplaceChild("rog_6",
				CubeListBuilder.create().texOffs(52, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.4000001F, -17.0F, -32.0F, 0.6320364F, 0.6692116F, 0.0F));

		PartDefinition snout = partdefinition.addOrReplaceChild("snout",
				CubeListBuilder.create().texOffs(102, 1).addBox(0.0F, 0.0F, 0.0F, 14.0F, 16.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -17.0F, -43.0F, -1.404164F, 0.0F, 0.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(106, 26).addBox(0.0F, 0.0F, 0.0F, 14.0F, 16.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -11.0F, -39.0F, -0.8836633F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedBasiliskModelAnimation.ConvertedBasiliskModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedBasiliskModelAnimation.ConvertedBasiliskModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rog_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rog_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rog_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rog_4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rog_5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rog_6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.snout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
