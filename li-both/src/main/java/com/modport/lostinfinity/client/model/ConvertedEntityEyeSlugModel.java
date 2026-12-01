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

public class ConvertedEntityEyeSlugModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_eye_slug_model"), "main");
	private final ModelPart neck;
	private final ModelPart eyesocket;
	private final ModelPart bottom;
	private final ModelPart bottom3;
	private final ModelPart eye;
	private final ModelPart shell;
	private final ModelPart bottom2;

	public ConvertedEntityEyeSlugModel(ModelPart root) {
		this.root = root;
		this.neck = root.getChild("neck");
		this.eyesocket = root.getChild("eyesocket");
		this.bottom = root.getChild("bottom");
		this.bottom3 = root.getChild("bottom3");
		this.eye = root.getChild("eye");
		this.shell = root.getChild("shell");
		this.bottom2 = root.getChild("bottom2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(40, 12).addBox(-3.0F, 5.5F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition eyesocket = partdefinition.addOrReplaceChild("eyesocket",
				CubeListBuilder.create().texOffs(0, 12).addBox(-4.5F, 2.0F, -4.5F, 9.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition bottom = partdefinition.addOrReplaceChild("bottom",
				CubeListBuilder.create().texOffs(32, 42).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 3.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 21.0F, -4.0F));

		PartDefinition bottom3 = partdefinition.addOrReplaceChild("bottom3",
				CubeListBuilder.create().texOffs(32, 29).addBox(1.5F, -5.0F, 14.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 21.0F, -4.0F));

		PartDefinition eye = partdefinition.addOrReplaceChild("eye",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition shell = partdefinition.addOrReplaceChild("shell",
				CubeListBuilder.create().texOffs(0, 28).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -1.5F));

		PartDefinition bottom2 = partdefinition.addOrReplaceChild("bottom2",
				CubeListBuilder.create().texOffs(32, 29).addBox(-4.5F, -5.0F, 14.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 21.0F, -4.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyesocket.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bottom3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shell.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bottom2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
