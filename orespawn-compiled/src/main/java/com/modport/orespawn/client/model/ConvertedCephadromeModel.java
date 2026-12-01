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

public class ConvertedCephadromeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cephadrome_model"), "main");
	private final ModelPart leftfoot;
	private final ModelPart butt;
	private final ModelPart rightfoot;
	private final ModelPart topfin1;
	private final ModelPart topfin2;
	private final ModelPart topfin3;
	private final ModelPart topfin4;
	private final ModelPart leftshoulder;
	private final ModelPart lefwingfin1;
	private final ModelPart tailfin1;
	private final ModelPart tailmembrane2;
	private final ModelPart tailfin2;
	private final ModelPart tailfin4;
	private final ModelPart tailfin3;
	private final ModelPart tailmembrane1;
	private final ModelPart topmem1;
	private final ModelPart topmem2;
	private final ModelPart topmem3;
	private final ModelPart topmem4;
	private final ModelPart neck1;
	private final ModelPart body;
	private final ModelPart chest1;
	private final ModelPart leftleg1;
	private final ModelPart mouth;
	private final ModelPart neck2;
	private final ModelPart head;
	private final ModelPart hammerhead;
	private final ModelPart chest;
	private final ModelPart neck3;
	private final ModelPart tail1;
	private final ModelPart rightleg1;
	private final ModelPart leftleg2;
	private final ModelPart rightleg2;
	private final ModelPart body2;
	private final ModelPart leftleg3;
	private final ModelPart rightleg3;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tailmembrane3;
	private final ModelPart leftwingfin2;
	private final ModelPart leftwingfin3;
	private final ModelPart leftwingfin4;
	private final ModelPart leftwingmembrane;
	private final ModelPart rightshoulder;
	private final ModelPart rightwingfin1;
	private final ModelPart rightwingfin2;
	private final ModelPart rightwingfin3;
	private final ModelPart rightwingfin4;
	private final ModelPart rightwingmembrane;
	private final ModelPart hammerhead2;

	public ConvertedCephadromeModel(ModelPart root) {
		this.root = root;
		this.leftfoot = root.getChild("leftfoot");
		this.butt = root.getChild("butt");
		this.rightfoot = root.getChild("rightfoot");
		this.topfin1 = root.getChild("topfin1");
		this.topfin2 = root.getChild("topfin2");
		this.topfin3 = root.getChild("topfin3");
		this.topfin4 = root.getChild("topfin4");
		this.leftshoulder = root.getChild("leftshoulder");
		this.lefwingfin1 = root.getChild("lefwingfin1");
		this.tailfin1 = root.getChild("tailfin1");
		this.tailmembrane2 = root.getChild("tailmembrane2");
		this.tailfin2 = root.getChild("tailfin2");
		this.tailfin4 = root.getChild("tailfin4");
		this.tailfin3 = root.getChild("tailfin3");
		this.tailmembrane1 = root.getChild("tailmembrane1");
		this.topmem1 = root.getChild("topmem1");
		this.topmem2 = root.getChild("topmem2");
		this.topmem3 = root.getChild("topmem3");
		this.topmem4 = root.getChild("topmem4");
		this.neck1 = root.getChild("neck1");
		this.body = root.getChild("body");
		this.chest1 = root.getChild("chest1");
		this.leftleg1 = root.getChild("leftleg1");
		this.mouth = root.getChild("mouth");
		this.neck2 = root.getChild("neck2");
		this.head = root.getChild("head");
		this.hammerhead = root.getChild("hammerhead");
		this.chest = root.getChild("chest");
		this.neck3 = root.getChild("neck3");
		this.tail1 = root.getChild("tail1");
		this.rightleg1 = root.getChild("rightleg1");
		this.leftleg2 = root.getChild("leftleg2");
		this.rightleg2 = root.getChild("rightleg2");
		this.body2 = root.getChild("body2");
		this.leftleg3 = root.getChild("leftleg3");
		this.rightleg3 = root.getChild("rightleg3");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tailmembrane3 = root.getChild("tailmembrane3");
		this.leftwingfin2 = root.getChild("leftwingfin2");
		this.leftwingfin3 = root.getChild("leftwingfin3");
		this.leftwingfin4 = root.getChild("leftwingfin4");
		this.leftwingmembrane = root.getChild("leftwingmembrane");
		this.rightshoulder = root.getChild("rightshoulder");
		this.rightwingfin1 = root.getChild("rightwingfin1");
		this.rightwingfin2 = root.getChild("rightwingfin2");
		this.rightwingfin3 = root.getChild("rightwingfin3");
		this.rightwingfin4 = root.getChild("rightwingfin4");
		this.rightwingmembrane = root.getChild("rightwingmembrane");
		this.hammerhead2 = root.getChild("hammerhead2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition leftfoot = partdefinition.addOrReplaceChild("leftfoot",
				CubeListBuilder.create().texOffs(41, 194).addBox(-2.0F, 34.0F, -12.0F, 9.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, -14.0F, 17.0F));

		PartDefinition butt = partdefinition.addOrReplaceChild("butt",
				CubeListBuilder.create().texOffs(367, 235).addBox(0.0F, 0.0F, -2.0F, 9.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, -8.0F, 29.0F, -0.8726646F, 0.0F, 0.0F));

		PartDefinition rightfoot = partdefinition.addOrReplaceChild("rightfoot",
				CubeListBuilder.create().texOffs(41, 170).addBox(-7.0F, 34.0F, -12.0F, 9.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, -14.0F, 17.0F));

		PartDefinition topfin1 = partdefinition.addOrReplaceChild("topfin1",
				CubeListBuilder.create().texOffs(64, 112).addBox(-3.0F, -2.0F, -30.0F, 6.0F, 3.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -15.0F, -7.0F, -1.850049F, 0.0F, 0.0F));

		PartDefinition topfin2 = partdefinition.addOrReplaceChild("topfin2",
				CubeListBuilder.create().texOffs(69, 81).addBox(-3.0F, -2.0F, -25.0F, 6.0F, 3.0F, 25.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -15.0F, -2.0F, -2.076942F, 0.0F, 0.0F));

		PartDefinition topfin3 = partdefinition.addOrReplaceChild("topfin3",
				CubeListBuilder.create().texOffs(-1, 140).addBox(-3.0F, -2.0F, -20.0F, 6.0F, 3.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, 3.0F, -2.426008F, 0.0F, 0.0F));

		PartDefinition topfin4 = partdefinition.addOrReplaceChild("topfin4",
				CubeListBuilder.create().texOffs(148, 148).addBox(-3.0F, -2.0F, -10.0F, 6.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -17.0F, 13.0F, -2.635447F, 0.0F, 0.0F));

		PartDefinition leftshoulder = partdefinition.addOrReplaceChild("leftshoulder",
				CubeListBuilder.create().texOffs(144, 236).addBox(0.0F, 0.0F, 1.0F, 6.0F, 8.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -16.0F, -14.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition lefwingfin1 = partdefinition.addOrReplaceChild("lefwingfin1",
				CubeListBuilder.create().texOffs(147, 96).addBox(0.0F, -2.0F, -2.0F, 70.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -12.0F, -11.0F, -0.2617994F, -0.1745329F, 0.0F));

		PartDefinition tailfin1 = partdefinition.addOrReplaceChild("tailfin1",
				CubeListBuilder.create().texOffs(168, 0).addBox(-6.0F, -1.0F, 0.0F, 12.0F, 3.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, 56.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition tailmembrane2 = partdefinition.addOrReplaceChild("tailmembrane2",
				CubeListBuilder.create().texOffs(201, 38).addBox(0.0F, -8.0F, 3.0F, 0.0F, 10.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 56.0F, -0.296706F, 0.0F, 0.0F));

		PartDefinition tailfin2 = partdefinition.addOrReplaceChild("tailfin2",
				CubeListBuilder.create().texOffs(186, 184).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 2.0F, 27.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, 56.0F, -0.1919862F, 0.0F, 0.0F));

		PartDefinition tailfin4 = partdefinition.addOrReplaceChild("tailfin4",
				CubeListBuilder.create().texOffs(186, 137).addBox(-4.0F, 1.0F, 1.0F, 8.0F, 3.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, 56.0F, -0.837758F, 0.0F, 0.0F));

		PartDefinition tailfin3 = partdefinition.addOrReplaceChild("tailfin3",
				CubeListBuilder.create().texOffs(185, 216).addBox(-4.0F, 0.0F, 1.0F, 8.0F, 2.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -5.0F, 57.0F, -0.5759587F, 0.0F, 0.0F));

		PartDefinition tailmembrane1 = partdefinition.addOrReplaceChild("tailmembrane1",
				CubeListBuilder.create().texOffs(245, 38).addBox(0.0F, 0.0F, 4.0F, 0.0F, 11.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, 56.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition topmem1 = partdefinition.addOrReplaceChild("topmem1",
				CubeListBuilder.create().texOffs(25, 0).addBox(0.0F, -25.0F, 0.0F, 0.0F, 24.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -15.0F, -6.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition topmem2 = partdefinition.addOrReplaceChild("topmem2",
				CubeListBuilder.create().texOffs(135, 0).addBox(1.0F, -22.0F, 0.0F, 0.0F, 20.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -15.0F, -2.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition topmem3 = partdefinition.addOrReplaceChild("topmem3",
				CubeListBuilder.create().texOffs(258, 0).addBox(0.0F, -18.0F, 0.0F, 0.0F, 18.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, 3.0F, -0.8901179F, 0.0F, 0.0F));

		PartDefinition topmem4 = partdefinition.addOrReplaceChild("topmem4",
				CubeListBuilder.create().texOffs(282, 0).addBox(0.0F, -9.0F, 0.0F, 0.0F, 9.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -17.0F, 13.0F, -1.117011F, 0.0F, 0.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(404, 235).addBox(-6.0F, -5.0F, -10.0F, 10.0F, 9.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -6.0F, -33.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(28, 220).addBox(-6.0F, -11.0F, -10.0F, 12.0F, 15.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, 3.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition chest1 = partdefinition.addOrReplaceChild("chest1",
				CubeListBuilder.create().texOffs(98, 210).addBox(-3.0F, -4.0F, -2.0F, 10.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -6.0F, -13.0F, 1.029744F, 0.0F, 0.0F));

		PartDefinition leftleg1 = partdefinition.addOrReplaceChild("leftleg1",
				CubeListBuilder.create().texOffs(135, 183).addBox(-1.0F, 0.0F, -4.0F, 7.0F, 18.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -14.0F, 17.0F, -0.5759587F, 0.0F, 0.0F));

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(92, 150).addBox(-7.0F, 1.0F, 3.0F, 14.0F, 15.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -43.0F, -0.8726646F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(152, 110).addBox(-6.0F, -5.0F, -17.0F, 11.0F, 10.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, -10.0F, -19.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(275, 219).addBox(-10.0F, -3.0F, -16.0F, 20.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -43.0F, 0.5061455F, 0.0F, 0.0F));

		PartDefinition hammerhead = partdefinition.addOrReplaceChild("hammerhead",
				CubeListBuilder.create().texOffs(258, 134).addBox(-18.0F, -2.0F, -15.0F, 36.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -43.0F, 0.4537856F, 0.0F, 0.0F));

		PartDefinition chest = partdefinition.addOrReplaceChild("chest",
				CubeListBuilder.create().texOffs(100, 15).addBox(-3.0F, -3.0F, 0.0F, 9.0F, 29.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 0.0F, -5.0F, 1.413717F, 0.0F, 0.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(264, 173).addBox(-6.0F, -5.0F, -16.0F, 12.0F, 11.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -11.0F, -6.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(51, 5).addBox(-5.0F, -6.0F, 0.0F, 10.0F, 13.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -10.0F, 22.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition rightleg1 = partdefinition.addOrReplaceChild("rightleg1",
				CubeListBuilder.create().texOffs(94, 175).addBox(-6.0F, 0.0F, -4.0F, 7.0F, 18.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -14.0F, 17.0F, -0.5759587F, 0.0F, 0.0F));

		PartDefinition leftleg2 = partdefinition.addOrReplaceChild("leftleg2",
				CubeListBuilder.create().texOffs(28, 112).addBox(-1.0F, 6.0F, -17.0F, 7.0F, 12.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -14.0F, 17.0F, 0.9773844F, 0.0F, 0.0F));

		PartDefinition rightleg2 = partdefinition.addOrReplaceChild("rightleg2",
				CubeListBuilder.create().texOffs(32, 90).addBox(-6.0F, 6.0F, -17.0F, 7.0F, 12.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -14.0F, 17.0F, 0.9773844F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(400, 179).addBox(0.0F, 3.0F, 3.0F, 12.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -23.0F, 6.0F, -0.1919862F, 0.0F, 0.0F));

		PartDefinition leftleg3 = partdefinition.addOrReplaceChild("leftleg3",
				CubeListBuilder.create().texOffs(351, 192).addBox(-1.0F, 17.0F, 10.0F, 7.0F, 17.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -14.0F, 17.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition rightleg3 = partdefinition.addOrReplaceChild("rightleg3",
				CubeListBuilder.create().texOffs(323, 192).addBox(-6.0F, 17.0F, 10.0F, 7.0F, 17.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -14.0F, 17.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(51, 55).addBox(-6.0F, -6.0F, 0.0F, 9.0F, 12.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.5F, -7.0F, 35.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(105, 52).addBox(-5.0F, -6.0F, 0.0F, 8.0F, 11.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -5.0F, 48.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition tailmembrane3 = partdefinition.addOrReplaceChild("tailmembrane3",
				CubeListBuilder.create().texOffs(155, 38).addBox(0.0F, -10.0F, 0.0F, 0.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 56.0F, -0.837758F, 0.0F, 0.0F));

		PartDefinition leftwingfin2 = partdefinition.addOrReplaceChild("leftwingfin2",
				CubeListBuilder.create().texOffs(160, 83).addBox(0.0F, -2.0F, 0.0F, 64.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -12.0F, -11.0F, -0.2617994F, -0.4363323F, 0.0F));

		PartDefinition leftwingfin3 = partdefinition.addOrReplaceChild("leftwingfin3",
				CubeListBuilder.create().texOffs(209, 106).addBox(0.0F, -2.0F, 0.0F, 48.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -11.0F, -10.0F, -0.2617994F, -0.7853982F, 0.0F));

		PartDefinition leftwingfin4 = partdefinition.addOrReplaceChild("leftwingfin4",
				CubeListBuilder.create().texOffs(233, 120).addBox(0.0F, 0.0F, 0.0F, 37.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -13.0F, -6.0F, -0.2617994F, -1.186824F, 0.0F));

		PartDefinition leftwingmembrane = partdefinition.addOrReplaceChild("leftwingmembrane",
				CubeListBuilder.create().texOffs(300, 27).addBox(3.0F, 0.0F, 0.0F, 64.0F, 0.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -13.0F, -10.0F, -0.0872665F, -0.1745329F, 0.0F));

		PartDefinition rightshoulder = partdefinition.addOrReplaceChild("rightshoulder",
				CubeListBuilder.create().texOffs(0, 193).addBox(0.0F, 0.0F, 0.0F, 6.0F, 8.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, -16.0F, -13.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition rightwingfin1 = partdefinition.addOrReplaceChild("rightwingfin1",
				CubeListBuilder.create().texOffs(344, 109).addBox(-69.0F, -2.0F, 0.0F, 69.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -12.0F, -13.0F, -0.2617994F, 0.1745329F, 0.0F));

		PartDefinition rightwingfin2 = partdefinition.addOrReplaceChild("rightwingfin2",
				CubeListBuilder.create().texOffs(349, 119).addBox(-63.0F, -2.0F, 0.0F, 64.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -12.0F, -11.0F, -0.2617994F, 0.4363323F, 0.0F));

		PartDefinition rightwingfin3 = partdefinition.addOrReplaceChild("rightwingfin3",
				CubeListBuilder.create().texOffs(368, 128).addBox(-49.0F, 0.0F, 0.0F, 48.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -13.0F, -9.0F, -0.2617994F, 0.7679449F, 0.0F));

		PartDefinition rightwingfin4 = partdefinition.addOrReplaceChild("rightwingfin4",
				CubeListBuilder.create().texOffs(379, 137).addBox(-35.0F, 0.0F, 0.0F, 37.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -13.0F, -6.0F, -0.2617994F, 1.186824F, 0.0F));

		PartDefinition rightwingmembrane = partdefinition.addOrReplaceChild("rightwingmembrane",
				CubeListBuilder.create().texOffs(300, 67).addBox(-67.0F, -1.0F, 0.0F, 64.0F, 0.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -12.0F, -12.0F, -0.0872665F, 0.1745329F, 0.0F));

		PartDefinition hammerhead2 = partdefinition.addOrReplaceChild("hammerhead2",
				CubeListBuilder.create().texOffs(258, 157).addBox(-25.0F, 0.0F, -14.0F, 50.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, -43.0F, 0.4537856F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedCephadromeModelAnimation.ConvertedCephadromeModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.leftfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.butt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topfin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topfin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lefwingfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailmembrane2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailmembrane1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topmem1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topmem2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topmem3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topmem4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chest1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hammerhead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailmembrane3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwingfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwingfin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwingfin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwingmembrane.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwingfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwingfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwingfin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwingfin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwingmembrane.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hammerhead2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
