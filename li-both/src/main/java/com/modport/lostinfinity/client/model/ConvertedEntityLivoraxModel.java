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

public class ConvertedEntityLivoraxModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_livorax_model"), "main");
	private final ModelPart Body;
	private final ModelPart Face;
	private final ModelPart WingLT;
	private final ModelPart WingRT;
	private final ModelPart WingLB;
	private final ModelPart WingRB;

	public ConvertedEntityLivoraxModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Face = this.Body.getChild("Face");
		this.WingLT = root.getChild("WingLT");
		this.WingRT = root.getChild("WingRT");
		this.WingLB = root.getChild("WingLB");
		this.WingRB = root.getChild("WingRB");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -5.0F, -4.0F, 16.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition Face = Body.addOrReplaceChild("Face",
				CubeListBuilder.create().texOffs(0, 32).addBox(-10.0F, -10.0F, -6.0F, 20.0F, 20.0F, 12.0F, new CubeDeformation(-4.0F)), PartPose.offset(0.0F, 3.0F, -5.0F));

		PartDefinition WingLT = partdefinition.addOrReplaceChild("WingLT",
				CubeListBuilder.create().texOffs(51, 0).addBox(-2.0F, -3.0F, -3.0F, 14.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(56, 14).addBox(12.0F, -2.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(4.0F, -8.0F, 0.0F, 26.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 3.0F, 0.0F));

		PartDefinition WingRT = partdefinition.addOrReplaceChild("WingRT",
				CubeListBuilder.create().texOffs(51, 0).mirror().addBox(-12.0F, -3.0F, -3.0F, 14.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 14).mirror().addBox(-20.0F, -2.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(54, 26).mirror().addBox(-30.0F, -8.0F, 0.0F, 26.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-7.0F, 3.0F, 0.0F));

		PartDefinition WingLB = partdefinition.addOrReplaceChild("WingLB",
				CubeListBuilder.create().texOffs(51, 0).addBox(-2.0F, -3.0F, -3.0F, 14.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(56, 14).addBox(12.0F, -2.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(4.0F, -8.0F, 0.0F, 26.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 18.0F, 0.0F));

		PartDefinition WingRB = partdefinition.addOrReplaceChild("WingRB",
				CubeListBuilder.create().texOffs(51, 0).mirror().addBox(-12.0F, -3.0F, -3.0F, 14.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(56, 14).mirror().addBox(-20.0F, -2.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(54, 26).mirror().addBox(-30.0F, -8.0F, 0.0F, 26.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-7.0F, 18.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityLivoraxModelAnimation.ConvertedEntityLivoraxModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingLT.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingRT.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingLB.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingRB.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
