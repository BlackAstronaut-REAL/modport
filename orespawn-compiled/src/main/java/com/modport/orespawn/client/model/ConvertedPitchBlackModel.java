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

public class ConvertedPitchBlackModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_pitch_black_model"), "main");
	private final ModelPart lclaw1;
	private final ModelPart body;
	private final ModelPart leftleg1;
	private final ModelPart tail1;
	private final ModelPart leftleg2;
	private final ModelPart body2;
	private final ModelPart leftleg3;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart lclaw2;
	private final ModelPart lclaw3;
	private final ModelPart lclaw4;
	private final ModelPart lclaw5;
	private final ModelPart lclaw6;
	private final ModelPart lclaw7;
	private final ModelPart tail4;
	private final ModelPart tail5;
	private final ModelPart tail6;
	private final ModelPart tail7;
	private final ModelPart tail8;
	private final ModelPart tail9;
	private final ModelPart tailpoint1;
	private final ModelPart tailpoint2;
	private final ModelPart llegspike;
	private final ModelPart tailspike1;
	private final ModelPart tailspike2;
	private final ModelPart tailspike3;
	private final ModelPart tailspike4;
	private final ModelPart tailspike5;
	private final ModelPart tailspike6;
	private final ModelPart neck1;
	private final ModelPart neck2;
	private final ModelPart neck3;
	private final ModelPart head1;
	private final ModelPart leye;
	private final ModelPart reye;
	private final ModelPart head2;
	private final ModelPart head3;
	private final ModelPart head4;
	private final ModelPart head5;
	private final ModelPart head6;
	private final ModelPart jaw1;
	private final ModelPart jaw2;
	private final ModelPart jaw3;
	private final ModelPart jaw4;
	private final ModelPart tooth1;
	private final ModelPart tooth2;
	private final ModelPart tooth3;
	private final ModelPart tooth4;
	private final ModelPart tooth5;
	private final ModelPart jaw5;
	private final ModelPart head7;
	private final ModelPart tooth6;
	private final ModelPart tooth7;
	private final ModelPart tooth8;
	private final ModelPart tooth9;
	private final ModelPart tooth10;
	private final ModelPart tooth11;
	private final ModelPart tooth12;
	private final ModelPart tooth13;
	private final ModelPart rightleg1;
	private final ModelPart rightleg2;
	private final ModelPart tooth14;
	private final ModelPart tooth15;
	private final ModelPart tooth16;
	private final ModelPart tooth17;
	private final ModelPart tooth18;
	private final ModelPart tooth19;
	private final ModelPart tooth20;
	private final ModelPart tooth21;
	private final ModelPart tooth22;
	private final ModelPart tooth23;
	private final ModelPart rightleg3;
	private final ModelPart llegspike2;
	private final ModelPart rclaw2;
	private final ModelPart rclaw4;
	private final ModelPart rclaw1;
	private final ModelPart rclaw5;
	private final ModelPart rclaw7;
	private final ModelPart rclaw3;
	private final ModelPart rclaw6;
	private final ModelPart wing1;
	private final ModelPart wing2;
	private final ModelPart wing3;
	private final ModelPart mem1;
	private final ModelPart mem2;
	private final ModelPart mem3;
	private final ModelPart wingclaw1;
	private final ModelPart wingclaw2;
	private final ModelPart wingclaw3;
	private final ModelPart lshoulder;
	private final ModelPart rshoulder;
	private final ModelPart rwing1;
	private final ModelPart rmem1;
	private final ModelPart rwing2;
	private final ModelPart rmem2;
	private final ModelPart rwing3;
	private final ModelPart rmem3;
	private final ModelPart rwingclaw1;
	private final ModelPart rwingclaw2;
	private final ModelPart rwingclaw3;

	public ConvertedPitchBlackModel(ModelPart root) {
		this.root = root;
		this.lclaw1 = root.getChild("lclaw1");
		this.body = root.getChild("body");
		this.leftleg1 = root.getChild("leftleg1");
		this.tail1 = root.getChild("tail1");
		this.leftleg2 = root.getChild("leftleg2");
		this.body2 = root.getChild("body2");
		this.leftleg3 = root.getChild("leftleg3");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.lclaw2 = root.getChild("lclaw2");
		this.lclaw3 = root.getChild("lclaw3");
		this.lclaw4 = root.getChild("lclaw4");
		this.lclaw5 = root.getChild("lclaw5");
		this.lclaw6 = root.getChild("lclaw6");
		this.lclaw7 = root.getChild("lclaw7");
		this.tail4 = root.getChild("tail4");
		this.tail5 = root.getChild("tail5");
		this.tail6 = root.getChild("tail6");
		this.tail7 = root.getChild("tail7");
		this.tail8 = root.getChild("tail8");
		this.tail9 = root.getChild("tail9");
		this.tailpoint1 = root.getChild("tailpoint1");
		this.tailpoint2 = root.getChild("tailpoint2");
		this.llegspike = root.getChild("llegspike");
		this.tailspike1 = root.getChild("tailspike1");
		this.tailspike2 = root.getChild("tailspike2");
		this.tailspike3 = root.getChild("tailspike3");
		this.tailspike4 = root.getChild("tailspike4");
		this.tailspike5 = root.getChild("tailspike5");
		this.tailspike6 = root.getChild("tailspike6");
		this.neck1 = root.getChild("neck1");
		this.neck2 = root.getChild("neck2");
		this.neck3 = root.getChild("neck3");
		this.head1 = root.getChild("head1");
		this.leye = root.getChild("leye");
		this.reye = root.getChild("reye");
		this.head2 = root.getChild("head2");
		this.head3 = root.getChild("head3");
		this.head4 = root.getChild("head4");
		this.head5 = root.getChild("head5");
		this.head6 = root.getChild("head6");
		this.jaw1 = root.getChild("jaw1");
		this.jaw2 = root.getChild("jaw2");
		this.jaw3 = root.getChild("jaw3");
		this.jaw4 = root.getChild("jaw4");
		this.tooth1 = root.getChild("tooth1");
		this.tooth2 = root.getChild("tooth2");
		this.tooth3 = root.getChild("tooth3");
		this.tooth4 = root.getChild("tooth4");
		this.tooth5 = root.getChild("tooth5");
		this.jaw5 = root.getChild("jaw5");
		this.head7 = root.getChild("head7");
		this.tooth6 = root.getChild("tooth6");
		this.tooth7 = root.getChild("tooth7");
		this.tooth8 = root.getChild("tooth8");
		this.tooth9 = root.getChild("tooth9");
		this.tooth10 = root.getChild("tooth10");
		this.tooth11 = root.getChild("tooth11");
		this.tooth12 = root.getChild("tooth12");
		this.tooth13 = root.getChild("tooth13");
		this.rightleg1 = root.getChild("rightleg1");
		this.rightleg2 = root.getChild("rightleg2");
		this.tooth14 = root.getChild("tooth14");
		this.tooth15 = root.getChild("tooth15");
		this.tooth16 = root.getChild("tooth16");
		this.tooth17 = root.getChild("tooth17");
		this.tooth18 = root.getChild("tooth18");
		this.tooth19 = root.getChild("tooth19");
		this.tooth20 = root.getChild("tooth20");
		this.tooth21 = root.getChild("tooth21");
		this.tooth22 = root.getChild("tooth22");
		this.tooth23 = root.getChild("tooth23");
		this.rightleg3 = root.getChild("rightleg3");
		this.llegspike2 = root.getChild("llegspike2");
		this.rclaw2 = root.getChild("rclaw2");
		this.rclaw4 = root.getChild("rclaw4");
		this.rclaw1 = root.getChild("rclaw1");
		this.rclaw5 = root.getChild("rclaw5");
		this.rclaw7 = root.getChild("rclaw7");
		this.rclaw3 = root.getChild("rclaw3");
		this.rclaw6 = root.getChild("rclaw6");
		this.wing1 = root.getChild("wing1");
		this.wing2 = root.getChild("wing2");
		this.wing3 = root.getChild("wing3");
		this.mem1 = root.getChild("mem1");
		this.mem2 = root.getChild("mem2");
		this.mem3 = root.getChild("mem3");
		this.wingclaw1 = root.getChild("wingclaw1");
		this.wingclaw2 = root.getChild("wingclaw2");
		this.wingclaw3 = root.getChild("wingclaw3");
		this.lshoulder = root.getChild("lshoulder");
		this.rshoulder = root.getChild("rshoulder");
		this.rwing1 = root.getChild("rwing1");
		this.rmem1 = root.getChild("rmem1");
		this.rwing2 = root.getChild("rwing2");
		this.rmem2 = root.getChild("rmem2");
		this.rwing3 = root.getChild("rwing3");
		this.rmem3 = root.getChild("rmem3");
		this.rwingclaw1 = root.getChild("rwingclaw1");
		this.rwingclaw2 = root.getChild("rwingclaw2");
		this.rwingclaw3 = root.getChild("rwingclaw3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lclaw1 = partdefinition.addOrReplaceChild("lclaw1",
				CubeListBuilder.create().texOffs(300, 111).addBox(-3.0F, 0.0F, -3.0F, 2.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 21.0F, 11.0F, 0.0F, 0.6632251F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(400, 26).addBox(-6.0F, -12.0F, -9.0F, 12.0F, 12.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 9.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition leftleg1 = partdefinition.addOrReplaceChild("leftleg1",
				CubeListBuilder.create().texOffs(300, 10).addBox(-1.0F, -5.0F, -20.0F, 5.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 5.0F, 23.0F, -0.5759587F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(400, 82).addBox(-5.0F, -6.0F, 0.0F, 8.0F, 10.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -3.0F, 22.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition leftleg2 = partdefinition.addOrReplaceChild("leftleg2",
				CubeListBuilder.create().texOffs(300, 31).addBox(-1.0F, -10.0F, -4.0F, 4.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 5.0F, 23.0F, 0.9773844F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(400, 50).addBox(0.0F, -3.0F, -3.0F, 12.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -9.0F, 10.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition leftleg3 = partdefinition.addOrReplaceChild("leftleg3",
				CubeListBuilder.create().texOffs(300, 51).addBox(-1.0F, -19.0F, 1.0F, 3.0F, 18.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 21.0F, 11.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(400, 106).addBox(-3.0F, -4.0F, 0.0F, 6.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, 33.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(400, 126).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, 42.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition lclaw2 = partdefinition.addOrReplaceChild("lclaw2",
				CubeListBuilder.create().texOffs(300, 76).addBox(-1.0F, -1.0F, -6.0F, 3.0F, 4.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 21.0F, 11.0F));

		PartDefinition lclaw3 = partdefinition.addOrReplaceChild("lclaw3",
				CubeListBuilder.create().texOffs(300, 95).addBox(2.0F, 0.0F, -6.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 21.0F, 11.0F, 0.0F, -0.6632251F, 0.0F));

		PartDefinition lclaw4 = partdefinition.addOrReplaceChild("lclaw4",
				CubeListBuilder.create().texOffs(310, 123).addBox(0.0F, 1.0F, -9.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 21.0F, 11.0F));

		PartDefinition lclaw5 = partdefinition.addOrReplaceChild("lclaw5",
				CubeListBuilder.create().texOffs(300, 123).addBox(-2.5F, 1.0F, -5.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 21.0F, 11.0F, 0.0F, 0.6632251F, 0.0F));

		PartDefinition lclaw6 = partdefinition.addOrReplaceChild("lclaw6",
				CubeListBuilder.create().texOffs(322, 123).addBox(2.5F, 1.0F, -9.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 21.0F, 11.0F, 0.0F, -0.6632251F, 0.0F));

		PartDefinition lclaw7 = partdefinition.addOrReplaceChild("lclaw7",
				CubeListBuilder.create().texOffs(333, 123).addBox(0.0F, 1.0F, 7.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 21.0F, 11.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(400, 143).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 51.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(400, 159).addBox(-1.5F, -2.0F, 0.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 59.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail6 = partdefinition.addOrReplaceChild("tail6",
				CubeListBuilder.create().texOffs(400, 180).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 68.0F, -0.1396263F, 0.1745329F, 0.0F));

		PartDefinition tail7 = partdefinition.addOrReplaceChild("tail7",
				CubeListBuilder.create().texOffs(400, 180).addBox(-2.0F, 0.0F, 0.0F, 2.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 68.0F, -0.1396263F, -0.1745329F, 0.0F));

		PartDefinition tail8 = partdefinition.addOrReplaceChild("tail8",
				CubeListBuilder.create().texOffs(400, 180).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 1.0F, 77.0F, -0.1396263F, -0.1745329F, 0.0F));

		PartDefinition tail9 = partdefinition.addOrReplaceChild("tail9",
				CubeListBuilder.create().texOffs(400, 180).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 1.0F, 77.0F, -0.1396263F, 0.1745329F, 0.0F));

		PartDefinition tailpoint1 = partdefinition.addOrReplaceChild("tailpoint1",
				CubeListBuilder.create().texOffs(400, 200).addBox(-1.0F, -1.0F, 0.0F, 1.0F, 1.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 3.0F, 85.0F, -0.1919862F, 0.1745329F, 0.0F));

		PartDefinition tailpoint2 = partdefinition.addOrReplaceChild("tailpoint2",
				CubeListBuilder.create().texOffs(400, 200).addBox(-1.0F, -1.0F, 0.0F, 1.0F, 1.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.0F, 86.0F, -0.1919862F, -0.1745329F, 0.0F));

		PartDefinition llegspike = partdefinition.addOrReplaceChild("llegspike",
				CubeListBuilder.create().texOffs(300, 131).addBox(0.0F, -28.0F, 1.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 21.0F, 11.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition tailspike1 = partdefinition.addOrReplaceChild("tailspike1",
				CubeListBuilder.create().texOffs(400, 230).addBox(1.0F, -1.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 1.0F, 77.0F, -0.1396263F, 0.1745329F, 0.0F));

		PartDefinition tailspike2 = partdefinition.addOrReplaceChild("tailspike2",
				CubeListBuilder.create().texOffs(400, 230).addBox(1.0F, -1.0F, 6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 68.0F, -0.1396263F, 0.1745329F, 0.0F));

		PartDefinition tailspike3 = partdefinition.addOrReplaceChild("tailspike3",
				CubeListBuilder.create().texOffs(400, 230).addBox(1.0F, -1.0F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 68.0F, -0.1396263F, 0.1745329F, 0.0F));

		PartDefinition tailspike4 = partdefinition.addOrReplaceChild("tailspike4",
				CubeListBuilder.create().texOffs(400, 230).addBox(0.0F, -1.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 1.0F, 77.0F, -0.1396263F, -0.1745329F, 0.0F));

		PartDefinition tailspike5 = partdefinition.addOrReplaceChild("tailspike5",
				CubeListBuilder.create().texOffs(400, 230).addBox(-2.0F, -1.0F, 6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 68.0F, -0.1396263F, -0.1745329F, 0.0F));

		PartDefinition tailspike6 = partdefinition.addOrReplaceChild("tailspike6",
				CubeListBuilder.create().texOffs(400, 230).addBox(-2.0F, -1.0F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 68.0F, -0.1396263F, -0.1745329F, 0.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(400, 7).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, -5.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(375, 10).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, -5.0F, -0.0523599F, 0.0F, 0.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(375, 23).addBox(-2.0F, -2.0F, -6.0F, 4.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, -9.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(123, 3).addBox(-18.0F, -1.0F, -12.0F, 36.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition leye = partdefinition.addOrReplaceChild("leye",
				CubeListBuilder.create().texOffs(76, 2).addBox(18.0F, -1.0F, -13.0F, 3.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition reye = partdefinition.addOrReplaceChild("reye",
				CubeListBuilder.create().texOffs(32, 2).addBox(-21.0F, -1.0F, -13.0F, 3.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(140, 18).addBox(-8.0F, -2.0F, -11.0F, 16.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(143, 32).addBox(-2.0F, -4.0F, -14.0F, 4.0F, 4.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(152, 55).addBox(-1.0F, -10.0F, -13.0F, 2.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.3665191F, 0.0F, 0.0F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(154, 77).addBox(-0.5F, -18.0F, -11.0F, 1.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.4363323F, 0.0F, 0.0F));

		PartDefinition head6 = partdefinition.addOrReplaceChild("head6",
				CubeListBuilder.create().texOffs(160, 97).addBox(-0.5F, -24.0F, -10.0F, 1.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.6632251F, 0.0F, 0.0F));

		PartDefinition jaw1 = partdefinition.addOrReplaceChild("jaw1",
				CubeListBuilder.create().texOffs(143, 114).addBox(-2.0F, 1.0F, -14.0F, 4.0F, 4.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition jaw2 = partdefinition.addOrReplaceChild("jaw2",
				CubeListBuilder.create().texOffs(150, 149).addBox(-1.0F, 4.0F, -12.0F, 2.0F, 5.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition jaw3 = partdefinition.addOrReplaceChild("jaw3",
				CubeListBuilder.create().texOffs(154, 168).addBox(-0.5F, 8.0F, -10.0F, 1.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.3316126F, 0.0F, 0.0F));

		PartDefinition jaw4 = partdefinition.addOrReplaceChild("jaw4",
				CubeListBuilder.create().texOffs(158, 182).addBox(-0.5F, 11.0F, -7.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.4014257F, 0.0F, 0.0F));

		PartDefinition tooth1 = partdefinition.addOrReplaceChild("tooth1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -14.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth2 = partdefinition.addOrReplaceChild("tooth2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, 0.0F, -14.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth3 = partdefinition.addOrReplaceChild("tooth3",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -14.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth4 = partdefinition.addOrReplaceChild("tooth4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth5 = partdefinition.addOrReplaceChild("tooth5",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition jaw5 = partdefinition.addOrReplaceChild("jaw5",
				CubeListBuilder.create().texOffs(151, 135).addBox(-3.0F, 1.0F, -4.0F, 6.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition head7 = partdefinition.addOrReplaceChild("head7",
				CubeListBuilder.create().texOffs(185, 34).addBox(-3.0F, -5.0F, -3.0F, 6.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth6 = partdefinition.addOrReplaceChild("tooth6",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth7 = partdefinition.addOrReplaceChild("tooth7",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth8 = partdefinition.addOrReplaceChild("tooth8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth9 = partdefinition.addOrReplaceChild("tooth9",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth10 = partdefinition.addOrReplaceChild("tooth10",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth11 = partdefinition.addOrReplaceChild("tooth11",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth12 = partdefinition.addOrReplaceChild("tooth12",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition tooth13 = partdefinition.addOrReplaceChild("tooth13",
				CubeListBuilder.create().texOffs(-1, 0).addBox(1.0F, 0.0F, -4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition rightleg1 = partdefinition.addOrReplaceChild("rightleg1",
				CubeListBuilder.create().texOffs(250, 10).addBox(-1.0F, -5.0F, -20.0F, 5.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 5.0F, 23.0F, -0.5934119F, 0.0F, 0.0F));

		PartDefinition rightleg2 = partdefinition.addOrReplaceChild("rightleg2",
				CubeListBuilder.create().texOffs(250, 32).addBox(0.0F, -10.0F, -4.0F, 4.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 5.0F, 23.0F, 0.9773844F, 0.0F, 0.0F));

		PartDefinition tooth14 = partdefinition.addOrReplaceChild("tooth14",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.5F, -2.0F, -14.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth15 = partdefinition.addOrReplaceChild("tooth15",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -2.0F, -14.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth16 = partdefinition.addOrReplaceChild("tooth16",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, -1.0F, -12.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth17 = partdefinition.addOrReplaceChild("tooth17",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -1.0F, -12.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth18 = partdefinition.addOrReplaceChild("tooth18",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, -1.0F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth19 = partdefinition.addOrReplaceChild("tooth19",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -1.0F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth20 = partdefinition.addOrReplaceChild("tooth20",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -1.0F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth21 = partdefinition.addOrReplaceChild("tooth21",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, -1.0F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth22 = partdefinition.addOrReplaceChild("tooth22",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition tooth23 = partdefinition.addOrReplaceChild("tooth23",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 0.0F, -6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -14.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition rightleg3 = partdefinition.addOrReplaceChild("rightleg3",
				CubeListBuilder.create().texOffs(250, 52).addBox(-1.0F, -19.0F, 1.0F, 3.0F, 18.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 11.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition llegspike2 = partdefinition.addOrReplaceChild("llegspike2",
				CubeListBuilder.create().texOffs(250, 130).addBox(0.0F, -28.0F, 1.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 11.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition rclaw2 = partdefinition.addOrReplaceChild("rclaw2",
				CubeListBuilder.create().texOffs(250, 76).addBox(-1.0F, -1.0F, -6.0F, 3.0F, 4.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 21.0F, 11.0F));

		PartDefinition rclaw4 = partdefinition.addOrReplaceChild("rclaw4",
				CubeListBuilder.create().texOffs(250, 123).addBox(0.0F, 1.0F, -9.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 21.0F, 11.0F));

		PartDefinition rclaw1 = partdefinition.addOrReplaceChild("rclaw1",
				CubeListBuilder.create().texOffs(250, 111).addBox(2.0F, 0.0F, -4.0F, 2.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 11.0F, 0.0F, -0.6632251F, 0.0F));

		PartDefinition rclaw5 = partdefinition.addOrReplaceChild("rclaw5",
				CubeListBuilder.create().texOffs(261, 123).addBox(2.5F, 1.0F, -6.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 11.0F, 0.0F, -0.6632251F, 0.0F));

		PartDefinition rclaw7 = partdefinition.addOrReplaceChild("rclaw7",
				CubeListBuilder.create().texOffs(283, 123).addBox(0.0F, 1.0F, 7.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 21.0F, 11.0F));

		PartDefinition rclaw3 = partdefinition.addOrReplaceChild("rclaw3",
				CubeListBuilder.create().texOffs(250, 95).addBox(-3.0F, 0.0F, -6.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 11.0F, 0.0F, 0.6632251F, 0.0F));

		PartDefinition rclaw6 = partdefinition.addOrReplaceChild("rclaw6",
				CubeListBuilder.create().texOffs(270, 123).addBox(-2.5F, 1.0F, -9.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 11.0F, 0.0F, 0.6632251F, 0.0F));

		PartDefinition wing1 = partdefinition.addOrReplaceChild("wing1",
				CubeListBuilder.create().texOffs(10, 30).addBox(-1.0F, -1.0F, -1.0F, 23.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -12.0F, 3.0F, 0.0F, 0.0872665F, -0.1396263F));

		PartDefinition wing2 = partdefinition.addOrReplaceChild("wing2",
				CubeListBuilder.create().texOffs(10, 40).addBox(-1.0F, -1.0F, -1.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(27.0F, -15.0F, 1.0F));

		PartDefinition wing3 = partdefinition.addOrReplaceChild("wing3",
				CubeListBuilder.create().texOffs(10, 50).addBox(-1.0F, -1.0F, -1.0F, 23.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(70.0F, -15.0F, 1.0F, 0.0F, -0.0872665F, 0.1745329F));

		PartDefinition mem1 = partdefinition.addOrReplaceChild("mem1",
				CubeListBuilder.create().texOffs(10, 60).addBox(-2.0F, 0.0F, 0.0F, 24.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -12.0F, 3.0F, 0.0F, 0.0872665F, -0.1396263F));

		PartDefinition mem2 = partdefinition.addOrReplaceChild("mem2",
				CubeListBuilder.create().texOffs(10, 85).addBox(0.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(27.0F, -15.0F, 1.0F));

		PartDefinition mem3 = partdefinition.addOrReplaceChild("mem3",
				CubeListBuilder.create().texOffs(10, 110).addBox(0.0F, 0.0F, 0.0F, 23.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(70.0F, -15.0F, 1.0F, 0.0F, -0.0872665F, 0.1745329F));

		PartDefinition wingclaw1 = partdefinition.addOrReplaceChild("wingclaw1",
				CubeListBuilder.create().texOffs(85, 49).addBox(0.0F, 0.0F, -9.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(70.0F, -15.0F, 1.0F));

		PartDefinition wingclaw2 = partdefinition.addOrReplaceChild("wingclaw2",
				CubeListBuilder.create().texOffs(67, 50).addBox(0.0F, 0.0F, -7.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(70.0F, -15.0F, 1.0F, 0.0F, 0.6108652F, 0.0F));

		PartDefinition wingclaw3 = partdefinition.addOrReplaceChild("wingclaw3",
				CubeListBuilder.create().texOffs(106, 50).addBox(1.0F, 0.0F, -7.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(69.0F, -15.0F, 1.0F, 0.0F, -0.6108652F, 0.0F));

		PartDefinition lshoulder = partdefinition.addOrReplaceChild("lshoulder",
				CubeListBuilder.create().texOffs(370, 40).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -13.0F, 1.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition rshoulder = partdefinition.addOrReplaceChild("rshoulder",
				CubeListBuilder.create().texOffs(370, 50).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -13.0F, 1.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition rwing1 = partdefinition.addOrReplaceChild("rwing1",
				CubeListBuilder.create().texOffs(10, 140).addBox(-22.0F, -1.0F, -1.0F, 23.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -12.0F, 3.0F, 0.0F, -0.0872665F, 0.1396263F));

		PartDefinition rmem1 = partdefinition.addOrReplaceChild("rmem1",
				CubeListBuilder.create().texOffs(10, 170).addBox(-22.0F, 0.0F, 0.0F, 24.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -12.0F, 3.0F, 0.0F, -0.0872665F, 0.1396263F));

		PartDefinition rwing2 = partdefinition.addOrReplaceChild("rwing2",
				CubeListBuilder.create().texOffs(10, 150).addBox(-43.0F, -1.0F, -1.0F, 44.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-27.0F, -15.0F, 1.0F));

		PartDefinition rmem2 = partdefinition.addOrReplaceChild("rmem2",
				CubeListBuilder.create().texOffs(10, 195).addBox(-43.0F, 0.0F, 0.0F, 43.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(-27.0F, -15.0F, 1.0F));

		PartDefinition rwing3 = partdefinition.addOrReplaceChild("rwing3",
				CubeListBuilder.create().texOffs(10, 160).addBox(-22.0F, -1.0F, -1.0F, 23.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-70.0F, -15.0F, 1.0F, 0.0F, 0.0872665F, -0.1745329F));

		PartDefinition rmem3 = partdefinition.addOrReplaceChild("rmem3",
				CubeListBuilder.create().texOffs(10, 220).addBox(-23.0F, 0.0F, 0.0F, 23.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-70.0F, -15.0F, 1.0F, 0.0F, 0.0872665F, -0.1745329F));

		PartDefinition rwingclaw1 = partdefinition.addOrReplaceChild("rwingclaw1",
				CubeListBuilder.create().texOffs(81, 157).addBox(0.0F, 0.0F, -9.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-70.0F, -15.0F, 1.0F));

		PartDefinition rwingclaw2 = partdefinition.addOrReplaceChild("rwingclaw2",
				CubeListBuilder.create().texOffs(64, 160).addBox(0.0F, 0.0F, -7.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-70.0F, -15.0F, 1.0F, 0.0F, -0.6108652F, 0.0F));

		PartDefinition rwingclaw3 = partdefinition.addOrReplaceChild("rwingclaw3",
				CubeListBuilder.create().texOffs(103, 159).addBox(0.0F, 0.0F, -6.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-70.0F, -15.0F, 1.0F, 0.0F, 0.6108652F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedPitchBlackModelAnimation.ConvertedPitchBlackModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail5").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail6").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail7").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail8").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail9").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailpoint1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailpoint2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegspike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailspike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailspike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailspike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailspike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailspike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailspike6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.reye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegspike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mem3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmem3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwingclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwingclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwingclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
