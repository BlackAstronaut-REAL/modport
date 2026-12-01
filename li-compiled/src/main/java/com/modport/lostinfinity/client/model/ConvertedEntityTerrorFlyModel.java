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

public class ConvertedEntityTerrorFlyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_terror_fly_model"), "main");
	private final ModelPart Body;
	private final ModelPart AntennaL;
	private final ModelPart AntennaR;
	private final ModelPart MouthL;
	private final ModelPart MouthR;
	private final ModelPart WingR;
	private final ModelPart WingL;
	private final ModelPart WingL2;
	private final ModelPart WingR2;

	public ConvertedEntityTerrorFlyModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.AntennaL = this.Body.getChild("AntennaL");
		this.AntennaR = this.Body.getChild("AntennaR");
		this.MouthL = this.Body.getChild("MouthL");
		this.MouthR = this.Body.getChild("MouthR");
		this.WingR = root.getChild("WingR");
		this.WingL = root.getChild("WingL");
		this.WingL2 = root.getChild("WingL2");
		this.WingR2 = root.getChild("WingR2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, 5.0F, -12.0F, 10.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 36).addBox(-7.0F, 4.0F, -8.0F, 14.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition AntennaL = Body.addOrReplaceChild("AntennaL",
				CubeListBuilder.create().texOffs(1, 16).addBox(-1.0F, -6.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(10, 16).addBox(-1.0F, -8.0F, -1.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(10, 20).addBox(5.0F, -8.5F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 6.0F, -10.0F));

		PartDefinition AntennaR = Body.addOrReplaceChild("AntennaR",
				CubeListBuilder.create().texOffs(1, 16).mirror().addBox(-1.0F, -6.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(10, 16).mirror().addBox(-5.0F, -8.0F, -1.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(10, 20).mirror().addBox(-8.0F, -8.5F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-3.0F, 6.0F, -10.0F));

		PartDefinition MouthL = Body.addOrReplaceChild("MouthL",
				CubeListBuilder.create().texOffs(10, 6).addBox(-7.0F, 0.0F, -10.0F, 7.0F, 6.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, -9.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, -7.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, -5.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, -3.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, -1.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, 1.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, 3.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, 5.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(45, 23).addBox(-8.1000004F, 4.0F, 7.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 12.0F, 2.0F));

		PartDefinition MouthR = Body.addOrReplaceChild("MouthR",
				CubeListBuilder.create().texOffs(10, 6).mirror().addBox(0.0F, 0.0F, -10.0F, 7.0F, 6.0F, 20.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, -8.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, -6.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, -4.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, -2.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, 0.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, 2.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, 4.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, 6.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 23).mirror().addBox(0.1F, 4.0F, 8.0F, 8.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-7.0F, 12.0F, 2.0F));

		PartDefinition WingR = partdefinition.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(56, 37).mirror().addBox(-20.0F, -3.5F, -4.0F, 20.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-5.0F, 13.5F, -2.0F, 0.0F, -0.4363F, 0.0F));

		PartDefinition WingL = partdefinition.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(56, 37).addBox(0.0F, -3.5F, -4.0F, 20.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 13.5F, -2.0F, 0.0F, 0.4363F, 0.0F));

		PartDefinition WingL2 = partdefinition.addOrReplaceChild("WingL2",
				CubeListBuilder.create().texOffs(56, 37).addBox(0.0F, -3.5F, -4.0F, 20.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 13.5F, 6.0F, 0.0F, -0.4363F, 0.0F));

		PartDefinition WingR2 = partdefinition.addOrReplaceChild("WingR2",
				CubeListBuilder.create().texOffs(56, 37).mirror().addBox(-20.0F, -3.5F, -4.0F, 20.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-5.0F, 13.5F, 6.0F, 0.0F, 0.4363F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityTerrorFlyModelAnimation.ConvertedEntityTerrorFlyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
