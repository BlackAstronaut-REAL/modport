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

public class ConvertedEntityHypnosaurModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_hypnosaur_model"), "main");
	private final ModelPart legfr;
	private final ModelPart headeye1;
	private final ModelPart legbl;
	private final ModelPart legfl;
	private final ModelPart headeye2;
	private final ModelPart legbr;
	private final ModelPart headcage1;
	private final ModelPart body;
	private final ModelPart headbar;
	private final ModelPart bodycage;
	private final ModelPart headcage2;

	public ConvertedEntityHypnosaurModel(ModelPart root) {
		this.root = root;
		this.legfr = root.getChild("legfr");
		this.headeye1 = root.getChild("headeye1");
		this.legbl = root.getChild("legbl");
		this.legfl = root.getChild("legfl");
		this.headeye2 = root.getChild("headeye2");
		this.legbr = root.getChild("legbr");
		this.headcage1 = root.getChild("headcage1");
		this.body = root.getChild("body");
		this.headbar = root.getChild("headbar");
		this.bodycage = root.getChild("bodycage");
		this.headcage2 = root.getChild("headcage2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 18.0F, -5.0F));

		PartDefinition headeye1 = partdefinition.addOrReplaceChild("headeye1",
				CubeListBuilder.create().texOffs(0, 21).addBox(-11.3000002F, -2.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.5F, -6.5F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 18.0F, 7.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 18.0F, -5.0F));

		PartDefinition headeye2 = partdefinition.addOrReplaceChild("headeye2",
				CubeListBuilder.create().texOffs(0, 21).addBox(7.3000002F, -2.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.5F, -6.5F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 18.0F, 7.0F));

		PartDefinition headcage1 = partdefinition.addOrReplaceChild("headcage1",
				CubeListBuilder.create().texOffs(0, 9).addBox(-11.8000002F, -2.5F, -4.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.5F, -6.5F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(28, 8).addBox(-5.0F, -10.0F, -7.0F, 10.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 2.0F, 1.5707964F, 0.0F, 0.0F));

		PartDefinition headbar = partdefinition.addOrReplaceChild("headbar",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.0F, -2.0F, -4.0F, 14.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.5F, -6.5F));

		PartDefinition bodycage = partdefinition.addOrReplaceChild("bodycage",
				CubeListBuilder.create().texOffs(14, 34).addBox(-5.5F, -1.5F, -7.0F, 11.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, 2.0F));

		PartDefinition headcage2 = partdefinition.addOrReplaceChild("headcage2",
				CubeListBuilder.create().texOffs(0, 9).addBox(6.8000002F, -2.5F, -4.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.5F, -6.5F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityHypnosaurModelAnimation.ConvertedEntityHypnosaurModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityHypnosaurModelAnimation.ConvertedEntityHypnosaurModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headeye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headeye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headcage1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodycage.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headcage2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
