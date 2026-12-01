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

public class ConvertedEntityGiantFyreweedModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_giant_fyreweed_model"), "main");
	private final ModelPart root_2;
	private final ModelPart vine1;
	private final ModelPart bulb;
	private final ModelPart vine2;
	private final ModelPart bulb2;
	private final ModelPart bulb3;
	private final ModelPart bulb4;
	private final ModelPart bulb5;
	private final ModelPart bulb6;
	private final ModelPart sidebulb1;
	private final ModelPart sidebulb2;
	private final ModelPart sidebulb3;
	private final ModelPart sidebulb4;

	public ConvertedEntityGiantFyreweedModel(ModelPart root) {
		this.root = root;
		this.root_2 = root.getChild("root");
		this.vine1 = this.root_2.getChild("vine1");
		this.bulb = this.root_2.getChild("bulb");
		this.vine2 = this.root_2.getChild("vine2");
		this.bulb2 = this.root_2.getChild("bulb2");
		this.bulb3 = this.root_2.getChild("bulb3");
		this.bulb4 = this.root_2.getChild("bulb4");
		this.bulb5 = this.root_2.getChild("bulb5");
		this.bulb6 = this.root_2.getChild("bulb6");
		this.sidebulb1 = this.root_2.getChild("sidebulb1");
		this.sidebulb2 = this.root_2.getChild("sidebulb2");
		this.sidebulb3 = this.root_2.getChild("sidebulb3");
		this.sidebulb4 = this.root_2.getChild("sidebulb4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition root_2 = partdefinition.addOrReplaceChild("root",
				CubeListBuilder.create(), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition vine1 = root_2.addOrReplaceChild("vine1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bulb = root_2.addOrReplaceChild("bulb",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, 16.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition vine2 = root_2.addOrReplaceChild("vine2",
				CubeListBuilder.create().texOffs(43, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bulb2 = root_2.addOrReplaceChild("bulb2",
				CubeListBuilder.create().texOffs(10, 17).addBox(-5.0F, 17.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bulb3 = root_2.addOrReplaceChild("bulb3",
				CubeListBuilder.create().texOffs(0, 39).addBox(3.0F, 14.0F, -6.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bulb4 = root_2.addOrReplaceChild("bulb4",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, 14.0F, -6.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bulb5 = root_2.addOrReplaceChild("bulb5",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, 14.0F, 3.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition bulb6 = root_2.addOrReplaceChild("bulb6",
				CubeListBuilder.create().texOffs(0, 39).addBox(3.0F, 14.0F, 3.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition sidebulb1 = root_2.addOrReplaceChild("sidebulb1",
				CubeListBuilder.create().texOffs(40, 37).addBox(-3.0F, 7.0F, -3.1F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(22, 9).addBox(-2.0F, 10.0F, -2.1F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(43, 0).addBox(-1.0F, -3.0F, -4.1F, 1.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-4.0F, -3.0F, -0.1F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6109F));

		PartDefinition sidebulb2 = root_2.addOrReplaceChild("sidebulb2",
				CubeListBuilder.create().texOffs(40, 37).mirror().addBox(-3.0F, 7.0F, -2.9F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(22, 9).mirror().addBox(-2.0F, 10.0F, -1.9F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(43, 0).mirror().addBox(0.0F, -3.0F, -3.9F, 1.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-4.0F, -3.0F, 0.1F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition sidebulb3 = root_2.addOrReplaceChild("sidebulb3",
				CubeListBuilder.create().texOffs(40, 37).mirror().addBox(-2.9F, 7.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(22, 1).mirror().addBox(-1.9F, 10.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(43, 0).mirror().addBox(0.1F, -3.0F, -4.0F, 1.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-3.9F, -3.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 1.0F, 0.6109F, 0.0F, 0.0F));

		PartDefinition sidebulb4 = root_2.addOrReplaceChild("sidebulb4",
				CubeListBuilder.create().texOffs(40, 37).mirror().addBox(-3.1F, 7.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(22, 1).mirror().addBox(-2.1F, 10.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(43, 0).mirror().addBox(-0.1F, -3.0F, -4.0F, 1.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-4.1F, -3.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(1.0F, 0.0F, -2.0F, -0.6109F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityGiantFyreweedModelAnimation.ConvertedEntityGiantFyreweedModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.root_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
