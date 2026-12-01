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

public class ConvertedEntityAndromedaSegmentModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_andromeda_segment_model"), "main");
	private final ModelPart BodyPlate;
	private final ModelPart LeftPlate;
	private final ModelPart RightPlate;
	private final ModelPart BodyWire;
	private final ModelPart WiresLeft;
	private final ModelPart WiresLeft2;
	private final ModelPart BodyRotor;
	private final ModelPart Rotor;
	private final ModelPart Head;
	private final ModelPart Head2;
	private final ModelPart AttachmentL;
	private final ModelPart AttachmentR;
	private final ModelPart Drill1;
	private final ModelPart Drill2;
	private final ModelPart Drill3;
	private final ModelPart Tail;

	public ConvertedEntityAndromedaSegmentModel(ModelPart root) {
		this.root = root;
		this.BodyPlate = root.getChild("BodyPlate");
		this.LeftPlate = this.BodyPlate.getChild("LeftPlate");
		this.RightPlate = this.BodyPlate.getChild("RightPlate");
		this.BodyWire = root.getChild("BodyWire");
		this.WiresLeft = this.BodyWire.getChild("WiresLeft");
		this.WiresLeft2 = this.BodyWire.getChild("WiresLeft2");
		this.BodyRotor = root.getChild("BodyRotor");
		this.Rotor = this.BodyRotor.getChild("Rotor");
		this.Head = root.getChild("Head");
		this.Head2 = this.Head.getChild("Head2");
		this.AttachmentL = this.Head2.getChild("AttachmentL");
		this.AttachmentR = this.Head2.getChild("AttachmentR");
		this.Drill1 = this.Head2.getChild("Drill1");
		this.Drill2 = this.Head2.getChild("Drill2");
		this.Drill3 = this.Head2.getChild("Drill3");
		this.Tail = root.getChild("Tail");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyPlate = partdefinition.addOrReplaceChild("BodyPlate",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -8.0F, 12.0F, 12.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 44).addBox(-8.0F, -8.0F, -2.0F, 16.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, -6.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, 4.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition LeftPlate = BodyPlate.addOrReplaceChild("LeftPlate",
				CubeListBuilder.create().texOffs(0, 29).addBox(7.5F, -10.0F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(1, 40).addBox(5.5F, -8.0F, 2.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 40).addBox(5.5F, -8.0F, -3.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 40).addBox(8.5F, -10.0F, -2.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 40).addBox(8.5F, -6.0F, -2.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 40).addBox(8.5F, -6.0F, 1.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(10, 40).addBox(8.5F, -10.0F, 1.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.5F, 0.0F));

		PartDefinition RightPlate = BodyPlate.addOrReplaceChild("RightPlate",
				CubeListBuilder.create().texOffs(0, 29).mirror().addBox(-8.5F, -10.0F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 40).mirror().addBox(-8.5F, -8.0F, 2.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 40).mirror().addBox(-8.5F, -8.0F, -3.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(10, 40).mirror().addBox(-10.5F, -10.0F, -2.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(10, 40).mirror().addBox(-10.5F, -6.0F, -2.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(10, 40).mirror().addBox(-10.5F, -6.0F, 1.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(10, 40).mirror().addBox(-10.5F, -10.0F, 1.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 7.5F, 0.0F));

		PartDefinition BodyWire = partdefinition.addOrReplaceChild("BodyWire",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -8.0F, 12.0F, 12.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, -6.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, 4.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(13, 30).addBox(-3.0F, -7.0F, -3.0F, 6.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(20, 38).addBox(-1.0F, -8.0F, -2.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition WiresLeft = BodyWire.addOrReplaceChild("WiresLeft",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -11.5F, -2.0F, 6.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(41, 7).addBox(6.0F, -4.5F, -3.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(41, 0).addBox(6.0F, -1.5F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(2.0F, -11.5F, 1.0F, 6.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.5F, 0.0F));

		PartDefinition WiresLeft2 = BodyWire.addOrReplaceChild("WiresLeft2",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-8.0F, -11.5F, -2.0F, 6.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(41, 7).mirror().addBox(-7.0F, -4.5F, -3.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(41, 0).mirror().addBox(-7.0F, -1.5F, -3.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-8.0F, -11.5F, 1.0F, 6.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 3.5F, 0.0F));

		PartDefinition BodyRotor = partdefinition.addOrReplaceChild("BodyRotor",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -8.0F, 12.0F, 12.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, -6.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, 4.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition Rotor = BodyRotor.addOrReplaceChild("Rotor",
				CubeListBuilder.create().texOffs(71, 44).addBox(-9.0F, -9.0F, -1.0F, 18.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(58, 48).addBox(5.0F, -11.0F, -1.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(58, 48).addBox(-2.0F, -11.0F, -1.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(58, 48).addBox(-9.0F, -11.0F, -1.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(58, 54).addBox(-2.0F, 9.0F, -1.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(58, 54).addBox(-9.0F, 9.0F, -1.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(58, 54).addBox(5.0F, 9.0F, -1.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 56).addBox(9.0F, 5.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 56).addBox(9.0F, -2.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 56).addBox(9.0F, -9.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 49).addBox(-11.0F, -9.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 49).addBox(-11.0F, -2.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 49).addBox(-11.0F, 5.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create(), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition Head2 = Head.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(88, 22).addBox(-6.0F, -6.0F, 0.0F, 12.0F, 12.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(88, 1).addBox(-6.0F, -6.0F, -8.0F, 12.0F, 12.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, 4.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(45, 17).addBox(-1.0F, -6.5F, -8.0F, 2.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(41, 51).addBox(-1.0F, 5.5F, -8.0F, 2.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition AttachmentL = Head2.addOrReplaceChild("AttachmentL",
				CubeListBuilder.create().texOffs(72, 29).addBox(7.0F, -9.5F, -1.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(72, 36).addBox(6.0F, -9.5F, 1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(72, 36).addBox(6.0F, -6.5F, 1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.5F, 0.0F));

		PartDefinition AttachmentR = Head2.addOrReplaceChild("AttachmentR",
				CubeListBuilder.create().texOffs(72, 29).mirror().addBox(-11.0F, -9.5F, -1.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(72, 36).mirror().addBox(-11.0F, -9.5F, 1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(72, 36).mirror().addBox(-11.0F, -6.5F, 1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 7.5F, 0.0F));

		PartDefinition Drill1 = Head2.addOrReplaceChild("Drill1",
				CubeListBuilder.create().texOffs(63, 14).addBox(-2.0F, -2.0F, -5.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(62, 18).addBox(-2.0F, -2.0F, -3.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(62, 18).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(62, 18).addBox(-2.0F, -2.0F, 3.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.2F)), PartPose.offset(0.0F, 0.0F, -5.0F));

		PartDefinition Drill2 = Head2.addOrReplaceChild("Drill2",
				CubeListBuilder.create().texOffs(50, 0).addBox(-1.0F, -1.0F, -5.0F, 2.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(50, 0).addBox(-1.0F, -1.0F, -3.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(50, 0).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(50, 0).addBox(-1.0F, -1.0F, 3.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.2F)), PartPose.offset(9.0F, 0.0F, -6.0F));

		PartDefinition Drill3 = Head2.addOrReplaceChild("Drill3",
				CubeListBuilder.create().texOffs(50, 0).addBox(-1.0F, -1.0F, -5.0F, 2.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(50, 0).addBox(-1.0F, -1.0F, -3.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(50, 0).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(50, 0).addBox(-1.0F, -1.0F, 3.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.2F)), PartPose.offset(-9.0F, 0.0F, -6.0F));

		PartDefinition Tail = partdefinition.addOrReplaceChild("Tail",
				CubeListBuilder.create().texOffs(65, 0).addBox(1.0F, -6.0F, -8.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 55).addBox(2.0F, -5.0F, -3.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 46).addBox(2.5F, -4.5F, 2.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(65, 0).addBox(-6.0F, -6.0F, -8.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 55).addBox(-5.0F, -5.0F, -3.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 46).addBox(-4.5F, -4.5F, 2.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(65, 0).addBox(-6.0F, 1.0F, -8.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 55).addBox(-5.0F, 2.0F, -3.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 46).addBox(-4.5F, 2.5F, 2.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(65, 0).addBox(1.0F, 1.0F, -8.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 55).addBox(2.0F, 2.0F, -3.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(112, 46).addBox(2.5F, 2.5F, 2.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(38, 31).addBox(-7.0F, -7.0F, -6.0F, 14.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityAndromedaSegmentModelAnimation.ConvertedEntityAndromedaSegmentModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Tail").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyPlate.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyWire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyRotor.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
