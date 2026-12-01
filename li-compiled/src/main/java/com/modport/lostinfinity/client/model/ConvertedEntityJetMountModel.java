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

public class ConvertedEntityJetMountModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_jet_mount_model"), "main");
	private final ModelPart Rocket;
	private final ModelPart fin_r1;
	private final ModelPart fin_r2;

	public ConvertedEntityJetMountModel(ModelPart root) {
		this.root = root;
		this.Rocket = root.getChild("Rocket");
		this.fin_r1 = this.Rocket.getChild("fin_r1");
		this.fin_r2 = this.Rocket.getChild("fin_r2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Rocket = partdefinition.addOrReplaceChild("Rocket",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -5.0F, -10.0F, 10.0F, 10.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(46, 5).addBox(0.0F, -12.0F, 5.0F, 1.0F, 7.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(42, 30).addBox(-5.0F, -5.0F, -9.0F, 10.0F, 10.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(42, 41).addBox(-5.0F, -5.0F, -7.0F, 10.0F, 10.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(42, 53).addBox(-5.0F, -5.0F, -5.0F, 10.0F, 10.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(0, 0).addBox(-4.0F, -4.0F, -12.0F, 8.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 11).addBox(-3.0F, -3.0F, -14.0F, 6.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(-2.0F, -2.0F, -16.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(55, 1).addBox(-1.0F, -1.0F, -18.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(41, 7).addBox(-0.5F, -0.5F, -22.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 45).addBox(-5.0F, -5.0F, 14.0F, 10.0F, 10.0F, 4.0F, new CubeDeformation(0.6F)).texOffs(0, 31).addBox(-5.0F, -5.0F, 10.0F, 10.0F, 10.0F, 3.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 19.0F, 1.0F));

		PartDefinition fin_r1 = Rocket.addOrReplaceChild("fin_r1",
				CubeListBuilder.create().texOffs(46, 5).mirror().addBox(-5.5F, -19.0F, -3.5F, 1.0F, 7.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.5F, -8.0F, 8.5F, 0.0F, 0.0F, -2.3562F));

		PartDefinition fin_r2 = Rocket.addOrReplaceChild("fin_r2",
				CubeListBuilder.create().texOffs(46, 5).addBox(4.5F, -19.0F, -3.5F, 1.0F, 7.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, -8.0F, 8.5F, 0.0F, 0.0F, 2.3562F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Rocket.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
