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

public class ConvertedEntityDeviantPiglinModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_piglin_model"), "main");
	private final ModelPart head;
	private final ModelPart nose;
	private final ModelPart legl;
	private final ModelPart back3;
	private final ModelPart horn2;
	private final ModelPart legr;
	private final ModelPart arml;
	private final ModelPart arml2;
	private final ModelPart armr;
	private final ModelPart armr2;
	private final ModelPart earr;
	private final ModelPart legr2;
	private final ModelPart horn1;
	private final ModelPart earl;
	private final ModelPart body;
	private final ModelPart back1;
	private final ModelPart back2;
	private final ModelPart legl2;

	public ConvertedEntityDeviantPiglinModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.nose = this.head.getChild("nose");
		this.legl = root.getChild("legl");
		this.back3 = root.getChild("back3");
		this.horn2 = this.head.getChild("horn2");
		this.legr = root.getChild("legr");
		this.arml = root.getChild("arml");
		this.arml2 = this.arml.getChild("arml2");
		this.armr = root.getChild("armr");
		this.armr2 = this.armr.getChild("armr2");
		this.earr = this.head.getChild("earr");
		this.legr2 = this.legr.getChild("legr2");
		this.horn1 = this.head.getChild("horn1");
		this.earl = this.head.getChild("earl");
		this.body = root.getChild("body");
		this.back1 = root.getChild("back1");
		this.back2 = root.getChild("back2");
		this.legl2 = this.legl.getChild("legl2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -8.0F, -4.0F, 10.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition nose = head.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(31, 1).mirror().addBox(0.0F, 0.0F, 0.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-2.0F, -5.0F, -5.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 0.1F));

		PartDefinition back3 = partdefinition.addOrReplaceChild("back3",
				CubeListBuilder.create().texOffs(0, 33).addBox(-1.0F, 0.0F, -3.0F, 2.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 6.5F, 0.0F, 0.8726646F, 0.0F, 0.0F));

		PartDefinition horn2 = head.addOrReplaceChild("horn2",
				CubeListBuilder.create().texOffs(2, 0).mirror().addBox(-1.0F, 2.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.0F, -5.0F, -5.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.1F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition arml2 = arml.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(50, 34).mirror().addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.0F, -2.0F, -2.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition armr2 = armr.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(50, 34).addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -2.0F, -2.0F));

		PartDefinition earr = head.addOrReplaceChild("earr",
				CubeListBuilder.create().texOffs(39, 6).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -7.0F, -2.0F));

		PartDefinition legr2 = legr.addOrReplaceChild("legr2",
				CubeListBuilder.create().texOffs(24, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 0.0F, -2.0F));

		PartDefinition horn1 = head.addOrReplaceChild("horn1",
				CubeListBuilder.create().texOffs(2, 0).mirror().addBox(-1.0F, 2.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-2.0F, -5.0F, -5.0F));

		PartDefinition earl = head.addOrReplaceChild("earl",
				CubeListBuilder.create().texOffs(39, 6).mirror().addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, -7.0F, -2.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition back1 = partdefinition.addOrReplaceChild("back1",
				CubeListBuilder.create().texOffs(0, 33).addBox(-1.0F, 0.0F, -3.0F, 2.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.5F, 0.0F, 2.2689281F, 0.0F, 0.0F));

		PartDefinition back2 = partdefinition.addOrReplaceChild("back2",
				CubeListBuilder.create().texOffs(0, 33).addBox(-1.0F, 0.0F, -3.0F, 2.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, 6.5F, 0.0F, 0.8726646F, 0.0F, 0.0F));

		PartDefinition legl2 = legl.addOrReplaceChild("legl2",
				CubeListBuilder.create().texOffs(24, 35).mirror().addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 0.0F, -2.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantPiglinModelAnimation.ConvertedEntityDeviantPiglinModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantPiglinModelAnimation.ConvertedEntityDeviantPiglinModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
