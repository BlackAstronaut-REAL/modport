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

public class ConvertedEntityVilebulbModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_vilebulb_model"), "main");
	private final ModelPart Cube;
	private final ModelPart bone;
	private final ModelPart bone4;
	private final ModelPart bone5;
	private final ModelPart bone6;
	private final ModelPart bone2;
	private final ModelPart bone3;

	public ConvertedEntityVilebulbModel(ModelPart root) {
		this.root = root;
		this.Cube = root.getChild("Cube");
		this.bone = this.Cube.getChild("bone");
		this.bone4 = this.Cube.getChild("bone4");
		this.bone5 = this.Cube.getChild("bone5");
		this.bone6 = this.Cube.getChild("bone6");
		this.bone2 = this.Cube.getChild("bone2");
		this.bone3 = this.Cube.getChild("bone3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Cube = partdefinition.addOrReplaceChild("Cube",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -8.0F, -8.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition bone = Cube.addOrReplaceChild("bone",
				CubeListBuilder.create().texOffs(1, 1).addBox(6.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(6.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -8.0F, 0.0F));

		PartDefinition bone4 = Cube.addOrReplaceChild("bone4",
				CubeListBuilder.create().texOffs(1, 1).addBox(6.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(6.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 0.0F, 0.0F, 0.0F, -3.1415999F));

		PartDefinition bone5 = Cube.addOrReplaceChild("bone5",
				CubeListBuilder.create().texOffs(1, 1).addBox(6.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(6.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 8.0F, -1.5707999F, 0.0F, -3.1415999F));

		PartDefinition bone6 = Cube.addOrReplaceChild("bone6",
				CubeListBuilder.create().texOffs(1, 1).addBox(6.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(6.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 1.5707999F, 0.0F, -3.1415999F));

		PartDefinition bone2 = Cube.addOrReplaceChild("bone2",
				CubeListBuilder.create().texOffs(1, 1).addBox(6.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-7.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(6.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 0.0F, 0.0F, 0.0F, 0.0F, 1.5707999F));

		PartDefinition bone3 = Cube.addOrReplaceChild("bone3",
				CubeListBuilder.create().texOffs(1, 1).mirror().addBox(-7.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 1).mirror().addBox(6.0F, -9.0F, -7.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 1).mirror().addBox(6.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 1).mirror().addBox(-7.0F, -9.0F, 6.0F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.0F, 0.0F, 0.0F, 0.0F, 0.0F, -1.5707999F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Cube.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
