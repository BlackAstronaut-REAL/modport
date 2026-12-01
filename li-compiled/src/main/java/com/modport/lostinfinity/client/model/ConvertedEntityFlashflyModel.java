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

public class ConvertedEntityFlashflyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_flashfly_model"), "main");
	private final ModelPart Wing1;
	private final ModelPart Body;
	private final ModelPart Wing2;
	private final ModelPart Wing3;
	private final ModelPart Wing4;

	public ConvertedEntityFlashflyModel(ModelPart root) {
		this.root = root;
		this.Wing1 = root.getChild("Wing1");
		this.Body = root.getChild("Body");
		this.Wing2 = root.getChild("Wing2");
		this.Wing3 = root.getChild("Wing3");
		this.Wing4 = root.getChild("Wing4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Wing1 = partdefinition.addOrReplaceChild("Wing1",
				CubeListBuilder.create().texOffs(1, 33).mirror().addBox(0.0F, -6.0F, -0.5F, 20.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(8.0F, 17.0F, -10.5F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(2, 49).addBox(-6.0F, 5.0F, -14.0F, 12.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-8.0F, 3.0F, -12.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(32, 35).addBox(7.0F, 3.0F, 4.0F, 1.0F, 14.0F, 15.0F, new CubeDeformation(0.0F)).texOffs(32, 35).mirror().addBox(-8.0F, 3.0F, 4.0F, 1.0F, 14.0F, 15.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition Wing2 = partdefinition.addOrReplaceChild("Wing2",
				CubeListBuilder.create().texOffs(1, 33).mirror().addBox(0.0F, -6.0F, -0.5F, 20.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 10.0F, -10.5F, 0.0F, 0.0F, -1.5707999F));

		PartDefinition Wing3 = partdefinition.addOrReplaceChild("Wing3",
				CubeListBuilder.create().texOffs(1, 33).mirror().addBox(0.0F, -6.0F, -0.5F, 20.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.0F, 17.0F, -10.5F, 0.0F, 0.0F, -3.1415999F));

		PartDefinition Wing4 = partdefinition.addOrReplaceChild("Wing4",
				CubeListBuilder.create().texOffs(1, 33).mirror().addBox(0.0F, -6.0F, -0.5F, 20.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 24.0F, -10.5F, 0.0F, 0.0F, 1.5707999F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityFlashflyModelAnimation.ConvertedEntityFlashflyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Wing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Wing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Wing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Wing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
