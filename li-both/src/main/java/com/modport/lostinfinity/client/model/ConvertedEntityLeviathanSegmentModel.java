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
import org.joml.Vector3f;

public class ConvertedEntityLeviathanSegmentModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_leviathan_segment_model"), "main");
	private final ModelPart Head;
	private final ModelPart JawTop;
	private final ModelPart GlowPin1;
	private final ModelPart GlowPin4;
	private final ModelPart GlowPin2;
	private final ModelPart GlowPin5;
	private final ModelPart GlowPin3;
	private final ModelPart GlowPin6;
	private final ModelPart JawBottom;
	private final ModelPart BodyNoFin;
	private final ModelPart BodyFin;
	private final ModelPart FinLeft;
	private final ModelPart FinRight;
	private final ModelPart BodyTail;
	private final ModelPart FinTop;
	private final ModelPart cube_r1;
	private final ModelPart cube_r2;
	private final ModelPart FinBottom;
	private final ModelPart cube_r3;
	private final ModelPart cube_r4;

	public ConvertedEntityLeviathanSegmentModel(ModelPart root) {
		this.root = root;
		this.Head = root.getChild("Head");
		this.JawTop = this.Head.getChild("JawTop");
		this.GlowPin1 = this.JawTop.getChild("GlowPin1");
		this.GlowPin4 = this.JawTop.getChild("GlowPin4");
		this.GlowPin2 = this.JawTop.getChild("GlowPin2");
		this.GlowPin5 = this.JawTop.getChild("GlowPin5");
		this.GlowPin3 = this.JawTop.getChild("GlowPin3");
		this.GlowPin6 = this.JawTop.getChild("GlowPin6");
		this.JawBottom = this.Head.getChild("JawBottom");
		this.BodyNoFin = root.getChild("BodyNoFin");
		this.BodyFin = root.getChild("BodyFin");
		this.FinLeft = this.BodyFin.getChild("FinLeft");
		this.FinRight = this.BodyFin.getChild("FinRight");
		this.BodyTail = root.getChild("BodyTail");
		this.FinTop = this.BodyTail.getChild("FinTop");
		this.cube_r1 = this.FinTop.getChild("cube_r1");
		this.cube_r2 = this.FinTop.getChild("cube_r2");
		this.FinBottom = this.BodyTail.getChild("FinBottom");
		this.cube_r3 = this.FinBottom.getChild("cube_r3");
		this.cube_r4 = this.FinBottom.getChild("cube_r4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create(), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition JawTop = Head.addOrReplaceChild("JawTop",
				CubeListBuilder.create().texOffs(78, 3).addBox(-6.0F, -7.0F, -13.0F, 12.0F, 7.0F, 13.0F, new CubeDeformation(0.0F)).texOffs(63, 28).addBox(-2.0F, -8.0F, -14.0F, 4.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(41, 29).addBox(-2.0F, -8.0F, -13.0F, 4.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(81, 3).addBox(-1.0F, -11.0F, -11.0F, 1.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(81, 3).addBox(-1.0F, -11.0F, -5.0F, 1.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(39, 36).addBox(4.0F, 0.0F, -12.25F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(39, 36).addBox(2.0F, 0.0F, -12.25F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(39, 36).addBox(-5.0F, 0.0F, -12.25F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(39, 36).addBox(-3.0F, 0.0F, -12.25F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.5F, 7.0F));

		PartDefinition GlowPin1 = JawTop.addOrReplaceChild("GlowPin1",
				CubeListBuilder.create().texOffs(102, 27).addBox(-0.5F, -6.0F, -0.5F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(119, 9).addBox(-1.0F, -10.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, -7.0F, -1.5F, -0.4363F, 0.4363F, 0.0F));

		PartDefinition GlowPin4 = JawTop.addOrReplaceChild("GlowPin4",
				CubeListBuilder.create().texOffs(102, 27).mirror().addBox(-0.5F, -6.0F, -0.5F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(119, 9).mirror().addBox(-1.0F, -10.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-4.5F, -7.0F, -1.5F, -0.4363F, -0.4363F, 0.0F));

		PartDefinition GlowPin2 = JawTop.addOrReplaceChild("GlowPin2",
				CubeListBuilder.create().texOffs(102, 27).addBox(-0.5F, -6.0F, -0.5F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(119, 9).addBox(-1.0F, -10.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, -7.0F, -6.5F, -0.4363F, 0.8727F, 0.0F));

		PartDefinition GlowPin5 = JawTop.addOrReplaceChild("GlowPin5",
				CubeListBuilder.create().texOffs(102, 27).mirror().addBox(-0.5F, -6.0F, -0.5F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(119, 9).mirror().addBox(-1.0F, -10.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.5F, -7.0F, -6.5F, -0.4363F, -0.8727F, 0.0F));

		PartDefinition GlowPin3 = JawTop.addOrReplaceChild("GlowPin3",
				CubeListBuilder.create().texOffs(102, 27).addBox(-0.5F, -6.0F, -0.5F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(119, 9).addBox(-1.0F, -10.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, -7.0F, -11.5F, -0.6109F, 1.2217F, 0.0F));

		PartDefinition GlowPin6 = JawTop.addOrReplaceChild("GlowPin6",
				CubeListBuilder.create().texOffs(102, 27).mirror().addBox(-0.5F, -6.0F, -0.5F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(119, 9).mirror().addBox(-1.0F, -10.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.5F, -7.0F, -11.5F, -0.6109F, -1.2217F, 0.0F));

		PartDefinition JawBottom = Head.addOrReplaceChild("JawBottom",
				CubeListBuilder.create().texOffs(9, 51).addBox(-5.0F, 2.0F, -11.0F, 10.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(62, 26).addBox(-6.0F, 0.0F, -12.0F, 12.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(4.5F, -2.0F, -11.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(4.5F, -2.0F, -9.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(4.5F, -2.0F, -7.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(4.5F, -2.0F, -5.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(-5.5F, -2.0F, -9.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(-5.5F, -2.0F, -7.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(-5.5F, -2.0F, -5.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(-5.5F, -2.0F, -11.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(-3.5F, -2.0F, -11.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(46, 37).addBox(2.5F, -2.0F, -11.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.5F, 7.0F));

		PartDefinition BodyNoFin = partdefinition.addOrReplaceChild("BodyNoFin",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -4.5F, -8.0F, 16.0F, 10.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(8.0F, -1.5F, -3.0F, 1.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 0).mirror().addBox(-9.0F, -1.5F, -3.0F, 1.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 49).addBox(7.5F, -2.0F, -3.5F, 1.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 49).mirror().addBox(-8.5F, -2.0F, -3.5F, 1.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(19, 27).addBox(-1.0F, -7.5F, -8.0F, 1.0F, 3.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 46).addBox(-7.0F, 5.5F, -8.0F, 14.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition BodyFin = partdefinition.addOrReplaceChild("BodyFin",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -4.5F, -8.0F, 16.0F, 10.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(19, 27).addBox(-1.0F, -7.5F, -8.0F, 1.0F, 3.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 46).addBox(-7.0F, 5.5F, -8.0F, 14.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition FinLeft = BodyFin.addOrReplaceChild("FinLeft",
				CubeListBuilder.create().texOffs(41, 26).addBox(-0.5F, -2.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(75, 40).addBox(0.0F, -1.5F, -1.5F, 6.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(3, 44).addBox(6.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 27).addBox(6.0F, -7.0F, 0.0F, 16.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 0.5F, 0.0F));

		PartDefinition FinRight = BodyFin.addOrReplaceChild("FinRight",
				CubeListBuilder.create().texOffs(41, 26).mirror().addBox(-0.5F, -2.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(75, 40).mirror().addBox(-6.0F, -1.5F, -1.5F, 6.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 44).mirror().addBox(-9.0F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 27).mirror().addBox(-22.0F, -7.0F, 0.0F, 16.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-8.0F, 0.5F, 0.0F));

		PartDefinition BodyTail = partdefinition.addOrReplaceChild("BodyTail",
				CubeListBuilder.create().texOffs(45, 46).addBox(-8.0F, -4.5F, -15.0F, 16.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(81, 3).addBox(-1.0F, -7.5F, -14.0F, 1.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(81, 3).addBox(-1.0F, -6.5F, -8.0F, 1.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(45, 46).addBox(-8.0F, -4.5F, -10.0F, 16.0F, 10.0F, 6.0F, new CubeDeformation(-0.5F)).texOffs(45, 46).addBox(-8.0F, -4.5F, -6.0F, 16.0F, 10.0F, 6.0F, new CubeDeformation(-1.0F)).texOffs(50, 0).addBox(-4.0F, -2.5F, -3.0F, 8.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(64, 16).addBox(1.0F, -1.5F, 7.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(64, 16).mirror().addBox(-3.0F, -1.5F, 7.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(84, 56).addBox(-7.0F, 5.5F, -15.0F, 14.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(84, 56).addBox(-7.0F, 4.5F, -10.0F, 14.0F, 2.0F, 6.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition FinTop = BodyTail.addOrReplaceChild("FinTop",
				CubeListBuilder.create(), PartPose.offset(0.0F, -2.5F, -1.0F));

		PartDefinition cube_r1 = FinTop.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(94, 25).addBox(-1.0F, -7.0F, -7.0F, 1.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, 13.0F, 0.6109F, 0.0F, 0.0F));

		PartDefinition cube_r2 = FinTop.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(120, 25).addBox(-1.0F, -16.0F, -1.0F, 2.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, 13.0F, 2.1817F, 0.0F, 0.0F));

		PartDefinition FinBottom = BodyTail.addOrReplaceChild("FinBottom",
				CubeListBuilder.create(), PartPose.offset(0.0F, 2.5F, -1.0F));

		PartDefinition cube_r3 = FinBottom.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(112, 25).addBox(-1.0F, -11.0F, 18.0F, 2.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -14.0F, 13.0F, -2.1817F, 0.0F, 0.0F));

		PartDefinition cube_r4 = FinBottom.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(94, 25).addBox(-1.0F, 12.0F, 6.0F, 1.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -14.0F, 13.0F, -0.6109F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("BodyTail").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 0.0F * 0.5F) * 0.12F; part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyNoFin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyFin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
