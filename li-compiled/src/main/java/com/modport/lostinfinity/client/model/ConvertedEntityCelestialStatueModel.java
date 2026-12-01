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

public class ConvertedEntityCelestialStatueModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_celestial_statue_model"), "main");
	private final ModelPart Body_1;
	private final ModelPart Body_2;
	private final ModelPart Head;
	private final ModelPart Armleft_Shoulder;
	private final ModelPart Armleft_1;
	private final ModelPart Armleft_2;
	private final ModelPart Armleft_3;
	private final ModelPart Finger_Left_1;
	private final ModelPart Finger_Left_2;
	private final ModelPart Finger_Left_3;
	private final ModelPart Finger_Left_4;
	private final ModelPart Finger_Left_5;
	private final ModelPart Armright_Shoulder;
	private final ModelPart Armright_1;
	private final ModelPart Armright_2;
	private final ModelPart Armright_3;
	private final ModelPart Finger_Right_1;
	private final ModelPart Finger_Right_2;
	private final ModelPart Finger_Right_3;
	private final ModelPart Finger_Right_4;
	private final ModelPart Finger_Right_5;
	private final ModelPart Leg_Left_1;
	private final ModelPart Leg_Left_2;
	private final ModelPart Leg_Left_3;
	private final ModelPart Leg_Right_1;
	private final ModelPart Leg_Right_2;
	private final ModelPart Leg_Right_3;

	public ConvertedEntityCelestialStatueModel(ModelPart root) {
		this.root = root;
		this.Body_1 = root.getChild("Body_1");
		this.Body_2 = this.Body_1.getChild("Body_2");
		this.Head = this.Body_2.getChild("Head");
		this.Armleft_Shoulder = this.Body_2.getChild("Armleft_Shoulder");
		this.Armleft_1 = this.Armleft_Shoulder.getChild("Armleft_1");
		this.Armleft_2 = this.Armleft_1.getChild("Armleft_2");
		this.Armleft_3 = this.Armleft_2.getChild("Armleft_3");
		this.Finger_Left_1 = this.Armleft_3.getChild("Finger_Left_1");
		this.Finger_Left_2 = this.Armleft_3.getChild("Finger_Left_2");
		this.Finger_Left_3 = this.Armleft_3.getChild("Finger_Left_3");
		this.Finger_Left_4 = this.Armleft_3.getChild("Finger_Left_4");
		this.Finger_Left_5 = this.Armleft_3.getChild("Finger_Left_5");
		this.Armright_Shoulder = this.Body_2.getChild("Armright_Shoulder");
		this.Armright_1 = this.Armright_Shoulder.getChild("Armright_1");
		this.Armright_2 = this.Armright_1.getChild("Armright_2");
		this.Armright_3 = this.Armright_2.getChild("Armright_3");
		this.Finger_Right_1 = this.Armright_3.getChild("Finger_Right_1");
		this.Finger_Right_2 = this.Armright_3.getChild("Finger_Right_2");
		this.Finger_Right_3 = this.Armright_3.getChild("Finger_Right_3");
		this.Finger_Right_4 = this.Armright_3.getChild("Finger_Right_4");
		this.Finger_Right_5 = this.Armright_3.getChild("Finger_Right_5");
		this.Leg_Left_1 = this.Body_1.getChild("Leg_Left_1");
		this.Leg_Left_2 = this.Leg_Left_1.getChild("Leg_Left_2");
		this.Leg_Left_3 = this.Leg_Left_2.getChild("Leg_Left_3");
		this.Leg_Right_1 = this.Body_1.getChild("Leg_Right_1");
		this.Leg_Right_2 = this.Leg_Right_1.getChild("Leg_Right_2");
		this.Leg_Right_3 = this.Leg_Right_2.getChild("Leg_Right_3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body_1 = partdefinition.addOrReplaceChild("Body_1",
				CubeListBuilder.create().texOffs(0, 103).addBox(-21.0F, -101.0F, -15.0F, 42.0F, 34.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -15.0F, 0.0F));

		PartDefinition Body_2 = Body_1.addOrReplaceChild("Body_2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-29.5F, -57.75F, -15.0F, 59.0F, 57.0F, 32.0F, new CubeDeformation(0.0F)).texOffs(103, 183).addBox(-15.5F, -61.75F, -11.0F, 31.0F, 10.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -100.25F, 0.0F));

		PartDefinition Head = Body_2.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(155, 99).addBox(-16.5F, -40.0F, -19.0F, 33.0F, 40.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -61.75F, 0.0F));

		PartDefinition Armleft_Shoulder = Body_2.addOrReplaceChild("Armleft_Shoulder",
				CubeListBuilder.create().texOffs(73, 227).addBox(-15.7060003F, -38.4944F, -21.0F, 24.0F, 52.0F, 45.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(49.0F, -45.75F, 0.0F, 0.0F, 0.0F, -1.3526F));

		PartDefinition Armleft_1 = Armleft_Shoulder.addOrReplaceChild("Armleft_1",
				CubeListBuilder.create().texOffs(327, 11).addBox(-5.0F, -30.5F, -5.0F, 10.0F, 35.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(194, 35).addBox(-9.0F, -30.5F, -9.0F, 18.0F, 35.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.75F, 2.5253999F, 2.0F, 0.0F, 0.0F, -1.789F));

		PartDefinition Armleft_2 = Armleft_1.addOrReplaceChild("Armleft_2",
				CubeListBuilder.create().texOffs(271, 64).addBox(-12.7060003F, -42.4944F, -13.0F, 26.0F, 44.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.2985F, -29.9151993F, 0.0F));

		PartDefinition Armleft_3 = Armleft_2.addOrReplaceChild("Armleft_3",
				CubeListBuilder.create().texOffs(354, 153).addBox(-5.7059999F, -36.4944F, -7.0F, 12.0F, 44.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(227, 185).addBox(-8.7060003F, -37.4944F, -10.0F, 18.0F, 44.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -40.0F, 0.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition Finger_Left_1 = Armleft_3.addOrReplaceChild("Finger_Left_1",
				CubeListBuilder.create().texOffs(122, 99).addBox(-1.706F, -19.4944F, -3.0F, 4.0F, 22.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -36.0F, -5.0F));

		PartDefinition Finger_Left_2 = Armleft_3.addOrReplaceChild("Finger_Left_2",
				CubeListBuilder.create().texOffs(201, 234).addBox(-1.706F, -23.4944F, -3.0F, 4.0F, 26.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -36.0F, -5.0F));

		PartDefinition Finger_Left_3 = Armleft_3.addOrReplaceChild("Finger_Left_3",
				CubeListBuilder.create().texOffs(175, 237).addBox(-1.706F, -21.4944F, -3.0F, 4.0F, 24.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -36.0F, -5.0F));

		PartDefinition Finger_Left_4 = Armleft_3.addOrReplaceChild("Finger_Left_4",
				CubeListBuilder.create().texOffs(99, 173).addBox(-0.706F, -16.4944F, -3.0F, 4.0F, 20.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, -31.0F, -5.0F));

		PartDefinition Finger_Left_5 = Armleft_3.addOrReplaceChild("Finger_Left_5",
				CubeListBuilder.create().texOffs(97, 243).addBox(-1.706F, -16.4944F, -3.0F, 3.0F, 18.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -35.0F, -5.0F));

		PartDefinition Armright_Shoulder = Body_2.addOrReplaceChild("Armright_Shoulder",
				CubeListBuilder.create().texOffs(73, 227).mirror().addBox(-8.2939997F, -38.4944F, -21.0F, 24.0F, 52.0F, 45.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-49.0F, -45.75F, 0.0F, 0.0F, 0.0F, 1.3526F));

		PartDefinition Armright_1 = Armright_Shoulder.addOrReplaceChild("Armright_1",
				CubeListBuilder.create().texOffs(327, 11).mirror().addBox(-5.0F, -31.5F, -5.0F, 10.0F, 35.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(194, 34).mirror().addBox(-9.0F, -31.5F, -9.0F, 18.0F, 35.0F, 18.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(11.7736998F, 2.309F, 2.0F, 0.0F, 0.0F, 1.789F));

		PartDefinition Armright_2 = Armright_1.addOrReplaceChild("Armright_2",
				CubeListBuilder.create().texOffs(271, 64).mirror().addBox(-13.2939997F, -42.4944F, -13.0F, 26.0F, 44.0F, 26.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.2985F, -30.9151993F, 0.0F));

		PartDefinition Armright_3 = Armright_2.addOrReplaceChild("Armright_3",
				CubeListBuilder.create().texOffs(354, 153).mirror().addBox(-6.2940001F, -36.4944F, -7.0F, 12.0F, 44.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(227, 185).mirror().addBox(-9.2939997F, -37.4944F, -10.0F, 18.0F, 44.0F, 20.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -40.0F, 0.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Finger_Right_1 = Armright_3.addOrReplaceChild("Finger_Right_1",
				CubeListBuilder.create().texOffs(122, 99).mirror().addBox(-2.2939999F, -19.4944F, -3.0F, 4.0F, 22.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, -36.0F, -5.0F));

		PartDefinition Finger_Right_2 = Armright_3.addOrReplaceChild("Finger_Right_2",
				CubeListBuilder.create().texOffs(201, 234).mirror().addBox(-2.2939999F, -23.4944F, -3.0F, 4.0F, 26.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-1.0F, -36.0F, -5.0F));

		PartDefinition Finger_Right_3 = Armright_3.addOrReplaceChild("Finger_Right_3",
				CubeListBuilder.create().texOffs(175, 237).mirror().addBox(-2.2939999F, -21.4944F, -3.0F, 4.0F, 24.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-6.0F, -36.0F, -5.0F));

		PartDefinition Finger_Right_4 = Armright_3.addOrReplaceChild("Finger_Right_4",
				CubeListBuilder.create().texOffs(99, 173).mirror().addBox(-3.2939999F, -16.4944F, -3.0F, 4.0F, 20.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-10.0F, -31.0F, -5.0F));

		PartDefinition Finger_Right_5 = Armright_3.addOrReplaceChild("Finger_Right_5",
				CubeListBuilder.create().texOffs(97, 243).mirror().addBox(-1.294F, -16.4944F, -3.0F, 3.0F, 18.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(8.0F, -35.0F, -5.0F));

		PartDefinition Leg_Left_1 = Body_1.addOrReplaceChild("Leg_Left_1",
				CubeListBuilder.create().texOffs(0, 174).mirror().addBox(-18.0F, -10.0F, -13.0F, 21.0F, 48.0F, 26.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(21.0F, -71.0F, 2.0F));

		PartDefinition Leg_Left_2 = Leg_Left_1.addOrReplaceChild("Leg_Left_2",
				CubeListBuilder.create().texOffs(309, 141).mirror().addBox(-5.0F, -4.0F, -5.0F, 10.0F, 57.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 254).mirror().addBox(-8.0F, -4.0F, -8.0F, 16.0F, 57.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-7.0F, 38.0F, 0.0F));

		PartDefinition Leg_Left_3 = Leg_Left_2.addOrReplaceChild("Leg_Left_3",
				CubeListBuilder.create().texOffs(270, 82).mirror().addBox(-12.0F, -1.0F, -16.0F, 24.0F, 22.0F, 30.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 51.0F, 0.0F));

		PartDefinition Leg_Right_1 = Body_1.addOrReplaceChild("Leg_Right_1",
				CubeListBuilder.create().texOffs(0, 174).addBox(-3.0F, -10.0F, -13.0F, 21.0F, 48.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offset(-21.0F, -71.0F, 2.0F));

		PartDefinition Leg_Right_2 = Leg_Right_1.addOrReplaceChild("Leg_Right_2",
				CubeListBuilder.create().texOffs(309, 141).addBox(-5.0F, -4.0F, -5.0F, 10.0F, 57.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(0, 254).addBox(-8.0F, -4.0F, -8.0F, 16.0F, 57.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 38.0F, 0.0F));

		PartDefinition Leg_Right_3 = Leg_Right_2.addOrReplaceChild("Leg_Right_3",
				CubeListBuilder.create().texOffs(270, 82).addBox(-12.0F, -1.0F, -16.0F, 24.0F, 22.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 51.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Leg_Left_1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg_Right_1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
