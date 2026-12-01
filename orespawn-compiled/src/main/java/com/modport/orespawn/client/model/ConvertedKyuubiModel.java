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

public class ConvertedKyuubiModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_kyuubi_model"), "main");
	private final ModelPart rtHorn5;
	private final ModelPart lfHorn5;
	private final ModelPart tail9;
	private final ModelPart tail8;
	private final ModelPart tail7;
	private final ModelPart tail6;
	private final ModelPart tail5;
	private final ModelPart tail2;
	private final ModelPart tail1;
	private final ModelPart tail0;
	private final ModelPart lfLegLower;
	private final ModelPart rtLegLower;
	private final ModelPart head;
	private final ModelPart chest;
	private final ModelPart lfArmUpper;
	private final ModelPart rtArmLower;
	private final ModelPart lfLegUpper;
	private final ModelPart rtLegUpper;
	private final ModelPart body;
	private final ModelPart rtArmUpper;
	private final ModelPart lfArmLower;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart lfHorn2;
	private final ModelPart rtHorn1;
	private final ModelPart rtHorn2;
	private final ModelPart lfHorn1;
	private final ModelPart lfHorn3;
	private final ModelPart rtHorn3;
	private final ModelPart lfHorn4;
	private final ModelPart rtHorn4;
	private final ModelPart headFire;
	private final ModelPart lfArmUpperFire;
	private final ModelPart chestFire;
	private final ModelPart bodyFire;
	private final ModelPart lfArmLowerFire;
	private final ModelPart rtArmUpperFire;
	private final ModelPart rtArmLowerFire;
	private final ModelPart lfLegUppperFire;
	private final ModelPart lfLegLowerFire;
	private final ModelPart rtLegUpperFire;
	private final ModelPart rtLegLowerFire;

	public ConvertedKyuubiModel(ModelPart root) {
		this.root = root;
		this.rtHorn5 = root.getChild("rtHorn5");
		this.lfHorn5 = root.getChild("lfHorn5");
		this.tail9 = root.getChild("tail9");
		this.tail8 = root.getChild("tail8");
		this.tail7 = root.getChild("tail7");
		this.tail6 = root.getChild("tail6");
		this.tail5 = root.getChild("tail5");
		this.tail2 = root.getChild("tail2");
		this.tail1 = root.getChild("tail1");
		this.tail0 = root.getChild("tail0");
		this.lfLegLower = root.getChild("lfLegLower");
		this.rtLegLower = root.getChild("rtLegLower");
		this.head = root.getChild("head");
		this.chest = root.getChild("chest");
		this.lfArmUpper = root.getChild("lfArmUpper");
		this.rtArmLower = root.getChild("rtArmLower");
		this.lfLegUpper = root.getChild("lfLegUpper");
		this.rtLegUpper = root.getChild("rtLegUpper");
		this.body = root.getChild("body");
		this.rtArmUpper = root.getChild("rtArmUpper");
		this.lfArmLower = root.getChild("lfArmLower");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.lfHorn2 = root.getChild("lfHorn2");
		this.rtHorn1 = root.getChild("rtHorn1");
		this.rtHorn2 = root.getChild("rtHorn2");
		this.lfHorn1 = root.getChild("lfHorn1");
		this.lfHorn3 = root.getChild("lfHorn3");
		this.rtHorn3 = root.getChild("rtHorn3");
		this.lfHorn4 = root.getChild("lfHorn4");
		this.rtHorn4 = root.getChild("rtHorn4");
		this.headFire = root.getChild("headFire");
		this.lfArmUpperFire = root.getChild("lfArmUpperFire");
		this.chestFire = root.getChild("chestFire");
		this.bodyFire = root.getChild("bodyFire");
		this.lfArmLowerFire = root.getChild("lfArmLowerFire");
		this.rtArmUpperFire = root.getChild("rtArmUpperFire");
		this.rtArmLowerFire = root.getChild("rtArmLowerFire");
		this.lfLegUppperFire = root.getChild("lfLegUppperFire");
		this.lfLegLowerFire = root.getChild("lfLegLowerFire");
		this.rtLegUpperFire = root.getChild("rtLegUpperFire");
		this.rtLegLowerFire = root.getChild("rtLegLowerFire");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rtHorn5 = partdefinition.addOrReplaceChild("rtHorn5",
				CubeListBuilder.create().texOffs(56, 8).addBox(-0.5F, -0.5F, -2.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -11.5F, -7.0F, -0.4461433F, 0.0F, 0.0F));

		PartDefinition lfHorn5 = partdefinition.addOrReplaceChild("lfHorn5",
				CubeListBuilder.create().texOffs(56, 24).addBox(-0.5F, -0.5F, -2.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -11.5F, -7.0F, -0.4461433F, 0.0F, 0.0F));

		PartDefinition tail9 = partdefinition.addOrReplaceChild("tail9",
				CubeListBuilder.create().texOffs(145, 47).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, -26.0F, 2.0076449F, 0.0F, 0.0F));

		PartDefinition tail8 = partdefinition.addOrReplaceChild("tail8",
				CubeListBuilder.create().texOffs(135, 45).addBox(-1.0F, -1.0F, -2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -25.75F, 1.524323F, 0.0F, 0.0F));

		PartDefinition tail7 = partdefinition.addOrReplaceChild("tail7",
				CubeListBuilder.create().texOffs(122, 44).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -24.0F, 0.8922867F, 0.0F, 0.0F));

		PartDefinition tail6 = partdefinition.addOrReplaceChild("tail6",
				CubeListBuilder.create().texOffs(105, 43).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -21.0F, 0.6320364F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(84, 42).addBox(-2.5F, -2.5F, -5.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, -17.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(20, 43).addBox(-2.0F, -2.0F, -5.0F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -7.0F, -0.7807508F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(9, 36).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -4.333333F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition tail0 = partdefinition.addOrReplaceChild("tail0",
				CubeListBuilder.create().texOffs(0, 46).addBox(-1.0F, -1.0F, -3.0F, 4.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 9.0F, -2.0F));

		PartDefinition lfLegLower = partdefinition.addOrReplaceChild("lfLegLower",
				CubeListBuilder.create().texOffs(205, 55).addBox(-2.0F, 0.0F, -3.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 18.0F, 2.0F, -0.4461433F, 0.0F, 0.0F));

		PartDefinition rtLegLower = partdefinition.addOrReplaceChild("rtLegLower",
				CubeListBuilder.create().texOffs(149, 53).addBox(-2.0F, -1.0F, -3.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 18.0F, 4.0F, -0.1487144F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(168, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 6.0F, 0.2230705F, 3.141593F, 0.0F));

		PartDefinition chest = partdefinition.addOrReplaceChild("chest",
				CubeListBuilder.create().texOffs(170, 17).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 5.0F, -0.8551081F, 0.0F, 0.0F));

		PartDefinition lfArmUpper = partdefinition.addOrReplaceChild("lfArmUpper",
				CubeListBuilder.create().texOffs(205, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 3.0F, 0.0F, 0.0F, 0.3020292F));

		PartDefinition rtArmLower = partdefinition.addOrReplaceChild("rtArmLower",
				CubeListBuilder.create().texOffs(136, 29).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 6.0F, 2.0F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition lfLegUpper = partdefinition.addOrReplaceChild("lfLegUpper",
				CubeListBuilder.create().texOffs(188, 46).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 12.0F, 0.0F, 0.260246F, 0.0F, 0.2602503F));

		PartDefinition rtLegUpper = partdefinition.addOrReplaceChild("rtLegUpper",
				CubeListBuilder.create().texOffs(168, 46).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 12.0F, 0.0F, 0.5948578F, 0.0F, -0.260246F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(170, 31).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 1.0F, -0.2974289F, 0.0F, 0.0F));

		PartDefinition rtArmUpper = partdefinition.addOrReplaceChild("rtArmUpper",
				CubeListBuilder.create().texOffs(142, 16).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 2.0F, 2.0F, 0.0F, 0.0F, -0.302028F));

		PartDefinition lfArmLower = partdefinition.addOrReplaceChild("lfArmLower",
				CubeListBuilder.create().texOffs(208, 31).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 6.0F, 2.0F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(38, 42).addBox(-2.5F, -2.0F, -5.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.5F, -10.0F, -0.96F, 0.0F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(59, 41).addBox(-3.0F, -3.0F, -6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -12.0F, -0.22F, 0.0F, 0.0F));

		PartDefinition lfHorn2 = partdefinition.addOrReplaceChild("lfHorn2",
				CubeListBuilder.create().texOffs(13, 5).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -10.0F, 2.0F, -0.2230705F, 0.0F, 0.0F));

		PartDefinition rtHorn1 = partdefinition.addOrReplaceChild("rtHorn1",
				CubeListBuilder.create().texOffs(0, 22).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -8.6999998F, 4.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition rtHorn2 = partdefinition.addOrReplaceChild("rtHorn2",
				CubeListBuilder.create().texOffs(13, 21).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -10.0F, 2.0F, -0.2230705F, 0.0F, 0.0F));

		PartDefinition lfHorn1 = partdefinition.addOrReplaceChild("lfHorn1",
				CubeListBuilder.create().texOffs(0, 6).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -8.6999998F, 4.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition lfHorn3 = partdefinition.addOrReplaceChild("lfHorn3",
				CubeListBuilder.create().texOffs(31, 6).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -11.0F, -2.0F, -0.0371786F, 0.0F, 0.0F));

		PartDefinition rtHorn3 = partdefinition.addOrReplaceChild("rtHorn3",
				CubeListBuilder.create().texOffs(31, 22).addBox(-1.5F, -1.5F, -3.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -11.0F, -2.0F, -0.0371786F, 0.0F, 0.0F));

		PartDefinition lfHorn4 = partdefinition.addOrReplaceChild("lfHorn4",
				CubeListBuilder.create().texOffs(45, 23).addBox(-1.0F, -1.0F, -2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -11.0F, -5.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition rtHorn4 = partdefinition.addOrReplaceChild("rtHorn4",
				CubeListBuilder.create().texOffs(45, 7).addBox(-1.0F, -1.0F, -2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -11.0F, -5.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition headFire = partdefinition.addOrReplaceChild("headFire",
				CubeListBuilder.create().texOffs(168, 84).addBox(-5.0F, -10.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 6.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition lfArmUpperFire = partdefinition.addOrReplaceChild("lfArmUpperFire",
				CubeListBuilder.create().texOffs(209, 108).addBox(-6.0F, -1.0F, -3.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 1.0F, 3.0F, 0.0F, 0.0F, 0.3020292F));

		PartDefinition chestFire = partdefinition.addOrReplaceChild("chestFire",
				CubeListBuilder.create().texOffs(170, 105).addBox(-5.0F, 0.0F, -3.0F, 10.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, 6.0F, -0.8551081F, 0.0F, 0.0F));

		PartDefinition bodyFire = partdefinition.addOrReplaceChild("bodyFire",
				CubeListBuilder.create().texOffs(170, 125).addBox(-5.0F, 0.0F, -4.0F, 10.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, 1.0F, -0.2974289F, 0.0F, 0.0F));

		PartDefinition lfArmLowerFire = partdefinition.addOrReplaceChild("lfArmLowerFire",
				CubeListBuilder.create().texOffs(208, 126).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.333333F, 5.0F, 1.5F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition rtArmUpperFire = partdefinition.addOrReplaceChild("rtArmUpperFire",
				CubeListBuilder.create().texOffs(142, 105).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -1.0F, 2.0F, 0.0F, 0.0F, -0.302028F));

		PartDefinition rtArmLowerFire = partdefinition.addOrReplaceChild("rtArmLowerFire",
				CubeListBuilder.create().texOffs(136, 122).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 5.0F, 1.0F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition lfLegUppperFire = partdefinition.addOrReplaceChild("lfLegUppperFire",
				CubeListBuilder.create().texOffs(188, 146).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 11.0F, 0.0F, 0.260246F, 0.0F, 0.2602503F));

		PartDefinition lfLegLowerFire = partdefinition.addOrReplaceChild("lfLegLowerFire",
				CubeListBuilder.create().texOffs(205, 163).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 16.0F, 2.0F, -0.4461433F, 0.0F, 0.0F));

		PartDefinition rtLegUpperFire = partdefinition.addOrReplaceChild("rtLegUpperFire",
				CubeListBuilder.create().texOffs(160, 146).addBox(-3.0F, 0.0F, -4.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 11.0F, 0.0F, 0.5948578F, 0.0F, -0.260246F));

		PartDefinition rtLegLowerFire = partdefinition.addOrReplaceChild("rtLegLowerFire",
				CubeListBuilder.create().texOffs(150, 167).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 15.0F, 4.0F, -0.1487144F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedKyuubiModelAnimation.ConvertedKyuubiModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedKyuubiModelAnimation.ConvertedKyuubiModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rtHorn5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfHorn5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfLegLower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtLegLower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfArmUpper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtArmLower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfLegUpper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtLegUpper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtArmUpper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfArmLower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfHorn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtHorn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtHorn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfHorn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfHorn3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtHorn3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfHorn4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtHorn4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfArmUpperFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chestFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfArmLowerFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtArmUpperFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtArmLowerFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfLegUppperFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfLegLowerFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtLegUpperFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtLegLowerFire.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
