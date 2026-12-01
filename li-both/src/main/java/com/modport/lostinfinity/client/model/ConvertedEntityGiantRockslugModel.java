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

public class ConvertedEntityGiantRockslugModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_giant_rockslug_model"), "main");
	private final ModelPart Body;
	private final ModelPart faceTendril1;
	private final ModelPart faceTendril2;
	private final ModelPart faceTendril3;
	private final ModelPart faceTendril4;
	private final ModelPart faceTendril5;
	private final ModelPart faceTendril6;
	private final ModelPart faceTendril7;
	private final ModelPart faceTendril8;
	private final ModelPart chargers;
	private final ModelPart Crystal;

	public ConvertedEntityGiantRockslugModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.faceTendril1 = this.Body.getChild("faceTendril1");
		this.faceTendril2 = this.Body.getChild("faceTendril2");
		this.faceTendril3 = this.Body.getChild("faceTendril3");
		this.faceTendril4 = this.Body.getChild("faceTendril4");
		this.faceTendril5 = this.Body.getChild("faceTendril5");
		this.faceTendril6 = this.Body.getChild("faceTendril6");
		this.faceTendril7 = this.Body.getChild("faceTendril7");
		this.faceTendril8 = this.Body.getChild("faceTendril8");
		this.chargers = this.Body.getChild("chargers");
		this.Crystal = root.getChild("Crystal");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, 4.0F, 0.0F, 12.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 6).addBox(3.0F, 12.0F, 5.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 6).addBox(-4.0F, 12.0F, 5.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 6).addBox(-2.0F, 12.0F, 5.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 6).addBox(1.0F, 12.0F, 5.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(42, 26).addBox(0.0F, 4.0F, -5.0F, 6.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(42, 26).mirror().addBox(-6.0F, 4.0F, -5.0F, 6.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 24).addBox(-5.0F, -3.0F, 12.0F, 10.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition faceTendril1 = Body.addOrReplaceChild("faceTendril1",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 9.5F, 0.0F));

		PartDefinition faceTendril2 = Body.addOrReplaceChild("faceTendril2",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, 9.5F, 0.0F));

		PartDefinition faceTendril3 = Body.addOrReplaceChild("faceTendril3",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 9.5F, 0.0F));

		PartDefinition faceTendril4 = Body.addOrReplaceChild("faceTendril4",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 9.5F, 0.0F));

		PartDefinition faceTendril5 = Body.addOrReplaceChild("faceTendril5",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, 6.5F, 0.0F));

		PartDefinition faceTendril6 = Body.addOrReplaceChild("faceTendril6",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 6.5F, 0.0F));

		PartDefinition faceTendril7 = Body.addOrReplaceChild("faceTendril7",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 6.5F, 0.0F));

		PartDefinition faceTendril8 = Body.addOrReplaceChild("faceTendril8",
				CubeListBuilder.create().texOffs(42, 4).addBox(-0.5F, -0.5F, -9.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 6.5F, 0.0F));

		PartDefinition chargers = Body.addOrReplaceChild("chargers",
				CubeListBuilder.create().texOffs(0, 26).addBox(2.0F, -4.0F, -5.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 26).addBox(-5.0F, -4.0F, -5.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 26).addBox(-5.0F, -4.0F, 2.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 26).addBox(2.0F, -4.0F, 2.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 6.0F));

		PartDefinition Crystal = partdefinition.addOrReplaceChild("Crystal",
				CubeListBuilder.create().texOffs(46, 48).addBox(4.5F, -9.0F, 11.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(46, 48).mirror().addBox(-5.5F, -9.0F, 11.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 17.0F, 5.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Crystal.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
