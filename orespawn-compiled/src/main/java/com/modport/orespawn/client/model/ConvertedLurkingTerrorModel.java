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

public class ConvertedLurkingTerrorModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_lurking_terror_model"), "main");
	private final ModelPart body;
	private final ModelPart leg1;
	private final ModelPart leg1part2;
	private final ModelPart leg1part3;
	private final ModelPart leg2;
	private final ModelPart leg2part2;
	private final ModelPart leg2part3;
	private final ModelPart leg3;
	private final ModelPart leg3part2;
	private final ModelPart leg3part3;
	private final ModelPart leg4;
	private final ModelPart leg4part2;
	private final ModelPart leg4part3;
	private final ModelPart leg5;
	private final ModelPart leg5part2;
	private final ModelPart leg6;
	private final ModelPart leg6part2;
	private final ModelPart thorax;
	private final ModelPart abdomen;
	private final ModelPart head;
	private final ModelPart jaw1;
	private final ModelPart jaw1part2;
	private final ModelPart jaw1tooth1;
	private final ModelPart jaw1tooth2;
	private final ModelPart jaw1tooth3;
	private final ModelPart jaw1tooth4;
	private final ModelPart jaw1tooth5;
	private final ModelPart jaw1tooth6;
	private final ModelPart jaw2;
	private final ModelPart jaw2part2;
	private final ModelPart jaw2tooth1;
	private final ModelPart jaw2tooth2;
	private final ModelPart jaw2tooth3;
	private final ModelPart jaw2tooth4;
	private final ModelPart jaw2tooth5;
	private final ModelPart jaw2tooth6;
	private final ModelPart jaw3;
	private final ModelPart jaw3part2;
	private final ModelPart jaw3tooth1;
	private final ModelPart jaw3tooth2;
	private final ModelPart jaw3tooth3;
	private final ModelPart jaw3tooth4;
	private final ModelPart jaw3tooth5;
	private final ModelPart jaw3tooth6;
	private final ModelPart jaw4;
	private final ModelPart jaw4part2;
	private final ModelPart jaw4tooth1;
	private final ModelPart jaw4tooth2;
	private final ModelPart jaw4tooth3;
	private final ModelPart jaw4tooth4;
	private final ModelPart jaw4tooth5;
	private final ModelPart jaw4tooth6;
	private final ModelPart tonguepart1;
	private final ModelPart tonguepart2;
	private final ModelPart tonguepart3;
	private final ModelPart wing_1;
	private final ModelPart wing_2;
	private final ModelPart wing_3;
	private final ModelPart wing_4;

	public ConvertedLurkingTerrorModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.leg1 = root.getChild("leg1");
		this.leg1part2 = root.getChild("leg1part2");
		this.leg1part3 = root.getChild("leg1part3");
		this.leg2 = root.getChild("leg2");
		this.leg2part2 = root.getChild("leg2part2");
		this.leg2part3 = root.getChild("leg2part3");
		this.leg3 = root.getChild("leg3");
		this.leg3part2 = root.getChild("leg3part2");
		this.leg3part3 = root.getChild("leg3part3");
		this.leg4 = root.getChild("leg4");
		this.leg4part2 = root.getChild("leg4part2");
		this.leg4part3 = root.getChild("leg4part3");
		this.leg5 = root.getChild("leg5");
		this.leg5part2 = root.getChild("leg5part2");
		this.leg6 = root.getChild("leg6");
		this.leg6part2 = root.getChild("leg6part2");
		this.thorax = root.getChild("thorax");
		this.abdomen = root.getChild("abdomen");
		this.head = root.getChild("head");
		this.jaw1 = root.getChild("jaw1");
		this.jaw1part2 = root.getChild("jaw1part2");
		this.jaw1tooth1 = root.getChild("jaw1tooth1");
		this.jaw1tooth2 = root.getChild("jaw1tooth2");
		this.jaw1tooth3 = root.getChild("jaw1tooth3");
		this.jaw1tooth4 = root.getChild("jaw1tooth4");
		this.jaw1tooth5 = root.getChild("jaw1tooth5");
		this.jaw1tooth6 = root.getChild("jaw1tooth6");
		this.jaw2 = root.getChild("jaw2");
		this.jaw2part2 = root.getChild("jaw2part2");
		this.jaw2tooth1 = root.getChild("jaw2tooth1");
		this.jaw2tooth2 = root.getChild("jaw2tooth2");
		this.jaw2tooth3 = root.getChild("jaw2tooth3");
		this.jaw2tooth4 = root.getChild("jaw2tooth4");
		this.jaw2tooth5 = root.getChild("jaw2tooth5");
		this.jaw2tooth6 = root.getChild("jaw2tooth6");
		this.jaw3 = root.getChild("jaw3");
		this.jaw3part2 = root.getChild("jaw3part2");
		this.jaw3tooth1 = root.getChild("jaw3tooth1");
		this.jaw3tooth2 = root.getChild("jaw3tooth2");
		this.jaw3tooth3 = root.getChild("jaw3tooth3");
		this.jaw3tooth4 = root.getChild("jaw3tooth4");
		this.jaw3tooth5 = root.getChild("jaw3tooth5");
		this.jaw3tooth6 = root.getChild("jaw3tooth6");
		this.jaw4 = root.getChild("jaw4");
		this.jaw4part2 = root.getChild("jaw4part2");
		this.jaw4tooth1 = root.getChild("jaw4tooth1");
		this.jaw4tooth2 = root.getChild("jaw4tooth2");
		this.jaw4tooth3 = root.getChild("jaw4tooth3");
		this.jaw4tooth4 = root.getChild("jaw4tooth4");
		this.jaw4tooth5 = root.getChild("jaw4tooth5");
		this.jaw4tooth6 = root.getChild("jaw4tooth6");
		this.tonguepart1 = root.getChild("tonguepart1");
		this.tonguepart2 = root.getChild("tonguepart2");
		this.tonguepart3 = root.getChild("tonguepart3");
		this.wing_1 = root.getChild("wing_1");
		this.wing_2 = root.getChild("wing_2");
		this.wing_3 = root.getChild("wing_3");
		this.wing_4 = root.getChild("wing_4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(39, 27).addBox(-4.0F, -4.0F, -8.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(18, 0).addBox(-15.0F, -1.5F, -1.5F, 16.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, -1.0F, 0.0F, -0.5759587F, -0.1919862F));

		PartDefinition leg1part2 = partdefinition.addOrReplaceChild("leg1part2",
				CubeListBuilder.create().texOffs(58, 0).addBox(-15.0F, -1.5F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, -1.0F, 0.0F, -0.5759587F, -0.1919862F));

		PartDefinition leg1part3 = partdefinition.addOrReplaceChild("leg1part3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-15.0F, -1.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, -1.0F, 0.0F, -0.5759587F, -0.6753082F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.5F, -1.5F, 16.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, -1.0F, 0.0F, 0.5759587F, 0.1919862F));

		PartDefinition leg2part2 = partdefinition.addOrReplaceChild("leg2part2",
				CubeListBuilder.create().texOffs(58, 0).addBox(12.0F, -1.5F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, -1.0F, 0.0F, 0.5759587F, 0.1919862F));

		PartDefinition leg2part3 = partdefinition.addOrReplaceChild("leg2part3",
				CubeListBuilder.create().texOffs(0, 0).addBox(13.0F, -1.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, -1.0F, 0.0F, 0.5759587F, 0.6753028F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(18, 0).addBox(-15.0F, -1.5F, -1.5F, 16.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, 1.0F, 0.0F, 0.2792527F, -0.1919862F));

		PartDefinition leg3part2 = partdefinition.addOrReplaceChild("leg3part2",
				CubeListBuilder.create().texOffs(58, 0).addBox(-15.0F, -1.5F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, 1.0F, 0.0F, 0.2792527F, -0.1919862F));

		PartDefinition leg3part3 = partdefinition.addOrReplaceChild("leg3part3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-15.0F, -1.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, 1.0F, 0.0F, 0.2792527F, -0.6753028F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.5F, -1.5F, 16.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, 1.0F, 0.0F, -0.2792527F, 0.1919862F));

		PartDefinition leg4part2 = partdefinition.addOrReplaceChild("leg4part2",
				CubeListBuilder.create().texOffs(58, 0).addBox(12.0F, -1.5F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, 1.0F, 0.0F, -0.2792527F, 0.1919862F));

		PartDefinition leg4part3 = partdefinition.addOrReplaceChild("leg4part3",
				CubeListBuilder.create().texOffs(0, 0).addBox(13.0F, -1.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, 1.0F, 0.0F, -0.2792527F, 0.6753028F));

		PartDefinition leg5 = partdefinition.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(119, 0).addBox(-4.0F, -1.5F, -1.5F, 25.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, 4.0F, 0.0F, -1.134359F, 0.3407057F));

		PartDefinition leg5part2 = partdefinition.addOrReplaceChild("leg5part2",
				CubeListBuilder.create().texOffs(18, 9).addBox(18.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 10.0F, 4.0F, 0.0F, -1.134359F, 0.3407057F));

		PartDefinition leg6 = partdefinition.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(119, 0).addBox(-21.0F, -1.5F, -1.5F, 25.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, 4.0F, 0.0F, 1.134359F, -0.3407057F));

		PartDefinition leg6part2 = partdefinition.addOrReplaceChild("leg6part2",
				CubeListBuilder.create().texOffs(18, 9).addBox(-21.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 10.0F, 4.0F, 0.0F, 1.134359F, -0.3407057F));

		PartDefinition thorax = partdefinition.addOrReplaceChild("thorax",
				CubeListBuilder.create().texOffs(0, 42).addBox(-2.0F, -2.0F, -6.0F, 4.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 9.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition abdomen = partdefinition.addOrReplaceChild("abdomen",
				CubeListBuilder.create().texOffs(118, 18).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, 20.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(27, 48).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, -8.0F));

		PartDefinition jaw1 = partdefinition.addOrReplaceChild("jaw1",
				CubeListBuilder.create().texOffs(96, 31).addBox(-1.0F, -1.0F, -13.0F, 1.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1part2 = partdefinition.addOrReplaceChild("jaw1part2",
				CubeListBuilder.create().texOffs(39, 17).addBox(-1.1F, -2.0F, -5.0F, 1.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1tooth1 = partdefinition.addOrReplaceChild("jaw1tooth1",
				CubeListBuilder.create().texOffs(39, 27).addBox(0.0F, -0.5F, -13.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1tooth2 = partdefinition.addOrReplaceChild("jaw1tooth2",
				CubeListBuilder.create().texOffs(39, 27).addBox(0.0F, -0.5F, -11.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1tooth3 = partdefinition.addOrReplaceChild("jaw1tooth3",
				CubeListBuilder.create().texOffs(39, 27).addBox(0.0F, -0.5F, -9.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1tooth4 = partdefinition.addOrReplaceChild("jaw1tooth4",
				CubeListBuilder.create().texOffs(39, 27).addBox(0.0F, -0.5F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1tooth5 = partdefinition.addOrReplaceChild("jaw1tooth5",
				CubeListBuilder.create().texOffs(39, 27).addBox(0.0F, -1.5F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw1tooth6 = partdefinition.addOrReplaceChild("jaw1tooth6",
				CubeListBuilder.create().texOffs(39, 27).addBox(0.0F, 0.5F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -8.0F, 0.0F, 0.4089647F, 0.0F));

		PartDefinition jaw2 = partdefinition.addOrReplaceChild("jaw2",
				CubeListBuilder.create().texOffs(96, 48).addBox(0.0F, -1.0F, -13.0F, 1.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2part2 = partdefinition.addOrReplaceChild("jaw2part2",
				CubeListBuilder.create().texOffs(39, 7).addBox(0.1F, -2.0F, -5.0F, 1.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2tooth1 = partdefinition.addOrReplaceChild("jaw2tooth1",
				CubeListBuilder.create().texOffs(96, 48).addBox(-1.0F, -0.5F, -13.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2tooth2 = partdefinition.addOrReplaceChild("jaw2tooth2",
				CubeListBuilder.create().texOffs(96, 48).addBox(-1.0F, -0.5F, -11.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2tooth3 = partdefinition.addOrReplaceChild("jaw2tooth3",
				CubeListBuilder.create().texOffs(96, 48).addBox(-1.0F, -0.5F, -9.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2tooth4 = partdefinition.addOrReplaceChild("jaw2tooth4",
				CubeListBuilder.create().texOffs(96, 48).addBox(-1.0F, -0.5F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2tooth5 = partdefinition.addOrReplaceChild("jaw2tooth5",
				CubeListBuilder.create().texOffs(96, 48).addBox(-1.0F, -1.5F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw2tooth6 = partdefinition.addOrReplaceChild("jaw2tooth6",
				CubeListBuilder.create().texOffs(96, 48).addBox(-1.0F, 0.5F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 10.0F, -8.0F, 0.0F, -0.4089656F, 0.0F));

		PartDefinition jaw3 = partdefinition.addOrReplaceChild("jaw3",
				CubeListBuilder.create().texOffs(95, 16).addBox(-1.0F, -1.0F, -13.0F, 2.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3part2 = partdefinition.addOrReplaceChild("jaw3part2",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, -1.0F, -5.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.9000001F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3tooth1 = partdefinition.addOrReplaceChild("jaw3tooth1",
				CubeListBuilder.create().texOffs(95, 16).addBox(-0.5F, 0.0F, -13.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3tooth2 = partdefinition.addOrReplaceChild("jaw3tooth2",
				CubeListBuilder.create().texOffs(95, 16).addBox(-0.5F, 0.0F, -11.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3tooth3 = partdefinition.addOrReplaceChild("jaw3tooth3",
				CubeListBuilder.create().texOffs(95, 16).addBox(-0.5F, 0.0F, -9.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3tooth4 = partdefinition.addOrReplaceChild("jaw3tooth4",
				CubeListBuilder.create().texOffs(95, 16).addBox(-0.5F, 0.0F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3tooth5 = partdefinition.addOrReplaceChild("jaw3tooth5",
				CubeListBuilder.create().texOffs(95, 16).addBox(-1.5F, 0.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw3tooth6 = partdefinition.addOrReplaceChild("jaw3tooth6",
				CubeListBuilder.create().texOffs(95, 16).addBox(0.5F, 0.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, -8.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition jaw4 = partdefinition.addOrReplaceChild("jaw4",
				CubeListBuilder.create().texOffs(95, 0).addBox(-1.0F, 0.0F, -13.0F, 2.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4part2 = partdefinition.addOrReplaceChild("jaw4part2",
				CubeListBuilder.create().texOffs(0, 20).addBox(-2.0F, 0.0F, -5.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.1000004F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4tooth1 = partdefinition.addOrReplaceChild("jaw4tooth1",
				CubeListBuilder.create().texOffs(95, 0).addBox(-0.5F, -1.0F, -13.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4tooth2 = partdefinition.addOrReplaceChild("jaw4tooth2",
				CubeListBuilder.create().texOffs(95, 0).addBox(-0.5F, -1.0F, -11.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4tooth3 = partdefinition.addOrReplaceChild("jaw4tooth3",
				CubeListBuilder.create().texOffs(95, 0).addBox(-0.5F, -1.0F, -9.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4tooth4 = partdefinition.addOrReplaceChild("jaw4tooth4",
				CubeListBuilder.create().texOffs(95, 0).addBox(-0.5F, -1.0F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4tooth5 = partdefinition.addOrReplaceChild("jaw4tooth5",
				CubeListBuilder.create().texOffs(95, 0).addBox(-1.5F, -1.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition jaw4tooth6 = partdefinition.addOrReplaceChild("jaw4tooth6",
				CubeListBuilder.create().texOffs(95, 0).addBox(0.5F, -1.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4089656F, 0.0F, 0.0F));

		PartDefinition tonguepart1 = partdefinition.addOrReplaceChild("tonguepart1",
				CubeListBuilder.create().texOffs(24, 34).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.6F, 9.3000002F, -15.0F, 1.041001F, 1.264073F, -1.07818F));

		PartDefinition tonguepart2 = partdefinition.addOrReplaceChild("tonguepart2",
				CubeListBuilder.create().texOffs(0, 46).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -11.0F, -0.1858931F, -0.2230717F, 0.669215F));

		PartDefinition tonguepart3 = partdefinition.addOrReplaceChild("tonguepart3",
				CubeListBuilder.create().texOffs(24, 27).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.2F, 11.3000002F, -19.0F, -0.2602503F, 0.3717861F, -1.07818F));

		PartDefinition wing_1 = partdefinition.addOrReplaceChild("wing_1",
				CubeListBuilder.create().texOffs(108, 42).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 6.0F, -5.0F, 0.5948578F, -0.9294653F, 0.0F));

		PartDefinition wing_2 = partdefinition.addOrReplaceChild("wing_2",
				CubeListBuilder.create().texOffs(141, 42).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 6.0F, -5.0F, 0.5948606F, 0.9294576F, 0.0F));

		PartDefinition wing_3 = partdefinition.addOrReplaceChild("wing_3",
				CubeListBuilder.create().texOffs(64, 27).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 0.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 6.0F, -1.0F, 0.3346075F, -0.4089647F, 0.0F));

		PartDefinition wing_4 = partdefinition.addOrReplaceChild("wing_4",
				CubeListBuilder.create().texOffs(153, 17).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 0.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 6.0F, -1.0F, 0.3346075F, 0.4089656F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedLurkingTerrorModelAnimation.ConvertedLurkingTerrorModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg1part2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg1part3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2part2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2part3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3part2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3part3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4part2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4part3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg5part2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg6part2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg6part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.thorax.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tonguepart1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tonguepart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tonguepart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
