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

public class ConvertedEntityClusterweedModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_clusterweed_model"), "main");
	private final ModelPart Orb;
	private final ModelPart OrbInner;
	private final ModelPart OrbInner2;
	private final ModelPart Body;
	private final ModelPart Needle1;
	private final ModelPart Needle2;
	private final ModelPart Needle3;
	private final ModelPart Needle4;
	private final ModelPart Needle5;
	private final ModelPart Needle6;
	private final ModelPart Needle7;
	private final ModelPart Needle8;
	private final ModelPart Needle9;
	private final ModelPart Needle10;
	private final ModelPart Needle11;
	private final ModelPart Needle12;
	private final ModelPart Needle13;
	private final ModelPart Needle14;
	private final ModelPart Needle15;
	private final ModelPart Needle16;

	public ConvertedEntityClusterweedModel(ModelPart root) {
		this.root = root;
		this.Orb = root.getChild("Orb");
		this.OrbInner = root.getChild("OrbInner");
		this.OrbInner2 = root.getChild("OrbInner2");
		this.Body = root.getChild("Body");
		this.Needle1 = root.getChild("Needle1");
		this.Needle2 = root.getChild("Needle2");
		this.Needle3 = root.getChild("Needle3");
		this.Needle4 = root.getChild("Needle4");
		this.Needle5 = root.getChild("Needle5");
		this.Needle6 = root.getChild("Needle6");
		this.Needle7 = root.getChild("Needle7");
		this.Needle8 = root.getChild("Needle8");
		this.Needle9 = root.getChild("Needle9");
		this.Needle10 = root.getChild("Needle10");
		this.Needle11 = root.getChild("Needle11");
		this.Needle12 = root.getChild("Needle12");
		this.Needle13 = root.getChild("Needle13");
		this.Needle14 = root.getChild("Needle14");
		this.Needle15 = root.getChild("Needle15");
		this.Needle16 = root.getChild("Needle16");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Orb = partdefinition.addOrReplaceChild("Orb",
				CubeListBuilder.create().texOffs(16, 26).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 0.0F));

		PartDefinition OrbInner = partdefinition.addOrReplaceChild("OrbInner",
				CubeListBuilder.create().texOffs(16, 26).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-2.0F)), PartPose.offset(0.0F, -6.0F, 0.0F));

		PartDefinition OrbInner2 = partdefinition.addOrReplaceChild("OrbInner2",
				CubeListBuilder.create().texOffs(0, 51).addBox(0.0F, 0.0F, -6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offset(-3.0F, -9.0F, 3.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -22.0F, -6.0F, 1.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(28, 0).addBox(-6.0F, -22.0F, 0.0F, 12.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 22.0F, 0.0F));

		PartDefinition Needle1 = partdefinition.addOrReplaceChild("Needle1",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 0.0F, 0.0F));

		PartDefinition Needle2 = partdefinition.addOrReplaceChild("Needle2",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -0.3927F, 0.0F));

		PartDefinition Needle3 = partdefinition.addOrReplaceChild("Needle3",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -0.7854F, 0.0F));

		PartDefinition Needle4 = partdefinition.addOrReplaceChild("Needle4",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -1.1781F, 0.0F));

		PartDefinition Needle5 = partdefinition.addOrReplaceChild("Needle5",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -1.5707999F, 0.0F));

		PartDefinition Needle6 = partdefinition.addOrReplaceChild("Needle6",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -1.9635F, 0.0F));

		PartDefinition Needle7 = partdefinition.addOrReplaceChild("Needle7",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -2.3562F, 0.0F));

		PartDefinition Needle8 = partdefinition.addOrReplaceChild("Needle8",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, -2.7488999F, 0.0F));

		PartDefinition Needle9 = partdefinition.addOrReplaceChild("Needle9",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 3.1415999F, 0.0F));

		PartDefinition Needle10 = partdefinition.addOrReplaceChild("Needle10",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 2.7488999F, 0.0F));

		PartDefinition Needle11 = partdefinition.addOrReplaceChild("Needle11",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 2.3562F, 0.0F));

		PartDefinition Needle12 = partdefinition.addOrReplaceChild("Needle12",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 1.9635F, 0.0F));

		PartDefinition Needle13 = partdefinition.addOrReplaceChild("Needle13",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 1.5707999F, 0.0F));

		PartDefinition Needle14 = partdefinition.addOrReplaceChild("Needle14",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 1.1781F, 0.0F));

		PartDefinition Needle15 = partdefinition.addOrReplaceChild("Needle15",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 0.7854F, 0.0F));

		PartDefinition Needle16 = partdefinition.addOrReplaceChild("Needle16",
				CubeListBuilder.create().texOffs(58, 0).addBox(-0.5F, -16.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 0.0F, -1.309F, 0.3927F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Orb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.OrbInner.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.OrbInner2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Needle16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
