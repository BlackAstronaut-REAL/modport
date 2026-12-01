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

public class ConvertedCamarasaurusModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_camarasaurus_model"), "main");
	private final ModelPart Body1;
	private final ModelPart Body2;
	private final ModelPart Body3;
	private final ModelPart Body4;
	private final ModelPart Tail0;
	private final ModelPart Neck1;
	private final ModelPart Neck2;
	private final ModelPart Neck3;
	private final ModelPart Head1;
	private final ModelPart Head2;
	private final ModelPart Tail1;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart BLegupleft;
	private final ModelPart FLegupleft;
	private final ModelPart BLegupright;
	private final ModelPart FLegupright;
	private final ModelPart BLegdownright;
	private final ModelPart FLegdownleft;
	private final ModelPart FLegdownright;
	private final ModelPart BLegdownleft;

	public ConvertedCamarasaurusModel(ModelPart root) {
		this.root = root;
		this.Body1 = root.getChild("Body1");
		this.Body2 = root.getChild("Body2");
		this.Body3 = root.getChild("Body3");
		this.Body4 = root.getChild("Body4");
		this.Tail0 = root.getChild("Tail0");
		this.Neck1 = root.getChild("Neck1");
		this.Neck2 = root.getChild("Neck2");
		this.Neck3 = root.getChild("Neck3");
		this.Head1 = root.getChild("Head1");
		this.Head2 = root.getChild("Head2");
		this.Tail1 = root.getChild("Tail1");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.BLegupleft = root.getChild("BLegupleft");
		this.FLegupleft = root.getChild("FLegupleft");
		this.BLegupright = root.getChild("BLegupright");
		this.FLegupright = root.getChild("FLegupright");
		this.BLegdownright = root.getChild("BLegdownright");
		this.FLegdownleft = root.getChild("FLegdownleft");
		this.FLegdownright = root.getChild("FLegdownright");
		this.BLegdownleft = root.getChild("BLegdownleft");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body1 = partdefinition.addOrReplaceChild("Body1",
				CubeListBuilder.create().texOffs(0, 135).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.0F, 0.0F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(0, 160).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -4.0F, -0.1858931F, 0.0F, 0.0F));

		PartDefinition Body3 = partdefinition.addOrReplaceChild("Body3",
				CubeListBuilder.create().texOffs(0, 177).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, -6.0F, -0.3346075F, 0.0F, 0.0F));

		PartDefinition Body4 = partdefinition.addOrReplaceChild("Body4",
				CubeListBuilder.create().texOffs(0, 120).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition Tail0 = partdefinition.addOrReplaceChild("Tail0",
				CubeListBuilder.create().texOffs(0, 107).addBox(-3.0F, -2.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 14.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition Neck1 = partdefinition.addOrReplaceChild("Neck1",
				CubeListBuilder.create().texOffs(0, 190).addBox(-3.0F, 0.0F, 0.0F, 6.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, -9.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition Neck2 = partdefinition.addOrReplaceChild("Neck2",
				CubeListBuilder.create().texOffs(0, 202).addBox(-2.0F, 0.0F, -6.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, -9.0F, -0.5948578F, 0.0F, 0.0F));

		PartDefinition Neck3 = partdefinition.addOrReplaceChild("Neck3",
				CubeListBuilder.create().texOffs(0, 214).addBox(-2.0F, -2.0F, -12.0F, 4.0F, 4.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -5.0F, -15.0F, -0.8179294F, 0.0F, 0.0F));

		PartDefinition Head1 = partdefinition.addOrReplaceChild("Head1",
				CubeListBuilder.create().texOffs(0, 232).addBox(-4.0F, -3.0F, -6.0F, 8.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -13.0F, -22.0F, -0.1115358F, 0.0F, 0.0F));

		PartDefinition Head2 = partdefinition.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(0, 245).addBox(-3.0F, -2.0F, -4.0F, 6.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -13.0F, -27.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(0, 93).addBox(-2.0F, -3.0F, 0.0F, 4.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 19.0F, -0.1115358F, 0.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(0, 82).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, 26.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(0, 73).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.5F, 34.0F, -0.0371786F, 0.0F, 0.0F));

		PartDefinition BLegupleft = partdefinition.addOrReplaceChild("BLegupleft",
				CubeListBuilder.create().texOffs(49, 157).addBox(0.0F, 0.0F, 0.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 9.0F, 7.0F, -0.1487195F, 0.0F, 0.0F));

		PartDefinition FLegupleft = partdefinition.addOrReplaceChild("FLegupleft",
				CubeListBuilder.create().texOffs(49, 141).addBox(0.0F, 0.0F, -6.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 8.0F, 2.0F));

		PartDefinition BLegupright = partdefinition.addOrReplaceChild("BLegupright",
				CubeListBuilder.create().texOffs(49, 126).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 9.0F, 7.0F, -0.1487144F, 0.0F, 0.0F));

		PartDefinition FLegupright = partdefinition.addOrReplaceChild("FLegupright",
				CubeListBuilder.create().texOffs(49, 110).addBox(-6.0F, 0.0F, -6.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 8.0F, 2.0F));

		PartDefinition BLegdownright = partdefinition.addOrReplaceChild("BLegdownright",
				CubeListBuilder.create().texOffs(115, 157).addBox(-5.0F, 7.0F, -1.0F, 5.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 9.0F, 7.0F));

		PartDefinition FLegdownleft = partdefinition.addOrReplaceChild("FLegdownleft",
				CubeListBuilder.create().texOffs(94, 143).addBox(0.0F, 8.0F, -6.0F, 5.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 8.0F, 2.0F));

		PartDefinition FLegdownright = partdefinition.addOrReplaceChild("FLegdownright",
				CubeListBuilder.create().texOffs(94, 157).addBox(-5.0F, 8.0F, -6.0F, 5.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 8.0F, 2.0F));

		PartDefinition BLegdownleft = partdefinition.addOrReplaceChild("BLegdownleft",
				CubeListBuilder.create().texOffs(115, 143).addBox(0.0F, 7.0F, -1.0F, 5.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 9.0F, 7.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedCamarasaurusModelAnimation.ConvertedCamarasaurusModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedCamarasaurusModelAnimation.ConvertedCamarasaurusModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BLegupleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FLegupleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BLegupright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FLegupright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BLegdownright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FLegdownleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FLegdownright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BLegdownleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
