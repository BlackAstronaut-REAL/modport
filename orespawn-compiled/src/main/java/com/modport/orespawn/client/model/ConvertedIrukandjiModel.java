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

public class ConvertedIrukandjiModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_irukandji_model"), "main");
	private final ModelPart body;
	private final ModelPart t11;
	private final ModelPart t12;
	private final ModelPart t21;
	private final ModelPart t22;
	private final ModelPart t31;
	private final ModelPart t32;
	private final ModelPart t41;
	private final ModelPart t42;

	public ConvertedIrukandjiModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.t11 = root.getChild("t11");
		this.t12 = root.getChild("t12");
		this.t21 = root.getChild("t21");
		this.t22 = root.getChild("t22");
		this.t31 = root.getChild("t31");
		this.t32 = root.getChild("t32");
		this.t41 = root.getChild("t41");
		this.t42 = root.getChild("t42");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 9).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 0.0F));

		PartDefinition t11 = partdefinition.addOrReplaceChild("t11",
				CubeListBuilder.create().texOffs(25, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 10.0F, -2.0F));

		PartDefinition t12 = partdefinition.addOrReplaceChild("t12",
				CubeListBuilder.create().texOffs(5, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, -2.0F));

		PartDefinition t21 = partdefinition.addOrReplaceChild("t21",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 10.0F, -2.0F));

		PartDefinition t22 = partdefinition.addOrReplaceChild("t22",
				CubeListBuilder.create().texOffs(20, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 17.0F, -2.0F));

		PartDefinition t31 = partdefinition.addOrReplaceChild("t31",
				CubeListBuilder.create().texOffs(30, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 10.0F, 1.0F));

		PartDefinition t32 = partdefinition.addOrReplaceChild("t32",
				CubeListBuilder.create().texOffs(10, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 1.0F));

		PartDefinition t41 = partdefinition.addOrReplaceChild("t41",
				CubeListBuilder.create().texOffs(35, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 10.0F, 1.0F));

		PartDefinition t42 = partdefinition.addOrReplaceChild("t42",
				CubeListBuilder.create().texOffs(15, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 17.0F, 1.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedIrukandjiModelAnimation.ConvertedIrukandjiModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t31.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t41.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t42.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
