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

public class ConvertedDragonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_dragon_model"), "main");
	private final ModelPart horn1;
	private final ModelPart horn2;
	private final ModelPart tail6;
	private final ModelPart wing15;
	private final ModelPart spike1;
	private final ModelPart spike2;
	private final ModelPart spike3;
	private final ModelPart spike4;
	private final ModelPart wing14;
	private final ModelPart spike5;
	private final ModelPart spike6;
	private final ModelPart spike7;
	private final ModelPart spike8;
	private final ModelPart spike9;
	private final ModelPart spike10;
	private final ModelPart head;
	private final ModelPart body;
	private final ModelPart leg1;
	private final ModelPart leg2;
	private final ModelPart leg3;
	private final ModelPart leg4;
	private final ModelPart body2;
	private final ModelPart neck1;
	private final ModelPart body3;
	private final ModelPart neck2;
	private final ModelPart neck3;
	private final ModelPart leg5;
	private final ModelPart leg6;
	private final ModelPart leg7;
	private final ModelPart leg9;
	private final ModelPart foot1;
	private final ModelPart foot2;
	private final ModelPart leg10;
	private final ModelPart leg11;
	private final ModelPart foot3;
	private final ModelPart foot4;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart mouth1;
	private final ModelPart mouth2;
	private final ModelPart tail5;
	private final ModelPart wing1;
	private final ModelPart wing2;
	private final ModelPart wing3;
	private final ModelPart wing4;
	private final ModelPart wing5;
	private final ModelPart wing6;
	private final ModelPart wing7;
	private final ModelPart wing8;
	private final ModelPart wing9;
	private final ModelPart wing10;
	private final ModelPart wing11;
	private final ModelPart wing12;
	private final ModelPart tail4;

	public ConvertedDragonModel(ModelPart root) {
		this.root = root;
		this.horn1 = root.getChild("horn1");
		this.horn2 = root.getChild("horn2");
		this.tail6 = root.getChild("tail6");
		this.wing15 = root.getChild("wing15");
		this.spike1 = root.getChild("spike1");
		this.spike2 = root.getChild("spike2");
		this.spike3 = root.getChild("spike3");
		this.spike4 = root.getChild("spike4");
		this.wing14 = root.getChild("wing14");
		this.spike5 = root.getChild("spike5");
		this.spike6 = root.getChild("spike6");
		this.spike7 = root.getChild("spike7");
		this.spike8 = root.getChild("spike8");
		this.spike9 = root.getChild("spike9");
		this.spike10 = root.getChild("spike10");
		this.head = root.getChild("head");
		this.body = root.getChild("body");
		this.leg1 = root.getChild("leg1");
		this.leg2 = root.getChild("leg2");
		this.leg3 = root.getChild("leg3");
		this.leg4 = root.getChild("leg4");
		this.body2 = root.getChild("body2");
		this.neck1 = root.getChild("neck1");
		this.body3 = root.getChild("body3");
		this.neck2 = root.getChild("neck2");
		this.neck3 = root.getChild("neck3");
		this.leg5 = root.getChild("leg5");
		this.leg6 = root.getChild("leg6");
		this.leg7 = root.getChild("leg7");
		this.leg9 = root.getChild("leg9");
		this.foot1 = root.getChild("foot1");
		this.foot2 = root.getChild("foot2");
		this.leg10 = root.getChild("leg10");
		this.leg11 = root.getChild("leg11");
		this.foot3 = root.getChild("foot3");
		this.foot4 = root.getChild("foot4");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.mouth1 = root.getChild("mouth1");
		this.mouth2 = root.getChild("mouth2");
		this.tail5 = root.getChild("tail5");
		this.wing1 = root.getChild("wing1");
		this.wing2 = root.getChild("wing2");
		this.wing3 = root.getChild("wing3");
		this.wing4 = root.getChild("wing4");
		this.wing5 = root.getChild("wing5");
		this.wing6 = root.getChild("wing6");
		this.wing7 = root.getChild("wing7");
		this.wing8 = root.getChild("wing8");
		this.wing9 = root.getChild("wing9");
		this.wing10 = root.getChild("wing10");
		this.wing11 = root.getChild("wing11");
		this.wing12 = root.getChild("wing12");
		this.tail4 = root.getChild("tail4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition horn1 = partdefinition.addOrReplaceChild("horn1",
				CubeListBuilder.create().texOffs(0, 39).addBox(2.0F, -4.0F, 1.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -23.0F, 0.4089647F, 0.2602503F, 0.0F));

		PartDefinition horn2 = partdefinition.addOrReplaceChild("horn2",
				CubeListBuilder.create().texOffs(0, 39).addBox(-4.0F, -4.0F, 1.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -23.0F, 0.4089647F, -0.2602503F, 0.0F));

		PartDefinition tail6 = partdefinition.addOrReplaceChild("tail6",
				CubeListBuilder.create().texOffs(0, 49).addBox(-1.0F, 0.0F, -2.0F, 2.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 43.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition wing15 = partdefinition.addOrReplaceChild("wing15",
				CubeListBuilder.create().texOffs(0, 62).addBox(1.0F, -1.0F, 1.0F, 12.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 3.0F, -5.0F, -0.0743572F, -0.4089594F, 0.0F));

		PartDefinition spike1 = partdefinition.addOrReplaceChild("spike1",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -3.0F, -5.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -17.0F));

		PartDefinition spike2 = partdefinition.addOrReplaceChild("spike2",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -3.0F, -5.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -11.0F));

		PartDefinition spike3 = partdefinition.addOrReplaceChild("spike3",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -4.0F, 1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 25.0F));

		PartDefinition spike4 = partdefinition.addOrReplaceChild("spike4",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -2.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, -7.0F));

		PartDefinition wing14 = partdefinition.addOrReplaceChild("wing14",
				CubeListBuilder.create().texOffs(0, 62).addBox(-13.0F, -1.0F, 0.0F, 12.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.0F, -5.0F, -0.0698132F, 0.4089656F, 0.0F));

		PartDefinition spike5 = partdefinition.addOrReplaceChild("spike5",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -2.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, -1.0F));

		PartDefinition spike6 = partdefinition.addOrReplaceChild("spike6",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -2.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 5.0F));

		PartDefinition spike7 = partdefinition.addOrReplaceChild("spike7",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -4.0F, 1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 13.0F));

		PartDefinition spike8 = partdefinition.addOrReplaceChild("spike8",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -2.0F, 1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 19.0F));

		PartDefinition spike9 = partdefinition.addOrReplaceChild("spike9",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -4.0F, 1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 31.0F));

		PartDefinition spike10 = partdefinition.addOrReplaceChild("spike10",
				CubeListBuilder.create().texOffs(0, 73).addBox(-1.0F, -4.0F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 36.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 81).addBox(-4.0F, -4.0F, -8.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -23.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(1, 99).addBox(-6.0F, -10.0F, -7.0F, 12.0F, 18.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 2.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(47, 112).addBox(-4.0F, -1.0F, -2.0F, 4.0F, 9.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 11.0F, 8.0F, -0.6320364F, 0.0F, 0.0F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(47, 112).addBox(1.0F, -1.0F, -2.0F, 4.0F, 9.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 11.0F, 8.0F, -0.6320364F, 0.0F, 0.0F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(18, 47).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 11.0F, -5.0F, 0.5576792F, 0.0F, 0.0F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(18, 47).addBox(0.0F, -2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 11.0F, -5.0F, 0.5576792F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(68, 94).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 22.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -10.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(43, 85).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 25.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(70, 59).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 24.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -11.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(43, 85).addBox(-3.0F, -2.0F, -6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -11.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(43, 85).addBox(-3.0F, -2.0F, -6.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -17.0F));

		PartDefinition leg5 = partdefinition.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(47, 99).addBox(0.0F, 3.0F, 3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 11.0F, -5.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition leg6 = partdefinition.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(47, 99).addBox(-3.0F, 3.0F, 3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 11.0F, -5.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition leg7 = partdefinition.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(38, 73).addBox(1.0F, 2.0F, -8.0F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 11.0F, 8.0F, 0.8922867F, 0.0F, 0.0F));

		PartDefinition leg9 = partdefinition.addOrReplaceChild("leg9",
				CubeListBuilder.create().texOffs(38, 73).addBox(-4.0F, 2.0F, -8.0F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 11.0F, 8.0F, 0.8922867F, 0.0F, 0.0F));

		PartDefinition foot1 = partdefinition.addOrReplaceChild("foot1",
				CubeListBuilder.create().texOffs(43, 63).addBox(-3.0F, 11.0F, -5.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 11.0F, -5.0F));

		PartDefinition foot2 = partdefinition.addOrReplaceChild("foot2",
				CubeListBuilder.create().texOffs(43, 63).addBox(0.0F, 11.0F, -5.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 11.0F, -5.0F));

		PartDefinition leg10 = partdefinition.addOrReplaceChild("leg10",
				CubeListBuilder.create().texOffs(39, 52).addBox(1.0F, 6.0F, 2.0F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 11.0F, 8.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition leg11 = partdefinition.addOrReplaceChild("leg11",
				CubeListBuilder.create().texOffs(39, 52).addBox(-4.0F, 6.0F, 2.0F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 11.0F, 8.0F, -0.5576792F, 0.0F, 0.0F));

		PartDefinition foot3 = partdefinition.addOrReplaceChild("foot3",
				CubeListBuilder.create().texOffs(43, 63).addBox(1.0F, 11.0F, -7.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 11.0F, 8.0F));

		PartDefinition foot4 = partdefinition.addOrReplaceChild("foot4",
				CubeListBuilder.create().texOffs(43, 63).addBox(-4.0F, 11.0F, -7.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 11.0F, 8.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(43, 85).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 13.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(43, 85).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 19.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(56, 45).addBox(-3.0F, -3.0F, 0.0F, 4.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 7.0F, 31.0F));

		PartDefinition mouth1 = partdefinition.addOrReplaceChild("mouth1",
				CubeListBuilder.create().texOffs(90, 22).addBox(-3.0F, -1.0F, -15.0F, 6.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -23.0F));

		PartDefinition mouth2 = partdefinition.addOrReplaceChild("mouth2",
				CubeListBuilder.create().texOffs(90, 6).addBox(-2.0F, 1.0F, -5.0F, 4.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -32.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(87, 36).addBox(0.0F, 0.0F, -5.0F, 0.0F, 11.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 49.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition wing1 = partdefinition.addOrReplaceChild("wing1",
				CubeListBuilder.create().texOffs(26, 40).addBox(0.0F, -1.0F, -1.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 3.0F, -5.0F, 0.0F, -0.4833219F, 0.0F));

		PartDefinition wing2 = partdefinition.addOrReplaceChild("wing2",
				CubeListBuilder.create().texOffs(110, 88).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(19.0F, 3.0F, -23.0F, 0.0F, 1.041001F, 0.0F));

		PartDefinition wing3 = partdefinition.addOrReplaceChild("wing3",
				CubeListBuilder.create().texOffs(109, 60).addBox(-1.0F, -1.0F, -24.0F, 2.0F, 2.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 3.0F, -1.0F, -0.0090881F, -0.3497888F, 0.0F));

		PartDefinition wing4 = partdefinition.addOrReplaceChild("wing4",
				CubeListBuilder.create().texOffs(26, 40).addBox(-11.0F, -1.0F, -1.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.0F, -5.0F, 0.0F, 0.4833166F, 0.0F));

		PartDefinition wing5 = partdefinition.addOrReplaceChild("wing5",
				CubeListBuilder.create().texOffs(109, 60).addBox(-1.0F, -1.0F, -24.0F, 2.0F, 2.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 3.0F, -1.0F, -0.0090932F, 0.3323281F, 0.0F));

		PartDefinition wing6 = partdefinition.addOrReplaceChild("wing6",
				CubeListBuilder.create().texOffs(110, 88).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -23.0F, 0.0F, -1.041002F, 0.0F));

		PartDefinition wing7 = partdefinition.addOrReplaceChild("wing7",
				CubeListBuilder.create().texOffs(124, 21).addBox(-8.0F, 0.0F, 1.0F, 8.0F, 1.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(19.0F, 2.0F, -23.0F, 0.0F, 1.041001F, 0.0F));

		PartDefinition wing8 = partdefinition.addOrReplaceChild("wing8",
				CubeListBuilder.create().texOffs(122, 10).addBox(-11.0F, -1.0F, 0.0F, 28.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 3.0F, -1.0F, 0.002272F, 1.264073F, -0.0174533F));

		PartDefinition wing9 = partdefinition.addOrReplaceChild("wing9",
				CubeListBuilder.create().texOffs(0, 10).addBox(-25.0F, -1.0F, 7.0F, 18.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(19.0F, 3.0F, -23.0F, 0.002272F, 1.264073F, 0.0F));

		PartDefinition wing10 = partdefinition.addOrReplaceChild("wing10",
				CubeListBuilder.create().texOffs(122, 10).addBox(-23.0F, -1.0F, 0.0F, 33.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 3.0F, -1.0F, -0.0022689F, -1.226894F, 0.0F));

		PartDefinition wing11 = partdefinition.addOrReplaceChild("wing11",
				CubeListBuilder.create().texOffs(124, 21).addBox(0.0F, -1.0F, 1.0F, 8.0F, 1.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -23.0F, 0.0F, -1.041002F, 0.0F));

		PartDefinition wing12 = partdefinition.addOrReplaceChild("wing12",
				CubeListBuilder.create().texOffs(0, 10).addBox(7.0F, -1.0F, 7.0F, 18.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -23.0F, 0.002272F, -1.2640719F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(56, 45).addBox(-3.0F, -3.0F, 0.0F, 4.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 7.0F, 37.0F));

		return LayerDefinition.create(meshdefinition, 256, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedDragonModelAnimation.ConvertedDragonModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail6").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg9").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("foot1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("foot2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg10").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg11").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("foot3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("foot4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail5").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.horn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.foot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.foot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.foot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.foot4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
