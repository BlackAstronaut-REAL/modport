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

public class ConvertedEntitySpinovernModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_spinovern_model"), "main");
	private final ModelPart body3;
	private final ModelPart mouth2;
	private final ModelPart wingl1;
	private final ModelPart wingr1;
	private final ModelPart head;
	private final ModelPart mouth;
	private final ModelPart body4;
	private final ModelPart body2;
	private final ModelPart body;
	private final ModelPart spine;

	public ConvertedEntitySpinovernModel(ModelPart root) {
		this.root = root;
		this.body3 = root.getChild("body3");
		this.mouth2 = root.getChild("mouth2");
		this.wingl1 = root.getChild("wingl1");
		this.wingr1 = root.getChild("wingr1");
		this.head = root.getChild("head");
		this.mouth = root.getChild("mouth");
		this.body4 = root.getChild("body4");
		this.body2 = root.getChild("body2");
		this.body = root.getChild("body");
		this.spine = root.getChild("spine");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(49, 49).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.5F, 20.5F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition mouth2 = partdefinition.addOrReplaceChild("mouth2",
				CubeListBuilder.create().texOffs(80, 0).addBox(-4.5F, 0.0F, -9.0F, 9.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -3.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition wingl1 = partdefinition.addOrReplaceChild("wingl1",
				CubeListBuilder.create().texOffs(46, 17).addBox(0.0F, 0.0F, -5.0F, 24.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 9.0F, 5.0F));

		PartDefinition wingr1 = partdefinition.addOrReplaceChild("wingr1",
				CubeListBuilder.create().texOffs(46, 17).mirror().addBox(-24.0F, 0.0F, -5.0F, 24.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.5F, 9.0F, 5.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(42, 0).addBox(-4.0F, -5.0F, -8.5F, 8.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -3.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(89, 51).addBox(-4.5F, -2.0F, -9.0F, 9.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -3.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(74, 41).addBox(-3.0F, -3.0F, 5.5F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.5F, 20.5F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(23, 38).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 9.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.5F, 15.5F, -0.3490658F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -5.0F, 0.0F, 10.0F, 10.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -3.0F));

		PartDefinition spine = partdefinition.addOrReplaceChild("spine",
				CubeListBuilder.create().texOffs(0, 35).addBox(-1.0F, -13.0F, 0.0F, 1.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -3.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntitySpinovernModelAnimation.ConvertedEntitySpinovernModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
