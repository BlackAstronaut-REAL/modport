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

public class ConvertedEntityDeviantWitherModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_wither_model"), "main");
	private final ModelPart BackFinL4_r1;
	private final ModelPart BackFinL3_r1;
	private final ModelPart BackFinL2_r1;
	private final ModelPart BackFinL1_r1;
	private final ModelPart BackFinR4_r1;
	private final ModelPart BackFinR3_r1;
	private final ModelPart BackFinR2_r1;
	private final ModelPart BackFinR1_r1;
	private final ModelPart head1;
	private final ModelPart head2;
	private final ModelPart head3;
	private final ModelPart bb_main;
	private final ModelPart BackConnector_r1;
	private final ModelPart ConnectorFin2_r1;
	private final ModelPart ConnectorFin1_r1;
	private final ModelPart LowerBody_r1;

	public ConvertedEntityDeviantWitherModel(ModelPart root) {
		this.root = root;
		this.BackFinL4_r1 = root.getChild("BackFinL4_r1");
		this.BackFinL3_r1 = root.getChild("BackFinL3_r1");
		this.BackFinL2_r1 = root.getChild("BackFinL2_r1");
		this.BackFinL1_r1 = root.getChild("BackFinL1_r1");
		this.BackFinR4_r1 = root.getChild("BackFinR4_r1");
		this.BackFinR3_r1 = root.getChild("BackFinR3_r1");
		this.BackFinR2_r1 = root.getChild("BackFinR2_r1");
		this.BackFinR1_r1 = root.getChild("BackFinR1_r1");
		this.head1 = root.getChild("head1");
		this.head2 = root.getChild("head2");
		this.head3 = root.getChild("head3");
		this.bb_main = root.getChild("bb_main");
		this.BackConnector_r1 = this.bb_main.getChild("BackConnector_r1");
		this.ConnectorFin2_r1 = this.bb_main.getChild("ConnectorFin2_r1");
		this.ConnectorFin1_r1 = this.bb_main.getChild("ConnectorFin1_r1");
		this.LowerBody_r1 = this.bb_main.getChild("LowerBody_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BackFinL4_r1 = partdefinition.addOrReplaceChild("BackFinL4_r1",
				CubeListBuilder.create().texOffs(55, 35).addBox(-0.5F, -19.0F, 1.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 2.618F));

		PartDefinition BackFinL3_r1 = partdefinition.addOrReplaceChild("BackFinL3_r1",
				CubeListBuilder.create().texOffs(55, 35).addBox(1.5F, -19.0F, -0.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 2.0943999F));

		PartDefinition BackFinL2_r1 = partdefinition.addOrReplaceChild("BackFinL2_r1",
				CubeListBuilder.create().texOffs(55, 35).addBox(1.5F, -17.0F, 0.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 1.2217F));

		PartDefinition BackFinL1_r1 = partdefinition.addOrReplaceChild("BackFinL1_r1",
				CubeListBuilder.create().texOffs(55, 35).addBox(0.5F, -15.0F, -0.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.5236F));

		PartDefinition BackFinR4_r1 = partdefinition.addOrReplaceChild("BackFinR4_r1",
				CubeListBuilder.create().texOffs(55, 35).mirror().addBox(-2.5F, -19.0F, 1.4F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -2.618F));

		PartDefinition BackFinR3_r1 = partdefinition.addOrReplaceChild("BackFinR3_r1",
				CubeListBuilder.create().texOffs(55, 35).mirror().addBox(-4.5F, -19.0F, -0.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -2.0943999F));

		PartDefinition BackFinR2_r1 = partdefinition.addOrReplaceChild("BackFinR2_r1",
				CubeListBuilder.create().texOffs(55, 35).mirror().addBox(-4.5F, -17.0F, 0.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -1.2217F));

		PartDefinition BackFinR1_r1 = partdefinition.addOrReplaceChild("BackFinR1_r1",
				CubeListBuilder.create().texOffs(55, 35).mirror().addBox(-3.5F, -15.0F, -0.5F, 3.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.5236F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 16).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, 2.0F, 1.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, 2.0F, 1.0F));

		PartDefinition bb_main = partdefinition.addOrReplaceChild("bb_main",
				CubeListBuilder.create().texOffs(0, 34).addBox(-1.5F, -19.0F, -1.5F, 3.0F, 14.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition BackConnector_r1 = bb_main.addOrReplaceChild("BackConnector_r1",
				CubeListBuilder.create().texOffs(40, 35).addBox(-1.5F, -14.0F, -3.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.25F)), PartPose.offsetAndRotation(0.0F, -10.0F, 0.0F, -0.7854F, 0.0F, 0.0F));

		PartDefinition ConnectorFin2_r1 = bb_main.addOrReplaceChild("ConnectorFin2_r1",
				CubeListBuilder.create().texOffs(23, 33).addBox(-11.0F, -10.0F, 0.5F, 6.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 33).addBox(-5.0F, -10.0F, -1.0F, 2.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -14.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition ConnectorFin1_r1 = bb_main.addOrReplaceChild("ConnectorFin1_r1",
				CubeListBuilder.create().texOffs(23, 33).mirror().addBox(5.0F, -10.0F, 0.5F, 6.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 33).mirror().addBox(3.0F, -10.0F, -1.0F, 2.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -14.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition LowerBody_r1 = bb_main.addOrReplaceChild("LowerBody_r1",
				CubeListBuilder.create().texOffs(0, 53).addBox(-1.5F, -1.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, -5.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantWitherModelAnimation.ConvertedEntityDeviantWitherModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BackFinL4_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinL3_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinL2_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinL1_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinR4_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinR3_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinR2_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackFinR1_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bb_main.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
