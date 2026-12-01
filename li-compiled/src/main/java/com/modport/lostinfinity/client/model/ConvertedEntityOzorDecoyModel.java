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

public class ConvertedEntityOzorDecoyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_ozor_decoy_model"), "main");
	private final ModelPart Body;
	private final ModelPart Rod1;
	private final ModelPart Rod2;
	private final ModelPart Rod3;
	private final ModelPart Rod4;
	private final ModelPart Rod5;
	private final ModelPart Rod6;
	private final ModelPart Rod7;
	private final ModelPart Rod8;
	private final ModelPart Head;
	private final ModelPart Rotor;
	private final ModelPart Rotor2;
	private final ModelPart Body2;
	private final ModelPart Rod9;
	private final ModelPart Rod10;
	private final ModelPart Rod11;
	private final ModelPart Rod12;
	private final ModelPart Rod13;
	private final ModelPart Rod14;
	private final ModelPart Rod15;
	private final ModelPart Rod16;
	private final ModelPart Head2;
	private final ModelPart Rotor3;
	private final ModelPart Rotor4;

	public ConvertedEntityOzorDecoyModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Rod1 = this.Body.getChild("Rod1");
		this.Rod2 = this.Body.getChild("Rod2");
		this.Rod3 = this.Body.getChild("Rod3");
		this.Rod4 = this.Body.getChild("Rod4");
		this.Rod5 = this.Body.getChild("Rod5");
		this.Rod6 = this.Body.getChild("Rod6");
		this.Rod7 = this.Body.getChild("Rod7");
		this.Rod8 = this.Body.getChild("Rod8");
		this.Head = root.getChild("Head");
		this.Rotor = root.getChild("Rotor");
		this.Rotor2 = root.getChild("Rotor2");
		this.Body2 = root.getChild("Body2");
		this.Rod9 = this.Body2.getChild("Rod9");
		this.Rod10 = this.Body2.getChild("Rod10");
		this.Rod11 = this.Body2.getChild("Rod11");
		this.Rod12 = this.Body2.getChild("Rod12");
		this.Rod13 = this.Body2.getChild("Rod13");
		this.Rod14 = this.Body2.getChild("Rod14");
		this.Rod15 = this.Body2.getChild("Rod15");
		this.Rod16 = this.Body2.getChild("Rod16");
		this.Head2 = root.getChild("Head2");
		this.Rotor3 = root.getChild("Rotor3");
		this.Rotor4 = root.getChild("Rotor4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 16).addBox(-8.0F, -7.0F, -8.0F, 16.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 39).addBox(-10.0F, 0.0F, -10.0F, 10.0F, 5.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(0, 39).mirror().addBox(0.0F, 0.0F, -10.0F, 10.0F, 5.0F, 20.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -17.0F, 0.0F));

		PartDefinition Rod1 = Body.addOrReplaceChild("Rod1",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offset(0.0F, 3.0F, -9.0F));

		PartDefinition Rod2 = Body.addOrReplaceChild("Rod2",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(8.0F, 3.0F, -8.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition Rod3 = Body.addOrReplaceChild("Rod3",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(9.0F, 3.0F, 0.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Rod4 = Body.addOrReplaceChild("Rod4",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(8.0F, 3.0F, 8.0F, 0.0F, -2.3562F, 0.0F));

		PartDefinition Rod5 = Body.addOrReplaceChild("Rod5",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 9.0F, 0.0F, 3.1415999F, 0.0F));

		PartDefinition Rod6 = Body.addOrReplaceChild("Rod6",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-8.0F, 3.0F, 8.0F, 0.0F, 2.3562F, 0.0F));

		PartDefinition Rod7 = Body.addOrReplaceChild("Rod7",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-9.0F, 3.0F, 0.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition Rod8 = Body.addOrReplaceChild("Rod8",
				CubeListBuilder.create().texOffs(0, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-8.0F, 3.0F, -8.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(24, 0).addBox(-5.0F, -3.0F, -5.0F, 10.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -27.0F, 0.0F));

		PartDefinition Rotor = partdefinition.addOrReplaceChild("Rotor",
				CubeListBuilder.create().texOffs(0, 40).addBox(6.0F, -1.0F, -10.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-9.0F, -2.0F, -8.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-18.0F, -1.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(13.0F, -3.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(11.0F, -3.0F, -14.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(1.0F, 0.0F, 11.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-6.0F, -1.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(3.0F, 0.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(9.0F, -1.0F, 2.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-1.0F, -2.0F, -14.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-8.0F, -2.0F, -16.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(13.0F, -2.0F, -8.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(10.0F, -3.0F, 11.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-13.0F, -1.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-13.0F, 0.0F, -13.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-15.0F, -2.0F, 1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(3.0F, -1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-4.0F, 1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-11.0F, 0.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-14.0F, -2.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(4.0F, -2.0F, -15.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(13.0F, -3.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-10.0F, -2.0F, 2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-4.0F, -2.0F, 11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-7.0F, 1.0F, 10.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(8.0F, -1.0F, 7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(10.0F, 1.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition Rotor2 = partdefinition.addOrReplaceChild("Rotor2",
				CubeListBuilder.create().texOffs(0, 40).addBox(6.0F, -1.0F, -10.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-9.0F, -2.0F, -8.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-18.0F, -1.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(13.0F, -3.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(11.0F, -3.0F, -14.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(1.0F, 0.0F, 11.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-6.0F, -1.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(3.0F, 0.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(9.0F, -1.0F, 2.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-1.0F, -2.0F, -14.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-8.0F, -2.0F, -16.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(13.0F, -2.0F, -8.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(10.0F, -3.0F, 11.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-13.0F, -1.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-13.0F, 0.0F, -13.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-15.0F, -2.0F, 1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(3.0F, -1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-4.0F, 1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-11.0F, 0.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-14.0F, -2.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(4.0F, -2.0F, -15.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(13.0F, -3.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-10.0F, -2.0F, 2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-4.0F, -2.0F, 11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(-7.0F, 1.0F, 10.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(8.0F, -1.0F, 7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(11, 54).addBox(10.0F, 1.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, 0.0F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(64, 16).addBox(-8.0F, -7.0F, -8.0F, 16.0F, 7.0F, 16.0F, new CubeDeformation(0.05F)).texOffs(64, 39).addBox(-10.0F, 0.0F, -10.0F, 10.0F, 5.0F, 20.0F, new CubeDeformation(0.05F)).texOffs(64, 39).mirror().addBox(0.0F, 0.0F, -10.0F, 10.0F, 5.0F, 20.0F, new CubeDeformation(0.05F)).mirror(false), PartPose.offset(0.0F, -17.0F, 0.0F));

		PartDefinition Rod9 = Body2.addOrReplaceChild("Rod9",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, 3.0F, -9.0F));

		PartDefinition Rod10 = Body2.addOrReplaceChild("Rod10",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(8.0F, 3.0F, -8.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition Rod11 = Body2.addOrReplaceChild("Rod11",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(9.0F, 3.0F, 0.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Rod12 = Body2.addOrReplaceChild("Rod12",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(8.0F, 3.0F, 8.0F, 0.0F, -2.3562F, 0.0F));

		PartDefinition Rod13 = Body2.addOrReplaceChild("Rod13",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(0.0F, 3.0F, 9.0F, 0.0F, 3.1415999F, 0.0F));

		PartDefinition Rod14 = Body2.addOrReplaceChild("Rod14",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(-8.0F, 3.0F, 8.0F, 0.0F, 2.3562F, 0.0F));

		PartDefinition Rod15 = Body2.addOrReplaceChild("Rod15",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(-9.0F, 3.0F, 0.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition Rod16 = Body2.addOrReplaceChild("Rod16",
				CubeListBuilder.create().texOffs(64, 17).addBox(-2.0F, -8.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 2).addBox(-3.0F, -12.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.05F)), PartPose.offsetAndRotation(-8.0F, 3.0F, -8.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition Head2 = partdefinition.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(88, 0).addBox(-5.0F, -3.0F, -5.0F, 10.0F, 6.0F, 10.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, -27.0F, 0.0F));

		PartDefinition Rotor3 = partdefinition.addOrReplaceChild("Rotor3",
				CubeListBuilder.create().texOffs(64, 40).addBox(6.0F, -1.0F, -10.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(-9.0F, -2.0F, -8.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(-18.0F, -1.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(13.0F, -3.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(11.0F, -3.0F, -14.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(1.0F, 0.0F, 11.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(-6.0F, -1.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(3.0F, 0.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(9.0F, -1.0F, 2.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-1.0F, -2.0F, -14.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-8.0F, -2.0F, -16.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(13.0F, -2.0F, -8.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(10.0F, -3.0F, 11.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-13.0F, -1.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-13.0F, 0.0F, -13.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-15.0F, -2.0F, 1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(3.0F, -1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-4.0F, 1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-11.0F, 0.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-14.0F, -2.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(4.0F, -2.0F, -15.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(13.0F, -3.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-10.0F, -2.0F, 2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-4.0F, -2.0F, 11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-7.0F, 1.0F, 10.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(8.0F, -1.0F, 7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(10.0F, 1.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition Rotor4 = partdefinition.addOrReplaceChild("Rotor4",
				CubeListBuilder.create().texOffs(64, 40).addBox(6.0F, -1.0F, -10.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(-9.0F, -2.0F, -8.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(-18.0F, -1.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(13.0F, -3.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(11.0F, -3.0F, -14.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(1.0F, 0.0F, 11.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 40).addBox(-6.0F, -1.0F, 5.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(3.0F, 0.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(9.0F, -1.0F, 2.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-1.0F, -2.0F, -14.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-8.0F, -2.0F, -16.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(13.0F, -2.0F, -8.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(10.0F, -3.0F, 11.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-13.0F, -1.0F, 7.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-13.0F, 0.0F, -13.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(64, 49).addBox(-15.0F, -2.0F, 1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(3.0F, -1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-4.0F, 1.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-11.0F, 0.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-14.0F, -2.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(4.0F, -2.0F, -15.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(13.0F, -3.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-10.0F, -2.0F, 2.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-4.0F, -2.0F, 11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(-7.0F, 1.0F, 10.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(8.0F, -1.0F, 7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)).texOffs(75, 54).addBox(10.0F, 1.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, -10.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityOzorDecoyModelAnimation.ConvertedEntityOzorDecoyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rotor.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rotor2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rotor3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rotor4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
