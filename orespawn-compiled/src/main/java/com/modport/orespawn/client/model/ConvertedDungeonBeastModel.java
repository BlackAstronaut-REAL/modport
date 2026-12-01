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

public class ConvertedDungeonBeastModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_dungeon_beast_model"), "main");
	private final ModelPart tail7;
	private final ModelPart head3;
	private final ModelPart neck;
	private final ModelPart lhornbase;
	private final ModelPart leye;
	private final ModelPart ljaw3;
	private final ModelPart ljaw1;
	private final ModelPart ljaw2;
	private final ModelPart rjaw1;
	private final ModelPart rjaw2;
	private final ModelPart rjaw3;
	private final ModelPart t1s3;
	private final ModelPart rshoulder;
	private final ModelPart rheel;
	private final ModelPart lshoulder;
	private final ModelPart rleg1;
	private final ModelPart rleg2;
	private final ModelPart lleg1;
	private final ModelPart lleg2;
	private final ModelPart rfoot;
	private final ModelPart ltoe3;
	private final ModelPart ltoe2;
	private final ModelPart ltoe1;
	private final ModelPart head1;
	private final ModelPart horn2;
	private final ModelPart rhornbase;
	private final ModelPart rh1;
	private final ModelPart lh1;
	private final ModelPart lh2;
	private final ModelPart rh2;
	private final ModelPart rh3;
	private final ModelPart lh3;
	private final ModelPart lh4;
	private final ModelPart rh4;
	private final ModelPart horn1;
	private final ModelPart t2s3;
	private final ModelPart tail3;
	private final ModelPart t4s1;
	private final ModelPart t6s1;
	private final ModelPart tail6;
	private final ModelPart body;
	private final ModelPart bodys1;
	private final ModelPart bodys2;
	private final ModelPart tail1;
	private final ModelPart bodys3;
	private final ModelPart t1s1;
	private final ModelPart t1s2;
	private final ModelPart tail2;
	private final ModelPart t3s2;
	private final ModelPart t2s2;
	private final ModelPart t2s1;
	private final ModelPart t3s1;
	private final ModelPart tail4;
	private final ModelPart tail5;
	private final ModelPart t5s1;
	private final ModelPart head2;
	private final ModelPart reye;
	private final ModelPart lfoot;
	private final ModelPart rfoot2;
	private final ModelPart lfoot2;
	private final ModelPart lheel;
	private final ModelPart rtoe3;
	private final ModelPart rtoe2;
	private final ModelPart rtoe1;

	public ConvertedDungeonBeastModel(ModelPart root) {
		this.root = root;
		this.tail7 = root.getChild("tail7");
		this.head3 = root.getChild("head3");
		this.neck = root.getChild("neck");
		this.lhornbase = root.getChild("lhornbase");
		this.leye = root.getChild("leye");
		this.ljaw3 = root.getChild("ljaw3");
		this.ljaw1 = root.getChild("ljaw1");
		this.ljaw2 = root.getChild("ljaw2");
		this.rjaw1 = root.getChild("rjaw1");
		this.rjaw2 = root.getChild("rjaw2");
		this.rjaw3 = root.getChild("rjaw3");
		this.t1s3 = root.getChild("t1s3");
		this.rshoulder = root.getChild("rshoulder");
		this.rheel = root.getChild("rheel");
		this.lshoulder = root.getChild("lshoulder");
		this.rleg1 = root.getChild("rleg1");
		this.rleg2 = root.getChild("rleg2");
		this.lleg1 = root.getChild("lleg1");
		this.lleg2 = root.getChild("lleg2");
		this.rfoot = root.getChild("rfoot");
		this.ltoe3 = root.getChild("ltoe3");
		this.ltoe2 = root.getChild("ltoe2");
		this.ltoe1 = root.getChild("ltoe1");
		this.head1 = root.getChild("head1");
		this.horn2 = root.getChild("horn2");
		this.rhornbase = root.getChild("rhornbase");
		this.rh1 = root.getChild("rh1");
		this.lh1 = root.getChild("lh1");
		this.lh2 = root.getChild("lh2");
		this.rh2 = root.getChild("rh2");
		this.rh3 = root.getChild("rh3");
		this.lh3 = root.getChild("lh3");
		this.lh4 = root.getChild("lh4");
		this.rh4 = root.getChild("rh4");
		this.horn1 = root.getChild("horn1");
		this.t2s3 = root.getChild("t2s3");
		this.tail3 = root.getChild("tail3");
		this.t4s1 = root.getChild("t4s1");
		this.t6s1 = root.getChild("t6s1");
		this.tail6 = root.getChild("tail6");
		this.body = root.getChild("body");
		this.bodys1 = root.getChild("bodys1");
		this.bodys2 = root.getChild("bodys2");
		this.tail1 = root.getChild("tail1");
		this.bodys3 = root.getChild("bodys3");
		this.t1s1 = root.getChild("t1s1");
		this.t1s2 = root.getChild("t1s2");
		this.tail2 = root.getChild("tail2");
		this.t3s2 = root.getChild("t3s2");
		this.t2s2 = root.getChild("t2s2");
		this.t2s1 = root.getChild("t2s1");
		this.t3s1 = root.getChild("t3s1");
		this.tail4 = root.getChild("tail4");
		this.tail5 = root.getChild("tail5");
		this.t5s1 = root.getChild("t5s1");
		this.head2 = root.getChild("head2");
		this.reye = root.getChild("reye");
		this.lfoot = root.getChild("lfoot");
		this.rfoot2 = root.getChild("rfoot2");
		this.lfoot2 = root.getChild("lfoot2");
		this.lheel = root.getChild("lheel");
		this.rtoe3 = root.getChild("rtoe3");
		this.rtoe2 = root.getChild("rtoe2");
		this.rtoe1 = root.getChild("rtoe1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition tail7 = partdefinition.addOrReplaceChild("tail7",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -0.5F, -0.5333334F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-24.0F, 23.5F, 0.0F, 0.0F, 0.0F, 3.141593F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -2.4666669F, 4.3000002F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.8028515F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -2.5333331F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.1745329F));

		PartDefinition lhornbase = partdefinition.addOrReplaceChild("lhornbase",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.5F, -3.0F, 0.5F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 15.0F, 0.0F));

		PartDefinition leye = partdefinition.addOrReplaceChild("leye",
				CubeListBuilder.create().texOffs(14, 15).addBox(3.0F, -1.4666671F, 3.3F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.4363323F, 0.0F));

		PartDefinition ljaw3 = partdefinition.addOrReplaceChild("ljaw3",
				CubeListBuilder.create().texOffs(10, 28).addBox(3.5F, 0.0F, 1.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 16.0F, 2.0F, 0.0F, 0.5235988F, 0.0F));

		PartDefinition ljaw1 = partdefinition.addOrReplaceChild("ljaw1",
				CubeListBuilder.create().texOffs(10, 20).addBox(0.0F, 0.0F, -1.4666671F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 16.0F, 2.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition ljaw2 = partdefinition.addOrReplaceChild("ljaw2",
				CubeListBuilder.create().texOffs(10, 24).addBox(2.0F, 0.0F, 0.3F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 16.0F, 2.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition rjaw1 = partdefinition.addOrReplaceChild("rjaw1",
				CubeListBuilder.create().texOffs(10, 20).addBox(0.0F, 0.0F, -0.4666667F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 16.0F, -2.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition rjaw2 = partdefinition.addOrReplaceChild("rjaw2",
				CubeListBuilder.create().texOffs(10, 24).addBox(2.0F, 0.0F, -2.3F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 16.0F, -2.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition rjaw3 = partdefinition.addOrReplaceChild("rjaw3",
				CubeListBuilder.create().texOffs(10, 28).addBox(3.5F, 0.0F, -2.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 16.0F, -2.0F, 0.0F, -0.5235988F, 0.0F));

		PartDefinition t1s3 = partdefinition.addOrReplaceChild("t1s3",
				CubeListBuilder.create().texOffs(75, 0).addBox(-3.0F, -7.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition rshoulder = partdefinition.addOrReplaceChild("rshoulder",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -2.2F, -5.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 15.0F, 0.0F));

		PartDefinition rheel = partdefinition.addOrReplaceChild("rheel",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.3F, 0.3F, 6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition lshoulder = partdefinition.addOrReplaceChild("lshoulder",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -2.2F, 3.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 15.0F, 0.0F));

		PartDefinition rleg1 = partdefinition.addOrReplaceChild("rleg1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.4666671F, -2.0F, -5.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 15.0F, -4.0F, 0.6981317F, 0.0F, 0.0F));

		PartDefinition rleg2 = partdefinition.addOrReplaceChild("rleg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -0.2F, 0.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.4666671F, -2.0F, -1.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 15.0F, 4.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.8F, 0.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition rfoot = partdefinition.addOrReplaceChild("rfoot",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -0.7F, 5.0F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition ltoe3 = partdefinition.addOrReplaceChild("ltoe3",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.7F, -1.5F, 4.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, 0.7853982F, -0.7853982F));

		PartDefinition ltoe2 = partdefinition.addOrReplaceChild("ltoe2",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.0F, -1.3F, 5.1999998F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, 0.0F, -0.7853982F));

		PartDefinition ltoe1 = partdefinition.addOrReplaceChild("ltoe1",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.0F, -0.6F, 5.1999998F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, -0.7853982F, -0.7853982F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -2.4666669F, -3.0F, 4.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 15.0F, 0.0F));

		PartDefinition horn2 = partdefinition.addOrReplaceChild("horn2",
				CubeListBuilder.create().texOffs(75, 6).addBox(-7.0F, -4.0F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, 2.1816621F));

		PartDefinition rhornbase = partdefinition.addOrReplaceChild("rhornbase",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.5F, -3.0F, -2.5F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 15.0F, 0.0F));

		PartDefinition rh1 = partdefinition.addOrReplaceChild("rh1",
				CubeListBuilder.create().texOffs(0, 28).addBox(4.0F, -3.0F, -2.5F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition lh1 = partdefinition.addOrReplaceChild("lh1",
				CubeListBuilder.create().texOffs(0, 28).addBox(4.0F, -3.0F, 0.5F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition lh2 = partdefinition.addOrReplaceChild("lh2",
				CubeListBuilder.create().texOffs(0, 23).addBox(5.0F, -4.0F, 1.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition rh2 = partdefinition.addOrReplaceChild("rh2",
				CubeListBuilder.create().texOffs(0, 23).addBox(5.0F, -4.0F, -2.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition rh3 = partdefinition.addOrReplaceChild("rh3",
				CubeListBuilder.create().texOffs(0, 19).addBox(6.0999999F, -2.4000001F, -2.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -1.396263F));

		PartDefinition lh3 = partdefinition.addOrReplaceChild("lh3",
				CubeListBuilder.create().texOffs(0, 19).addBox(6.0999999F, -2.4000001F, 1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -1.396263F));

		PartDefinition lh4 = partdefinition.addOrReplaceChild("lh4",
				CubeListBuilder.create().texOffs(0, 15).addBox(6.5F, -1.8F, 1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -1.745329F));

		PartDefinition rh4 = partdefinition.addOrReplaceChild("rh4",
				CubeListBuilder.create().texOffs(0, 15).addBox(6.5F, -1.8F, -2.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, -1.745329F));

		PartDefinition horn1 = partdefinition.addOrReplaceChild("horn1",
				CubeListBuilder.create().texOffs(75, 6).addBox(-8.0F, -2.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, 0.0F, 2.6179941F));

		PartDefinition t2s3 = partdefinition.addOrReplaceChild("t2s3",
				CubeListBuilder.create().texOffs(75, 0).addBox(3.0F, 3.4666669F, -0.5333334F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 17.0F, 0.0F, 0.0F, 0.0F, 2.007129F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.5F, -2.5F, 6.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 20.0F, 0.0F, 0.0F, 0.0F, 2.5307269F));

		PartDefinition t4s1 = partdefinition.addOrReplaceChild("t4s1",
				CubeListBuilder.create().texOffs(75, 0).addBox(0.5333334F, 1.5333329F, -0.4666667F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 22.7999992F, 0.0F, 0.0F, 0.0F, 2.356194F));

		PartDefinition t6s1 = partdefinition.addOrReplaceChild("t6s1",
				CubeListBuilder.create().texOffs(75, 0).addBox(0.0F, 0.5F, -0.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 23.5F, 0.0F, 0.0F, 0.0F, 2.356194F));

		PartDefinition tail6 = partdefinition.addOrReplaceChild("tail6",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -0.5F, -1.0F, 4.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 23.5F, 0.0F, 0.0F, 0.0F, 3.141593F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -3.0F, -4.0F, 7.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 15.0F, 0.0F));

		PartDefinition bodys1 = partdefinition.addOrReplaceChild("bodys1",
				CubeListBuilder.create().texOffs(75, 0).addBox(6.0F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition bodys2 = partdefinition.addOrReplaceChild("bodys2",
				CubeListBuilder.create().texOffs(75, 0).addBox(4.0F, -4.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -2.5333331F, -3.5F, 7.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, 2.792527F));

		PartDefinition bodys3 = partdefinition.addOrReplaceChild("bodys3",
				CubeListBuilder.create().texOffs(75, 0).addBox(2.0F, -5.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition t1s1 = partdefinition.addOrReplaceChild("t1s1",
				CubeListBuilder.create().texOffs(75, 0).addBox(1.0F, -5.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition t1s2 = partdefinition.addOrReplaceChild("t1s2",
				CubeListBuilder.create().texOffs(75, 0).addBox(-1.0F, -6.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -2.0F, -3.0F, 7.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 17.0F, 0.0F, 0.0F, 0.0F, 2.5307269F));

		PartDefinition t3s2 = partdefinition.addOrReplaceChild("t3s2",
				CubeListBuilder.create().texOffs(75, 0).addBox(2.5F, 2.4666669F, -0.5333334F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 20.0F, 0.0F, 0.0F, 0.0F, 2.007129F));

		PartDefinition t2s2 = partdefinition.addOrReplaceChild("t2s2",
				CubeListBuilder.create().texOffs(75, 0).addBox(1.0F, 2.4666669F, -0.5333334F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 17.0F, 0.0F, 0.0F, 0.0F, 2.007129F));

		PartDefinition t2s1 = partdefinition.addOrReplaceChild("t2s1",
				CubeListBuilder.create().texOffs(75, 0).addBox(-1.0F, 1.4666671F, -0.5333334F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 17.0F, 0.0F, 0.0F, 0.0F, 2.007129F));

		PartDefinition t3s1 = partdefinition.addOrReplaceChild("t3s1",
				CubeListBuilder.create().texOffs(75, 0).addBox(0.5F, 1.4666671F, -0.5333334F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 20.0F, 0.0F, 0.0F, 0.0F, 2.007129F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -2.0F, 5.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 22.7999992F, 0.0F, 0.0F, 0.0F, 3.0543261F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -0.5F, -1.5F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 23.2000008F, 0.0F, 0.0F, 0.0F, 3.0543261F));

		PartDefinition t5s1 = partdefinition.addOrReplaceChild("t5s1",
				CubeListBuilder.create().texOffs(75, 0).addBox(0.0F, 0.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 23.2000008F, 0.0F, 0.0F, 0.0F, 2.356194F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.0F, -2.4666669F, -6.3000002F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, -0.8028515F, 0.0F));

		PartDefinition reye = partdefinition.addOrReplaceChild("reye",
				CubeListBuilder.create().texOffs(5, 15).addBox(3.0F, -1.4666671F, -5.3000002F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 0.0F, 0.0F, -0.4363323F, 0.0F));

		PartDefinition lfoot = partdefinition.addOrReplaceChild("lfoot",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -2.3F, 5.0F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition rfoot2 = partdefinition.addOrReplaceChild("rfoot2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.6F, -1.5F, 5.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, 0.7853982F, 0.0F));

		PartDefinition lfoot2 = partdefinition.addOrReplaceChild("lfoot2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.7F, -0.5F, 5.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, -0.7853982F, 0.0F));

		PartDefinition lheel = partdefinition.addOrReplaceChild("lheel",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.3F, -1.3F, 6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, 7.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition rtoe3 = partdefinition.addOrReplaceChild("rtoe3",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.7F, 0.6F, 4.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, -0.7853982F, -0.7853982F));

		PartDefinition rtoe2 = partdefinition.addOrReplaceChild("rtoe2",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.0F, 0.3F, 5.1999998F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, 0.0F, -0.7853982F));

		PartDefinition rtoe1 = partdefinition.addOrReplaceChild("rtoe1",
				CubeListBuilder.create().texOffs(32, 0).addBox(-3.0F, -0.6F, 5.1999998F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 17.0F, -7.0F, -1.570796F, 0.7853982F, -0.7853982F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedDungeonBeastModelAnimation.ConvertedDungeonBeastModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedDungeonBeastModelAnimation.ConvertedDungeonBeastModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head3").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.tail7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lhornbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ljaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ljaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ljaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rjaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rjaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rjaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t1s3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rheel.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rhornbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rh1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lh1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lh2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rh2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rh3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lh3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lh4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rh4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t2s3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t4s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t6s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodys1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodys2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodys3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t1s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t1s2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t3s2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t2s2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t2s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t3s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t5s1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.reye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lheel.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
