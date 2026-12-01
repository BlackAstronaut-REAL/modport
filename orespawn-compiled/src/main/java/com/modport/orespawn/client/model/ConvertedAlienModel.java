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

public class ConvertedAlienModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_alien_model"), "main");
	private final ModelPart torso;
	private final ModelPart stomach;
	private final ModelPart rThigh;
	private final ModelPart lThigh;
	private final ModelPart lShin;
	private final ModelPart rShin;
	private final ModelPart lShin1;
	private final ModelPart rShin1;
	private final ModelPart lFoot;
	private final ModelPart rFoot;
	private final ModelPart neck;
	private final ModelPart fan;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart tail5;
	private final ModelPart tail1;
	private final ModelPart fanl1;
	private final ModelPart fanr1;
	private final ModelPart fanl2;
	private final ModelPart fanr2;
	private final ModelPart fanl3;
	private final ModelPart fanr3;
	private final ModelPart fanl4;
	private final ModelPart fanr4;
	private final ModelPart fanl5;
	private final ModelPart fanr5;
	private final ModelPart fanl6;
	private final ModelPart fanr6;
	private final ModelPart spike4;
	private final ModelPart spike5;
	private final ModelPart spike3;
	private final ModelPart fanl7;
	private final ModelPart fanr7;
	private final ModelPart head;
	private final ModelPart head1;
	private final ModelPart jaw1;
	private final ModelPart head2;
	private final ModelPart jaw2;
	private final ModelPart fang1;
	private final ModelPart fang2;
	private final ModelPart fang3;
	private final ModelPart fang4;
	private final ModelPart spike2;
	private final ModelPart spike1;
	private final ModelPart arml1;
	private final ModelPart armr1;
	private final ModelPart arml2;
	private final ModelPart armr2;
	private final ModelPart clawr1;
	private final ModelPart clawr2;
	private final ModelPart clawr3;
	private final ModelPart clawl2;
	private final ModelPart clawl3;
	private final ModelPart clawl1;

	public ConvertedAlienModel(ModelPart root) {
		this.root = root;
		this.torso = root.getChild("torso");
		this.stomach = root.getChild("stomach");
		this.rThigh = root.getChild("rThigh");
		this.lThigh = root.getChild("lThigh");
		this.lShin = root.getChild("lShin");
		this.rShin = root.getChild("rShin");
		this.lShin1 = root.getChild("lShin1");
		this.rShin1 = root.getChild("rShin1");
		this.lFoot = root.getChild("lFoot");
		this.rFoot = root.getChild("rFoot");
		this.neck = root.getChild("neck");
		this.fan = root.getChild("fan");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.tail5 = root.getChild("tail5");
		this.tail1 = root.getChild("tail1");
		this.fanl1 = root.getChild("fanl1");
		this.fanr1 = root.getChild("fanr1");
		this.fanl2 = root.getChild("fanl2");
		this.fanr2 = root.getChild("fanr2");
		this.fanl3 = root.getChild("fanl3");
		this.fanr3 = root.getChild("fanr3");
		this.fanl4 = root.getChild("fanl4");
		this.fanr4 = root.getChild("fanr4");
		this.fanl5 = root.getChild("fanl5");
		this.fanr5 = root.getChild("fanr5");
		this.fanl6 = root.getChild("fanl6");
		this.fanr6 = root.getChild("fanr6");
		this.spike4 = root.getChild("spike4");
		this.spike5 = root.getChild("spike5");
		this.spike3 = root.getChild("spike3");
		this.fanl7 = root.getChild("fanl7");
		this.fanr7 = root.getChild("fanr7");
		this.head = root.getChild("head");
		this.head1 = root.getChild("head1");
		this.jaw1 = root.getChild("jaw1");
		this.head2 = root.getChild("head2");
		this.jaw2 = root.getChild("jaw2");
		this.fang1 = root.getChild("fang1");
		this.fang2 = root.getChild("fang2");
		this.fang3 = root.getChild("fang3");
		this.fang4 = root.getChild("fang4");
		this.spike2 = root.getChild("spike2");
		this.spike1 = root.getChild("spike1");
		this.arml1 = root.getChild("arml1");
		this.armr1 = root.getChild("armr1");
		this.arml2 = root.getChild("arml2");
		this.armr2 = root.getChild("armr2");
		this.clawr1 = root.getChild("clawr1");
		this.clawr2 = root.getChild("clawr2");
		this.clawr3 = root.getChild("clawr3");
		this.clawl2 = root.getChild("clawl2");
		this.clawl3 = root.getChild("clawl3");
		this.clawl1 = root.getChild("clawl1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition torso = partdefinition.addOrReplaceChild("torso",
				CubeListBuilder.create().texOffs(0, 46).addBox(-4.5F, -2.0F, 0.0F, 9.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.5F, -8.0F, -0.1919862F, 0.0F, 0.0F));

		PartDefinition stomach = partdefinition.addOrReplaceChild("stomach",
				CubeListBuilder.create().texOffs(0, 27).addBox(-3.5F, -5.0F, 8.0F, 7.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.5F, -8.0F, -0.5585054F, 0.0F, 0.0F));

		PartDefinition rThigh = partdefinition.addOrReplaceChild("rThigh",
				CubeListBuilder.create().texOffs(59, 45).addBox(-1.5F, -4.0F, -2.5F, 4.0F, 14.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 7.0F, 8.0F, -0.8028515F, 0.2443461F, 0.418879F));

		PartDefinition lThigh = partdefinition.addOrReplaceChild("lThigh",
				CubeListBuilder.create().texOffs(40, 45).addBox(-2.5F, -4.0F, -2.5F, 4.0F, 14.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, 8.0F, -0.8028515F, -0.2443461F, -0.418879F));

		PartDefinition lShin = partdefinition.addOrReplaceChild("lShin",
				CubeListBuilder.create().texOffs(79, 49).addBox(-2.0F, 8.0F, -5.5F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, 8.0F, -0.4014257F, -0.2443461F, -0.418879F));

		PartDefinition rShin = partdefinition.addOrReplaceChild("rShin",
				CubeListBuilder.create().texOffs(79, 33).addBox(-1.0F, 8.0F, -5.5F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 7.0F, 8.0F, -0.4014257F, 0.2443461F, 0.418879F));

		PartDefinition lShin1 = partdefinition.addOrReplaceChild("lShin1",
				CubeListBuilder.create().texOffs(113, 40).addBox(-1.5F, 5.5F, 9.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, 8.0F, -0.8028515F, -0.2443461F, -0.418879F));

		PartDefinition rShin1 = partdefinition.addOrReplaceChild("rShin1",
				CubeListBuilder.create().texOffs(113, 53).addBox(-0.5F, 5.5F, 9.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 7.0F, 8.0F, -0.8028515F, 0.2443461F, 0.418879F));

		PartDefinition lFoot = partdefinition.addOrReplaceChild("lFoot",
				CubeListBuilder.create().texOffs(110, 24).addBox(5.0F, 15.0F, -8.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, 8.0F, 0.0F, -0.2443461F, 0.0F));

		PartDefinition rFoot = partdefinition.addOrReplaceChild("rFoot",
				CubeListBuilder.create().texOffs(95, 24).addBox(-7.0F, 15.0F, -8.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 7.0F, 8.0F, 0.0F, 0.2443461F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(23, 86).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.5F, -8.0F, -0.1919862F, 0.0F, 0.0F));

		PartDefinition fan = partdefinition.addOrReplaceChild("fan",
				CubeListBuilder.create().texOffs(149, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -7.0F, -10.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(85, 66).addBox(-2.0F, -1.5F, 0.0F, 4.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.5F, 20.5F, -0.3141593F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(118, 66).addBox(-1.5F, -1.5F, 0.0F, 3.0F, 3.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 30.5F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(149, 66).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.5F, 40.5F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(178, 66).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 50.5F, -0.0523599F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(50, 66).addBox(-2.0F, -2.5F, 0.0F, 4.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.5F, 10.5F, -0.4014257F, 0.0F, 0.0F));

		PartDefinition fanl1 = partdefinition.addOrReplaceChild("fanl1",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition fanr1 = partdefinition.addOrReplaceChild("fanr1",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition fanl2 = partdefinition.addOrReplaceChild("fanl2",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition fanr2 = partdefinition.addOrReplaceChild("fanr2",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition fanl3 = partdefinition.addOrReplaceChild("fanl3",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 0.7853982F));

		PartDefinition fanr3 = partdefinition.addOrReplaceChild("fanr3",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -0.7853982F));

		PartDefinition fanl4 = partdefinition.addOrReplaceChild("fanl4",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 1.0471981F));

		PartDefinition fanr4 = partdefinition.addOrReplaceChild("fanr4",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -1.0471981F));

		PartDefinition fanl5 = partdefinition.addOrReplaceChild("fanl5",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 1.308997F));

		PartDefinition fanr5 = partdefinition.addOrReplaceChild("fanr5",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -1.308997F));

		PartDefinition fanl6 = partdefinition.addOrReplaceChild("fanl6",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 1.570796F));

		PartDefinition fanr6 = partdefinition.addOrReplaceChild("fanr6",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -1.570796F));

		PartDefinition spike4 = partdefinition.addOrReplaceChild("spike4",
				CubeListBuilder.create().texOffs(178, 66).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 41.0F, -0.0523599F, 0.5235988F, 0.0F));

		PartDefinition spike5 = partdefinition.addOrReplaceChild("spike5",
				CubeListBuilder.create().texOffs(178, 66).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 41.0F, -0.0523599F, -0.5759587F, 0.0F));

		PartDefinition spike3 = partdefinition.addOrReplaceChild("spike3",
				CubeListBuilder.create().texOffs(178, 66).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.5F, 30.5F, 0.3141593F, 0.0F, 0.0F));

		PartDefinition fanl7 = partdefinition.addOrReplaceChild("fanl7",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, 1.8325959F));

		PartDefinition fanr7 = partdefinition.addOrReplaceChild("fanr7",
				CubeListBuilder.create().texOffs(130, 10).addBox(-3.0F, -24.0F, 0.0F, 6.0F, 24.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -10.0F, 0.0F, 0.0F, -1.8325959F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(200, 0).addBox(-3.0F, -4.0F, -7.0F, 6.0F, 7.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(200, 18).addBox(-2.5F, -2.0F, -15.0F, 5.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition jaw1 = partdefinition.addOrReplaceChild("jaw1",
				CubeListBuilder.create().texOffs(200, 43).addBox(-2.0F, -1.0F, -7.0F, 4.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, -19.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(200, 31).addBox(-2.0F, -2.0F, -22.0F, 4.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition jaw2 = partdefinition.addOrReplaceChild("jaw2",
				CubeListBuilder.create().texOffs(200, 56).addBox(-1.5F, -1.0F, -13.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, -19.0F));

		PartDefinition fang1 = partdefinition.addOrReplaceChild("fang1",
				CubeListBuilder.create().texOffs(42, 0).addBox(1.0F, 0.0F, -20.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition fang2 = partdefinition.addOrReplaceChild("fang2",
				CubeListBuilder.create().texOffs(50, 0).addBox(-2.0F, 0.0F, -20.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition fang3 = partdefinition.addOrReplaceChild("fang3",
				CubeListBuilder.create().texOffs(60, 0).addBox(1.0F, 0.0F, -14.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition fang4 = partdefinition.addOrReplaceChild("fang4",
				CubeListBuilder.create().texOffs(69, 0).addBox(-2.0F, 0.0F, -14.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -11.0F));

		PartDefinition spike2 = partdefinition.addOrReplaceChild("spike2",
				CubeListBuilder.create().texOffs(178, 66).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.5F, 20.5F, 0.3141593F, 0.0F, 0.0F));

		PartDefinition spike1 = partdefinition.addOrReplaceChild("spike1",
				CubeListBuilder.create().texOffs(178, 66).addBox(-0.5F, -1.5F, 0.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.5F, 10.5F, 0.3141593F, 0.0F, 0.0F));

		PartDefinition arml1 = partdefinition.addOrReplaceChild("arml1",
				CubeListBuilder.create().texOffs(50, 98).addBox(0.0F, 0.0F, -2.0F, 11.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -1.0F, -6.0F, 0.0F, -0.5235988F, 0.1745329F));

		PartDefinition armr1 = partdefinition.addOrReplaceChild("armr1",
				CubeListBuilder.create().texOffs(49, 88).addBox(0.0F, 0.0F, -2.0F, 11.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -1.0F, -6.0F, 0.0F, -2.6179941F, -0.1745329F));

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(41, 107).addBox(0.0F, -1.0F, -1.0F, 15.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, 2.0F, -1.0F, 0.0F, 0.8552113F, 0.0F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(42, 115).addBox(0.0F, -1.0F, -2.0F, 15.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 2.0F, -1.0F, 0.0F, 2.2689281F, 0.0F));

		PartDefinition clawr1 = partdefinition.addOrReplaceChild("clawr1",
				CubeListBuilder.create().texOffs(100, 85).addBox(-0.5F, -1.0F, -6.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 2.0F, -12.0F, -0.1745329F, 0.4363323F, 0.0F));

		PartDefinition clawr2 = partdefinition.addOrReplaceChild("clawr2",
				CubeListBuilder.create().texOffs(100, 94).addBox(0.0F, 0.0F, -10.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 2.0F, -12.0F, 0.0F, 0.8726646F, 0.0F));

		PartDefinition clawr3 = partdefinition.addOrReplaceChild("clawr3",
				CubeListBuilder.create().texOffs(100, 107).addBox(0.0F, 1.0F, -6.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 2.0F, -12.0F, 0.1745329F, 0.4363323F, 0.0F));

		PartDefinition clawl2 = partdefinition.addOrReplaceChild("clawl2",
				CubeListBuilder.create().texOffs(130, 94).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(21.0F, 2.0F, -12.0F, 0.0F, 2.2689281F, 0.0F));

		PartDefinition clawl3 = partdefinition.addOrReplaceChild("clawl3",
				CubeListBuilder.create().texOffs(130, 109).addBox(0.0F, 1.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(21.0F, 2.0F, -12.0F, -0.1745329F, 2.70526F, 0.0F));

		PartDefinition clawl1 = partdefinition.addOrReplaceChild("clawl1",
				CubeListBuilder.create().texOffs(130, 83).addBox(0.0F, -1.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(21.0F, 2.0F, -12.0F, 0.1745329F, 2.70526F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedAlienModelAnimation.ConvertedAlienModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedAlienModelAnimation.ConvertedAlienModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.torso.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.stomach.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rThigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lThigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lShin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rShin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lShin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rShin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fan.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanl7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanr7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fang1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fang2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fang3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fang4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.clawr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.clawr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.clawr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.clawl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.clawl3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.clawl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
