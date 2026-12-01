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

public class ConvertedEntityGalaxyBeastModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_galaxy_beast_model"), "main");
	private final ModelPart tentacle3;
	private final ModelPart tail3;
	private final ModelPart neck4;
	private final ModelPart legfrb;
	private final ModelPart tentacle9;
	private final ModelPart tentacle7;
	private final ModelPart fin4;
	private final ModelPart wingLC2;
	private final ModelPart legblb;
	private final ModelPart wingL;
	private final ModelPart tail2;
	private final ModelPart head8;
	private final ModelPart wingRC2;
	private final ModelPart wingRC1;
	private final ModelPart legbrt;
	private final ModelPart legbr;
	private final ModelPart head3;
	private final ModelPart tail4;
	private final ModelPart tentacle2;
	private final ModelPart tail5;
	private final ModelPart fin1;
	private final ModelPart legflt;
	private final ModelPart head4;
	private final ModelPart head9;
	private final ModelPart legfr;
	private final ModelPart fin2;
	private final ModelPart head6;
	private final ModelPart neck1;
	private final ModelPart legfrt;
	private final ModelPart legflb;
	private final ModelPart legfl;
	private final ModelPart head;
	private final ModelPart tail1;
	private final ModelPart tentacle4;
	private final ModelPart tentacle5;
	private final ModelPart wingLC1;
	private final ModelPart tentacle6;
	private final ModelPart body;
	private final ModelPart fin3;
	private final ModelPart tentacle1;
	private final ModelPart wingR;
	private final ModelPart head5;
	private final ModelPart tail6;
	private final ModelPart head2;
	private final ModelPart tentacle8;
	private final ModelPart legblt;
	private final ModelPart neck2;
	private final ModelPart neck3;
	private final ModelPart legbrb;
	private final ModelPart legbl;
	private final ModelPart bodyL;
	private final ModelPart neckfin;
	private final ModelPart head7;

	public ConvertedEntityGalaxyBeastModel(ModelPart root) {
		this.root = root;
		this.tentacle3 = root.getChild("tentacle3");
		this.tail3 = root.getChild("tail3");
		this.neck4 = root.getChild("neck4");
		this.legfrb = root.getChild("legfrb");
		this.tentacle9 = root.getChild("tentacle9");
		this.tentacle7 = root.getChild("tentacle7");
		this.fin4 = root.getChild("fin4");
		this.wingLC2 = root.getChild("wingLC2");
		this.legblb = root.getChild("legblb");
		this.wingL = root.getChild("wingL");
		this.tail2 = root.getChild("tail2");
		this.head8 = root.getChild("head8");
		this.wingRC2 = root.getChild("wingRC2");
		this.wingRC1 = root.getChild("wingRC1");
		this.legbrt = root.getChild("legbrt");
		this.legbr = root.getChild("legbr");
		this.head3 = root.getChild("head3");
		this.tail4 = root.getChild("tail4");
		this.tentacle2 = root.getChild("tentacle2");
		this.tail5 = root.getChild("tail5");
		this.fin1 = root.getChild("fin1");
		this.legflt = root.getChild("legflt");
		this.head4 = root.getChild("head4");
		this.head9 = root.getChild("head9");
		this.legfr = root.getChild("legfr");
		this.fin2 = root.getChild("fin2");
		this.head6 = root.getChild("head6");
		this.neck1 = root.getChild("neck1");
		this.legfrt = root.getChild("legfrt");
		this.legflb = root.getChild("legflb");
		this.legfl = root.getChild("legfl");
		this.head = root.getChild("head");
		this.tail1 = root.getChild("tail1");
		this.tentacle4 = root.getChild("tentacle4");
		this.tentacle5 = root.getChild("tentacle5");
		this.wingLC1 = root.getChild("wingLC1");
		this.tentacle6 = root.getChild("tentacle6");
		this.body = root.getChild("body");
		this.fin3 = root.getChild("fin3");
		this.tentacle1 = root.getChild("tentacle1");
		this.wingR = root.getChild("wingR");
		this.head5 = root.getChild("head5");
		this.tail6 = root.getChild("tail6");
		this.head2 = root.getChild("head2");
		this.tentacle8 = root.getChild("tentacle8");
		this.legblt = root.getChild("legblt");
		this.neck2 = root.getChild("neck2");
		this.neck3 = root.getChild("neck3");
		this.legbrb = root.getChild("legbrb");
		this.legbl = root.getChild("legbl");
		this.bodyL = root.getChild("bodyL");
		this.neckfin = root.getChild("neckfin");
		this.head7 = root.getChild("head7");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition tentacle3 = partdefinition.addOrReplaceChild("tentacle3",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 6.1999998F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(179, 0).addBox(-3.0F, -5.0F, 6.0F, 6.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 23.5F, -0.5585054F, 0.0F, 0.0F));

		PartDefinition neck4 = partdefinition.addOrReplaceChild("neck4",
				CubeListBuilder.create().texOffs(129, 29).addBox(2.5F, -1.5F, -2.7F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition legfrb = partdefinition.addOrReplaceChild("legfrb",
				CubeListBuilder.create().texOffs(233, 49).addBox(-1.5F, 11.0F, -1.5F, 3.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 10.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition tentacle9 = partdefinition.addOrReplaceChild("tentacle9",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 22.2000008F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition tentacle7 = partdefinition.addOrReplaceChild("tentacle7",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.5F, 18.2000008F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition fin4 = partdefinition.addOrReplaceChild("fin4",
				CubeListBuilder.create().texOffs(76, 19).mirror().addBox(3.0F, -4.0F, 0.0F, 1.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 5.0F, 0.2F));

		PartDefinition wingLC2 = partdefinition.addOrReplaceChild("wingLC2",
				CubeListBuilder.create().texOffs(94, 0).addBox(0.0F, -0.5F, 4.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 5.0F, 12.1999998F));

		PartDefinition legblb = partdefinition.addOrReplaceChild("legblb",
				CubeListBuilder.create().texOffs(233, 49).addBox(-1.5F, 11.0F, -1.5F, 3.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 10.0F, 18.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition wingL = partdefinition.addOrReplaceChild("wingL",
				CubeListBuilder.create().texOffs(50, 0).addBox(4.0F, 0.0F, -7.0F, 12.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 5.0F, 12.1999998F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(152, 0).addBox(-4.0F, -4.0F, 4.0F, 8.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 23.5F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition head8 = partdefinition.addOrReplaceChild("head8",
				CubeListBuilder.create().texOffs(200, 42).addBox(1.0F, 2.0F, -11.0F, 1.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition wingRC2 = partdefinition.addOrReplaceChild("wingRC2",
				CubeListBuilder.create().texOffs(94, 0).addBox(-6.0F, -0.5F, 4.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 5.0F, 12.1999998F));

		PartDefinition wingRC1 = partdefinition.addOrReplaceChild("wingRC1",
				CubeListBuilder.create().texOffs(94, 0).addBox(-6.0F, -0.5F, -4.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 5.0F, 12.1999998F));

		PartDefinition legbrt = partdefinition.addOrReplaceChild("legbrt",
				CubeListBuilder.create().texOffs(222, 25).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 10.0F, 18.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(222, 34).addBox(-1.5F, 3.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 10.0F, 18.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(150, 43).addBox(3.0F, -3.0F, -11.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(203, 0).addBox(-2.0F, -6.1999998F, 8.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 23.5F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition tentacle2 = partdefinition.addOrReplaceChild("tentacle2",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.5F, 2.2F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(222, 0).addBox(-1.5F, -7.0F, 10.0F, 1.0F, 5.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 23.5F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition fin1 = partdefinition.addOrReplaceChild("fin1",
				CubeListBuilder.create().texOffs(46, 34).addBox(-6.5F, -1.5F, 6.5F, 2.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.2F));

		PartDefinition legflt = partdefinition.addOrReplaceChild("legflt",
				CubeListBuilder.create().texOffs(222, 25).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 10.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(145, 43).addBox(-4.0F, -1.0F, -11.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition head9 = partdefinition.addOrReplaceChild("head9",
				CubeListBuilder.create().texOffs(200, 42).addBox(-2.0F, 2.0F, -11.0F, 1.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(222, 34).addBox(-1.5F, 3.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 10.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition fin2 = partdefinition.addOrReplaceChild("fin2",
				CubeListBuilder.create().texOffs(46, 34).addBox(4.5F, -1.5F, 6.5F, 2.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.2F));

		PartDefinition head6 = partdefinition.addOrReplaceChild("head6",
				CubeListBuilder.create().texOffs(181, 38).addBox(-2.5F, -4.0F, -11.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(108, 22).addBox(-3.0F, -2.0F, 0.0F, 6.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -3.0F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition legfrt = partdefinition.addOrReplaceChild("legfrt",
				CubeListBuilder.create().texOffs(222, 25).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 10.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition legflb = partdefinition.addOrReplaceChild("legflb",
				CubeListBuilder.create().texOffs(233, 49).addBox(-1.5F, 11.0F, -1.5F, 3.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 10.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(222, 34).addBox(-1.5F, 3.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 10.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(150, 22).addBox(-3.0F, -3.0F, -12.0F, 6.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(116, 0).addBox(-5.0F, -3.0F, 0.0F, 10.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 9.0F, 23.5F));

		PartDefinition tentacle4 = partdefinition.addOrReplaceChild("tentacle4",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.5F, 10.1999998F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition tentacle5 = partdefinition.addOrReplaceChild("tentacle5",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.5F, 10.1999998F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition wingLC1 = partdefinition.addOrReplaceChild("wingLC1",
				CubeListBuilder.create().texOffs(94, 0).addBox(0.0F, -0.5F, -4.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 5.0F, 12.1999998F));

		PartDefinition tentacle6 = partdefinition.addOrReplaceChild("tentacle6",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 14.1999998F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 8.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.2F));

		PartDefinition fin3 = partdefinition.addOrReplaceChild("fin3",
				CubeListBuilder.create().texOffs(76, 19).addBox(-4.0F, -4.0F, 0.0F, 1.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.2F));

		PartDefinition tentacle1 = partdefinition.addOrReplaceChild("tentacle1",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.5F, 2.2F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition wingR = partdefinition.addOrReplaceChild("wingR",
				CubeListBuilder.create().texOffs(50, 0).addBox(-16.0F, 0.0F, -7.0F, 12.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 5.0F, 12.1999998F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(145, 43).addBox(3.0F, -1.0F, -11.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition tail6 = partdefinition.addOrReplaceChild("tail6",
				CubeListBuilder.create().texOffs(222, 0).addBox(0.5F, -7.0F, 10.0F, 1.0F, 5.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 23.5F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(150, 43).addBox(-4.0F, -3.0F, -11.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		PartDefinition tentacle8 = partdefinition.addOrReplaceChild("tentacle8",
				CubeListBuilder.create().texOffs(6, 34).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.5F, 18.2000008F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition legblt = partdefinition.addOrReplaceChild("legblt",
				CubeListBuilder.create().texOffs(222, 25).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 10.0F, 18.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(135, 17).addBox(-2.0F, -1.5F, -3.5F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(129, 29).addBox(-3.5F, -1.5F, -2.7F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition legbrb = partdefinition.addOrReplaceChild("legbrb",
				CubeListBuilder.create().texOffs(233, 49).addBox(-1.5F, 11.0F, -1.5F, 3.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, 10.0F, 18.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(222, 34).addBox(-1.5F, 3.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 10.0F, 18.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition bodyL = partdefinition.addOrReplaceChild("bodyL",
				CubeListBuilder.create().texOffs(0, 32).addBox(-5.0F, 0.0F, 0.5F, 10.0F, 8.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 0.2F));

		PartDefinition neckfin = partdefinition.addOrReplaceChild("neckfin",
				CubeListBuilder.create().texOffs(182, 17).mirror().addBox(-1.0F, -4.0F, -3.5F, 1.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 5.0F, -3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition head7 = partdefinition.addOrReplaceChild("head7",
				CubeListBuilder.create().texOffs(181, 38).addBox(1.5F, -4.0F, -11.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -5.0F));

		return LayerDefinition.create(meshdefinition, 256, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityGalaxyBeastModelAnimation.ConvertedEntityGalaxyBeastModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("head8").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail5").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail6").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.tentacle3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfrb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingLC2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legblb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingRC2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingRC1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legflt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legflb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingLC1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tentacle8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legblt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbrb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neckfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
