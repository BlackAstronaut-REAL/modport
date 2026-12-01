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
import org.joml.Vector3f;

public class ConvertedModelArmorHeadguard<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_headguard"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart helmetfin5;
	private final ModelPart helmetfin6;
	private final ModelPart helmetfin3;
	private final ModelPart helmetback;
	private final ModelPart helmetfin;
	private final ModelPart helmetfin4;
	private final ModelPart helmetridge;
	private final ModelPart helmetfin2;
	private final ModelPart helmet;

	public ConvertedModelArmorHeadguard(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("head").getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.helmetfin5 = this.field_78116_c.getChild("helmetfin5");
		this.helmetfin6 = this.field_78116_c.getChild("helmetfin6");
		this.helmetfin3 = this.field_78116_c.getChild("helmetfin3");
		this.helmetback = this.field_78116_c.getChild("helmetback");
		this.helmetfin = this.field_78116_c.getChild("helmetfin");
		this.helmetfin4 = this.field_78116_c.getChild("helmetfin4");
		this.helmetridge = this.field_78116_c.getChild("helmetridge");
		this.helmetfin2 = this.field_78116_c.getChild("helmetfin2");
		this.helmet = this.field_78116_c.getChild("helmet");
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
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = bridgeHeadAnchor.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = bridgeBodyAnchor.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = bridgeRightArmAnchor.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178724_i = bridgeLeftArmAnchor.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178721_j = bridgeRightLegAnchor.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178722_k = bridgeLeftLegAnchor.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition helmetfin5 = field_78116_c.addOrReplaceChild("helmetfin5",
				CubeListBuilder.create().texOffs(54, 34).addBox(8.0F, -4.5F, 3.5F, 1.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmetfin6 = field_78116_c.addOrReplaceChild("helmetfin6",
				CubeListBuilder.create().texOffs(49, 47).addBox(8.0F, 4.5F, -0.5F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmetfin3 = field_78116_c.addOrReplaceChild("helmetfin3",
				CubeListBuilder.create().texOffs(38, 34).addBox(-1.0F, -1.5F, 2.5F, 1.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmetback = field_78116_c.addOrReplaceChild("helmetback",
				CubeListBuilder.create().texOffs(0, 47).addBox(-0.5F, 4.0F, 4.5F, 9.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmetfin = field_78116_c.addOrReplaceChild("helmetfin",
				CubeListBuilder.create().texOffs(49, 47).addBox(-1.0F, 4.5F, -0.5F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmetfin4 = field_78116_c.addOrReplaceChild("helmetfin4",
				CubeListBuilder.create().texOffs(38, 34).mirror().addBox(8.0F, -1.5F, 2.5F, 1.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmetridge = field_78116_c.addOrReplaceChild("helmetridge",
				CubeListBuilder.create().texOffs(0, 32).addBox(2.5F, -0.2F, -0.7F, 3.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -8.5F, -4.0F, 0.0F, 0.0048869F, 0.0F));

		PartDefinition helmetfin2 = field_78116_c.addOrReplaceChild("helmetfin2",
				CubeListBuilder.create().texOffs(54, 34).addBox(-1.0F, -4.5F, 3.5F, 1.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		PartDefinition helmet = field_78116_c.addOrReplaceChild("helmet",
				CubeListBuilder.create().texOffs(20, 50).addBox(-0.5F, 0.0F, -0.5F, 9.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.5F, -4.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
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
		this.helmetfin5.resetPose();
		this.helmetfin6.resetPose();
		this.helmetfin3.resetPose();
		this.helmetback.resetPose();
		this.helmetfin.resetPose();
		this.helmetfin4.resetPose();
		this.helmetridge.resetPose();
		this.helmetfin2.resetPose();
		this.helmet.resetPose();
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
