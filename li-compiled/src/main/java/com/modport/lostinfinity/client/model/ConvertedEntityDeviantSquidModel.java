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

public class ConvertedEntityDeviantSquidModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_squid_model"), "main");
	private final ModelPart body;
	private final ModelPart tentacle1;
	private final ModelPart tentacle2;
	private final ModelPart tentacle3;
	private final ModelPart tentacle4;
	private final ModelPart tentacle5;
	private final ModelPart tentacle6;
	private final ModelPart tentacle7;
	private final ModelPart tentacle8;

	public ConvertedEntityDeviantSquidModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.tentacle1 = root.getChild("tentacle1");
		this.tentacle2 = root.getChild("tentacle2");
		this.tentacle3 = root.getChild("tentacle3");
		this.tentacle4 = root.getChild("tentacle4");
		this.tentacle5 = root.getChild("tentacle5");
		this.tentacle6 = root.getChild("tentacle6");
		this.tentacle7 = root.getChild("tentacle7");
		this.tentacle8 = root.getChild("tentacle8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -8.0F, -6.0F, 12.0F, 16.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 31).addBox(4.0F, -13.0F, -8.0F, 1.0F, 15.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(0, 31).mirror().addBox(-5.0F, -13.0F, -8.0F, 1.0F, 15.0F, 18.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -1.0F, 0.0F));

		PartDefinition tentacle1 = partdefinition.addOrReplaceChild("tentacle1",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(39, 39).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 6.0F, 0.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition tentacle2 = partdefinition.addOrReplaceChild("tentacle2",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(48, 21).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, 6.0F, 3.5F, 0.0F, 0.7854F, 0.0F));

		PartDefinition tentacle3 = partdefinition.addOrReplaceChild("tentacle3",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(39, 39).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 5.0F));

		PartDefinition tentacle4 = partdefinition.addOrReplaceChild("tentacle4",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(48, 21).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, 6.0F, 3.5F, 0.0F, -0.7854F, 0.0F));

		PartDefinition tentacle5 = partdefinition.addOrReplaceChild("tentacle5",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(39, 39).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 6.0F, 0.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition tentacle6 = partdefinition.addOrReplaceChild("tentacle6",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(48, 21).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, 6.0F, -3.5F, 0.0F, -2.3562F, 0.0F));

		PartDefinition tentacle7 = partdefinition.addOrReplaceChild("tentacle7",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(39, 39).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -5.0F, 0.0F, -3.1415999F, 0.0F));

		PartDefinition tentacle8 = partdefinition.addOrReplaceChild("tentacle8",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(48, 21).addBox(0.0F, 0.0F, 1.0F, 1.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, 6.0F, -3.5F, 0.0F, -3.927F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantSquidModelAnimation.ConvertedEntityDeviantSquidModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
