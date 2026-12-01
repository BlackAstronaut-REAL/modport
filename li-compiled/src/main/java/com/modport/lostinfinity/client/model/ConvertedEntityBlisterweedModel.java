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
import org.joml.Vector3f;

public class ConvertedEntityBlisterweedModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_blisterweed_model"), "main");
	private final ModelPart Bulb4;
	private final ModelPart bone_r1;
	private final ModelPart Bulb3;
	private final ModelPart bone_r2;
	private final ModelPart Bulb2;
	private final ModelPart bone_r3;
	private final ModelPart Bulb1;
	private final ModelPart bone_r4;
	private final ModelPart Orb;
	private final ModelPart OrbInner;
	private final ModelPart OrbInner2;
	private final ModelPart Body;

	public ConvertedEntityBlisterweedModel(ModelPart root) {
		this.root = root;
		this.Bulb4 = root.getChild("Bulb4");
		this.bone_r1 = this.Bulb4.getChild("bone_r1");
		this.Bulb3 = root.getChild("Bulb3");
		this.bone_r2 = this.Bulb3.getChild("bone_r2");
		this.Bulb2 = root.getChild("Bulb2");
		this.bone_r3 = this.Bulb2.getChild("bone_r3");
		this.Bulb1 = root.getChild("Bulb1");
		this.bone_r4 = this.Bulb1.getChild("bone_r4");
		this.Orb = root.getChild("Orb");
		this.OrbInner = root.getChild("OrbInner");
		this.OrbInner2 = root.getChild("OrbInner2");
		this.Body = root.getChild("Body");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Bulb4 = partdefinition.addOrReplaceChild("Bulb4",
				CubeListBuilder.create().texOffs(34, 53).addBox(2.0F, 4.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 26.0F, -6.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition bone_r1 = Bulb4.addOrReplaceChild("bone_r1",
				CubeListBuilder.create().texOffs(51, 52).addBox(-2.0F, -5.0F, -1.0F, 4.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(25, 51).addBox(-4.0F, -5.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 1.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Bulb3 = partdefinition.addOrReplaceChild("Bulb3",
				CubeListBuilder.create().texOffs(34, 53).addBox(2.0F, 4.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 26.0F, 0.0F, 0.0F, 3.1415999F, 0.0F));

		PartDefinition bone_r2 = Bulb3.addOrReplaceChild("bone_r2",
				CubeListBuilder.create().texOffs(51, 52).addBox(-2.0F, -5.0F, -1.0F, 4.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(25, 51).addBox(-4.0F, -5.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 1.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Bulb2 = partdefinition.addOrReplaceChild("Bulb2",
				CubeListBuilder.create().texOffs(34, 53).addBox(2.0F, 4.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 26.0F, 6.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition bone_r3 = Bulb2.addOrReplaceChild("bone_r3",
				CubeListBuilder.create().texOffs(51, 52).addBox(-2.0F, -5.0F, -1.0F, 4.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(25, 51).addBox(-4.0F, -5.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 1.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Bulb1 = partdefinition.addOrReplaceChild("Bulb1",
				CubeListBuilder.create().texOffs(34, 53).addBox(2.0F, 4.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 26.0F, 0.0F));

		PartDefinition bone_r4 = Bulb1.addOrReplaceChild("bone_r4",
				CubeListBuilder.create().texOffs(51, 52).addBox(-2.0F, -5.0F, -1.0F, 4.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(25, 51).addBox(-4.0F, -5.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 1.0F, 0.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Orb = partdefinition.addOrReplaceChild("Orb",
				CubeListBuilder.create().texOffs(16, 26).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 30.0F, 0.0F));

		PartDefinition OrbInner = partdefinition.addOrReplaceChild("OrbInner",
				CubeListBuilder.create().texOffs(16, 26).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-2.0F)), PartPose.offset(0.0F, 30.0F, 0.0F));

		PartDefinition OrbInner2 = partdefinition.addOrReplaceChild("OrbInner2",
				CubeListBuilder.create().texOffs(0, 51).addBox(0.0F, 0.0F, -6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offset(-3.0F, 27.0F, 3.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.25F, -12.0F, -6.25F, 1.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(28, 0).addBox(-6.25F, -12.0F, -0.25F, 12.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.25F, 12.0F, 0.25F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Bulb4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bulb3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bulb2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bulb1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Orb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.OrbInner.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.OrbInner2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
