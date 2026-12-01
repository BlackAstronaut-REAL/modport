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

public class ConvertedEntityClusterCannonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_cluster_cannon_model"), "main");
	private final ModelPart Cannon;
	private final ModelPart Pivot;
	private final ModelPart Stand;
	private final ModelPart bone_r1;

	public ConvertedEntityClusterCannonModel(ModelPart root) {
		this.root = root;
		this.Cannon = root.getChild("Cannon");
		this.Pivot = root.getChild("Pivot");
		this.Stand = root.getChild("Stand");
		this.bone_r1 = this.Stand.getChild("bone_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Cannon = partdefinition.addOrReplaceChild("Cannon",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -10.0F, 6.0F, 6.0F, 22.0F, new CubeDeformation(0.0F)).texOffs(40, 9).addBox(-4.0F, -4.0F, 12.0F, 8.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(3.0F, -2.0F, 4.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(3.0F, 1.0F, 4.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(48, 43).addBox(-3.5F, -3.5F, -5.0F, 7.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(31, 43).addBox(-3.5F, -3.5F, -3.0F, 7.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(48, 52).addBox(-3.5F, -3.5F, -7.0F, 7.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 12).addBox(-3.0F, -3.0F, -13.0F, 6.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -1.0F, -0.6109F, 0.0F, 0.0F));

		PartDefinition Pivot = partdefinition.addOrReplaceChild("Pivot",
				CubeListBuilder.create().texOffs(0, 45).addBox(-1.5F, -8.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(18, 49).addBox(-0.5F, -10.0F, -4.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(23, 52).addBox(0.5F, -5.0F, -4.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(23, 52).addBox(-1.5F, -5.0F, -4.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition Stand = partdefinition.addOrReplaceChild("Stand",
				CubeListBuilder.create().texOffs(0, 30).addBox(-2.0F, -5.0F, -3.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(17, 34).addBox(-8.0F, 3.0F, 5.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(22, 39).addBox(-6.0F, 3.5F, -2.0F, 12.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(14, 29).addBox(-8.0F, 3.0F, -9.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(1, 45).addBox(6.0F, 3.0F, -7.0F, 2.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(1, 45).mirror().addBox(-8.0F, 3.0F, -7.0F, 2.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 19.0F, 1.0F));

		PartDefinition bone_r1 = Stand.addOrReplaceChild("bone_r1",
				CubeListBuilder.create().texOffs(22, 39).addBox(-6.0F, -1.0F, -1.0F, 12.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.5F, -1.0F, 0.0F, -1.5707999F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Cannon.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Pivot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Stand.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
