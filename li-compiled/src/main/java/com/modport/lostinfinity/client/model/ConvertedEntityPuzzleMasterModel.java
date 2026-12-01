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

public class ConvertedEntityPuzzleMasterModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_puzzle_master_model"), "main");
	private final ModelPart Glass;
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart RightArm;
	private final ModelPart RightArm_r1;
	private final ModelPart ChainLantern;
	private final ModelPart Orb;
	private final ModelPart LeftArm;
	private final ModelPart Shield;
	private final ModelPart Shield2;
	private final ModelPart RightLeg;
	private final ModelPart LeftLeg;
	private final ModelPart Head2;
	private final ModelPart Body2;
	private final ModelPart RightArm2;
	private final ModelPart RightArm_r2;
	private final ModelPart ChainLantern2;
	private final ModelPart Orb2;
	private final ModelPart LeftArm2;
	private final ModelPart Shield3;
	private final ModelPart Shield4;
	private final ModelPart RightLeg2;
	private final ModelPart LeftLeg2;
	private final ModelPart Head3;
	private final ModelPart Body3;
	private final ModelPart RightArm3;
	private final ModelPart RightArm_r3;
	private final ModelPart ChainLantern3;
	private final ModelPart Orb3;
	private final ModelPart LeftArm3;
	private final ModelPart Shield5;
	private final ModelPart Shield6;
	private final ModelPart RightLeg3;
	private final ModelPart LeftLeg3;

	public ConvertedEntityPuzzleMasterModel(ModelPart root) {
		this.root = root;
		this.Glass = root.getChild("Glass");
		this.Head = root.getChild("Head");
		this.Body = root.getChild("Body");
		this.RightArm = root.getChild("RightArm");
		this.RightArm_r1 = this.RightArm.getChild("RightArm_r1");
		this.ChainLantern = this.RightArm.getChild("ChainLantern");
		this.Orb = this.ChainLantern.getChild("Orb");
		this.LeftArm = root.getChild("LeftArm");
		this.Shield = this.LeftArm.getChild("Shield");
		this.Shield2 = this.LeftArm.getChild("Shield2");
		this.RightLeg = root.getChild("RightLeg");
		this.LeftLeg = root.getChild("LeftLeg");
		this.Head2 = root.getChild("Head2");
		this.Body2 = root.getChild("Body2");
		this.RightArm2 = root.getChild("RightArm2");
		this.RightArm_r2 = this.RightArm2.getChild("RightArm_r2");
		this.ChainLantern2 = this.RightArm2.getChild("ChainLantern2");
		this.Orb2 = this.ChainLantern2.getChild("Orb2");
		this.LeftArm2 = root.getChild("LeftArm2");
		this.Shield3 = this.LeftArm2.getChild("Shield3");
		this.Shield4 = this.LeftArm2.getChild("Shield4");
		this.RightLeg2 = root.getChild("RightLeg2");
		this.LeftLeg2 = root.getChild("LeftLeg2");
		this.Head3 = root.getChild("Head3");
		this.Body3 = root.getChild("Body3");
		this.RightArm3 = root.getChild("RightArm3");
		this.RightArm_r3 = this.RightArm3.getChild("RightArm_r3");
		this.ChainLantern3 = this.RightArm3.getChild("ChainLantern3");
		this.Orb3 = this.ChainLantern3.getChild("Orb3");
		this.LeftArm3 = root.getChild("LeftArm3");
		this.Shield5 = this.LeftArm3.getChild("Shield5");
		this.Shield6 = this.LeftArm3.getChild("Shield6");
		this.RightLeg3 = root.getChild("RightLeg3");
		this.LeftLeg3 = root.getChild("LeftLeg3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Glass = partdefinition.addOrReplaceChild("Glass",
				CubeListBuilder.create().texOffs(110, 28).addBox(-4.0F, -7.0F, -6.0F, 8.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -9.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(2, 1).addBox(4.0F, -7.0F, -6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(27, 0).addBox(4.0F, -7.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(27, 0).addBox(-5.0F, -7.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(39, 16).addBox(-5.0F, -5.0F, -5.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(39, 16).addBox(4.0F, -5.0F, -5.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(2, 1).addBox(-5.0F, -7.0F, -6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(34, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -33.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(70, 29).addBox(-4.0F, 10.0F, -2.0F, 8.0F, 3.0F, 4.0F, new CubeDeformation(0.2F)).texOffs(17, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 17.0F, 4.0F, new CubeDeformation(0.3F)), PartPose.offset(0.0F, -33.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create(), PartPose.offset(-5.0F, -31.0F, 0.0F));

		PartDefinition RightArm_r1 = RightArm.addOrReplaceChild("RightArm_r1",
				CubeListBuilder.create().texOffs(0, 18).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(67, 4).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.1F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition ChainLantern = RightArm.addOrReplaceChild("ChainLantern",
				CubeListBuilder.create().texOffs(86, 0).addBox(-2.5F, -2.5F, -4.0F, 5.0F, 19.0F, 8.0F, new CubeDeformation(-2.0F)).texOffs(44, 24).addBox(-2.5F, 14.5F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, -0.5F, -11.0F));

		PartDefinition Orb = ChainLantern.addOrReplaceChild("Orb",
				CubeListBuilder.create().texOffs(48, 16).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 0.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(0, 18).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(67, 4).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(5.0F, -31.0F, 0.0F));

		PartDefinition Shield = LeftArm.addOrReplaceChild("Shield",
				CubeListBuilder.create().texOffs(62, 21).addBox(-1.0F, -7.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 21).addBox(-1.0F, -2.0F, 3.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 21).addBox(-1.0F, -2.0F, -7.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 21).addBox(-1.0F, 3.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition Shield2 = LeftArm.addOrReplaceChild("Shield2",
				CubeListBuilder.create().texOffs(43, 25).addBox(0.0F, -11.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 25).addBox(0.0F, 9.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 25).addBox(0.0F, -1.0F, -11.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 25).addBox(0.0F, -1.0F, 9.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(112, 0).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 21.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, -21.0F, 0.0F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(112, 0).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 21.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, -21.0F, 0.0F));

		PartDefinition Head2 = partdefinition.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(0, 44).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(2, 45).addBox(4.0F, -7.0F, -6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(27, 44).addBox(4.0F, -7.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(27, 44).addBox(-5.0F, -7.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(39, 60).addBox(-5.0F, -5.0F, -5.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(39, 60).addBox(4.0F, -5.0F, -5.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(2, 45).addBox(-5.0F, -7.0F, -6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(34, 44).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -33.0F, 0.0F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(70, 73).addBox(-4.0F, 10.0F, -2.0F, 8.0F, 3.0F, 4.0F, new CubeDeformation(0.2F)).texOffs(17, 60).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 17.0F, 4.0F, new CubeDeformation(0.3F)), PartPose.offset(0.0F, -33.0F, 0.0F));

		PartDefinition RightArm2 = partdefinition.addOrReplaceChild("RightArm2",
				CubeListBuilder.create(), PartPose.offset(-5.0F, -31.0F, 0.0F));

		PartDefinition RightArm_r2 = RightArm2.addOrReplaceChild("RightArm_r2",
				CubeListBuilder.create().texOffs(0, 62).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(67, 48).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.1F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition ChainLantern2 = RightArm2.addOrReplaceChild("ChainLantern2",
				CubeListBuilder.create().texOffs(86, 44).addBox(-2.5F, -2.5F, -4.0F, 5.0F, 19.0F, 8.0F, new CubeDeformation(-2.0F)).texOffs(44, 68).addBox(-2.5F, 14.5F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, -0.5F, -11.0F));

		PartDefinition Orb2 = ChainLantern2.addOrReplaceChild("Orb2",
				CubeListBuilder.create().texOffs(48, 60).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 0.0F));

		PartDefinition LeftArm2 = partdefinition.addOrReplaceChild("LeftArm2",
				CubeListBuilder.create().texOffs(0, 62).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(67, 48).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(5.0F, -31.0F, 0.0F));

		PartDefinition Shield3 = LeftArm2.addOrReplaceChild("Shield3",
				CubeListBuilder.create().texOffs(62, 65).addBox(-1.0F, -7.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 65).addBox(-1.0F, -2.0F, 3.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 65).addBox(-1.0F, -2.0F, -7.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 65).addBox(-1.0F, 3.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition Shield4 = LeftArm2.addOrReplaceChild("Shield4",
				CubeListBuilder.create().texOffs(43, 69).addBox(0.0F, -11.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 69).addBox(0.0F, 9.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 69).addBox(0.0F, -1.0F, -11.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 69).addBox(0.0F, -1.0F, 9.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition RightLeg2 = partdefinition.addOrReplaceChild("RightLeg2",
				CubeListBuilder.create().texOffs(112, 44).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 21.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, -21.0F, 0.0F));

		PartDefinition LeftLeg2 = partdefinition.addOrReplaceChild("LeftLeg2",
				CubeListBuilder.create().texOffs(112, 44).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 21.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, -21.0F, 0.0F));

		PartDefinition Head3 = partdefinition.addOrReplaceChild("Head3",
				CubeListBuilder.create().texOffs(0, 85).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(2, 86).addBox(4.0F, -7.0F, -6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(27, 85).addBox(4.0F, -7.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(27, 85).addBox(-5.0F, -7.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(39, 101).addBox(-5.0F, -5.0F, -5.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(39, 101).addBox(4.0F, -5.0F, -5.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(2, 86).addBox(-5.0F, -7.0F, -6.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(34, 85).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -33.0F, 0.0F));

		PartDefinition Body3 = partdefinition.addOrReplaceChild("Body3",
				CubeListBuilder.create().texOffs(70, 114).addBox(-4.0F, 10.0F, -2.0F, 8.0F, 3.0F, 4.0F, new CubeDeformation(0.2F)).texOffs(17, 101).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 17.0F, 4.0F, new CubeDeformation(0.3F)), PartPose.offset(0.0F, -33.0F, 0.0F));

		PartDefinition RightArm3 = partdefinition.addOrReplaceChild("RightArm3",
				CubeListBuilder.create(), PartPose.offset(-5.0F, -31.0F, 0.0F));

		PartDefinition RightArm_r3 = RightArm3.addOrReplaceChild("RightArm_r3",
				CubeListBuilder.create().texOffs(0, 103).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(67, 89).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.1F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition ChainLantern3 = RightArm3.addOrReplaceChild("ChainLantern3",
				CubeListBuilder.create().texOffs(86, 85).addBox(-2.5F, -2.5F, -4.0F, 5.0F, 19.0F, 8.0F, new CubeDeformation(-2.0F)).texOffs(44, 109).addBox(-2.5F, 14.5F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, -0.5F, -11.0F));

		PartDefinition Orb3 = ChainLantern3.addOrReplaceChild("Orb3",
				CubeListBuilder.create().texOffs(48, 101).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 0.0F));

		PartDefinition LeftArm3 = partdefinition.addOrReplaceChild("LeftArm3",
				CubeListBuilder.create().texOffs(0, 103).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(67, 89).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(5.0F, -31.0F, 0.0F));

		PartDefinition Shield5 = LeftArm3.addOrReplaceChild("Shield5",
				CubeListBuilder.create().texOffs(62, 106).addBox(-1.0F, -7.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 106).addBox(-1.0F, -2.0F, 3.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 106).addBox(-1.0F, -2.0F, -7.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(62, 106).addBox(-1.0F, 3.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition Shield6 = LeftArm3.addOrReplaceChild("Shield6",
				CubeListBuilder.create().texOffs(43, 110).addBox(0.0F, -11.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 110).addBox(0.0F, 9.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 110).addBox(0.0F, -1.0F, -11.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(43, 110).addBox(0.0F, -1.0F, 9.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition RightLeg3 = partdefinition.addOrReplaceChild("RightLeg3",
				CubeListBuilder.create().texOffs(112, 85).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 21.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, -21.0F, 0.0F));

		PartDefinition LeftLeg3 = partdefinition.addOrReplaceChild("LeftLeg3",
				CubeListBuilder.create().texOffs(112, 85).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 21.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, -21.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityPuzzleMasterModelAnimation.ConvertedEntityPuzzleMasterModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityPuzzleMasterModelAnimation.ConvertedEntityPuzzleMasterModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Glass.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
