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

public class ConvertedRobot5Model<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_robot5_model"), "main");
	private final ModelPart lwheel1;
	private final ModelPart lwheel2;
	private final ModelPart rwheel1;
	private final ModelPart rwheel2;
	private final ModelPart axle;
	private final ModelPart drivebox;
	private final ModelPart stand;
	private final ModelPart swivel;
	private final ModelPart barrel1;
	private final ModelPart barrel2;
	private final ModelPart ammobox;

	public ConvertedRobot5Model(ModelPart root) {
		this.root = root;
		this.lwheel1 = root.getChild("lwheel1");
		this.lwheel2 = root.getChild("lwheel2");
		this.rwheel1 = root.getChild("rwheel1");
		this.rwheel2 = root.getChild("rwheel2");
		this.axle = root.getChild("axle");
		this.drivebox = root.getChild("drivebox");
		this.stand = root.getChild("stand");
		this.swivel = root.getChild("swivel");
		this.barrel1 = root.getChild("barrel1");
		this.barrel2 = root.getChild("barrel2");
		this.ammobox = root.getChild("ammobox");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lwheel1 = partdefinition.addOrReplaceChild("lwheel1",
				CubeListBuilder.create().texOffs(0, 23).addBox(0.0F, -4.0F, -4.0F, 2.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 19.0F, 0.0F));

		PartDefinition lwheel2 = partdefinition.addOrReplaceChild("lwheel2",
				CubeListBuilder.create().texOffs(0, 43).addBox(0.0F, -4.0F, -4.0F, 2.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 19.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition rwheel1 = partdefinition.addOrReplaceChild("rwheel1",
				CubeListBuilder.create().texOffs(0, 23).addBox(0.0F, -4.0F, -4.0F, 2.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 19.0F, 0.0F));

		PartDefinition rwheel2 = partdefinition.addOrReplaceChild("rwheel2",
				CubeListBuilder.create().texOffs(0, 43).addBox(0.0F, -4.0F, -4.0F, 2.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 19.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition axle = partdefinition.addOrReplaceChild("axle",
				CubeListBuilder.create().texOffs(42, 0).addBox(-6.0F, -0.5F, -0.5F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 0.0F));

		PartDefinition drivebox = partdefinition.addOrReplaceChild("drivebox",
				CubeListBuilder.create().texOffs(47, 4).addBox(-2.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 0.0F));

		PartDefinition stand = partdefinition.addOrReplaceChild("stand",
				CubeListBuilder.create().texOffs(35, 0).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition swivel = partdefinition.addOrReplaceChild("swivel",
				CubeListBuilder.create().texOffs(22, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition barrel1 = partdefinition.addOrReplaceChild("barrel1",
				CubeListBuilder.create().texOffs(24, 25).addBox(-1.0F, -2.0F, -10.0F, 2.0F, 2.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition barrel2 = partdefinition.addOrReplaceChild("barrel2",
				CubeListBuilder.create().texOffs(27, 43).addBox(-0.5F, -1.5F, -19.0F, 1.0F, 1.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition ammobox = partdefinition.addOrReplaceChild("ammobox",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -2.0F, 3.0F, 4.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedRobot5ModelAnimation.ConvertedRobot5ModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lwheel1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwheel2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwheel1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwheel2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.axle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.drivebox.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.stand.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.swivel.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.barrel1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.barrel2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ammobox.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
