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

public class ConvertedRobot4Model<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_robot4_model"), "main");
	private final ModelPart leftfootfront;
	private final ModelPart leftfootbase;
	private final ModelPart leftfootback;
	private final ModelPart leftfoottip;
	private final ModelPart leftshin;
	private final ModelPart leftcalf;
	private final ModelPart leftkneegaurd;
	private final ModelPart leftthigh;
	private final ModelPart rightfootfront;
	private final ModelPart rightfoottip;
	private final ModelPart rightfootbase;
	private final ModelPart rightfootback;
	private final ModelPart rightshin;
	private final ModelPart rightcalf;
	private final ModelPart rightkneegaurd;
	private final ModelPart rightthigh;
	private final ModelPart hips;
	private final ModelPart stomach;
	private final ModelPart chest;
	private final ModelPart neck;
	private final ModelPart head;
	private final ModelPart righttopspinebase;
	private final ModelPart lefttopspinebase;
	private final ModelPart righttopspinetip;
	private final ModelPart lefttopspinetip;
	private final ModelPart middlerightspinebase;
	private final ModelPart middleleftspinebase;
	private final ModelPart middleleftspinetip;
	private final ModelPart middlerightspinetip;
	private final ModelPart torso;
	private final ModelPart rightsholder;
	private final ModelPart leftsholder;
	private final ModelPart rightsholdergaurd;
	private final ModelPart sheildbase;
	private final ModelPart sheildtip;
	private final ModelPart rightupperarm;
	private final ModelPart rightlowerarm;
	private final ModelPart sheildend;
	private final ModelPart leftupperarm;
	private final ModelPart sholdergaurdtip;
	private final ModelPart cannonbase;
	private final ModelPart cannonend;
	private final ModelPart leftcannonpiece;
	private final ModelPart topcannonpiece;
	private final ModelPart rightcannonpiece;
	private final ModelPart bottomcannonpiece;
	private final ModelPart glowycannonbit1;
	private final ModelPart glowycannonbit2;
	private final ModelPart glowycannonbit3;
	private final ModelPart glowycannonbit4;
	private final ModelPart glowycannonbit5;
	private final ModelPart cannonammo;
	private final ModelPart lowerrightspinebase;
	private final ModelPart lowerleftspinebase;
	private final ModelPart lowerrightspinetip;
	private final ModelPart lowerleftspinetip;

	public ConvertedRobot4Model(ModelPart root) {
		this.root = root;
		this.leftfootfront = root.getChild("leftfootfront");
		this.leftfootbase = root.getChild("leftfootbase");
		this.leftfootback = root.getChild("leftfootback");
		this.leftfoottip = root.getChild("leftfoottip");
		this.leftshin = root.getChild("leftshin");
		this.leftcalf = root.getChild("leftcalf");
		this.leftkneegaurd = root.getChild("leftkneegaurd");
		this.leftthigh = root.getChild("leftthigh");
		this.rightfootfront = root.getChild("rightfootfront");
		this.rightfoottip = root.getChild("rightfoottip");
		this.rightfootbase = root.getChild("rightfootbase");
		this.rightfootback = root.getChild("rightfootback");
		this.rightshin = root.getChild("rightshin");
		this.rightcalf = root.getChild("rightcalf");
		this.rightkneegaurd = root.getChild("rightkneegaurd");
		this.rightthigh = root.getChild("rightthigh");
		this.hips = root.getChild("hips");
		this.stomach = root.getChild("stomach");
		this.chest = root.getChild("chest");
		this.neck = root.getChild("neck");
		this.head = root.getChild("head");
		this.righttopspinebase = root.getChild("righttopspinebase");
		this.lefttopspinebase = root.getChild("lefttopspinebase");
		this.righttopspinetip = root.getChild("righttopspinetip");
		this.lefttopspinetip = root.getChild("lefttopspinetip");
		this.middlerightspinebase = root.getChild("middlerightspinebase");
		this.middleleftspinebase = root.getChild("middleleftspinebase");
		this.middleleftspinetip = root.getChild("middleleftspinetip");
		this.middlerightspinetip = root.getChild("middlerightspinetip");
		this.torso = root.getChild("torso");
		this.rightsholder = root.getChild("rightsholder");
		this.leftsholder = root.getChild("leftsholder");
		this.rightsholdergaurd = root.getChild("rightsholdergaurd");
		this.sheildbase = root.getChild("sheildbase");
		this.sheildtip = root.getChild("sheildtip");
		this.rightupperarm = root.getChild("rightupperarm");
		this.rightlowerarm = root.getChild("rightlowerarm");
		this.sheildend = root.getChild("sheildend");
		this.leftupperarm = root.getChild("leftupperarm");
		this.sholdergaurdtip = root.getChild("sholdergaurdtip");
		this.cannonbase = root.getChild("cannonbase");
		this.cannonend = root.getChild("cannonend");
		this.leftcannonpiece = root.getChild("leftcannonpiece");
		this.topcannonpiece = root.getChild("topcannonpiece");
		this.rightcannonpiece = root.getChild("rightcannonpiece");
		this.bottomcannonpiece = root.getChild("bottomcannonpiece");
		this.glowycannonbit1 = root.getChild("glowycannonbit1");
		this.glowycannonbit2 = root.getChild("glowycannonbit2");
		this.glowycannonbit3 = root.getChild("glowycannonbit3");
		this.glowycannonbit4 = root.getChild("glowycannonbit4");
		this.glowycannonbit5 = root.getChild("glowycannonbit5");
		this.cannonammo = root.getChild("cannonammo");
		this.lowerrightspinebase = root.getChild("lowerrightspinebase");
		this.lowerleftspinebase = root.getChild("lowerleftspinebase");
		this.lowerrightspinetip = root.getChild("lowerrightspinetip");
		this.lowerleftspinetip = root.getChild("lowerleftspinetip");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition leftfootfront = partdefinition.addOrReplaceChild("leftfootfront",
				CubeListBuilder.create().texOffs(20, 50).addBox(-6.0F, 22.0F, -9.0F, 8.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -3.0F, 6.0F));

		PartDefinition leftfootbase = partdefinition.addOrReplaceChild("leftfootbase",
				CubeListBuilder.create().texOffs(20, 100).addBox(-4.0F, 22.0F, -4.0F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -3.0F, 6.0F));

		PartDefinition leftfootback = partdefinition.addOrReplaceChild("leftfootback",
				CubeListBuilder.create().texOffs(20, 150).addBox(-4.5F, 22.0F, 1.0F, 5.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -3.0F, 6.0F));

		PartDefinition leftfoottip = partdefinition.addOrReplaceChild("leftfoottip",
				CubeListBuilder.create().texOffs(20, 200).addBox(-4.5F, 23.0F, -12.0F, 5.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -3.0F, 6.0F));

		PartDefinition leftshin = partdefinition.addOrReplaceChild("leftshin",
				CubeListBuilder.create().texOffs(20, 250).addBox(-5.0F, 10.0F, -9.0F, 6.0F, 13.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -3.0F, 6.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition leftcalf = partdefinition.addOrReplaceChild("leftcalf",
				CubeListBuilder.create().texOffs(20, 300).addBox(-6.0F, 10.0F, -9.0F, 8.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -3.0F, 6.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition leftkneegaurd = partdefinition.addOrReplaceChild("leftkneegaurd",
				CubeListBuilder.create().texOffs(20, 350).addBox(-5.5F, 4.0F, -14.0F, 7.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -3.0F, 6.0F, 0.6283185F, 0.0F, 0.0F));

		PartDefinition leftthigh = partdefinition.addOrReplaceChild("leftthigh",
				CubeListBuilder.create().texOffs(20, 400).addBox(-5.0F, 0.0F, -4.0F, 6.0F, 13.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -3.0F, 6.0F, -0.1745329F, 0.1745329F, 0.0F));

		PartDefinition rightfootfront = partdefinition.addOrReplaceChild("rightfootfront",
				CubeListBuilder.create().texOffs(20, 450).addBox(0.0F, 22.0F, -9.0F, 8.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -3.0F, 6.0F));

		PartDefinition rightfoottip = partdefinition.addOrReplaceChild("rightfoottip",
				CubeListBuilder.create().texOffs(100, 50).addBox(1.5F, 23.0F, -12.0F, 5.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -3.0F, 6.0F));

		PartDefinition rightfootbase = partdefinition.addOrReplaceChild("rightfootbase",
				CubeListBuilder.create().texOffs(100, 150).addBox(2.0F, 22.0F, -4.0F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -3.0F, 6.0F));

		PartDefinition rightfootback = partdefinition.addOrReplaceChild("rightfootback",
				CubeListBuilder.create().texOffs(100, 100).addBox(1.5F, 22.0F, 1.0F, 5.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -3.0F, 6.0F));

		PartDefinition rightshin = partdefinition.addOrReplaceChild("rightshin",
				CubeListBuilder.create().texOffs(100, 200).addBox(1.0F, 10.0F, -9.0F, 6.0F, 13.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -3.0F, 6.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition rightcalf = partdefinition.addOrReplaceChild("rightcalf",
				CubeListBuilder.create().texOffs(100, 250).addBox(0.0F, 10.0F, -10.0F, 8.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -3.0F, 6.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition rightkneegaurd = partdefinition.addOrReplaceChild("rightkneegaurd",
				CubeListBuilder.create().texOffs(100, 300).addBox(0.5F, 4.0F, -15.0F, 7.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -3.0F, 6.0F, 0.6283185F, 0.0F, 0.0F));

		PartDefinition rightthigh = partdefinition.addOrReplaceChild("rightthigh",
				CubeListBuilder.create().texOffs(100, 400).addBox(0.0F, 0.0F, -5.0F, 6.0F, 13.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -3.0F, 6.0F, -0.1745329F, -0.1745329F, 0.0F));

		PartDefinition hips = partdefinition.addOrReplaceChild("hips",
				CubeListBuilder.create().texOffs(100, 350).addBox(0.0F, 0.0F, 0.0F, 14.0F, 7.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -3.0F, 2.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition stomach = partdefinition.addOrReplaceChild("stomach",
				CubeListBuilder.create().texOffs(100, 450).addBox(0.0F, 0.0F, 0.0F, 12.0F, 6.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -9.0F, 2.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition chest = partdefinition.addOrReplaceChild("chest",
				CubeListBuilder.create().texOffs(200, 50).addBox(0.0F, 0.0F, 0.0F, 18.0F, 12.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -23.0F, -4.0F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(200, 100).addBox(0.0F, 0.0F, 0.0F, 6.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -22.0F, -7.0F, 0.8726646F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(200, 150).addBox(-3.0F, -3.0F, -5.0F, 6.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -26.0F, -5.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition righttopspinebase = partdefinition.addOrReplaceChild("righttopspinebase",
				CubeListBuilder.create().texOffs(200, 200).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -29.0F, 5.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition lefttopspinebase = partdefinition.addOrReplaceChild("lefttopspinebase",
				CubeListBuilder.create().texOffs(200, 250).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -29.0F, 5.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition righttopspinetip = partdefinition.addOrReplaceChild("righttopspinetip",
				CubeListBuilder.create().texOffs(200, 300).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, -35.0F, 8.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition lefttopspinetip = partdefinition.addOrReplaceChild("lefttopspinetip",
				CubeListBuilder.create().texOffs(200, 350).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, -35.0F, 8.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition middlerightspinebase = partdefinition.addOrReplaceChild("middlerightspinebase",
				CubeListBuilder.create().texOffs(200, 400).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -25.0F, 14.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition middleleftspinebase = partdefinition.addOrReplaceChild("middleleftspinebase",
				CubeListBuilder.create().texOffs(200, 450).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -25.0F, 14.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition middleleftspinetip = partdefinition.addOrReplaceChild("middleleftspinetip",
				CubeListBuilder.create().texOffs(300, 50).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, -28.0F, 18.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition middlerightspinetip = partdefinition.addOrReplaceChild("middlerightspinetip",
				CubeListBuilder.create().texOffs(300, 100).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.5F, -28.0F, 18.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition torso = partdefinition.addOrReplaceChild("torso",
				CubeListBuilder.create().texOffs(300, 150).addBox(0.0F, 0.0F, 0.0F, 14.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -13.0F, 0.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition rightsholder = partdefinition.addOrReplaceChild("rightsholder",
				CubeListBuilder.create().texOffs(300, 200).addBox(0.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, -18.0F, 4.0F));

		PartDefinition leftsholder = partdefinition.addOrReplaceChild("leftsholder",
				CubeListBuilder.create().texOffs(300, 250).addBox(-6.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, -18.0F, 4.0F));

		PartDefinition rightsholdergaurd = partdefinition.addOrReplaceChild("rightsholdergaurd",
				CubeListBuilder.create().texOffs(300, 300).addBox(8.0F, -4.0F, -4.0F, 4.0F, 12.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -18.0F, 4.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition sheildbase = partdefinition.addOrReplaceChild("sheildbase",
				CubeListBuilder.create().texOffs(300, 350).addBox(8.0F, -4.0F, -30.0F, 3.0F, 12.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -18.0F, 4.0F, 1.0471981F, 0.0F, 0.0F));

		PartDefinition sheildtip = partdefinition.addOrReplaceChild("sheildtip",
				CubeListBuilder.create().texOffs(300, 400).addBox(9.0F, -2.0F, -34.0F, 3.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -18.0F, 4.0F, 1.0471981F, 0.0F, 0.0F));

		PartDefinition rightupperarm = partdefinition.addOrReplaceChild("rightupperarm",
				CubeListBuilder.create().texOffs(300, 450).addBox(3.0F, -1.0F, -4.0F, 6.0F, 13.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -18.0F, 4.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition rightlowerarm = partdefinition.addOrReplaceChild("rightlowerarm",
				CubeListBuilder.create().texOffs(350, 50).addBox(3.0F, 0.0F, -25.0F, 6.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -18.0F, 4.0F, 1.0471981F, 0.0F, 0.0F));

		PartDefinition sheildend = partdefinition.addOrReplaceChild("sheildend",
				CubeListBuilder.create().texOffs(350, 100).addBox(8.0F, -1.0F, -11.0F, 3.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -18.0F, 4.0F, 1.0471981F, 0.0F, 0.0F));

		PartDefinition leftupperarm = partdefinition.addOrReplaceChild("leftupperarm",
				CubeListBuilder.create().texOffs(350, 200).addBox(-9.0F, -1.0F, -4.0F, 6.0F, 15.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -18.0F, 4.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition sholdergaurdtip = partdefinition.addOrReplaceChild("sholdergaurdtip",
				CubeListBuilder.create().texOffs(350, 250).addBox(10.0F, -3.0F, -7.0F, 2.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -18.0F, 4.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition cannonbase = partdefinition.addOrReplaceChild("cannonbase",
				CubeListBuilder.create().texOffs(350, 300).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 12.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition cannonend = partdefinition.addOrReplaceChild("cannonend",
				CubeListBuilder.create().texOffs(350, 400).addBox(-3.0F, 11.0F, -3.0F, 6.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition leftcannonpiece = partdefinition.addOrReplaceChild("leftcannonpiece",
				CubeListBuilder.create().texOffs(20, 20).addBox(-5.0F, 11.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition topcannonpiece = partdefinition.addOrReplaceChild("topcannonpiece",
				CubeListBuilder.create().texOffs(40, 20).addBox(-1.5F, 11.0F, -5.0F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition rightcannonpiece = partdefinition.addOrReplaceChild("rightcannonpiece",
				CubeListBuilder.create().texOffs(80, 20).addBox(2.0F, 11.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition bottomcannonpiece = partdefinition.addOrReplaceChild("bottomcannonpiece",
				CubeListBuilder.create().texOffs(100, 20).addBox(-1.5F, 11.0F, 2.0F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition glowycannonbit1 = partdefinition.addOrReplaceChild("glowycannonbit1",
				CubeListBuilder.create().texOffs(150, 20).addBox(-3.5F, 0.0F, -11.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition glowycannonbit2 = partdefinition.addOrReplaceChild("glowycannonbit2",
				CubeListBuilder.create().texOffs(200, 20).addBox(1.5F, 0.0F, -11.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition glowycannonbit3 = partdefinition.addOrReplaceChild("glowycannonbit3",
				CubeListBuilder.create().texOffs(250, 20).addBox(-3.0F, -2.0F, -8.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition glowycannonbit4 = partdefinition.addOrReplaceChild("glowycannonbit4",
				CubeListBuilder.create().texOffs(300, 20).addBox(1.0F, -2.0F, -8.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition glowycannonbit5 = partdefinition.addOrReplaceChild("glowycannonbit5",
				CubeListBuilder.create().texOffs(350, 20).addBox(-1.0F, -5.0F, -5.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-15.0F, -5.0F, 1.0F));

		PartDefinition cannonammo = partdefinition.addOrReplaceChild("cannonammo",
				CubeListBuilder.create().texOffs(400, 400).addBox(-6.0F, 3.0F, 0.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, -5.0F, 1.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition lowerrightspinebase = partdefinition.addOrReplaceChild("lowerrightspinebase",
				CubeListBuilder.create().texOffs(400, 450).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -19.0F, 15.0F, -1.0471981F, 0.0F, 0.0F));

		PartDefinition lowerleftspinebase = partdefinition.addOrReplaceChild("lowerleftspinebase",
				CubeListBuilder.create().texOffs(360, 450).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -19.0F, 15.0F, -1.0471981F, 0.0F, 0.0F));

		PartDefinition lowerrightspinetip = partdefinition.addOrReplaceChild("lowerrightspinetip",
				CubeListBuilder.create().texOffs(250, 100).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, -21.0F, 20.0F, -1.134464F, 0.0F, 0.0F));

		PartDefinition lowerleftspinetip = partdefinition.addOrReplaceChild("lowerleftspinetip",
				CubeListBuilder.create().texOffs(150, 100).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.5F, -21.0F, 20.0F, -1.134464F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedRobot4ModelAnimation.ConvertedRobot4ModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedRobot4ModelAnimation.ConvertedRobot4ModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.leftfootfront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftfootbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftfootback.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftfoottip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftshin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftcalf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftkneegaurd.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftthigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightfootfront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightfoottip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightfootbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightfootback.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightshin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightcalf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightkneegaurd.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightthigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hips.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.stomach.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.righttopspinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lefttopspinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.righttopspinetip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lefttopspinetip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.middlerightspinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.middleleftspinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.middleleftspinetip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.middlerightspinetip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.torso.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightsholder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftsholder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightsholdergaurd.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sheildbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sheildtip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightupperarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightlowerarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sheildend.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftupperarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.sholdergaurdtip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.cannonbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.cannonend.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftcannonpiece.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topcannonpiece.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightcannonpiece.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bottomcannonpiece.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.glowycannonbit1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.glowycannonbit2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.glowycannonbit3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.glowycannonbit4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.glowycannonbit5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.cannonammo.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerrightspinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerleftspinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerrightspinetip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerleftspinetip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
