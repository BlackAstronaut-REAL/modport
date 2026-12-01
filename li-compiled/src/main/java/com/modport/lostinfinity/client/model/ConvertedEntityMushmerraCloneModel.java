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

public class ConvertedEntityMushmerraCloneModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_mushmerra_clone_model"), "main");
	private final ModelPart Body_1;
	private final ModelPart body2_r1;
	private final ModelPart Neck_1;
	private final ModelPart neck2_r1;
	private final ModelPart Head_1;
	private final ModelPart head2_r1;
	private final ModelPart Body_2;
	private final ModelPart Leg_Left_1;
	private final ModelPart Leg_Right_1;
	private final ModelPart Arm_Left_1;
	private final ModelPart Arm_Right_1;
	private final ModelPart armright3_r1;

	public ConvertedEntityMushmerraCloneModel(ModelPart root) {
		this.root = root;
		this.Body_1 = root.getChild("Body_1");
		this.body2_r1 = this.Body_1.getChild("body2_r1");
		this.Neck_1 = this.Body_1.getChild("Neck_1");
		this.neck2_r1 = this.Neck_1.getChild("neck2_r1");
		this.Head_1 = this.Neck_1.getChild("Head_1");
		this.head2_r1 = this.Head_1.getChild("head2_r1");
		this.Body_2 = this.Body_1.getChild("Body_2");
		this.Leg_Left_1 = this.Body_2.getChild("Leg_Left_1");
		this.Leg_Right_1 = this.Body_2.getChild("Leg_Right_1");
		this.Arm_Left_1 = this.Body_1.getChild("Arm_Left_1");
		this.Arm_Right_1 = this.Body_1.getChild("Arm_Right_1");
		this.armright3_r1 = this.Arm_Right_1.getChild("armright3_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body_1 = partdefinition.addOrReplaceChild("Body_1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -7.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -2.0F, 0.3927F, 0.0F, 0.0F));

		PartDefinition body2_r1 = Body_1.addOrReplaceChild("body2_r1",
				CubeListBuilder.create().texOffs(50, 0).addBox(0.0F, -27.0F, -13.0F, 0.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, 0.0F, -0.3927F, 0.0F, 0.0F));

		PartDefinition Neck_1 = Body_1.addOrReplaceChild("Neck_1",
				CubeListBuilder.create().texOffs(11, 25).addBox(-2.0F, -2.0F, -9.0F, 4.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -6.0F));

		PartDefinition neck2_r1 = Neck_1.addOrReplaceChild("neck2_r1",
				CubeListBuilder.create().texOffs(30, 31).addBox(-2.0F, 11.0F, -26.0F, 4.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, 6.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition Head_1 = Neck_1.addOrReplaceChild("Head_1",
				CubeListBuilder.create(), PartPose.offset(0.0F, -11.0F, -7.0F));

		PartDefinition head2_r1 = Head_1.addOrReplaceChild("head2_r1",
				CubeListBuilder.create().texOffs(0, 48).addBox(-4.0F, 6.0F, -34.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(12, 39).addBox(-2.0F, 11.0F, -30.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 26.0F, 13.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition Body_2 = Body_1.addOrReplaceChild("Body_2",
				CubeListBuilder.create().texOffs(64, 14).addBox(-3.0F, -4.0F, 0.0F, 6.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(37, -11).addBox(0.0F, -12.0F, 0.0F, 0.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, 3.0F, -0.7854F, 0.0F, 0.0F));

		PartDefinition Leg_Left_1 = Body_2.addOrReplaceChild("Leg_Left_1",
				CubeListBuilder.create().texOffs(114, 34).addBox(0.0F, -3.0F, -2.0F, 3.0F, 19.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 1.0F, 9.0F, 0.3927F, 0.0F, 0.0F));

		PartDefinition Leg_Right_1 = Body_2.addOrReplaceChild("Leg_Right_1",
				CubeListBuilder.create().texOffs(114, 34).mirror().addBox(-3.0F, -3.0F, -2.0F, 3.0F, 19.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, 1.0F, 9.0F, 0.3927F, 0.0F, 0.0F));

		PartDefinition Arm_Left_1 = Body_1.addOrReplaceChild("Arm_Left_1",
				CubeListBuilder.create().texOffs(110, 0).addBox(0.0F, -5.0F, -3.0F, 4.0F, 27.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -5.0F, -1.0F, -0.3927F, 0.0F, 0.0F));

		PartDefinition Arm_Right_1 = Body_1.addOrReplaceChild("Arm_Right_1",
				CubeListBuilder.create().texOffs(110, 0).mirror().addBox(-4.0F, -5.0F, -3.0F, 4.0F, 27.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-2.0F, -10.0F, -2.0F, 0.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-6.0F, -5.0F, -1.0F, -0.3927F, 0.0F, 0.0F));

		PartDefinition armright3_r1 = Arm_Right_1.addOrReplaceChild("armright3_r1",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-1.0F, -27.0F, 6.0F, 0.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 17.0F, 1.0F, 0.0F, -1.5707999F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityMushmerraCloneModelAnimation.ConvertedEntityMushmerraCloneModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head_1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
