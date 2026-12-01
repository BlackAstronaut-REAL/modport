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

public class ConvertedEntityDeviantStrayModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_stray_model"), "main");
	private final ModelPart armr;
	private final ModelPart armrcase1;
	private final ModelPart staff1;
	private final ModelPart body;
	private final ModelPart bodycase1;
	private final ModelPart legl;
	private final ModelPart leglcase2;
	private final ModelPart head;
	private final ModelPart headcase1;
	private final ModelPart leglcase1;
	private final ModelPart armrcase2;
	private final ModelPart bodycase2;
	private final ModelPart arml;
	private final ModelPart headcase2;
	private final ModelPart legr;
	private final ModelPart armlcase1;
	private final ModelPart armlcase2;
	private final ModelPart legrcase2;
	private final ModelPart staff2;
	private final ModelPart legrcase1;

	public ConvertedEntityDeviantStrayModel(ModelPart root) {
		this.root = root;
		this.armr = root.getChild("armr");
		this.armrcase1 = this.armr.getChild("armrcase1");
		this.staff1 = this.armr.getChild("staff1");
		this.body = root.getChild("body");
		this.bodycase1 = this.body.getChild("bodycase1");
		this.legl = root.getChild("legl");
		this.leglcase2 = this.legl.getChild("leglcase2");
		this.head = root.getChild("head");
		this.headcase1 = this.head.getChild("headcase1");
		this.leglcase1 = this.legl.getChild("leglcase1");
		this.armrcase2 = this.armr.getChild("armrcase2");
		this.bodycase2 = this.body.getChild("bodycase2");
		this.arml = root.getChild("arml");
		this.headcase2 = this.head.getChild("headcase2");
		this.legr = root.getChild("legr");
		this.armlcase1 = this.arml.getChild("armlcase1");
		this.armlcase2 = this.arml.getChild("armlcase2");
		this.legrcase2 = this.legr.getChild("legrcase2");
		this.staff2 = this.armr.getChild("staff2");
		this.legrcase1 = this.legr.getChild("legrcase1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(100, 0).addBox(-1.0F, -2.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 2.0F, 0.0F, 0.0F, 0.0F, 0.1000074F));

		PartDefinition armrcase1 = armr.addOrReplaceChild("armrcase1",
				CubeListBuilder.create().texOffs(100, 16).addBox(-1.5F, -2.0999999F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition staff1 = armr.addOrReplaceChild("staff1",
				CubeListBuilder.create().texOffs(86, 46).addBox(-1.5F, 7.0F, -14.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(64, 0).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bodycase1 = body.addOrReplaceChild("bodycase1",
				CubeListBuilder.create().texOffs(64, 18).addBox(0.0F, 0.0F, 0.0F, 9.0F, 13.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, -0.5F, -2.5F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(42, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 12.0F, 0.1F));

		PartDefinition leglcase2 = legl.addOrReplaceChild("leglcase2",
				CubeListBuilder.create().texOffs(42, 34).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headcase1 = head.addOrReplaceChild("headcase1",
				CubeListBuilder.create().texOffs(0, 17).addBox(0.0F, 0.0F, 0.0F, 9.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, -9.0F, -4.5F));

		PartDefinition leglcase1 = legl.addOrReplaceChild("leglcase1",
				CubeListBuilder.create().texOffs(42, 16).addBox(-1.5F, 0.0F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition armrcase2 = armr.addOrReplaceChild("armrcase2",
				CubeListBuilder.create().texOffs(110, 33).addBox(-2.0F, -2.2F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bodycase2 = body.addOrReplaceChild("bodycase2",
				CubeListBuilder.create().texOffs(64, 38).addBox(0.0F, 0.0F, 0.0F, 10.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -1.0F, -3.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(100, 0).mirror().addBox(-1.0F, -2.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 2.0F, 0.0F, 0.0F, 0.0F, -0.1000074F));

		PartDefinition headcase2 = head.addOrReplaceChild("headcase2",
				CubeListBuilder.create().texOffs(0, 37).addBox(0.0F, 0.0F, 0.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -10.0F, -5.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(42, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 12.0F, 0.1F));

		PartDefinition armlcase1 = arml.addOrReplaceChild("armlcase1",
				CubeListBuilder.create().texOffs(100, 16).addBox(-1.5F, -2.0999999F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition armlcase2 = arml.addOrReplaceChild("armlcase2",
				CubeListBuilder.create().texOffs(110, 33).addBox(-2.0F, -2.2F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition legrcase2 = legr.addOrReplaceChild("legrcase2",
				CubeListBuilder.create().texOffs(42, 34).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition staff2 = armr.addOrReplaceChild("staff2",
				CubeListBuilder.create().texOffs(42, 52).addBox(-2.5F, -2.5F, -2.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 8.0F, -16.0F));

		PartDefinition legrcase1 = legr.addOrReplaceChild("legrcase1",
				CubeListBuilder.create().texOffs(42, 16).addBox(-1.5F, 0.0F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantStrayModelAnimation.ConvertedEntityDeviantStrayModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantStrayModelAnimation.ConvertedEntityDeviantStrayModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
