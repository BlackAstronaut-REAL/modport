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

public class ConvertedVelocityRaptorModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_velocity_raptor_model"), "main");
	private final ModelPart hf3;
	private final ModelPart hf4;
	private final ModelPart hf2;
	private final ModelPart hf1;
	private final ModelPart lff2;
	private final ModelPart lff1;
	private final ModelPart lff3;
	private final ModelPart rff2;
	private final ModelPart rff3;
	private final ModelPart rff1;
	private final ModelPart tf4;
	private final ModelPart tf1;
	private final ModelPart Shape1;
	private final ModelPart neck;
	private final ModelPart head1;
	private final ModelPart lf1;
	private final ModelPart lf2;
	private final ModelPart head2;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart bl1;
	private final ModelPart br1;
	private final ModelPart bl2;
	private final ModelPart br2;
	private final ModelPart bl3;
	private final ModelPart br3;
	private final ModelPart rf1;
	private final ModelPart rf2;
	private final ModelPart tf2;
	private final ModelPart tf3;
	private final ModelPart bl4;
	private final ModelPart br4;
	private final ModelPart Hat1;
	private final ModelPart Hat2;

	public ConvertedVelocityRaptorModel(ModelPart root) {
		this.root = root;
		this.hf3 = root.getChild("hf3");
		this.hf4 = root.getChild("hf4");
		this.hf2 = root.getChild("hf2");
		this.hf1 = root.getChild("hf1");
		this.lff2 = root.getChild("lff2");
		this.lff1 = root.getChild("lff1");
		this.lff3 = root.getChild("lff3");
		this.rff2 = root.getChild("rff2");
		this.rff3 = root.getChild("rff3");
		this.rff1 = root.getChild("rff1");
		this.tf4 = root.getChild("tf4");
		this.tf1 = root.getChild("tf1");
		this.Shape1 = root.getChild("Shape1");
		this.neck = root.getChild("neck");
		this.head1 = root.getChild("head1");
		this.lf1 = root.getChild("lf1");
		this.lf2 = root.getChild("lf2");
		this.head2 = root.getChild("head2");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.bl1 = root.getChild("bl1");
		this.br1 = root.getChild("br1");
		this.bl2 = root.getChild("bl2");
		this.br2 = root.getChild("br2");
		this.bl3 = root.getChild("bl3");
		this.br3 = root.getChild("br3");
		this.rf1 = root.getChild("rf1");
		this.rf2 = root.getChild("rf2");
		this.tf2 = root.getChild("tf2");
		this.tf3 = root.getChild("tf3");
		this.bl4 = root.getChild("bl4");
		this.br4 = root.getChild("br4");
		this.Hat1 = root.getChild("Hat1");
		this.Hat2 = root.getChild("Hat2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition hf3 = partdefinition.addOrReplaceChild("hf3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -2.0F, 0.4537856F, 0.0F, 0.0F));

		PartDefinition hf4 = partdefinition.addOrReplaceChild("hf4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -0.2F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -1.5F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition hf2 = partdefinition.addOrReplaceChild("hf2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -3.5F, 0.6632251F, 0.0F, 0.0F));

		PartDefinition hf1 = partdefinition.addOrReplaceChild("hf1",
				CubeListBuilder.create().texOffs(0, 1).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -4.5F, 0.9424778F, 0.0F, 0.0F));

		PartDefinition lff2 = partdefinition.addOrReplaceChild("lff2",
				CubeListBuilder.create().texOffs(0, 6).addBox(0.5F, 2.5F, 3.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, 1.0F, -0.4537856F, 0.0F, 0.0F));

		PartDefinition lff1 = partdefinition.addOrReplaceChild("lff1",
				CubeListBuilder.create().texOffs(0, 6).addBox(0.5F, 2.0F, 2.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, 1.0F, -0.2792527F, 0.0F, 0.0F));

		PartDefinition lff3 = partdefinition.addOrReplaceChild("lff3",
				CubeListBuilder.create().texOffs(0, 6).addBox(0.5F, 1.0F, 4.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, 1.0F, -1.0471981F, 0.0F, 0.0F));

		PartDefinition rff2 = partdefinition.addOrReplaceChild("rff2",
				CubeListBuilder.create().texOffs(0, 6).addBox(-0.5F, 2.5F, 3.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, 1.0F, -0.4537856F, 0.0F, 0.0F));

		PartDefinition rff3 = partdefinition.addOrReplaceChild("rff3",
				CubeListBuilder.create().texOffs(0, 6).addBox(-0.5F, 1.0F, 4.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, 1.0F, -1.0471981F, 0.0F, 0.0F));

		PartDefinition rff1 = partdefinition.addOrReplaceChild("rff1",
				CubeListBuilder.create().texOffs(0, 6).addBox(-0.5F, 2.0F, 2.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, 1.0F, -0.2792527F, 0.0F, 0.0F));

		PartDefinition tf4 = partdefinition.addOrReplaceChild("tf4",
				CubeListBuilder.create().texOffs(0, 3).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 25.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition tf1 = partdefinition.addOrReplaceChild("tf1",
				CubeListBuilder.create().texOffs(0, 3).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 19.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition Shape1 = partdefinition.addOrReplaceChild("Shape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 7.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(0, 19).addBox(-1.0F, -7.0F, -2.0F, 2.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, 2.0F, 1.082104F, 0.0F, 0.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 49).addBox(-2.0F, 0.0F, -7.0F, 3.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 7.0F, -1.0F));

		PartDefinition lf1 = partdefinition.addOrReplaceChild("lf1",
				CubeListBuilder.create().texOffs(0, 31).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, 1.0F, 0.2792527F, 0.0F, 0.0F));

		PartDefinition lf2 = partdefinition.addOrReplaceChild("lf2",
				CubeListBuilder.create().texOffs(16, 19).addBox(0.0F, 1.0F, 2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, 1.0F, -0.4363323F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, 0.0F, -10.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -1.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(0, 38).addBox(-1.0F, 0.0F, 0.0F, 2.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 11.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(26, 11).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 10.0F, 15.0F));

		PartDefinition bl1 = partdefinition.addOrReplaceChild("bl1",
				CubeListBuilder.create().texOffs(22, 24).addBox(-1.0F, 0.0F, 0.0F, 2.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 13.0F, 6.0F));

		PartDefinition br1 = partdefinition.addOrReplaceChild("br1",
				CubeListBuilder.create().texOffs(36, 0).addBox(-1.0F, 0.0F, 0.0F, 2.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 13.0F, 6.0F));

		PartDefinition bl2 = partdefinition.addOrReplaceChild("bl2",
				CubeListBuilder.create().texOffs(12, 26).addBox(-1.0F, 5.0F, -3.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.0F, 6.0F, 0.4886922F, 0.0F, 0.0F));

		PartDefinition br2 = partdefinition.addOrReplaceChild("br2",
				CubeListBuilder.create().texOffs(13, 36).addBox(-1.0F, 5.0F, -3.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.0F, 6.0F, 0.4886922F, 0.0F, 0.0F));

		PartDefinition bl3 = partdefinition.addOrReplaceChild("bl3",
				CubeListBuilder.create().texOffs(28, 39).addBox(-1.0F, 9.0F, -1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 13.0F, 6.0F));

		PartDefinition br3 = partdefinition.addOrReplaceChild("br3",
				CubeListBuilder.create().texOffs(18, 45).addBox(-1.0F, 9.0F, -1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 13.0F, 6.0F));

		PartDefinition rf1 = partdefinition.addOrReplaceChild("rf1",
				CubeListBuilder.create().texOffs(35, 31).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, 1.0F, 0.2792527F, 0.0F, 0.0F));

		PartDefinition rf2 = partdefinition.addOrReplaceChild("rf2",
				CubeListBuilder.create().texOffs(11, 19).addBox(-1.0F, 1.0F, 2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, 1.0F, -0.4363323F, 0.0F, 0.0F));

		PartDefinition tf2 = partdefinition.addOrReplaceChild("tf2",
				CubeListBuilder.create().texOffs(0, 3).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 21.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition tf3 = partdefinition.addOrReplaceChild("tf3",
				CubeListBuilder.create().texOffs(0, 3).addBox(0.0F, 0.0F, 0.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 23.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition bl4 = partdefinition.addOrReplaceChild("bl4",
				CubeListBuilder.create().texOffs(31, 10).addBox(-1.0F, 6.0F, -5.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.0F, 6.0F, 0.6283185F, 0.0F, 0.0F));

		PartDefinition br4 = partdefinition.addOrReplaceChild("br4",
				CubeListBuilder.create().texOffs(31, 15).addBox(0.0F, 6.0F, -5.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.0F, 6.0F, 0.6283185F, 0.0F, 0.0F));

		PartDefinition Hat1 = partdefinition.addOrReplaceChild("Hat1",
				CubeListBuilder.create().texOffs(50, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 6.0F, -6.0F));

		PartDefinition Hat2 = partdefinition.addOrReplaceChild("Hat2",
				CubeListBuilder.create().texOffs(50, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, 4.0F, -4.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedVelocityRaptorModelAnimation.ConvertedVelocityRaptorModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedVelocityRaptorModelAnimation.ConvertedVelocityRaptorModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.hf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hf4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lff2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lff1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lff3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rff2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rff3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rff1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tf4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.br1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.br2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bl3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.br3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bl4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.br4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
