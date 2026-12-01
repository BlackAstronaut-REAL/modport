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

public class ConvertedThePrinceTeenModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_the_prince_teen_model"), "main");
	private final ModelPart body;
	private final ModelPart leftleg1;
	private final ModelPart tail1;
	private final ModelPart leftleg2;
	private final ModelPart body2;
	private final ModelPart leftleg3;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart lclaw2;
	private final ModelPart lclaw4;
	private final ModelPart lclaw5;
	private final ModelPart lclaw6;
	private final ModelPart lclaw7;
	private final ModelPart tail4;
	private final ModelPart tail5;
	private final ModelPart neck1;
	private final ModelPart neck3;
	private final ModelPart head3;
	private final ModelPart jaw1;
	private final ModelPart jaw5;
	private final ModelPart head7;
	private final ModelPart rightleg1;
	private final ModelPart rightleg2;
	private final ModelPart rightleg3;
	private final ModelPart rclaw2;
	private final ModelPart rclaw4;
	private final ModelPart rclaw5;
	private final ModelPart rclaw7;
	private final ModelPart rclaw6;
	private final ModelPart wing1;
	private final ModelPart wing2;
	private final ModelPart mem1;
	private final ModelPart mem2;
	private final ModelPart lshoulder;
	private final ModelPart rshoulder;
	private final ModelPart rwing1;
	private final ModelPart rmem1;
	private final ModelPart rwing2;
	private final ModelPart rmem2;
	private final ModelPart neck4;
	private final ModelPart neck5;
	private final ModelPart wing3;
	private final ModelPart mem3;
	private final ModelPart rwing3;
	private final ModelPart rmem3;
	private final ModelPart wing4;
	private final ModelPart mem4;
	private final ModelPart rwing4;
	private final ModelPart rmem4;
	private final ModelPart Tailspike1;
	private final ModelPart Tailspike2;
	private final ModelPart Tailspike3;
	private final ModelPart headfin;
	private final ModelPart backfin1;
	private final ModelPart backfin2;
	private final ModelPart neck3L;
	private final ModelPart neck4L;
	private final ModelPart neck3R;
	private final ModelPart neck4R;
	private final ModelPart neck5L;
	private final ModelPart neck5R;
	private final ModelPart jaw5L;
	private final ModelPart jaw5R;
	private final ModelPart head7L;
	private final ModelPart headfinL;
	private final ModelPart headfinR;
	private final ModelPart head7R;
	private final ModelPart jaw1L;
	private final ModelPart jaw1R;
	private final ModelPart head3L;
	private final ModelPart head3R;

	public ConvertedThePrinceTeenModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.leftleg1 = root.getChild("leftleg1");
		this.tail1 = root.getChild("tail1");
		this.leftleg2 = root.getChild("leftleg2");
		this.body2 = root.getChild("body2");
		this.leftleg3 = root.getChild("leftleg3");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.lclaw2 = root.getChild("lclaw2");
		this.lclaw4 = root.getChild("lclaw4");
		this.lclaw5 = root.getChild("lclaw5");
		this.lclaw6 = root.getChild("lclaw6");
		this.lclaw7 = root.getChild("lclaw7");
		this.tail4 = root.getChild("tail4");
		this.tail5 = root.getChild("tail5");
		this.neck1 = root.getChild("neck1");
		this.neck3 = root.getChild("neck3");
		this.head3 = root.getChild("head3");
		this.jaw1 = root.getChild("jaw1");
		this.jaw5 = root.getChild("jaw5");
		this.head7 = root.getChild("head7");
		this.rightleg1 = root.getChild("rightleg1");
		this.rightleg2 = root.getChild("rightleg2");
		this.rightleg3 = root.getChild("rightleg3");
		this.rclaw2 = root.getChild("rclaw2");
		this.rclaw4 = root.getChild("rclaw4");
		this.rclaw5 = root.getChild("rclaw5");
		this.rclaw7 = root.getChild("rclaw7");
		this.rclaw6 = root.getChild("rclaw6");
		this.wing1 = root.getChild("wing1");
		this.wing2 = root.getChild("wing2");
		this.mem1 = root.getChild("mem1");
		this.mem2 = root.getChild("mem2");
		this.lshoulder = root.getChild("lshoulder");
		this.rshoulder = root.getChild("rshoulder");
		this.rwing1 = root.getChild("rwing1");
		this.rmem1 = root.getChild("rmem1");
		this.rwing2 = root.getChild("rwing2");
		this.rmem2 = root.getChild("rmem2");
		this.neck4 = root.getChild("neck4");
		this.neck5 = root.getChild("neck5");
		this.wing3 = root.getChild("wing3");
		this.mem3 = root.getChild("mem3");
		this.rwing3 = root.getChild("rwing3");
		this.rmem3 = root.getChild("rmem3");
		this.wing4 = root.getChild("wing4");
		this.mem4 = root.getChild("mem4");
		this.rwing4 = root.getChild("rwing4");
		this.rmem4 = root.getChild("rmem4");
		this.Tailspike1 = root.getChild("Tailspike1");
		this.Tailspike2 = root.getChild("Tailspike2");
		this.Tailspike3 = root.getChild("Tailspike3");
		this.headfin = root.getChild("headfin");
		this.backfin1 = root.getChild("backfin1");
		this.backfin2 = root.getChild("backfin2");
		this.neck3L = root.getChild("neck3L");
		this.neck4L = root.getChild("neck4L");
		this.neck3R = root.getChild("neck3R");
		this.neck4R = root.getChild("neck4R");
		this.neck5L = root.getChild("neck5L");
		this.neck5R = root.getChild("neck5R");
		this.jaw5L = root.getChild("jaw5L");
		this.jaw5R = root.getChild("jaw5R");
		this.head7L = root.getChild("head7L");
		this.headfinL = root.getChild("headfinL");
		this.headfinR = root.getChild("headfinR");
		this.head7R = root.getChild("head7R");
		this.jaw1L = root.getChild("jaw1L");
		this.jaw1R = root.getChild("jaw1R");
		this.head3L = root.getChild("head3L");
		this.head3R = root.getChild("head3R");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(400, 26).addBox(-12.5F, -12.0F, -9.0F, 25.0F, 12.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 9.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition leftleg1 = partdefinition.addOrReplaceChild("leftleg1",
				CubeListBuilder.create().texOffs(300, 10).addBox(-1.0F, -1.0F, -3.0F, 5.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -8.0F, 13.0F, -0.5759587F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(400, 82).addBox(-9.0F, -6.0F, 0.0F, 18.0F, 10.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, 22.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition leftleg2 = partdefinition.addOrReplaceChild("leftleg2",
				CubeListBuilder.create().texOffs(300, 31).addBox(-1.0F, 6.0F, -7.0F, 4.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -8.0F, 13.0F, 0.9773844F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(400, 50).addBox(0.0F, -3.0F, -3.0F, 26.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -9.0F, 10.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition leftleg3 = partdefinition.addOrReplaceChild("leftleg3",
				CubeListBuilder.create().texOffs(300, 51).addBox(-1.0F, -1.0F, -2.0F, 3.0F, 19.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, 7.0F, 22.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(400, 106).addBox(-5.0F, -4.0F, 0.0F, 10.0F, 7.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, 33.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(400, 126).addBox(-3.0F, -2.0F, 0.0F, 6.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, 42.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition lclaw2 = partdefinition.addOrReplaceChild("lclaw2",
				CubeListBuilder.create().texOffs(300, 76).addBox(-3.0F, 0.0F, -3.0F, 7.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(14.0F, 21.0F, 13.0F));

		PartDefinition lclaw4 = partdefinition.addOrReplaceChild("lclaw4",
				CubeListBuilder.create().texOffs(310, 123).addBox(0.0F, 1.0F, -7.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(14.0F, 21.0F, 13.0F));

		PartDefinition lclaw5 = partdefinition.addOrReplaceChild("lclaw5",
				CubeListBuilder.create().texOffs(297, 123).addBox(-2.5F, 1.0F, -7.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(14.0F, 21.0F, 13.0F));

		PartDefinition lclaw6 = partdefinition.addOrReplaceChild("lclaw6",
				CubeListBuilder.create().texOffs(322, 123).addBox(2.5F, 1.0F, -7.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(14.0F, 21.0F, 13.0F));

		PartDefinition lclaw7 = partdefinition.addOrReplaceChild("lclaw7",
				CubeListBuilder.create().texOffs(334, 123).addBox(0.0F, 1.0F, 5.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(14.0F, 21.0F, 13.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(400, 143).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 51.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(400, 159).addBox(-1.5F, -2.0F, 0.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 59.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(400, 7).addBox(-12.0F, -4.0F, 0.0F, 24.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -5.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(365, 5).addBox(-3.0F, -3.0F, -9.0F, 6.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -8.0F, -5.0F, 0.0174533F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(143, 149).addBox(-2.0F, -3.0F, -15.0F, 4.0F, 4.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -34.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition jaw1 = partdefinition.addOrReplaceChild("jaw1",
				CubeListBuilder.create().texOffs(143, 173).addBox(-1.5F, 1.0F, -14.0F, 3.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition jaw5 = partdefinition.addOrReplaceChild("jaw5",
				CubeListBuilder.create().texOffs(144, 206).addBox(-2.5F, 1.0F, -3.0F, 5.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition head7 = partdefinition.addOrReplaceChild("head7",
				CubeListBuilder.create().texOffs(144, 192).addBox(-3.0F, -4.0F, -3.0F, 6.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -34.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition rightleg1 = partdefinition.addOrReplaceChild("rightleg1",
				CubeListBuilder.create().texOffs(250, 10).addBox(-1.0F, -1.0F, -3.0F, 5.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -8.0F, 13.0F, -0.5934119F, 0.0F, 0.0F));

		PartDefinition rightleg2 = partdefinition.addOrReplaceChild("rightleg2",
				CubeListBuilder.create().texOffs(250, 32).addBox(0.0F, 6.0F, -7.0F, 4.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -8.0F, 13.0F, 0.9773844F, 0.0F, 0.0F));

		PartDefinition rightleg3 = partdefinition.addOrReplaceChild("rightleg3",
				CubeListBuilder.create().texOffs(250, 52).addBox(1.0F, 1.0F, -2.0F, 3.0F, 19.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 5.0F, 23.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition rclaw2 = partdefinition.addOrReplaceChild("rclaw2",
				CubeListBuilder.create().texOffs(250, 76).addBox(-1.0F, 0.0F, -3.0F, 7.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 21.0F, 13.0F));

		PartDefinition rclaw4 = partdefinition.addOrReplaceChild("rclaw4",
				CubeListBuilder.create().texOffs(247, 123).addBox(2.0F, 1.0F, -7.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 21.0F, 13.0F));

		PartDefinition rclaw5 = partdefinition.addOrReplaceChild("rclaw5",
				CubeListBuilder.create().texOffs(258, 123).addBox(-0.5F, 1.0F, -7.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 21.0F, 13.0F));

		PartDefinition rclaw7 = partdefinition.addOrReplaceChild("rclaw7",
				CubeListBuilder.create().texOffs(283, 123).addBox(2.0F, 1.0F, 5.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 21.0F, 13.0F));

		PartDefinition rclaw6 = partdefinition.addOrReplaceChild("rclaw6",
				CubeListBuilder.create().texOffs(270, 123).addBox(4.5F, 1.0F, -7.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 21.0F, 13.0F));

		PartDefinition wing1 = partdefinition.addOrReplaceChild("wing1",
				CubeListBuilder.create().texOffs(10, 30).addBox(-1.0F, -1.0F, -1.0F, 23.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -12.0F, 3.0F, 0.0F, 0.0872665F, 0.0F));

		PartDefinition wing2 = partdefinition.addOrReplaceChild("wing2",
				CubeListBuilder.create().texOffs(10, 40).addBox(-1.0F, -1.0F, -1.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(34.0F, -12.0F, 1.0F));

		PartDefinition mem1 = partdefinition.addOrReplaceChild("mem1",
				CubeListBuilder.create().texOffs(10, 60).addBox(-2.0F, 0.0F, 0.0F, 24.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -12.0F, 3.0F, 0.0F, 0.0872665F, 0.0F));

		PartDefinition mem2 = partdefinition.addOrReplaceChild("mem2",
				CubeListBuilder.create().texOffs(10, 85).addBox(0.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(34.0F, -12.0F, 1.0F));

		PartDefinition lshoulder = partdefinition.addOrReplaceChild("lshoulder",
				CubeListBuilder.create().texOffs(370, 78).addBox(0.0F, 0.0F, 0.0F, 5.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -13.0F, 1.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition rshoulder = partdefinition.addOrReplaceChild("rshoulder",
				CubeListBuilder.create().texOffs(370, 66).addBox(0.0F, 0.0F, 0.0F, 5.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -13.0F, 1.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition rwing1 = partdefinition.addOrReplaceChild("rwing1",
				CubeListBuilder.create().texOffs(10, 140).addBox(-22.0F, -1.0F, -1.0F, 23.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -12.0F, 3.0F, 0.0F, -0.0872665F, 0.0F));

		PartDefinition rmem1 = partdefinition.addOrReplaceChild("rmem1",
				CubeListBuilder.create().texOffs(10, 170).addBox(-22.0F, 0.0F, 0.0F, 24.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -12.0F, 3.0F, 0.0F, -0.0872665F, 0.0F));

		PartDefinition rwing2 = partdefinition.addOrReplaceChild("rwing2",
				CubeListBuilder.create().texOffs(10, 150).addBox(-43.0F, -1.0F, -1.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-34.0F, -12.0F, 1.0F));

		PartDefinition rmem2 = partdefinition.addOrReplaceChild("rmem2",
				CubeListBuilder.create().texOffs(10, 195).addBox(-43.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(-34.0F, -12.0F, 1.0F));

		PartDefinition neck4 = partdefinition.addOrReplaceChild("neck4",
				CubeListBuilder.create().texOffs(366, 23).addBox(-2.5F, -2.5F, -9.0F, 5.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -8.0F, -14.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition neck5 = partdefinition.addOrReplaceChild("neck5",
				CubeListBuilder.create().texOffs(369, 41).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -22.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition wing3 = partdefinition.addOrReplaceChild("wing3",
				CubeListBuilder.create().texOffs(10, 46).addBox(0.0F, 0.0F, 0.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -13.0F, 3.0F, 0.0F, 0.0F, -0.3490659F));

		PartDefinition mem3 = partdefinition.addOrReplaceChild("mem3",
				CubeListBuilder.create().texOffs(10, 110).addBox(0.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -12.5F, 5.0F, 0.0F, 0.0F, -0.3490659F));

		PartDefinition rwing3 = partdefinition.addOrReplaceChild("rwing3",
				CubeListBuilder.create().texOffs(10, 156).addBox(-43.0F, 0.0F, 0.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -13.0F, 3.0F, 0.0F, 0.0F, 0.3490659F));

		PartDefinition rmem3 = partdefinition.addOrReplaceChild("rmem3",
				CubeListBuilder.create().texOffs(10, 221).addBox(-42.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -12.5F, 5.0F, 0.0F, 0.0F, 0.3490659F));

		PartDefinition wing4 = partdefinition.addOrReplaceChild("wing4",
				CubeListBuilder.create().texOffs(10, 46).addBox(0.0F, 0.0F, 0.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -12.0F, 3.0F, 0.0F, 0.0F, 0.3490659F));

		PartDefinition mem4 = partdefinition.addOrReplaceChild("mem4",
				CubeListBuilder.create().texOffs(10, 110).addBox(0.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -11.5F, 5.0F, 0.0F, 0.0F, 0.3490659F));

		PartDefinition rwing4 = partdefinition.addOrReplaceChild("rwing4",
				CubeListBuilder.create().texOffs(10, 156).addBox(-43.0F, 0.0F, 0.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -12.0F, 3.0F, 0.0F, 0.0F, -0.3490659F));

		PartDefinition rmem4 = partdefinition.addOrReplaceChild("rmem4",
				CubeListBuilder.create().texOffs(10, 221).addBox(-42.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -11.5F, 5.0F, 0.0F, 0.0F, -0.3490659F));

		PartDefinition Tailspike1 = partdefinition.addOrReplaceChild("Tailspike1",
				CubeListBuilder.create().texOffs(150, 0).addBox(-7.0F, 0.0F, 0.0F, 14.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 69.0F));

		PartDefinition Tailspike2 = partdefinition.addOrReplaceChild("Tailspike2",
				CubeListBuilder.create().texOffs(150, 11).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 75.0F));

		PartDefinition Tailspike3 = partdefinition.addOrReplaceChild("Tailspike3",
				CubeListBuilder.create().texOffs(150, 23).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 80.0F));

		PartDefinition headfin = partdefinition.addOrReplaceChild("headfin",
				CubeListBuilder.create().texOffs(150, 216).addBox(-0.5F, -3.0F, 3.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -34.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition backfin1 = partdefinition.addOrReplaceChild("backfin1",
				CubeListBuilder.create().texOffs(69, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -11.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition backfin2 = partdefinition.addOrReplaceChild("backfin2",
				CubeListBuilder.create().texOffs(85, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -11.0F, 10.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition neck3L = partdefinition.addOrReplaceChild("neck3L",
				CubeListBuilder.create().texOffs(365, 100).addBox(-3.0F, -3.0F, -9.0F, 6.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -5.0F, 0.0174533F, 0.0F, 0.0F));

		PartDefinition neck4L = partdefinition.addOrReplaceChild("neck4L",
				CubeListBuilder.create().texOffs(366, 119).addBox(-2.5F, -2.5F, -9.0F, 5.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -14.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition neck3R = partdefinition.addOrReplaceChild("neck3R",
				CubeListBuilder.create().texOffs(365, 175).addBox(-3.0F, -3.0F, -9.0F, 6.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -8.0F, -5.0F, 0.0174533F, 0.0F, 0.0F));

		PartDefinition neck4R = partdefinition.addOrReplaceChild("neck4R",
				CubeListBuilder.create().texOffs(366, 194).addBox(-2.5F, -2.5F, -9.0F, 5.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -8.0F, -14.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition neck5L = partdefinition.addOrReplaceChild("neck5L",
				CubeListBuilder.create().texOffs(369, 137).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -7.0F, -23.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition neck5R = partdefinition.addOrReplaceChild("neck5R",
				CubeListBuilder.create().texOffs(369, 212).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -7.0F, -23.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition jaw5L = partdefinition.addOrReplaceChild("jaw5L",
				CubeListBuilder.create().texOffs(200, 206).addBox(-2.5F, 1.0F, -3.0F, 5.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -6.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition jaw5R = partdefinition.addOrReplaceChild("jaw5R",
				CubeListBuilder.create().texOffs(250, 206).addBox(-2.5F, 1.0F, -3.0F, 5.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition head7L = partdefinition.addOrReplaceChild("head7L",
				CubeListBuilder.create().texOffs(200, 192).addBox(-3.0F, -4.0F, -3.0F, 6.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -6.0F, -34.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition headfinL = partdefinition.addOrReplaceChild("headfinL",
				CubeListBuilder.create().texOffs(200, 216).addBox(-0.5F, -3.0F, 3.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -6.0F, -34.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition headfinR = partdefinition.addOrReplaceChild("headfinR",
				CubeListBuilder.create().texOffs(250, 216).addBox(-0.5F, -3.0F, 3.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -34.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition head7R = partdefinition.addOrReplaceChild("head7R",
				CubeListBuilder.create().texOffs(250, 192).addBox(-3.0F, -4.0F, -3.0F, 6.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -34.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition jaw1L = partdefinition.addOrReplaceChild("jaw1L",
				CubeListBuilder.create().texOffs(200, 173).addBox(-1.5F, 1.0F, -14.0F, 3.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -6.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition jaw1R = partdefinition.addOrReplaceChild("jaw1R",
				CubeListBuilder.create().texOffs(250, 173).addBox(-1.5F, 1.0F, -14.0F, 3.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition head3L = partdefinition.addOrReplaceChild("head3L",
				CubeListBuilder.create().texOffs(200, 149).addBox(-2.0F, -3.0F, -15.0F, 4.0F, 4.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -6.0F, -34.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition head3R = partdefinition.addOrReplaceChild("head3R",
				CubeListBuilder.create().texOffs(250, 149).addBox(-2.0F, -3.0F, -15.0F, 4.0F, 4.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -34.0F, -0.2443461F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedThePrinceTeenModelAnimation.ConvertedThePrinceTeenModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail5").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("head3").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailspike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailspike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailspike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.backfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.backfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck4L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck4R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck5L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck5R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw5L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw5R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfinL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfinR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
