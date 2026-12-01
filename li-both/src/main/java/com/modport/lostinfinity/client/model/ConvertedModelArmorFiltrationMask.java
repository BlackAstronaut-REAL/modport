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

public class ConvertedModelArmorFiltrationMask<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_filtration_mask"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart head3;
	private final ModelPart head14;
	private final ModelPart head13;
	private final ModelPart head4;
	private final ModelPart head12;
	private final ModelPart head11;
	private final ModelPart head6;
	private final ModelPart head7;
	private final ModelPart head8;
	private final ModelPart head5;
	private final ModelPart head2;
	private final ModelPart head10;
	private final ModelPart head16;
	private final ModelPart head15;
	private final ModelPart head9;
	private final ModelPart head18;
	private final ModelPart head17;

	public ConvertedModelArmorFiltrationMask(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("head").getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.head3 = this.field_78116_c.getChild("head3");
		this.head14 = this.field_78116_c.getChild("head14");
		this.head13 = this.field_78116_c.getChild("head13");
		this.head4 = this.field_78116_c.getChild("head4");
		this.head12 = this.field_78116_c.getChild("head12");
		this.head11 = this.field_78116_c.getChild("head11");
		this.head6 = this.field_78116_c.getChild("head6");
		this.head7 = this.field_78116_c.getChild("head7");
		this.head8 = this.field_78116_c.getChild("head8");
		this.head5 = this.field_78116_c.getChild("head5");
		this.head2 = this.field_78116_c.getChild("head2");
		this.head10 = this.field_78116_c.getChild("head10");
		this.head16 = this.field_78116_c.getChild("head16");
		this.head15 = this.field_78116_c.getChild("head15");
		this.head9 = this.field_78116_c.getChild("head9");
		this.head18 = this.field_78116_c.getChild("head18");
		this.head17 = this.field_78116_c.getChild("head17");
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

		PartDefinition head3 = field_78116_c.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(0, 41).addBox(2.0F, 5.0F, -1.5F, 4.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head14 = field_78116_c.addOrReplaceChild("head14",
				CubeListBuilder.create().texOffs(51, 52).addBox(-4.5F, -5.1999998F, 4.1999998F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head13 = field_78116_c.addOrReplaceChild("head13",
				CubeListBuilder.create().texOffs(51, 52).addBox(-4.5F, -6.6999998F, 4.1999998F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head4 = field_78116_c.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(0, 48).addBox(8.0F, 5.5F, -1.5F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head12 = field_78116_c.addOrReplaceChild("head12",
				CubeListBuilder.create().texOffs(39, 51).addBox(-1.0F, 1.5F, 3.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head11 = field_78116_c.addOrReplaceChild("head11",
				CubeListBuilder.create().texOffs(39, 51).addBox(8.0F, 1.5F, 3.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head6 = field_78116_c.addOrReplaceChild("head6",
				CubeListBuilder.create().texOffs(13, 44).addBox(-2.5F, 4.6999998F, 4.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head7 = field_78116_c.addOrReplaceChild("head7",
				CubeListBuilder.create().texOffs(13, 44).addBox(7.5F, 4.6999998F, 4.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head8 = field_78116_c.addOrReplaceChild("head8",
				CubeListBuilder.create().texOffs(10, 52).addBox(-1.5F, -8.5F, -2.5F, 3.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head5 = field_78116_c.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(0, 48).addBox(-2.0F, 5.5F, -1.5F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head2 = field_78116_c.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 35).addBox(-1.0F, 6.0F, -2.0F, 10.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head10 = field_78116_c.addOrReplaceChild("head10",
				CubeListBuilder.create().texOffs(29, 45).addBox(-5.0F, -3.0F, 3.5F, 10.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head16 = field_78116_c.addOrReplaceChild("head16",
				CubeListBuilder.create().texOffs(37, 51).addBox(-1.0F, 1.5F, 1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head15 = field_78116_c.addOrReplaceChild("head15",
				CubeListBuilder.create().texOffs(37, 51).addBox(8.0F, 1.5F, 1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -8.0F, -4.0F));

		PartDefinition head9 = field_78116_c.addOrReplaceChild("head9",
				CubeListBuilder.create().texOffs(26, 52).addBox(-2.0F, -7.5F, 4.0F, 4.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head18 = field_78116_c.addOrReplaceChild("head18",
				CubeListBuilder.create().texOffs(51, 52).addBox(1.5F, -6.6999998F, 4.1999998F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head17 = field_78116_c.addOrReplaceChild("head17",
				CubeListBuilder.create().texOffs(51, 52).addBox(1.5F, -5.1999998F, 4.1999998F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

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
		this.head3.resetPose();
		this.head14.resetPose();
		this.head13.resetPose();
		this.head4.resetPose();
		this.head12.resetPose();
		this.head11.resetPose();
		this.head6.resetPose();
		this.head7.resetPose();
		this.head8.resetPose();
		this.head5.resetPose();
		this.head2.resetPose();
		this.head10.resetPose();
		this.head16.resetPose();
		this.head15.resetPose();
		this.head9.resetPose();
		this.head18.resetPose();
		this.head17.resetPose();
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
