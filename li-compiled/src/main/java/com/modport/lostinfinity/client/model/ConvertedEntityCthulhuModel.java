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

public class ConvertedEntityCthulhuModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_cthulhu_model"), "main");
	private final ModelPart Body_1;
	private final ModelPart Body_2;
	private final ModelPart Wing_Left_1;
	private final ModelPart Wing_Left_2;
	private final ModelPart Wing_Right_1;
	private final ModelPart Wing_Right_2;
	private final ModelPart Arm_Left_1;
	private final ModelPart Arm_Left_2;
	private final ModelPart Finger_Left_1;
	private final ModelPart Finger_Left_2;
	private final ModelPart Finger_Left_3;
	private final ModelPart Finger_Left_4;
	private final ModelPart Arm_Right_1;
	private final ModelPart Arm_Right_2;
	private final ModelPart Finger_Right_1;
	private final ModelPart Finger_Right_2;
	private final ModelPart Finger_Right_3;
	private final ModelPart Finger_Right_4;
	private final ModelPart Body_3;
	private final ModelPart Tentacles_Left_1;
	private final ModelPart Tentacles_Right_1;
	private final ModelPart Head_1;
	private final ModelPart head3_r1;
	private final ModelPart Head_Tentacle_Left_1;
	private final ModelPart Head_Tentacle_Left_2;
	private final ModelPart Head_Tentacle_Left_3;
	private final ModelPart Head_Tentacle_Left_4;
	private final ModelPart Head_Tentacle_Right_3;
	private final ModelPart Head_Tentacle_Right_4;
	private final ModelPart Head_Tentacle_Right_1;
	private final ModelPart Head_Tentacle_Right_2;

	public ConvertedEntityCthulhuModel(ModelPart root) {
		this.root = root;
		this.Body_1 = root.getChild("Body_1");
		this.Body_2 = this.Body_1.getChild("Body_2");
		this.Wing_Left_1 = this.Body_2.getChild("Wing_Left_1");
		this.Wing_Left_2 = this.Wing_Left_1.getChild("Wing_Left_2");
		this.Wing_Right_1 = this.Body_2.getChild("Wing_Right_1");
		this.Wing_Right_2 = this.Wing_Right_1.getChild("Wing_Right_2");
		this.Arm_Left_1 = this.Body_2.getChild("Arm_Left_1");
		this.Arm_Left_2 = this.Arm_Left_1.getChild("Arm_Left_2");
		this.Finger_Left_1 = this.Arm_Left_2.getChild("Finger_Left_1");
		this.Finger_Left_2 = this.Arm_Left_2.getChild("Finger_Left_2");
		this.Finger_Left_3 = this.Arm_Left_2.getChild("Finger_Left_3");
		this.Finger_Left_4 = this.Arm_Left_2.getChild("Finger_Left_4");
		this.Arm_Right_1 = this.Body_2.getChild("Arm_Right_1");
		this.Arm_Right_2 = this.Arm_Right_1.getChild("Arm_Right_2");
		this.Finger_Right_1 = this.Arm_Right_2.getChild("Finger_Right_1");
		this.Finger_Right_2 = this.Arm_Right_2.getChild("Finger_Right_2");
		this.Finger_Right_3 = this.Arm_Right_2.getChild("Finger_Right_3");
		this.Finger_Right_4 = this.Arm_Right_2.getChild("Finger_Right_4");
		this.Body_3 = this.Body_2.getChild("Body_3");
		this.Tentacles_Left_1 = this.Body_3.getChild("Tentacles_Left_1");
		this.Tentacles_Right_1 = this.Body_3.getChild("Tentacles_Right_1");
		this.Head_1 = this.Body_3.getChild("Head_1");
		this.head3_r1 = this.Head_1.getChild("head3_r1");
		this.Head_Tentacle_Left_1 = this.Head_1.getChild("Head_Tentacle_Left_1");
		this.Head_Tentacle_Left_2 = this.Head_Tentacle_Left_1.getChild("Head_Tentacle_Left_2");
		this.Head_Tentacle_Left_3 = this.Head_1.getChild("Head_Tentacle_Left_3");
		this.Head_Tentacle_Left_4 = this.Head_Tentacle_Left_3.getChild("Head_Tentacle_Left_4");
		this.Head_Tentacle_Right_3 = this.Head_1.getChild("Head_Tentacle_Right_3");
		this.Head_Tentacle_Right_4 = this.Head_Tentacle_Right_3.getChild("Head_Tentacle_Right_4");
		this.Head_Tentacle_Right_1 = this.Head_1.getChild("Head_Tentacle_Right_1");
		this.Head_Tentacle_Right_2 = this.Head_Tentacle_Right_1.getChild("Head_Tentacle_Right_2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body_1 = partdefinition.addOrReplaceChild("Body_1",
				CubeListBuilder.create().texOffs(0, 400).addBox(-32.0F, -71.0F, -30.0F, 64.0F, 71.0F, 49.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 29.0F, 0.0F));

		PartDefinition Body_2 = Body_1.addOrReplaceChild("Body_2",
				CubeListBuilder.create().texOffs(0, 526).addBox(-42.0F, -72.0F, -34.0F, 84.0F, 72.0F, 72.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -64.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Wing_Left_1 = Body_2.addOrReplaceChild("Wing_Left_1",
				CubeListBuilder.create().texOffs(424, 579).addBox(-11.0F, -141.0F, -14.0F, 22.0F, 149.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, -57.0F, 29.0F, -0.1317F, 0.0387F, 0.4271F));

		PartDefinition Wing_Left_2 = Wing_Left_1.addOrReplaceChild("Wing_Left_2",
				CubeListBuilder.create().texOffs(440, 379).addBox(-9.0F, -167.0F, -11.0F, 18.0F, 175.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(0.25F, -199.0F, -8.0F, 0.0F, 249.0F, 142.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -133.0F, 0.0F, -1.8442F, 0.1969F, 0.2179F));

		PartDefinition Wing_Right_1 = Body_2.addOrReplaceChild("Wing_Right_1",
				CubeListBuilder.create().texOffs(424, 579).mirror().addBox(-11.0F, -141.0F, -14.0F, 22.0F, 149.0F, 22.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-18.0F, -57.0F, 29.0F, -0.1317F, -0.0387F, -0.4271F));

		PartDefinition Wing_Right_2 = Wing_Right_1.addOrReplaceChild("Wing_Right_2",
				CubeListBuilder.create().texOffs(440, 379).mirror().addBox(-9.0F, -167.0F, -11.0F, 18.0F, 175.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 0).mirror().addBox(-0.25F, -199.0F, -8.0F, 0.0F, 249.0F, 142.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, -133.0F, 0.0F, -1.8442F, -0.1969F, -0.2179F));

		PartDefinition Arm_Left_1 = Body_2.addOrReplaceChild("Arm_Left_1",
				CubeListBuilder.create().texOffs(0, 796).addBox(-7.6360002F, -17.2796993F, -21.4969006F, 84.0F, 32.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(41.0F, -62.0F, 27.0F));

		PartDefinition Arm_Left_2 = Arm_Left_1.addOrReplaceChild("Arm_Left_2",
				CubeListBuilder.create().texOffs(0, 870).addBox(1.0F, -22.0F, -24.0F, 108.0F, 46.0F, 46.0F, new CubeDeformation(0.0F)).texOffs(221, 761).addBox(5.0F, -48.0F, -17.0F, 86.0F, 26.0F, 33.0F, new CubeDeformation(0.0F)), PartPose.offset(70.3639984F, -2.2797F, -4.4969001F));

		PartDefinition Finger_Left_1 = Arm_Left_2.addOrReplaceChild("Finger_Left_1",
				CubeListBuilder.create().texOffs(256, 719).addBox(-5.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(2, 973).addBox(21.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offset(105.0F, -17.0F, -18.0F));

		PartDefinition Finger_Left_2 = Arm_Left_2.addOrReplaceChild("Finger_Left_2",
				CubeListBuilder.create().texOffs(256, 719).addBox(-5.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(2, 973).addBox(21.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offset(105.0F, -17.0F, -1.0F));

		PartDefinition Finger_Left_3 = Arm_Left_2.addOrReplaceChild("Finger_Left_3",
				CubeListBuilder.create().texOffs(256, 719).addBox(-5.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(2, 973).addBox(21.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offset(105.0F, -17.0F, 16.0F));

		PartDefinition Finger_Left_4 = Arm_Left_2.addOrReplaceChild("Finger_Left_4",
				CubeListBuilder.create().texOffs(256, 719).addBox(-5.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(2, 973).addBox(21.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offset(98.0F, 10.0F, -31.0F));

		PartDefinition Arm_Right_1 = Body_2.addOrReplaceChild("Arm_Right_1",
				CubeListBuilder.create().texOffs(0, 796).mirror().addBox(-76.3639984F, -17.2796993F, -21.4969006F, 84.0F, 32.0F, 32.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-41.0F, -62.0F, 27.0F));

		PartDefinition Arm_Right_2 = Arm_Right_1.addOrReplaceChild("Arm_Right_2",
				CubeListBuilder.create().texOffs(0, 870).mirror().addBox(-109.0F, -22.0F, -24.0F, 108.0F, 46.0F, 46.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(221, 761).mirror().addBox(-91.0F, -48.0F, -17.0F, 86.0F, 26.0F, 33.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-70.3639984F, -2.2797F, -4.4969001F));

		PartDefinition Finger_Right_1 = Arm_Right_2.addOrReplaceChild("Finger_Right_1",
				CubeListBuilder.create().texOffs(256, 719).mirror().addBox(-49.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(2, 973).mirror().addBox(-95.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-105.0F, -17.0F, -18.0F));

		PartDefinition Finger_Right_2 = Arm_Right_2.addOrReplaceChild("Finger_Right_2",
				CubeListBuilder.create().texOffs(256, 719).mirror().addBox(-49.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(2, 973).mirror().addBox(-95.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-105.0F, -17.0F, -1.0F));

		PartDefinition Finger_Right_3 = Arm_Right_2.addOrReplaceChild("Finger_Right_3",
				CubeListBuilder.create().texOffs(256, 719).mirror().addBox(-49.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(2, 973).mirror().addBox(-95.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-105.0F, -17.0F, 16.0F));

		PartDefinition Finger_Right_4 = Arm_Right_2.addOrReplaceChild("Finger_Right_4",
				CubeListBuilder.create().texOffs(256, 719).mirror().addBox(-49.0F, -8.0F, -7.0F, 54.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(2, 973).mirror().addBox(-95.0F, -18.0F, 0.25F, 74.0F, 43.0F, 0.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-98.0F, 10.0F, -31.0F));

		PartDefinition Body_3 = Body_2.addOrReplaceChild("Body_3",
				CubeListBuilder.create().texOffs(0, 680).addBox(-34.0F, -48.0F, -31.0F, 68.0F, 48.0F, 53.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -59.75F, 2.25F, 0.3927F, 0.0F, 0.0F));

		PartDefinition Tentacles_Left_1 = Body_3.addOrReplaceChild("Tentacles_Left_1",
				CubeListBuilder.create().texOffs(254, 489).addBox(0.0F, -48.0F, -25.0F, 0.0F, 48.0F, 53.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -48.0F, -6.0F, 0.0F, 0.0F, 0.7854F));

		PartDefinition Tentacles_Right_1 = Body_3.addOrReplaceChild("Tentacles_Right_1",
				CubeListBuilder.create().texOffs(254, 489).mirror().addBox(0.0F, -48.0F, -25.0F, 0.0F, 48.0F, 53.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-32.0F, -48.0F, -6.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition Head_1 = Body_3.addOrReplaceChild("Head_1",
				CubeListBuilder.create().texOffs(275, 829).addBox(-19.0F, -19.0F, -37.0F, 38.0F, 20.0F, 62.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -39.0F, -25.0F, 0.7854F, 0.0F, 0.0F));

		PartDefinition head3_r1 = Head_1.addOrReplaceChild("head3_r1",
				CubeListBuilder.create().texOffs(333, 650).addBox(-9.0F, 0.0F, -30.0F, 18.0F, 10.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(333, 617).addBox(-9.0F, 0.0F, -19.0F, 18.0F, 10.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -19.0F, -37.0F, 0.3927F, 0.0F, 0.0F));

		PartDefinition Head_Tentacle_Left_1 = Head_1.addOrReplaceChild("Head_Tentacle_Left_1",
				CubeListBuilder.create().texOffs(205, 689).addBox(-3.0F, -5.0F, -6.0F, 25.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -10.0F, -16.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition Head_Tentacle_Left_2 = Head_Tentacle_Left_1.addOrReplaceChild("Head_Tentacle_Left_2",
				CubeListBuilder.create().texOffs(289, 691).addBox(-6.0F, -3.0F, -4.0F, 34.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(22.0F, 0.0F, 0.0F, 0.1388F, 0.2383F, 0.3561F));

		PartDefinition Head_Tentacle_Left_3 = Head_1.addOrReplaceChild("Head_Tentacle_Left_3",
				CubeListBuilder.create().texOffs(205, 689).addBox(-3.0F, -5.0F, -6.0F, 25.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -7.0F, -30.0F, 0.2074F, 1.169F, 0.2248F));

		PartDefinition Head_Tentacle_Left_4 = Head_Tentacle_Left_3.addOrReplaceChild("Head_Tentacle_Left_4",
				CubeListBuilder.create().texOffs(289, 691).addBox(-6.0F, -3.0F, -4.0F, 34.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(22.0F, 0.0F, 0.0F, 0.1189F, 0.2437F, 0.3123F));

		PartDefinition Head_Tentacle_Right_3 = Head_1.addOrReplaceChild("Head_Tentacle_Right_3",
				CubeListBuilder.create().texOffs(205, 689).mirror().addBox(-22.0F, -5.0F, -6.0F, 25.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-13.0F, -7.0F, -30.0F, 0.2074F, -1.169F, -0.2248F));

		PartDefinition Head_Tentacle_Right_4 = Head_Tentacle_Right_3.addOrReplaceChild("Head_Tentacle_Right_4",
				CubeListBuilder.create().texOffs(289, 691).mirror().addBox(-28.0F, -3.0F, -4.0F, 34.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-22.0F, 0.0F, 0.0F, 0.1351F, -0.2382F, -0.3564F));

		PartDefinition Head_Tentacle_Right_1 = Head_1.addOrReplaceChild("Head_Tentacle_Right_1",
				CubeListBuilder.create().texOffs(205, 689).mirror().addBox(-22.0F, -5.0F, -6.0F, 25.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-17.0F, -10.0F, -16.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition Head_Tentacle_Right_2 = Head_Tentacle_Right_1.addOrReplaceChild("Head_Tentacle_Right_2",
				CubeListBuilder.create().texOffs(289, 691).mirror().addBox(-28.0F, -3.0F, -4.0F, 34.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-22.0F, 0.0F, 0.0F, 0.1351F, -0.2382F, -0.3564F));

		return LayerDefinition.create(meshdefinition, 512, 1024);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Wing_Left_1").ifPresent(part -> part.zRot += Mth.sin(ageInTicks * 0.3F) * 0.35F);
		this.getAnyDescendantWithName("Wing_Right_1").ifPresent(part -> part.zRot += -Mth.sin(ageInTicks * 0.3F) * 0.35F);
		this.getAnyDescendantWithName("Arm_Left_1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("Arm_Right_1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("Head_1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
