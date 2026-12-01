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

public class ConvertedEntityDeviantShulkerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_shulker_model"), "main");
	private final ModelPart top;
	private final ModelPart finr;
	private final ModelPart headbar;
	private final ModelPart head;
	private final ModelPart finl;
	private final ModelPart bot;

	public ConvertedEntityDeviantShulkerModel(ModelPart root) {
		this.root = root;
		this.top = root.getChild("top");
		this.finr = root.getChild("finr");
		this.headbar = root.getChild("headbar");
		this.head = root.getChild("head");
		this.finl = root.getChild("finl");
		this.bot = root.getChild("bot");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition top = partdefinition.addOrReplaceChild("top",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -15.0F, -8.0F, 16.0F, 12.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition finr = partdefinition.addOrReplaceChild("finr",
				CubeListBuilder.create().texOffs(75, 0).mirror().addBox(-13.0F, -10.0F, -10.0F, 1.0F, 20.0F, 20.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition headbar = partdefinition.addOrReplaceChild("headbar",
				CubeListBuilder.create().texOffs(28, 56).addBox(-12.0F, -1.0F, -1.5F, 24.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 52).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition finl = partdefinition.addOrReplaceChild("finl",
				CubeListBuilder.create().texOffs(75, 0).addBox(12.0F, -10.0F, -10.0F, 1.0F, 20.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition bot = partdefinition.addOrReplaceChild("bot",
				CubeListBuilder.create().texOffs(0, 28).addBox(-8.0F, 3.0F, -8.0F, 16.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantShulkerModelAnimation.ConvertedEntityDeviantShulkerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.top.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.finr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbar.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.finl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
