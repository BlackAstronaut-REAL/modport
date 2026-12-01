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

public class ConvertedStinkBugModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_stink_bug_model"), "main");
	private final ModelPart f6;
	private final ModelPart b10;
	private final ModelPart l6;
	private final ModelPart l4;
	private final ModelPart f4;
	private final ModelPart l5;
	private final ModelPart f5;
	private final ModelPart l3;
	private final ModelPart l2;
	private final ModelPart l1;
	private final ModelPart f3;
	private final ModelPart f2;
	private final ModelPart f1;
	private final ModelPart jaw;
	private final ModelPart b9;
	private final ModelPart head;
	private final ModelPart b4;
	private final ModelPart h1;
	private final ModelPart h2;
	private final ModelPart body;
	private final ModelPart t21;
	private final ModelPart tail;
	private final ModelPart t22;
	private final ModelPart t20;
	private final ModelPart t19;
	private final ModelPart t6;
	private final ModelPart t11;
	private final ModelPart t9;
	private final ModelPart t4;
	private final ModelPart t2;
	private final ModelPart t7;
	private final ModelPart t12;
	private final ModelPart t10;
	private final ModelPart t8;
	private final ModelPart t5;
	private final ModelPart t3;
	private final ModelPart t1;
	private final ModelPart t18;
	private final ModelPart t16;
	private final ModelPart t14;
	private final ModelPart t13;
	private final ModelPart t15;
	private final ModelPart t17;
	private final ModelPart b1;
	private final ModelPart b2;
	private final ModelPart b3;
	private final ModelPart b8;
	private final ModelPart b7;
	private final ModelPart b6;
	private final ModelPart b5;

	public ConvertedStinkBugModel(ModelPart root) {
		this.root = root;
		this.f6 = root.getChild("f6");
		this.b10 = root.getChild("b10");
		this.l6 = root.getChild("l6");
		this.l4 = root.getChild("l4");
		this.f4 = root.getChild("f4");
		this.l5 = root.getChild("l5");
		this.f5 = root.getChild("f5");
		this.l3 = root.getChild("l3");
		this.l2 = root.getChild("l2");
		this.l1 = root.getChild("l1");
		this.f3 = root.getChild("f3");
		this.f2 = root.getChild("f2");
		this.f1 = root.getChild("f1");
		this.jaw = root.getChild("jaw");
		this.b9 = root.getChild("b9");
		this.head = root.getChild("head");
		this.b4 = root.getChild("b4");
		this.h1 = root.getChild("h1");
		this.h2 = root.getChild("h2");
		this.body = root.getChild("body");
		this.t21 = root.getChild("t21");
		this.tail = root.getChild("tail");
		this.t22 = root.getChild("t22");
		this.t20 = root.getChild("t20");
		this.t19 = root.getChild("t19");
		this.t6 = root.getChild("t6");
		this.t11 = root.getChild("t11");
		this.t9 = root.getChild("t9");
		this.t4 = root.getChild("t4");
		this.t2 = root.getChild("t2");
		this.t7 = root.getChild("t7");
		this.t12 = root.getChild("t12");
		this.t10 = root.getChild("t10");
		this.t8 = root.getChild("t8");
		this.t5 = root.getChild("t5");
		this.t3 = root.getChild("t3");
		this.t1 = root.getChild("t1");
		this.t18 = root.getChild("t18");
		this.t16 = root.getChild("t16");
		this.t14 = root.getChild("t14");
		this.t13 = root.getChild("t13");
		this.t15 = root.getChild("t15");
		this.t17 = root.getChild("t17");
		this.b1 = root.getChild("b1");
		this.b2 = root.getChild("b2");
		this.b3 = root.getChild("b3");
		this.b8 = root.getChild("b8");
		this.b7 = root.getChild("b7");
		this.b6 = root.getChild("b6");
		this.b5 = root.getChild("b5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition f6 = partdefinition.addOrReplaceChild("f6",
				CubeListBuilder.create().texOffs(20, 16).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 22.0F, 3.0F));

		PartDefinition b10 = partdefinition.addOrReplaceChild("b10",
				CubeListBuilder.create().texOffs(0, 2).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 1.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition l6 = partdefinition.addOrReplaceChild("l6",
				CubeListBuilder.create().texOffs(20, 13).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 21.0F, 3.0F));

		PartDefinition l4 = partdefinition.addOrReplaceChild("l4",
				CubeListBuilder.create().texOffs(20, 13).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 21.0F, -3.0F));

		PartDefinition f4 = partdefinition.addOrReplaceChild("f4",
				CubeListBuilder.create().texOffs(20, 16).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 22.0F, -3.0F));

		PartDefinition l5 = partdefinition.addOrReplaceChild("l5",
				CubeListBuilder.create().texOffs(20, 13).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 21.0F, 0.0F));

		PartDefinition f5 = partdefinition.addOrReplaceChild("f5",
				CubeListBuilder.create().texOffs(20, 16).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 22.0F, 0.0F));

		PartDefinition l3 = partdefinition.addOrReplaceChild("l3",
				CubeListBuilder.create().texOffs(20, 13).addBox(0.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 21.0F, 3.0F));

		PartDefinition l2 = partdefinition.addOrReplaceChild("l2",
				CubeListBuilder.create().texOffs(20, 13).addBox(0.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 21.0F, 0.0F));

		PartDefinition l1 = partdefinition.addOrReplaceChild("l1",
				CubeListBuilder.create().texOffs(20, 13).addBox(0.0F, 0.0F, -1.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 21.0F, -3.0F));

		PartDefinition f3 = partdefinition.addOrReplaceChild("f3",
				CubeListBuilder.create().texOffs(20, 16).addBox(0.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, 22.0F, 3.0F));

		PartDefinition f2 = partdefinition.addOrReplaceChild("f2",
				CubeListBuilder.create().texOffs(20, 16).addBox(0.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, 22.0F, 0.0F));

		PartDefinition f1 = partdefinition.addOrReplaceChild("f1",
				CubeListBuilder.create().texOffs(20, 16).addBox(0.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, 22.0F, -3.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(28, 8).addBox(-3.5F, 0.0F, -8.0F, 5.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 21.0F, 0.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition b9 = partdefinition.addOrReplaceChild("b9",
				CubeListBuilder.create().texOffs(0, 2).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, -1.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(28, 0).addBox(-3.5F, -3.5F, -8.0F, 5.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 21.0F, 0.0F));

		PartDefinition b4 = partdefinition.addOrReplaceChild("b4",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, -0.5F, 2.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition h1 = partdefinition.addOrReplaceChild("h1",
				CubeListBuilder.create().texOffs(0, 2).addBox(-0.5F, -2.0F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 18.0F, -7.0F, 0.5235988F, 0.3490659F, 0.0F));

		PartDefinition h2 = partdefinition.addOrReplaceChild("h2",
				CubeListBuilder.create().texOffs(0, 2).addBox(-0.5F, -2.0F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.5F, 18.0F, -7.0F, 0.5235988F, -0.3490659F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 6.0F, 5.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 21.0F, 0.0F));

		PartDefinition t21 = partdefinition.addOrReplaceChild("t21",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.5F, 3.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(0, 13).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t22 = partdefinition.addOrReplaceChild("t22",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, 3.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t20 = partdefinition.addOrReplaceChild("t20",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, 3.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t19 = partdefinition.addOrReplaceChild("t19",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.5F, 3.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t6 = partdefinition.addOrReplaceChild("t6",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, 2.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t11 = partdefinition.addOrReplaceChild("t11",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.5F, -0.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t9 = partdefinition.addOrReplaceChild("t9",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.5F, -0.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t4 = partdefinition.addOrReplaceChild("t4",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, 2.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t2 = partdefinition.addOrReplaceChild("t2",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, 2.5F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t7 = partdefinition.addOrReplaceChild("t7",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t12 = partdefinition.addOrReplaceChild("t12",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -0.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t10 = partdefinition.addOrReplaceChild("t10",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -0.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t8 = partdefinition.addOrReplaceChild("t8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -0.5F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t5 = partdefinition.addOrReplaceChild("t5",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, 0.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t3 = partdefinition.addOrReplaceChild("t3",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, 0.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t1 = partdefinition.addOrReplaceChild("t1",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, 0.5F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t18 = partdefinition.addOrReplaceChild("t18",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, 2.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t16 = partdefinition.addOrReplaceChild("t16",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, 2.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t14 = partdefinition.addOrReplaceChild("t14",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, 2.5F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t13 = partdefinition.addOrReplaceChild("t13",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, 0.5F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t15 = partdefinition.addOrReplaceChild("t15",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, 0.5F, 2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition t17 = partdefinition.addOrReplaceChild("t17",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, 0.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 4.0F, -0.3316126F, 0.0F, 0.0F));

		PartDefinition b1 = partdefinition.addOrReplaceChild("b1",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, -0.5F, -3.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition b2 = partdefinition.addOrReplaceChild("b2",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, -0.5F, -1.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition b3 = partdefinition.addOrReplaceChild("b3",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.5F, -0.5F, 0.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition b8 = partdefinition.addOrReplaceChild("b8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -0.5F, 2.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition b7 = partdefinition.addOrReplaceChild("b7",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, -0.5F, 0.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition b6 = partdefinition.addOrReplaceChild("b6",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, -0.5F, -1.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition b5 = partdefinition.addOrReplaceChild("b5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.9666671F, -0.5F, -3.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedStinkBugModelAnimation.ConvertedStinkBugModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedStinkBugModelAnimation.ConvertedStinkBugModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.f6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.f4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.f5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.f3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.f2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.f1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
