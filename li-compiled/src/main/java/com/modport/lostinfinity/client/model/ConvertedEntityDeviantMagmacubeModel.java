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

public class ConvertedEntityDeviantMagmacubeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_magmacube_model"), "main");
	private final ModelPart inner;
	private final ModelPart middle;
	private final ModelPart extr1;
	private final ModelPart extl2;
	private final ModelPart mouth;
	private final ModelPart extr2;
	private final ModelPart outer;
	private final ModelPart eye;
	private final ModelPart extl1;

	public ConvertedEntityDeviantMagmacubeModel(ModelPart root) {
		this.root = root;
		this.inner = root.getChild("inner");
		this.middle = root.getChild("middle");
		this.extr1 = root.getChild("extr1");
		this.extl2 = root.getChild("extl2");
		this.mouth = root.getChild("mouth");
		this.extr2 = root.getChild("extr2");
		this.outer = root.getChild("outer");
		this.eye = root.getChild("eye");
		this.extl1 = root.getChild("extl1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition inner = partdefinition.addOrReplaceChild("inner",
				CubeListBuilder.create().texOffs(0, 46).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition middle = partdefinition.addOrReplaceChild("middle",
				CubeListBuilder.create().texOffs(0, 25).addBox(-5.0F, -5.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition extr1 = partdefinition.addOrReplaceChild("extr1",
				CubeListBuilder.create().texOffs(35, 38).addBox(-7.0F, -6.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition extl2 = partdefinition.addOrReplaceChild("extl2",
				CubeListBuilder.create().texOffs(35, 38).addBox(7.0F, -6.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(42, 3).addBox(-3.0F, 0.7F, -4.5F, 6.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition extr2 = partdefinition.addOrReplaceChild("extr2",
				CubeListBuilder.create().texOffs(35, 38).addBox(-8.0F, -6.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition outer = partdefinition.addOrReplaceChild("outer",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition eye = partdefinition.addOrReplaceChild("eye",
				CubeListBuilder.create().texOffs(42, 27).addBox(-2.0F, -3.5F, -4.5F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition extl1 = partdefinition.addOrReplaceChild("extl1",
				CubeListBuilder.create().texOffs(35, 38).addBox(6.0F, -6.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantMagmacubeModelAnimation.ConvertedEntityDeviantMagmacubeModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.inner.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.middle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.extr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.extl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.extr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.outer.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.extl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
