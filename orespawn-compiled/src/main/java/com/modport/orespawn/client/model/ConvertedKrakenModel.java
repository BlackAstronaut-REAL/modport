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

public class ConvertedKrakenModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_kraken_model"), "main");
	private final ModelPart Lefteye;
	private final ModelPart Backbody;
	private final ModelPart Centerbody;
	private final ModelPart Head;
	private final ModelPart Sucktioncupleft;
	private final ModelPart Finright;
	private final ModelPart Tailbase1;
	private final ModelPart Tail2;
	private final ModelPart Tailtip;
	private final ModelPart Finleft;
	private final ModelPart Frontbody;
	private final ModelPart Mouth1;
	private final ModelPart Tent54;
	private final ModelPart Tent62;
	private final ModelPart Tent63;
	private final ModelPart Tent64;
	private final ModelPart Tent58;
	private final ModelPart Tent66;
	private final ModelPart Tent67;
	private final ModelPart Tent68;
	private final ModelPart Tent28;
	private final ModelPart Tent51;
	private final ModelPart Tent52;
	private final ModelPart Tent53;
	private final ModelPart Tent65;
	private final ModelPart Tent55;
	private final ModelPart Tent56;
	private final ModelPart Tent57;
	private final ModelPart Sucktioncupright;
	private final ModelPart Righteye;
	private final ModelPart Mouth2;
	private final ModelPart Mouth3;
	private final ModelPart Mouth4;
	private final ModelPart Mouth5;
	private final ModelPart Mouth6;
	private final ModelPart Mouth7;
	private final ModelPart Mouth8;
	private final ModelPart Tent61;
	private final ModelPart Tent38;
	private final ModelPart Tent22;
	private final ModelPart Tent23;
	private final ModelPart Tent24;
	private final ModelPart Tent25;
	private final ModelPart Tent26;
	private final ModelPart Tent27;
	private final ModelPart Tooth1;
	private final ModelPart Tent48;
	private final ModelPart Tent32;
	private final ModelPart Tent33;
	private final ModelPart Tent34;
	private final ModelPart Tent35;
	private final ModelPart Tent36;
	private final ModelPart Tent37;
	private final ModelPart Jet;
	private final ModelPart Tent41;
	private final ModelPart Tent42;
	private final ModelPart Tent43;
	private final ModelPart Tent44;
	private final ModelPart Tent45;
	private final ModelPart Tent46;
	private final ModelPart Tent47;
	private final ModelPart Tent21;
	private final ModelPart Tent11;
	private final ModelPart Tent12;
	private final ModelPart Tent13;
	private final ModelPart Tent14;
	private final ModelPart Tent15;
	private final ModelPart Tent16;
	private final ModelPart Tent31;
	private final ModelPart Tent18;
	private final ModelPart Tooth2;
	private final ModelPart Tooth3;
	private final ModelPart Tooth4;
	private final ModelPart Tooth5;
	private final ModelPart Tooth6;
	private final ModelPart Tooth7;
	private final ModelPart Tooth8;
	private final ModelPart Tooth9;
	private final ModelPart Tooth10;
	private final ModelPart Tooth11;
	private final ModelPart Tooth12;
	private final ModelPart Tooth13;
	private final ModelPart Tooth14;
	private final ModelPart Tooth15;
	private final ModelPart Tooth16;
	private final ModelPart Tooth17;
	private final ModelPart Tooth18;
	private final ModelPart Tooth19;
	private final ModelPart Tooth20;
	private final ModelPart Tooth21;
	private final ModelPart Tooth22;
	private final ModelPart Tooth23;
	private final ModelPart Tooth24;
	private final ModelPart Tooth25;
	private final ModelPart Tooth26;
	private final ModelPart Tooth27;
	private final ModelPart Tooth28;
	private final ModelPart Tooth29;
	private final ModelPart Tooth30;
	private final ModelPart Tooth31;
	private final ModelPart Tooth32;
	private final ModelPart Tooth33;
	private final ModelPart Tooth34;
	private final ModelPart Tooth35;
	private final ModelPart Tooth36;
	private final ModelPart Tooth37;
	private final ModelPart Tooth38;
	private final ModelPart Tooth39;
	private final ModelPart Tooth40;
	private final ModelPart Tooth41;
	private final ModelPart Tent17;

	public ConvertedKrakenModel(ModelPart root) {
		this.root = root;
		this.Lefteye = root.getChild("Lefteye");
		this.Backbody = root.getChild("Backbody");
		this.Centerbody = root.getChild("Centerbody");
		this.Head = root.getChild("Head");
		this.Sucktioncupleft = root.getChild("Sucktioncupleft");
		this.Finright = root.getChild("Finright");
		this.Tailbase1 = root.getChild("Tailbase1");
		this.Tail2 = root.getChild("Tail2");
		this.Tailtip = root.getChild("Tailtip");
		this.Finleft = root.getChild("Finleft");
		this.Frontbody = root.getChild("Frontbody");
		this.Mouth1 = root.getChild("Mouth1");
		this.Tent54 = root.getChild("Tent54");
		this.Tent62 = root.getChild("Tent62");
		this.Tent63 = root.getChild("Tent63");
		this.Tent64 = root.getChild("Tent64");
		this.Tent58 = root.getChild("Tent58");
		this.Tent66 = root.getChild("Tent66");
		this.Tent67 = root.getChild("Tent67");
		this.Tent68 = root.getChild("Tent68");
		this.Tent28 = root.getChild("Tent28");
		this.Tent51 = root.getChild("Tent51");
		this.Tent52 = root.getChild("Tent52");
		this.Tent53 = root.getChild("Tent53");
		this.Tent65 = root.getChild("Tent65");
		this.Tent55 = root.getChild("Tent55");
		this.Tent56 = root.getChild("Tent56");
		this.Tent57 = root.getChild("Tent57");
		this.Sucktioncupright = root.getChild("Sucktioncupright");
		this.Righteye = root.getChild("Righteye");
		this.Mouth2 = root.getChild("Mouth2");
		this.Mouth3 = root.getChild("Mouth3");
		this.Mouth4 = root.getChild("Mouth4");
		this.Mouth5 = root.getChild("Mouth5");
		this.Mouth6 = root.getChild("Mouth6");
		this.Mouth7 = root.getChild("Mouth7");
		this.Mouth8 = root.getChild("Mouth8");
		this.Tent61 = root.getChild("Tent61");
		this.Tent38 = root.getChild("Tent38");
		this.Tent22 = root.getChild("Tent22");
		this.Tent23 = root.getChild("Tent23");
		this.Tent24 = root.getChild("Tent24");
		this.Tent25 = root.getChild("Tent25");
		this.Tent26 = root.getChild("Tent26");
		this.Tent27 = root.getChild("Tent27");
		this.Tooth1 = root.getChild("Tooth1");
		this.Tent48 = root.getChild("Tent48");
		this.Tent32 = root.getChild("Tent32");
		this.Tent33 = root.getChild("Tent33");
		this.Tent34 = root.getChild("Tent34");
		this.Tent35 = root.getChild("Tent35");
		this.Tent36 = root.getChild("Tent36");
		this.Tent37 = root.getChild("Tent37");
		this.Jet = root.getChild("Jet");
		this.Tent41 = root.getChild("Tent41");
		this.Tent42 = root.getChild("Tent42");
		this.Tent43 = root.getChild("Tent43");
		this.Tent44 = root.getChild("Tent44");
		this.Tent45 = root.getChild("Tent45");
		this.Tent46 = root.getChild("Tent46");
		this.Tent47 = root.getChild("Tent47");
		this.Tent21 = root.getChild("Tent21");
		this.Tent11 = root.getChild("Tent11");
		this.Tent12 = root.getChild("Tent12");
		this.Tent13 = root.getChild("Tent13");
		this.Tent14 = root.getChild("Tent14");
		this.Tent15 = root.getChild("Tent15");
		this.Tent16 = root.getChild("Tent16");
		this.Tent31 = root.getChild("Tent31");
		this.Tent18 = root.getChild("Tent18");
		this.Tooth2 = root.getChild("Tooth2");
		this.Tooth3 = root.getChild("Tooth3");
		this.Tooth4 = root.getChild("Tooth4");
		this.Tooth5 = root.getChild("Tooth5");
		this.Tooth6 = root.getChild("Tooth6");
		this.Tooth7 = root.getChild("Tooth7");
		this.Tooth8 = root.getChild("Tooth8");
		this.Tooth9 = root.getChild("Tooth9");
		this.Tooth10 = root.getChild("Tooth10");
		this.Tooth11 = root.getChild("Tooth11");
		this.Tooth12 = root.getChild("Tooth12");
		this.Tooth13 = root.getChild("Tooth13");
		this.Tooth14 = root.getChild("Tooth14");
		this.Tooth15 = root.getChild("Tooth15");
		this.Tooth16 = root.getChild("Tooth16");
		this.Tooth17 = root.getChild("Tooth17");
		this.Tooth18 = root.getChild("Tooth18");
		this.Tooth19 = root.getChild("Tooth19");
		this.Tooth20 = root.getChild("Tooth20");
		this.Tooth21 = root.getChild("Tooth21");
		this.Tooth22 = root.getChild("Tooth22");
		this.Tooth23 = root.getChild("Tooth23");
		this.Tooth24 = root.getChild("Tooth24");
		this.Tooth25 = root.getChild("Tooth25");
		this.Tooth26 = root.getChild("Tooth26");
		this.Tooth27 = root.getChild("Tooth27");
		this.Tooth28 = root.getChild("Tooth28");
		this.Tooth29 = root.getChild("Tooth29");
		this.Tooth30 = root.getChild("Tooth30");
		this.Tooth31 = root.getChild("Tooth31");
		this.Tooth32 = root.getChild("Tooth32");
		this.Tooth33 = root.getChild("Tooth33");
		this.Tooth34 = root.getChild("Tooth34");
		this.Tooth35 = root.getChild("Tooth35");
		this.Tooth36 = root.getChild("Tooth36");
		this.Tooth37 = root.getChild("Tooth37");
		this.Tooth38 = root.getChild("Tooth38");
		this.Tooth39 = root.getChild("Tooth39");
		this.Tooth40 = root.getChild("Tooth40");
		this.Tooth41 = root.getChild("Tooth41");
		this.Tent17 = root.getChild("Tent17");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Lefteye = partdefinition.addOrReplaceChild("Lefteye",
				CubeListBuilder.create().texOffs(56, 458).addBox(0.0F, -8.0F, -12.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offset(20.0F, 6.0F, 0.0F));

		PartDefinition Backbody = partdefinition.addOrReplaceChild("Backbody",
				CubeListBuilder.create().texOffs(320, 272).addBox(-24.0F, -24.0F, 0.0F, 48.0F, 48.0F, 48.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 118.0F));

		PartDefinition Centerbody = partdefinition.addOrReplaceChild("Centerbody",
				CubeListBuilder.create().texOffs(320, 176).addBox(-24.0F, -24.0F, -24.0F, 48.0F, 48.0F, 48.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 94.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(336, 0).addBox(-20.0F, -20.0F, -40.0F, 40.0F, 40.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 22.0F));

		PartDefinition Sucktioncupleft = partdefinition.addOrReplaceChild("Sucktioncupleft",
				CubeListBuilder.create().texOffs(80, 84).addBox(-8.0F, -4.0F, -32.0F, 16.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, 4.0F, -246.0F, 0.3490659F, 0.2617994F, 0.0F));

		PartDefinition Finright = partdefinition.addOrReplaceChild("Finright",
				CubeListBuilder.create().texOffs(0, 329).addBox(-40.0F, -8.0F, -32.0F, 40.0F, 12.0F, 104.0F, new CubeDeformation(0.0F)), PartPose.offset(-12.0F, 9.0F, 173.0F));

		PartDefinition Tailbase1 = partdefinition.addOrReplaceChild("Tailbase1",
				CubeListBuilder.create().texOffs(368, 368).addBox(-20.0F, -20.0F, 0.0F, 40.0F, 40.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 165.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(384, 440).addBox(-16.0F, -16.0F, 0.0F, 32.0F, 32.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 197.0F));

		PartDefinition Tailtip = partdefinition.addOrReplaceChild("Tailtip",
				CubeListBuilder.create().texOffs(272, 457).addBox(-12.0F, -12.0F, 0.0F, 24.0F, 24.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 229.0F));

		PartDefinition Finleft = partdefinition.addOrReplaceChild("Finleft",
				CubeListBuilder.create().texOffs(0, 201).addBox(0.0F, -8.0F, -32.0F, 40.0F, 12.0F, 104.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 9.0F, 173.0F));

		PartDefinition Frontbody = partdefinition.addOrReplaceChild("Frontbody",
				CubeListBuilder.create().texOffs(320, 80).addBox(-20.0F, -20.0F, -47.0F, 48.0F, 48.0F, 48.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 2.0F, 69.0F));

		PartDefinition Mouth1 = partdefinition.addOrReplaceChild("Mouth1",
				CubeListBuilder.create().texOffs(232, 160).addBox(-2.0F, -8.0F, -24.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, 2.0F, -14.0F, -0.3839724F, -0.3839724F, -0.7853982F));

		PartDefinition Tent54 = partdefinition.addOrReplaceChild("Tent54",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(37.0F, -21.0F, -101.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent62 = partdefinition.addOrReplaceChild("Tent62",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, -16.0F, -43.0F, -0.2617994F, 0.3490659F, 0.0F));

		PartDefinition Tent63 = partdefinition.addOrReplaceChild("Tent63",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-31.0F, -24.0F, -69.5332947F, -0.0872665F, 0.1745329F, 0.0F));

		PartDefinition Tent64 = partdefinition.addOrReplaceChild("Tent64",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, -27.0F, -98.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent58 = partdefinition.addOrReplaceChild("Tent58",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -6.0F, -218.0F, 0.3490659F, 0.2617994F, 0.0F));

		PartDefinition Tent66 = partdefinition.addOrReplaceChild("Tent66",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-31.0F, -21.0F, -160.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent67 = partdefinition.addOrReplaceChild("Tent67",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-28.0F, -18.0F, -191.0F, 0.2617994F, -0.1745329F, 0.0F));

		PartDefinition Tent68 = partdefinition.addOrReplaceChild("Tent68",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-23.0F, -10.0F, -219.0F, 0.3490659F, -0.2617994F, 0.0F));

		PartDefinition Tent28 = partdefinition.addOrReplaceChild("Tent28",
				CubeListBuilder.create().texOffs(0, 57).addBox(-1.0F, -1.0F, -32.0F, 1.0F, 1.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 80.0F, -217.0F, 0.0872665F, -0.1745329F, 0.0F));

		PartDefinition Tent51 = partdefinition.addOrReplaceChild("Tent51",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -8.0F, -15.0F, -0.2617994F, -0.2617994F, 0.0F));

		PartDefinition Tent52 = partdefinition.addOrReplaceChild("Tent52",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(22.0F, -16.0F, -44.0F, -0.2617994F, -0.3490659F, -0.0523599F));

		PartDefinition Tent53 = partdefinition.addOrReplaceChild("Tent53",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -24.0F, -71.0F, 0.0872665F, -0.1745329F, 0.0F));

		PartDefinition Tent65 = partdefinition.addOrReplaceChild("Tent65",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-34.0F, -24.0F, -129.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent55 = partdefinition.addOrReplaceChild("Tent55",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -19.0F, -129.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent56 = partdefinition.addOrReplaceChild("Tent56",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(42.0F, -16.0F, -159.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent57 = partdefinition.addOrReplaceChild("Tent57",
				CubeListBuilder.create().texOffs(80, 124).addBox(-2.0F, -2.0F, -32.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(45.0F, -14.0F, -189.0F, 0.2617994F, 0.1745329F, 0.0F));

		PartDefinition Sucktioncupright = partdefinition.addOrReplaceChild("Sucktioncupright",
				CubeListBuilder.create().texOffs(80, 84).addBox(-8.0F, -4.0F, -32.0F, 16.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 0.0F, -246.0F, 0.3490659F, -0.2617994F, 0.0F));

		PartDefinition Righteye = partdefinition.addOrReplaceChild("Righteye",
				CubeListBuilder.create().texOffs(0, 458).addBox(-4.0F, -8.0F, -12.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offset(-20.0F, 6.0F, 0.0F));

		PartDefinition Mouth2 = partdefinition.addOrReplaceChild("Mouth2",
				CubeListBuilder.create().texOffs(232, 92).addBox(-2.0F, -8.0F, -24.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 2.0F, -14.0F, -0.3839724F, 0.3839724F, 0.7853982F));

		PartDefinition Mouth3 = partdefinition.addOrReplaceChild("Mouth3",
				CubeListBuilder.create().texOffs(232, 12).addBox(-2.0F, -8.0F, -24.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 18.0F, -14.0F, 0.3839724F, 0.3839724F, -0.8004762F));

		PartDefinition Mouth4 = partdefinition.addOrReplaceChild("Mouth4",
				CubeListBuilder.create().texOffs(288, 427).addBox(-8.0F, -2.0F, -24.0F, 16.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 21.0F, -14.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition Mouth5 = partdefinition.addOrReplaceChild("Mouth5",
				CubeListBuilder.create().texOffs(288, 387).addBox(-2.0F, -8.0F, -24.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, 18.0F, -14.0F, 0.3839724F, -0.3839724F, 0.7853982F));

		PartDefinition Mouth6 = partdefinition.addOrReplaceChild("Mouth6",
				CubeListBuilder.create().texOffs(175, 160).addBox(-2.0F, -8.0F, -24.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 9.0F, -14.0F, 0.0F, -0.3839724F, 0.0F));

		PartDefinition Mouth7 = partdefinition.addOrReplaceChild("Mouth7",
				CubeListBuilder.create().texOffs(232, 52).addBox(-2.0F, -8.0F, -24.0F, 4.0F, 16.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 9.0F, -14.0F, 0.0F, 0.3839724F, 0.0F));

		PartDefinition Mouth8 = partdefinition.addOrReplaceChild("Mouth8",
				CubeListBuilder.create().texOffs(232, 132).addBox(-8.0F, -2.0F, -24.0F, 16.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -14.0F, -0.3839724F, 0.0F, 0.0F));

		PartDefinition Tent61 = partdefinition.addOrReplaceChild("Tent61",
				CubeListBuilder.create().texOffs(80, 161).addBox(-4.0F, -4.0F, -32.0F, 8.0F, 8.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, -8.0F, -15.0F, -0.2617994F, 0.2617994F, 0.0F));

		PartDefinition Tent38 = partdefinition.addOrReplaceChild("Tent38",
				CubeListBuilder.create().texOffs(0, 57).addBox(0.0F, 0.0F, -32.0F, 1.0F, 1.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(57.0F, 69.0F, -217.0F));

		PartDefinition Tent22 = partdefinition.addOrReplaceChild("Tent22",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 30.0F, -43.0F, 0.2617994F, 0.1745329F, 0.0F));

		PartDefinition Tent23 = partdefinition.addOrReplaceChild("Tent23",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-26.0F, 38.0F, -71.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tent24 = partdefinition.addOrReplaceChild("Tent24",
				CubeListBuilder.create().texOffs(0, 125).addBox(-3.0F, -3.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-26.0F, 49.0F, -101.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tent25 = partdefinition.addOrReplaceChild("Tent25",
				CubeListBuilder.create().texOffs(0, 125).addBox(-3.0F, -3.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-26.0F, 59.0F, -129.0F, 0.2617994F, -0.0872665F, 0.0F));

		PartDefinition Tent26 = partdefinition.addOrReplaceChild("Tent26",
				CubeListBuilder.create().texOffs(0, 90).addBox(-2.0F, -2.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-24.0F, 67.0F, -158.0F, 0.2617994F, -0.0872665F, 0.0F));

		PartDefinition Tent27 = partdefinition.addOrReplaceChild("Tent27",
				CubeListBuilder.create().texOffs(0, 90).addBox(-2.0F, -2.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-22.0F, 75.0F, -187.0F, 0.1745329F, -0.1745329F, 0.0F));

		PartDefinition Tooth1 = partdefinition.addOrReplaceChild("Tooth1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 23.0F, -29.0F, -0.1745329F, -0.3490659F, 0.0F));

		PartDefinition Tent48 = partdefinition.addOrReplaceChild("Tent48",
				CubeListBuilder.create().texOffs(0, 57).addBox(0.0F, 0.0F, -32.0F, 1.0F, 1.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(82.0F, 25.0F, -212.0F, 0.0872665F, 0.2617994F, 0.0F));

		PartDefinition Tent32 = partdefinition.addOrReplaceChild("Tent32",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(24.0F, 30.0F, -44.0F, 0.2617994F, -0.3490659F, 0.0F));

		PartDefinition Tent33 = partdefinition.addOrReplaceChild("Tent33",
				CubeListBuilder.create().texOffs(0, 161).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(34.0F, 38.0F, -72.0F, 0.3490659F, -0.2617994F, 0.0F));

		PartDefinition Tent34 = partdefinition.addOrReplaceChild("Tent34",
				CubeListBuilder.create().texOffs(0, 125).addBox(-2.0F, -2.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(41.0F, 48.0F, -100.0F, 0.2617994F, -0.2617994F, 0.0F));

		PartDefinition Tent35 = partdefinition.addOrReplaceChild("Tent35",
				CubeListBuilder.create().texOffs(0, 125).addBox(-2.0F, -2.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(49.0F, 56.0F, -128.0F, 0.1745329F, -0.1745329F, 0.0F));

		PartDefinition Tent36 = partdefinition.addOrReplaceChild("Tent36",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 61.0F, -157.0F, 0.1745329F, -0.0872665F, 0.0F));

		PartDefinition Tent37 = partdefinition.addOrReplaceChild("Tent37",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(57.0F, 66.0F, -186.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition Jet = partdefinition.addOrReplaceChild("Jet",
				CubeListBuilder.create().texOffs(80, 42).addBox(-5.0F, -5.0F, -32.0F, 10.0F, 10.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 26.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tent41 = partdefinition.addOrReplaceChild("Tent41",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(16.0F, 7.0F, -15.0F, 0.0872665F, -0.4363323F, 0.0F));

		PartDefinition Tent42 = partdefinition.addOrReplaceChild("Tent42",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(28.0F, 9.0F, -42.0F, 0.0872665F, -0.5235988F, 0.0F));

		PartDefinition Tent43 = partdefinition.addOrReplaceChild("Tent43",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(43.0F, 12.0F, -69.0F, 0.0872665F, -0.6108652F, 0.0F));

		PartDefinition Tent44 = partdefinition.addOrReplaceChild("Tent44",
				CubeListBuilder.create().texOffs(0, 125).addBox(-2.0F, -2.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(60.0F, 14.0F, -95.0F, 0.0872665F, -0.4363323F, 0.0F));

		PartDefinition Tent45 = partdefinition.addOrReplaceChild("Tent45",
				CubeListBuilder.create().texOffs(0, 125).addBox(-2.0F, -2.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(73.0F, 17.0F, -123.0F, 0.0872665F, -0.2617994F, 0.0F));

		PartDefinition Tent46 = partdefinition.addOrReplaceChild("Tent46",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(81.0F, 20.0F, -152.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition Tent47 = partdefinition.addOrReplaceChild("Tent47",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(84.0F, 23.0F, -182.0F, 0.0872665F, 0.0872665F, 0.0F));

		PartDefinition Tent21 = partdefinition.addOrReplaceChild("Tent21",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 22.0F, -15.0F, 0.2617994F, 0.2617994F, 0.0F));

		PartDefinition Tent11 = partdefinition.addOrReplaceChild("Tent11",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 7.0F, -15.0F, 0.0872665F, 0.4363323F, 0.0F));

		PartDefinition Tent12 = partdefinition.addOrReplaceChild("Tent12",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-26.0F, 10.0F, -42.0F, 0.0872665F, 0.3490659F, 0.0F));

		PartDefinition Tent13 = partdefinition.addOrReplaceChild("Tent13",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 13.0F, -70.0F, 0.0872665F, 0.2617994F, 0.0F));

		PartDefinition Tent14 = partdefinition.addOrReplaceChild("Tent14",
				CubeListBuilder.create().texOffs(0, 125).addBox(-2.0F, -2.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-44.0F, 15.0F, -98.0F, 0.0872665F, 0.4363323F, 0.0F));

		PartDefinition Tent15 = partdefinition.addOrReplaceChild("Tent15",
				CubeListBuilder.create().texOffs(0, 125).addBox(-2.0F, -2.0F, -32.0F, 5.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-57.0F, 18.0F, -127.0F, 0.0872665F, 0.2617994F, 0.0F));

		PartDefinition Tent16 = partdefinition.addOrReplaceChild("Tent16",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-65.0F, 21.0F, -156.0F, 0.0872665F, 0.0872665F, 0.0F));

		PartDefinition Tent31 = partdefinition.addOrReplaceChild("Tent31",
				CubeListBuilder.create().texOffs(0, 162).addBox(-4.0F, -4.0F, -32.0F, 7.0F, 7.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(16.0F, 22.0F, -15.0F, 0.2617994F, -0.2617994F, 0.0F));

		PartDefinition Tent18 = partdefinition.addOrReplaceChild("Tent18",
				CubeListBuilder.create().texOffs(0, 57).addBox(-1.0F, -1.0F, -32.0F, 1.0F, 1.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, 27.0F, -217.0F, 0.0872665F, -0.1745329F, 0.0F));

		PartDefinition Tooth2 = partdefinition.addOrReplaceChild("Tooth2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 24.0F, -27.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth3 = partdefinition.addOrReplaceChild("Tooth3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 24.0F, -27.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth4 = partdefinition.addOrReplaceChild("Tooth4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 24.0F, -27.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth5 = partdefinition.addOrReplaceChild("Tooth5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 24.0F, -27.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth6 = partdefinition.addOrReplaceChild("Tooth6",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 24.0F, -27.0F, -0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth7 = partdefinition.addOrReplaceChild("Tooth7",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 23.0F, -28.0F, -0.3490659F, 0.1745329F, 0.0F));

		PartDefinition Tooth8 = partdefinition.addOrReplaceChild("Tooth8",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 21.0F, -29.0F, -0.3490659F, 0.1745329F, 0.0F));

		PartDefinition Tooth9 = partdefinition.addOrReplaceChild("Tooth9",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 20.0F, -28.0F, -0.3490659F, 0.1745329F, 0.0F));

		PartDefinition Tooth10 = partdefinition.addOrReplaceChild("Tooth10",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, 19.0F, -28.0F, -0.3490659F, 0.1745329F, 0.0F));

		PartDefinition Tooth11 = partdefinition.addOrReplaceChild("Tooth11",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 14.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth12 = partdefinition.addOrReplaceChild("Tooth12",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 12.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth13 = partdefinition.addOrReplaceChild("Tooth13",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 10.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth14 = partdefinition.addOrReplaceChild("Tooth14",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 8.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth15 = partdefinition.addOrReplaceChild("Tooth15",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 6.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth16 = partdefinition.addOrReplaceChild("Tooth16",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 4.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth17 = partdefinition.addOrReplaceChild("Tooth17",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 2.0F, -30.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Tooth18 = partdefinition.addOrReplaceChild("Tooth18",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -1.0F, -32.0F, 0.1745329F, 0.3490659F, 0.0F));

		PartDefinition Tooth19 = partdefinition.addOrReplaceChild("Tooth19",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, -3.0F, -32.0F, 0.1745329F, 0.3490659F, 0.0F));

		PartDefinition Tooth20 = partdefinition.addOrReplaceChild("Tooth20",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -5.0F, -32.0F, 0.1745329F, 0.3490659F, 0.0F));

		PartDefinition Tooth21 = partdefinition.addOrReplaceChild("Tooth21",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -5.0F, -32.0F, 0.1745329F, 0.3490659F, 0.0F));

		PartDefinition Tooth22 = partdefinition.addOrReplaceChild("Tooth22",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -7.0F, -32.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth23 = partdefinition.addOrReplaceChild("Tooth23",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -7.0F, -32.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth24 = partdefinition.addOrReplaceChild("Tooth24",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -7.0F, -32.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth25 = partdefinition.addOrReplaceChild("Tooth25",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -7.0F, -32.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth26 = partdefinition.addOrReplaceChild("Tooth26",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -7.0F, -32.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth27 = partdefinition.addOrReplaceChild("Tooth27",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -7.0F, -32.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition Tooth28 = partdefinition.addOrReplaceChild("Tooth28",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -32.0F, 0.3490659F, -0.1745329F, 0.0F));

		PartDefinition Tooth29 = partdefinition.addOrReplaceChild("Tooth29",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, -4.0F, -32.0F, 0.3490659F, -0.1745329F, 0.0F));

		PartDefinition Tooth30 = partdefinition.addOrReplaceChild("Tooth30",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -2.0F, -32.0F, 0.3490659F, -0.1745329F, 0.0F));

		PartDefinition Tooth31 = partdefinition.addOrReplaceChild("Tooth31",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 0.0F, -32.0F, 0.3490659F, -0.1745329F, 0.0F));

		PartDefinition Tooth32 = partdefinition.addOrReplaceChild("Tooth32",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 4.0F, -32.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Tooth33 = partdefinition.addOrReplaceChild("Tooth33",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 6.0F, -32.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Tooth34 = partdefinition.addOrReplaceChild("Tooth34",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 8.0F, -32.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Tooth35 = partdefinition.addOrReplaceChild("Tooth35",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 10.0F, -32.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Tooth36 = partdefinition.addOrReplaceChild("Tooth36",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 12.0F, -32.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Tooth37 = partdefinition.addOrReplaceChild("Tooth37",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 14.0F, -32.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Tooth38 = partdefinition.addOrReplaceChild("Tooth38",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, 18.0F, -30.0F, -0.1745329F, -0.3490659F, 0.0F));

		PartDefinition Tooth39 = partdefinition.addOrReplaceChild("Tooth39",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, 20.0F, -30.0F, -0.1745329F, -0.3490659F, 0.0F));

		PartDefinition Tooth40 = partdefinition.addOrReplaceChild("Tooth40",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 22.0F, -30.0F, -0.1745329F, -0.3490659F, 0.0F));

		PartDefinition Tooth41 = partdefinition.addOrReplaceChild("Tooth41",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, -8.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 23.0F, -29.0F, -0.1745329F, -0.3490659F, 0.0F));

		PartDefinition Tent17 = partdefinition.addOrReplaceChild("Tent17",
				CubeListBuilder.create().texOffs(0, 90).addBox(-1.0F, -1.0F, -32.0F, 3.0F, 3.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-68.0F, 24.0F, -187.0F, 0.0872665F, -0.1745329F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedKrakenModelAnimation.ConvertedKrakenModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Lefteye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Backbody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Centerbody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Sucktioncupleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Finright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailbase1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailtip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Finleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Frontbody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent54.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent62.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent63.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent64.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent58.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent66.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent67.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent68.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent28.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent51.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent52.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent53.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent65.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent55.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent56.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent57.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Sucktioncupright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Righteye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent61.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent38.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent24.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent25.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent26.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent27.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent48.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent33.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent34.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent35.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent36.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent37.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Jet.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent41.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent42.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent43.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent44.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent45.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent46.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent47.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent31.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth24.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth25.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth26.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth27.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth28.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth29.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth30.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth31.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth33.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth34.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth35.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth36.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth37.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth38.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth39.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth40.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth41.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tent17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
