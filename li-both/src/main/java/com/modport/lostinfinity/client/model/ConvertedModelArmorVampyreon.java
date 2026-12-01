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
import net.minecraft.world.entity.EquipmentSlot;
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedModelArmorVampyreon<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_vampyreon"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart wingR;
	private final ModelPart WingR3_r1;
	private final ModelPart WingR2_r1;
	private final ModelPart wingL;
	private final ModelPart WingL3_r1;
	private final ModelPart WingL2_r1;
	private final ModelPart LeftArmLayer_r1;
	private final ModelPart LeftArmLayer_r2;
	private final ModelPart RightBoot;
	private final ModelPart LeftBoot;

	public ConvertedModelArmorVampyreon(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.wingR = this.field_78115_e.getChild("wingR");
		this.WingR3_r1 = this.wingR.getChild("WingR3_r1");
		this.WingR2_r1 = this.wingR.getChild("WingR2_r1");
		this.wingL = this.field_78115_e.getChild("wingL");
		this.WingL3_r1 = this.wingL.getChild("WingL3_r1");
		this.WingL2_r1 = this.wingL.getChild("WingL2_r1");
		this.LeftArmLayer_r1 = this.field_178724_i.getChild("LeftArmLayer_r1");
		this.LeftArmLayer_r2 = this.field_178724_i.getChild("LeftArmLayer_r2");
		this.RightBoot = root.getChild("right_leg").getChild("RightBoot");
		this.LeftBoot = root.getChild("left_leg").getChild("LeftBoot");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();
		PartDefinition bridgeHeadAnchor = partdefinition.addOrReplaceChild("head", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeHatAnchor = partdefinition.addOrReplaceChild("hat", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeBodyAnchor = partdefinition.addOrReplaceChild("body", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeRightArmAnchor = partdefinition.addOrReplaceChild("right_arm", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeLeftArmAnchor = partdefinition.addOrReplaceChild("left_arm", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeRightLegAnchor = partdefinition.addOrReplaceChild("right_leg", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeLeftLegAnchor = partdefinition.addOrReplaceChild("left_leg", CubeListBuilder.create(), PartPose.ZERO);

		PartDefinition field_78116_c = bridgeHeadAnchor.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(66, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(50, 52).addBox(-2.25F, -1.0F, -5.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(72, 50).addBox(-3.25F, -9.0F, -5.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(111, 34).addBox(-5.0F, -4.0F, -3.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(111, 34).addBox(4.0F, -4.0F, -3.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(111, 23).addBox(-5.0F, -8.0F, -1.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(111, 23).mirror().addBox(4.0F, -8.0F, -1.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(72, 50).addBox(2.75F, -9.0F, -5.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(106, 2).addBox(2.5F, -11.0F, -1.0F, 1.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(106, 2).mirror().addBox(-3.0F, -11.0F, -1.0F, 1.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 41).addBox(-1.25F, -9.0F, -5.0F, 3.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(50, 52).addBox(1.25F, -1.0F, -5.0F, 1.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(61, 52).addBox(-0.5F, -1.5F, -4.8000002F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = bridgeBodyAnchor.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(38, 32).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.4F)).texOffs(18, 52).addBox(-2.5F, 3.0F, -3.5F, 5.0F, 5.0F, 2.0F, new CubeDeformation(0.25F)).texOffs(18, 40).addBox(-3.5F, 2.0F, -3.0F, 7.0F, 7.0F, 2.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = bridgeRightArmAnchor.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(101, 50).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.5F)).texOffs(91, 50).addBox(-4.0F, -2.0F, -2.25F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(91, 50).addBox(-4.0F, -2.0F, 1.25F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178724_i = bridgeLeftArmAnchor.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(101, 50).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.5F)).texOffs(116, 50).addBox(3.5F, -1.5F, 1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(116, 50).addBox(3.5F, 0.5F, 1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(116, 50).addBox(3.5F, -1.5F, -2.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(116, 50).addBox(3.5F, 0.5F, -2.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178721_j = bridgeRightLegAnchor.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178722_k = bridgeLeftLegAnchor.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition wingR = field_78115_e.addOrReplaceChild("wingR",
				CubeListBuilder.create().texOffs(67, 17).addBox(-0.75F, -1.0F, -1.75F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(79, 17).addBox(-0.25F, 0.0F, -2.75F, 1.0F, 13.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.25F, 1.0F, 2.75F, 0.3491F, 0.0F, 0.0F));

		PartDefinition WingR3_r1 = wingR.addOrReplaceChild("WingR3_r1",
				CubeListBuilder.create().texOffs(67, 17).addBox(-0.5F, 3.5F, -5.5F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.25F, 0.5F, 3.75F, -0.5236F, 0.0F, 0.0F));

		PartDefinition WingR2_r1 = wingR.addOrReplaceChild("WingR2_r1",
				CubeListBuilder.create().texOffs(67, 17).addBox(-0.5F, 0.5F, -5.5F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.25F, 0.5F, 3.75F, -0.2618F, 0.0F, 0.0F));

		PartDefinition wingL = field_78115_e.addOrReplaceChild("wingL",
				CubeListBuilder.create().texOffs(67, 17).mirror().addBox(-0.25F, -1.0F, -1.75F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(79, 17).mirror().addBox(-0.75F, 0.0F, -2.75F, 1.0F, 13.0F, 15.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.25F, 1.0F, 2.75F, 0.3491F, 0.0F, 0.0F));

		PartDefinition WingL3_r1 = wingL.addOrReplaceChild("WingL3_r1",
				CubeListBuilder.create().texOffs(67, 17).mirror().addBox(-0.5F, 3.5F, -5.5F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.25F, 0.5F, 3.75F, -0.5236F, 0.0F, 0.0F));

		PartDefinition WingL2_r1 = wingL.addOrReplaceChild("WingL2_r1",
				CubeListBuilder.create().texOffs(67, 17).mirror().addBox(-0.5F, 0.5F, -5.5F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.25F, 0.5F, 3.75F, -0.2618F, 0.0F, 0.0F));

		PartDefinition LeftArmLayer_r1 = field_178724_i.addOrReplaceChild("LeftArmLayer_r1",
				CubeListBuilder.create().texOffs(116, 50).addBox(0.5F, -3.5F, -4.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(116, 50).addBox(0.5F, -3.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -2.0F, 2.0F, 0.0F, 0.0F, -1.5707999F));

		PartDefinition LeftArmLayer_r2 = field_178724_i.addOrReplaceChild("LeftArmLayer_r2",
				CubeListBuilder.create().texOffs(116, 50).addBox(-1.5F, -2.0F, 3.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(116, 50).addBox(-1.5F, -2.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -2.0F, -2.0F, 0.0F, 0.0F, -0.7854F));

		PartDefinition RightBoot = bridgeRightLegAnchor.addOrReplaceChild("RightBoot",
				CubeListBuilder.create().texOffs(36, 50).addBox(-3.9000001F, -8.5F, 2.0F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.25F)).texOffs(68, 32).addBox(-2.9000001F, -6.0F, 3.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.25F)).texOffs(0, 54).addBox(-2.9000001F, -7.5F, 2.0F, 2.0F, 1.0F, 3.0F, new CubeDeformation(0.25F)), PartPose.offset(3.8F, 0.0F, 0.0F));

		PartDefinition LeftBoot = bridgeLeftLegAnchor.addOrReplaceChild("LeftBoot",
				CubeListBuilder.create().texOffs(36, 50).mirror().addBox(2.9000001F, -8.5F, 2.0F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(68, 32).mirror().addBox(0.9F, -6.0F, 3.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(0, 54).mirror().addBox(0.9F, -7.5F, 2.0F, 2.0F, 1.0F, 3.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offset(-3.8F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.field_78116_c.resetPose();
		this.field_178720_f.resetPose();
		this.field_78115_e.resetPose();
		this.field_178723_h.resetPose();
		this.field_178724_i.resetPose();
		this.field_178721_j.resetPose();
		this.field_178722_k.resetPose();
		this.wingR.resetPose();
		this.WingR3_r1.resetPose();
		this.WingR2_r1.resetPose();
		this.wingL.resetPose();
		this.WingL3_r1.resetPose();
		this.WingL2_r1.resetPose();
		this.LeftArmLayer_r1.resetPose();
		this.LeftArmLayer_r2.resetPose();
		this.RightBoot.resetPose();
		this.LeftBoot.resetPose();
		KeyframeAnimations.animate(this, ConvertedModelArmorVampyreonAnimation.ConvertedModelArmorVampyreonIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("right_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("left_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("right_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("left_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.field_78116_c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178720_f.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_78115_e.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178723_h.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178724_i.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178721_j.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178722_k.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
	public void setArmorSlot(EquipmentSlot equipmentSlot) {
         		// HumanoidArmorLayer controls visibility on the seven vanilla anchor parts.
         		// Keep nested custom geometry visible; filtering it again here hides shared-set helmets.
         	}

}
