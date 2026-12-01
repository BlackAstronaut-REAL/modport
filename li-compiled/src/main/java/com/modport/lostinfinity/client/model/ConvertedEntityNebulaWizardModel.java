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

public class ConvertedEntityNebulaWizardModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_nebula_wizard_model"), "main");
	private final ModelPart Body;
	private final ModelPart Bottom;
	private final ModelPart cube_r1;
	private final ModelPart Head;
	private final ModelPart ArmLeft1;
	private final ModelPart ArmRight1;
	private final ModelPart ArmLeft2;
	private final ModelPart ArmRight2;
	private final ModelPart BodyDuplicate;
	private final ModelPart Bottom2;
	private final ModelPart cube_r2;
	private final ModelPart Head2;
	private final ModelPart ArmLeft3;
	private final ModelPart ArmRight3;
	private final ModelPart ArmLeft4;
	private final ModelPart ArmRight4;

	public ConvertedEntityNebulaWizardModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Bottom = this.Body.getChild("Bottom");
		this.cube_r1 = this.Bottom.getChild("cube_r1");
		this.Head = this.Body.getChild("Head");
		this.ArmLeft1 = this.Body.getChild("ArmLeft1");
		this.ArmRight1 = this.Body.getChild("ArmRight1");
		this.ArmLeft2 = this.Body.getChild("ArmLeft2");
		this.ArmRight2 = this.Body.getChild("ArmRight2");
		this.BodyDuplicate = root.getChild("BodyDuplicate");
		this.Bottom2 = this.BodyDuplicate.getChild("Bottom2");
		this.cube_r2 = this.Bottom2.getChild("cube_r2");
		this.Head2 = this.BodyDuplicate.getChild("Head2");
		this.ArmLeft3 = this.BodyDuplicate.getChild("ArmLeft3");
		this.ArmRight3 = this.BodyDuplicate.getChild("ArmRight3");
		this.ArmLeft4 = this.BodyDuplicate.getChild("ArmLeft4");
		this.ArmRight4 = this.BodyDuplicate.getChild("ArmRight4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -7.0F, -2.0F, 10.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(28, 9).addBox(-2.0F, -8.0F, -3.0F, 4.0F, 16.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(46, 4).addBox(-2.0F, -13.0F, -2.0F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(60, 34).mirror().addBox(1.0F, -13.0F, 3.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(60, 34).addBox(-2.0F, -13.0F, 3.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(48, 16).addBox(4.0F, -1.0F, -3.0F, 2.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(48, 16).mirror().addBox(-6.0F, -1.0F, -3.0F, 2.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(28, 0).addBox(2.0F, -8.0F, -3.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(28, 0).mirror().addBox(-6.0F, -8.0F, -3.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Bottom = Body.addOrReplaceChild("Bottom",
				CubeListBuilder.create().texOffs(27, 55).mirror().addBox(-6.0F, -0.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(27, 55).mirror().addBox(-6.0F, -0.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(27, 53).mirror().addBox(-6.0F, 2.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.4F)).mirror(false).texOffs(27, 53).mirror().addBox(-6.0F, 2.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.4F)).mirror(false).texOffs(27, 51).mirror().addBox(-6.0F, 6.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.8F)).mirror(false).texOffs(27, 51).mirror().addBox(-6.0F, 6.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.8F)).mirror(false).texOffs(27, 49).mirror().addBox(-6.0F, 11.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.2F)).mirror(false).texOffs(27, 49).mirror().addBox(-6.0F, 11.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.2F)).mirror(false), PartPose.offset(0.0F, 10.5F, 0.0F));

		PartDefinition cube_r1 = Bottom.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(27, 49).mirror().addBox(-12.0F, -0.6F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.2F)).mirror(false).texOffs(27, 49).mirror().addBox(-12.0F, -0.6F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.2F)).mirror(false).texOffs(27, 51).mirror().addBox(-12.0F, -5.5999999F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.8F)).mirror(false).texOffs(27, 51).mirror().addBox(-12.0F, -5.5999999F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.8F)).mirror(false).texOffs(27, 53).mirror().addBox(-12.0F, -9.6000004F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.4F)).mirror(false).texOffs(27, 53).mirror().addBox(-12.0F, -9.6000004F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.4F)).mirror(false).texOffs(27, 55).mirror().addBox(-12.0F, -12.5F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(27, 55).mirror().addBox(-12.0F, -12.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 12.0F, 6.5F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Head = Body.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(24, 34).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(43, 57).addBox(-6.0F, -7.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(43, 57).mirror().addBox(4.0F, -7.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(43, 57).addBox(-6.0F, -5.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(43, 57).mirror().addBox(4.0F, -5.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 57).addBox(-6.0F, -3.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 57).mirror().addBox(4.0F, -3.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 45).addBox(-5.0F, -9.0F, 1.0F, 10.0F, 9.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -13.0F, 0.0F));

		PartDefinition ArmLeft1 = Body.addOrReplaceChild("ArmLeft1",
				CubeListBuilder.create().texOffs(0, 19).addBox(-1.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 24).addBox(10.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.2F)).texOffs(0, 29).addBox(16.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(5.0F, -4.5F, 1.0F, 0.0F, 0.3491F, -0.1745F));

		PartDefinition ArmRight1 = Body.addOrReplaceChild("ArmRight1",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-11.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 24).mirror().addBox(-22.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false).texOffs(0, 29).mirror().addBox(-28.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-5.0F, -4.5F, 1.0F, 0.0F, -0.3491F, 0.1745F));

		PartDefinition ArmLeft2 = Body.addOrReplaceChild("ArmLeft2",
				CubeListBuilder.create().texOffs(0, 19).addBox(-1.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 24).addBox(10.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.2F)).texOffs(0, 29).addBox(16.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(5.0F, -1.5F, 1.0F, 0.0F, 0.6109F, 0.0873F));

		PartDefinition ArmRight2 = Body.addOrReplaceChild("ArmRight2",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-11.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 24).mirror().addBox(-22.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false).texOffs(0, 29).mirror().addBox(-28.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-5.0F, -1.5F, 1.0F, 0.0F, -0.6109F, -0.0873F));

		PartDefinition BodyDuplicate = partdefinition.addOrReplaceChild("BodyDuplicate",
				CubeListBuilder.create().texOffs(64, 0).addBox(-5.0F, -7.0F, -2.0F, 10.0F, 14.0F, 4.0F, new CubeDeformation(0.2F)).texOffs(92, 9).addBox(-2.0F, -8.0F, -3.0F, 4.0F, 16.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(110, 4).addBox(-2.0F, -13.0F, -2.0F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.2F)).texOffs(124, 34).mirror().addBox(1.0F, -13.0F, 3.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(124, 34).addBox(-2.0F, -13.0F, 3.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(112, 16).addBox(4.0F, -1.0F, -3.0F, 2.0F, 11.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(112, 16).mirror().addBox(-6.0F, -1.0F, -3.0F, 2.0F, 11.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(92, 0).addBox(2.0F, -8.0F, -3.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(92, 0).mirror().addBox(-6.0F, -8.0F, -3.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Bottom2 = BodyDuplicate.addOrReplaceChild("Bottom2",
				CubeListBuilder.create().texOffs(91, 55).mirror().addBox(-6.0F, -0.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(91, 55).mirror().addBox(-6.0F, -0.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(91, 53).mirror().addBox(-6.0F, 2.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.6F)).mirror(false).texOffs(91, 53).mirror().addBox(-6.0F, 2.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.6F)).mirror(false).texOffs(91, 51).mirror().addBox(-6.0F, 6.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.0F)).mirror(false).texOffs(91, 51).mirror().addBox(-6.0F, 6.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.0F)).mirror(false).texOffs(91, 49).mirror().addBox(-6.0F, 11.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.6F)).mirror(false).texOffs(91, 49).mirror().addBox(-6.0F, 11.5F, -6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.6F)).mirror(false), PartPose.offset(0.0F, 10.5F, 0.0F));

		PartDefinition cube_r2 = Bottom2.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(91, 49).mirror().addBox(-12.0F, -0.6F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.6F)).mirror(false).texOffs(91, 49).mirror().addBox(-12.0F, -0.6F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.6F)).mirror(false).texOffs(91, 51).mirror().addBox(-12.0F, -5.5999999F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.0F)).mirror(false).texOffs(91, 51).mirror().addBox(-12.0F, -5.5999999F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(1.0F)).mirror(false).texOffs(91, 53).mirror().addBox(-12.0F, -9.6000004F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.6F)).mirror(false).texOffs(91, 53).mirror().addBox(-12.0F, -9.6000004F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.6F)).mirror(false).texOffs(91, 55).mirror().addBox(-12.0F, -12.5F, -7.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(91, 55).mirror().addBox(-12.0F, -12.5F, 6.0F, 12.0F, 1.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false), PartPose.offsetAndRotation(0.0F, 12.0F, 6.5F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Head2 = BodyDuplicate.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(88, 34).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 5.0F, new CubeDeformation(0.2F)).texOffs(107, 57).addBox(-6.0F, -7.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(107, 57).mirror().addBox(4.0F, -7.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(107, 57).addBox(-6.0F, -5.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(107, 57).mirror().addBox(4.0F, -5.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(64, 57).addBox(-6.0F, -3.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.2F)).texOffs(64, 57).mirror().addBox(4.0F, -3.0F, -3.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(64, 45).addBox(-5.0F, -9.0F, 1.0F, 10.0F, 9.0F, 3.0F, new CubeDeformation(0.2F)), PartPose.offset(0.0F, -13.0F, 0.0F));

		PartDefinition ArmLeft3 = BodyDuplicate.addOrReplaceChild("ArmLeft3",
				CubeListBuilder.create().texOffs(64, 19).addBox(-1.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).texOffs(64, 24).addBox(10.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).texOffs(64, 29).addBox(16.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(0.2F)), PartPose.offsetAndRotation(5.0F, -4.5F, 1.0F, 0.0F, 0.3491F, -0.1745F));

		PartDefinition ArmRight3 = BodyDuplicate.addOrReplaceChild("ArmRight3",
				CubeListBuilder.create().texOffs(64, 19).mirror().addBox(-11.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(64, 24).mirror().addBox(-22.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(64, 29).mirror().addBox(-28.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false), PartPose.offsetAndRotation(-5.0F, -4.5F, 1.0F, 0.0F, -0.3491F, 0.1745F));

		PartDefinition ArmLeft4 = BodyDuplicate.addOrReplaceChild("ArmLeft4",
				CubeListBuilder.create().texOffs(64, 19).addBox(-1.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).texOffs(64, 24).addBox(10.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).texOffs(64, 29).addBox(16.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(0.2F)), PartPose.offsetAndRotation(5.0F, -1.5F, 1.0F, 0.0F, 0.6109F, 0.0873F));

		PartDefinition ArmRight4 = BodyDuplicate.addOrReplaceChild("ArmRight4",
				CubeListBuilder.create().texOffs(64, 19).mirror().addBox(-11.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(64, 24).mirror().addBox(-22.0F, -1.5F, -1.5F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(64, 29).mirror().addBox(-28.0F, -4.5F, -0.5F, 12.0F, 8.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false), PartPose.offsetAndRotation(-5.0F, -1.5F, 1.0F, 0.0F, -0.6109F, -0.0873F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityNebulaWizardModelAnimation.ConvertedEntityNebulaWizardModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("ArmLeft1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmLeft2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmLeft3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmLeft4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyDuplicate.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
