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

public class ConvertedEntityTotemSplitterModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_totem_splitter_model"), "main");
	private final ModelPart OrbInner;
	private final ModelPart Orb;
	private final ModelPart Body;
	private final ModelPart bone_r1;
	private final ModelPart bone_r2;
	private final ModelPart bone_r3;
	private final ModelPart bone_r4;
	private final ModelPart OrbRing;

	public ConvertedEntityTotemSplitterModel(ModelPart root) {
		this.root = root;
		this.OrbInner = root.getChild("OrbInner");
		this.Orb = root.getChild("Orb");
		this.Body = root.getChild("Body");
		this.bone_r1 = this.Body.getChild("bone_r1");
		this.bone_r2 = this.Body.getChild("bone_r2");
		this.bone_r3 = this.Body.getChild("bone_r3");
		this.bone_r4 = this.Body.getChild("bone_r4");
		this.OrbRing = root.getChild("OrbRing");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition OrbInner = partdefinition.addOrReplaceChild("OrbInner",
				CubeListBuilder.create().texOffs(32, 24).addBox(-6.0F, -2.0F, -2.0F, 12.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(52, 33).addBox(4.0F, -2.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(52, 33).addBox(2.0F, -2.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(52, 33).addBox(0.0F, -2.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(52, 33).addBox(-2.0F, -2.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 0.0F));

		PartDefinition Orb = partdefinition.addOrReplaceChild("Orb",
				CubeListBuilder.create().texOffs(16, 40).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -11.0F, -4.0F, 6.0F, 16.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 1.0F));

		PartDefinition bone_r1 = Body.addOrReplaceChild("bone_r1",
				CubeListBuilder.create().texOffs(41, 0).mirror().addBox(-4.5F, -1.0F, -3.0F, 1.0F, 17.0F, 6.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(6.5F, -11.0F, -1.0F, 0.0F, 0.0F, -0.4363F));

		PartDefinition bone_r2 = Body.addOrReplaceChild("bone_r2",
				CubeListBuilder.create().texOffs(26, 4).addBox(-3.0F, 0.5F, -1.5F, 6.0F, 17.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, -10.5F, 2.5F, 0.4363F, 0.0F, 0.0F));

		PartDefinition bone_r3 = Body.addOrReplaceChild("bone_r3",
				CubeListBuilder.create().texOffs(26, 4).addBox(-3.0F, 0.5F, 0.5F, 6.0F, 17.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, -10.5F, -4.5F, -0.4363F, 0.0F, 0.0F));

		PartDefinition bone_r4 = Body.addOrReplaceChild("bone_r4",
				CubeListBuilder.create().texOffs(41, 0).addBox(3.5F, -1.0F, -3.0F, 1.0F, 17.0F, 6.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(-6.5F, -11.0F, -1.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition OrbRing = partdefinition.addOrReplaceChild("OrbRing",
				CubeListBuilder.create().texOffs(18, 29).addBox(-12.0F, 4.0F, -4.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(0, 36).addBox(10.0F, -2.0F, -4.0F, 2.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(0, 23).addBox(9.0F, -1.0F, -3.0F, 4.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(56, 10).addBox(-12.0F, 0.0F, -3.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(56, 0).addBox(-12.0F, -2.0F, 1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityTotemSplitterModelAnimation.ConvertedEntityTotemSplitterModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.OrbInner.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Orb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.OrbRing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
