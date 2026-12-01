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

public class ConvertedEntityShroomiteModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_shroomite_model"), "main");
	private final ModelPart Body_1;
	private final ModelPart Leg_Left_1;
	private final ModelPart Leg_Right_1;
	private final ModelPart Cap_1;

	public ConvertedEntityShroomiteModel(ModelPart root) {
		this.root = root;
		this.Body_1 = root.getChild("Body_1");
		this.Leg_Left_1 = this.Body_1.getChild("Leg_Left_1");
		this.Leg_Right_1 = this.Body_1.getChild("Leg_Right_1");
		this.Cap_1 = this.Body_1.getChild("Cap_1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body_1 = partdefinition.addOrReplaceChild("Body_1",
				CubeListBuilder.create().texOffs(0, 18).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		PartDefinition Leg_Left_1 = Body_1.addOrReplaceChild("Leg_Left_1",
				CubeListBuilder.create().texOffs(26, 22).addBox(-1.25F, 1.0F, -1.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.75F, 4.0F, 0.0F));

		PartDefinition Leg_Right_1 = Body_1.addOrReplaceChild("Leg_Right_1",
				CubeListBuilder.create().texOffs(26, 22).mirror().addBox(-1.75F, 1.0F, -1.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.75F, 4.0F, 0.0F));

		PartDefinition Cap_1 = Body_1.addOrReplaceChild("Cap_1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, 0.0F, -6.0F, 12.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(36, 23).addBox(-3.5F, 5.0F, -3.5F, 7.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityShroomiteModelAnimation.ConvertedEntityShroomiteModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
