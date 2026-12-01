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

public class ConvertedModelArmorPlasmythic<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_plasmythic"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart LSP2_r1;
	private final ModelPart LeftHorn_r1;
	private final ModelPart MiddleHorn_r1;
	private final ModelPart PlateStrap4_r1;
	private final ModelPart PlateStrap3_r1;
	private final ModelPart PlateStrap1_r1;
	private final ModelPart WingR;
	private final ModelPart WingR4_r1;
	private final ModelPart WingR2_r1;
	private final ModelPart WingR2;
	private final ModelPart WingR5_r1;
	private final ModelPart WingR3_r1;
	private final ModelPart WingL;
	private final ModelPart WingL4_r1;
	private final ModelPart WingL2_r1;
	private final ModelPart WingL2;
	private final ModelPart WingL5_r1;
	private final ModelPart WingL3_r1;
	private final ModelPart RightArmGem_r1;
	private final ModelPart LeftArmGem_r1;
	private final ModelPart LeftLegLayer_r1;

	public ConvertedModelArmorPlasmythic(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.LSP2_r1 = this.field_78116_c.getChild("LSP2_r1");
		this.LeftHorn_r1 = this.field_78116_c.getChild("LeftHorn_r1");
		this.MiddleHorn_r1 = this.field_78116_c.getChild("MiddleHorn_r1");
		this.PlateStrap4_r1 = this.field_78115_e.getChild("PlateStrap4_r1");
		this.PlateStrap3_r1 = this.field_78115_e.getChild("PlateStrap3_r1");
		this.PlateStrap1_r1 = this.field_78115_e.getChild("PlateStrap1_r1");
		this.WingR = this.field_78115_e.getChild("WingR");
		this.WingR4_r1 = this.WingR.getChild("WingR4_r1");
		this.WingR2_r1 = this.WingR.getChild("WingR2_r1");
		this.WingR2 = this.field_78115_e.getChild("WingR2");
		this.WingR5_r1 = this.WingR2.getChild("WingR5_r1");
		this.WingR3_r1 = this.WingR2.getChild("WingR3_r1");
		this.WingL = this.field_78115_e.getChild("WingL");
		this.WingL4_r1 = this.WingL.getChild("WingL4_r1");
		this.WingL2_r1 = this.WingL.getChild("WingL2_r1");
		this.WingL2 = this.field_78115_e.getChild("WingL2");
		this.WingL5_r1 = this.WingL2.getChild("WingL5_r1");
		this.WingL3_r1 = this.WingL2.getChild("WingL3_r1");
		this.RightArmGem_r1 = this.field_178723_h.getChild("RightArmGem_r1");
		this.LeftArmGem_r1 = this.field_178724_i.getChild("LeftArmGem_r1");
		this.LeftLegLayer_r1 = this.field_178722_k.getChild("LeftLegLayer_r1");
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
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(64, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(99, 0).addBox(-3.5F, -10.0F, -4.5F, 7.0F, 9.0F, 6.0F, new CubeDeformation(0.5F)).texOffs(112, 16).addBox(-3.0F, -9.5F, -5.1999998F, 6.0F, 8.0F, 1.0F, new CubeDeformation(0.5F)).texOffs(106, 29).addBox(-5.0F, -7.6999998F, -3.9000001F, 1.0F, 3.0F, 9.0F, new CubeDeformation(0.5F)).texOffs(95, 25).addBox(-5.5F, -7.3000002F, -3.4000001F, 1.0F, 2.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(95, 25).addBox(4.5F, -7.3000002F, -3.4000001F, 1.0F, 2.0F, 8.0F, new CubeDeformation(0.5F)).texOffs(106, 29).addBox(4.0F, -7.6999998F, -3.9000001F, 1.0F, 3.0F, 9.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = bridgeBodyAnchor.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(16, 32).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.4F)).texOffs(28, 49).addBox(-2.0F, 1.0F, -3.0F, 4.0F, 10.0F, 3.0F, new CubeDeformation(0.4F)).texOffs(43, 56).addBox(-1.5F, 1.5F, -3.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.4F)).texOffs(43, 56).mirror().addBox(-1.5F, 7.5F, -3.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.4F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = bridgeRightArmAnchor.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(40, 32).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178724_i = bridgeLeftArmAnchor.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 32).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178721_j = bridgeRightLegAnchor.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 32).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(72, 52).addBox(-1.6F, 1.0F, -2.5F, 3.0F, 6.0F, 1.0F, new CubeDeformation(0.25F)).texOffs(72, 43).addBox(-2.3F, 3.5F, -1.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.25F)).texOffs(72, 43).addBox(-2.3F, 7.5F, -0.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178722_k = bridgeLeftLegAnchor.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(72, 52).addBox(-1.4F, 1.0F, -2.5F, 3.0F, 6.0F, 1.0F, new CubeDeformation(0.25F)).texOffs(72, 43).addBox(1.3F, 3.5F, -1.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.25F)).texOffs(72, 43).addBox(1.3F, 7.5F, -0.5F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LSP2_r1 = field_78116_c.addOrReplaceChild("LSP2_r1",
				CubeListBuilder.create().texOffs(84, 29).addBox(3.25F, 1.3F, 0.0F, 1.0F, 3.0F, 7.0F, new CubeDeformation(0.5F)).texOffs(72, 25).addBox(3.8F, 1.8F, 0.5F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.5F)).texOffs(72, 25).addBox(-4.8000002F, 1.8F, 0.5F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.5F)).texOffs(84, 29).addBox(-4.25F, 1.3F, 0.0F, 1.0F, 3.0F, 7.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(0.0F, -6.0F, 0.0F, -0.4363F, 0.0F, 0.0F));

		PartDefinition LeftHorn_r1 = field_78116_c.addOrReplaceChild("LeftHorn_r1",
				CubeListBuilder.create().texOffs(95, 16).addBox(3.5F, -2.0F, -2.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.5F)).texOffs(95, 16).addBox(-4.5F, -2.0F, -2.0F, 1.0F, 2.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(0.0F, -8.0F, 0.0F, 0.8727F, 0.0F, 0.0F));

		PartDefinition MiddleHorn_r1 = field_78116_c.addOrReplaceChild("MiddleHorn_r1",
				CubeListBuilder.create().texOffs(71, 17).addBox(-2.0F, -1.5F, -11.0F, 4.0F, 1.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(0.0F, -0.8584F, -9.8395996F, 3.1415999F, 0.0F, 0.0F));

		PartDefinition PlateStrap4_r1 = field_78115_e.addOrReplaceChild("PlateStrap4_r1",
				CubeListBuilder.create().texOffs(28, 49).addBox(-7.0F, -9.0F, -2.8F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.4F)).texOffs(28, 49).addBox(-5.0F, -1.0F, -2.8F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.4F)), PartPose.offsetAndRotation(0.0F, 11.0F, 0.0F, 0.0F, 0.0F, 1.0472F));

		PartDefinition PlateStrap3_r1 = field_78115_e.addOrReplaceChild("PlateStrap3_r1",
				CubeListBuilder.create().texOffs(28, 49).addBox(-5.0F, -3.0F, -2.8F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.4F)), PartPose.offsetAndRotation(0.0F, 11.0F, 0.0F, 0.0F, 0.0F, 2.0943999F));

		PartDefinition PlateStrap1_r1 = field_78115_e.addOrReplaceChild("PlateStrap1_r1",
				CubeListBuilder.create().texOffs(28, 49).addBox(5.0F, -9.0F, -2.8F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.4F)), PartPose.offsetAndRotation(0.0F, 11.0F, 0.0F, 0.0F, 0.0F, -1.0472F));

		PartDefinition WingR = field_78115_e.addOrReplaceChild("WingR",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-2.0F, 2.0F, 3.5F, 0.3491F, 0.0F, 0.0F));

		PartDefinition WingR4_r1 = WingR.addOrReplaceChild("WingR4_r1",
				CubeListBuilder.create().texOffs(121, 44).addBox(-0.5F, -8.0F, 12.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(121, 44).addBox(-0.5F, -8.0F, 6.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(93, 45).addBox(-0.5F, -9.0F, -0.5F, 1.0F, 1.0F, 16.0F, new CubeDeformation(0.4F)), PartPose.offset(0.0F, 7.0F, -3.0F));

		PartDefinition WingR2_r1 = WingR.addOrReplaceChild("WingR2_r1",
				CubeListBuilder.create().texOffs(57, 24).addBox(-0.5F, -10.5F, -2.5F, 1.0F, 15.0F, 9.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.4F, 0.5F, 1.8F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition WingR2 = field_78115_e.addOrReplaceChild("WingR2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-2.0F, 9.0F, 3.5F, -0.3491F, 0.0F, 0.0F));

		PartDefinition WingR5_r1 = WingR2.addOrReplaceChild("WingR5_r1",
				CubeListBuilder.create().texOffs(121, 44).addBox(-0.5F, -8.0F, 12.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(121, 44).addBox(-0.5F, -8.0F, 6.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(93, 45).addBox(-0.5F, -9.0F, -0.5F, 1.0F, 1.0F, 16.0F, new CubeDeformation(0.4F)), PartPose.offset(0.0F, 7.0F, -3.0F));

		PartDefinition WingR3_r1 = WingR2.addOrReplaceChild("WingR3_r1",
				CubeListBuilder.create().texOffs(57, 24).addBox(-0.5F, -10.5F, -2.5F, 1.0F, 15.0F, 9.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.4F, 0.5F, 1.8F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition WingL = field_78115_e.addOrReplaceChild("WingL",
				CubeListBuilder.create(), PartPose.offsetAndRotation(2.0F, 2.0F, 3.5F, 0.3491F, 0.0F, 0.0F));

		PartDefinition WingL4_r1 = WingL.addOrReplaceChild("WingL4_r1",
				CubeListBuilder.create().texOffs(121, 44).mirror().addBox(-0.5F, -8.0F, 12.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(121, 44).mirror().addBox(-0.5F, -8.0F, 6.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(93, 45).mirror().addBox(-0.5F, -9.0F, -0.5F, 1.0F, 1.0F, 16.0F, new CubeDeformation(0.4F)).mirror(false), PartPose.offset(0.0F, 7.0F, -3.0F));

		PartDefinition WingL2_r1 = WingL.addOrReplaceChild("WingL2_r1",
				CubeListBuilder.create().texOffs(57, 24).mirror().addBox(-0.5F, -10.5F, -2.5F, 1.0F, 15.0F, 9.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(-0.4F, 0.5F, 1.8F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition WingL2 = field_78115_e.addOrReplaceChild("WingL2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(2.0F, 9.0F, 3.5F, -0.3491F, 0.0F, 0.0F));

		PartDefinition WingL5_r1 = WingL2.addOrReplaceChild("WingL5_r1",
				CubeListBuilder.create().texOffs(121, 44).mirror().addBox(-0.5F, -8.0F, 12.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(121, 44).mirror().addBox(-0.5F, -8.0F, 6.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(93, 45).mirror().addBox(-0.5F, -9.0F, -0.5F, 1.0F, 1.0F, 16.0F, new CubeDeformation(0.4F)).mirror(false), PartPose.offset(0.0F, 7.0F, -3.0F));

		PartDefinition WingL3_r1 = WingL2.addOrReplaceChild("WingL3_r1",
				CubeListBuilder.create().texOffs(57, 24).mirror().addBox(-0.5F, -10.5F, -2.5F, 1.0F, 15.0F, 9.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(-0.4F, 0.5F, 1.8F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition RightArmGem_r1 = field_178723_h.addOrReplaceChild("RightArmGem_r1",
				CubeListBuilder.create().texOffs(72, 52).addBox(-7.5F, -24.0F, -3.0999999F, 3.0F, 6.0F, 1.0F, new CubeDeformation(0.25F)).texOffs(43, 45).addBox(-9.0F, -26.0F, -1.5F, 4.0F, 6.0F, 3.0F, new CubeDeformation(0.25F)), PartPose.offset(5.0F, 22.0F, 0.0F));

		PartDefinition LeftArmGem_r1 = field_178724_i.addOrReplaceChild("LeftArmGem_r1",
				CubeListBuilder.create().texOffs(72, 52).addBox(4.5F, -24.0F, -3.0999999F, 3.0F, 6.0F, 1.0F, new CubeDeformation(0.25F)).texOffs(43, 45).mirror().addBox(5.0F, -26.0F, -1.5F, 4.0F, 6.0F, 3.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offset(-5.0F, 22.0F, 0.0F));

		PartDefinition LeftLegLayer_r1 = field_178722_k.addOrReplaceChild("LeftLegLayer_r1",
				CubeListBuilder.create().texOffs(0, 48).addBox(-0.1F, -12.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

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
		this.LSP2_r1.resetPose();
		this.LeftHorn_r1.resetPose();
		this.MiddleHorn_r1.resetPose();
		this.PlateStrap4_r1.resetPose();
		this.PlateStrap3_r1.resetPose();
		this.PlateStrap1_r1.resetPose();
		this.WingR.resetPose();
		this.WingR4_r1.resetPose();
		this.WingR2_r1.resetPose();
		this.WingR2.resetPose();
		this.WingR5_r1.resetPose();
		this.WingR3_r1.resetPose();
		this.WingL.resetPose();
		this.WingL4_r1.resetPose();
		this.WingL2_r1.resetPose();
		this.WingL2.resetPose();
		this.WingL5_r1.resetPose();
		this.WingL3_r1.resetPose();
		this.RightArmGem_r1.resetPose();
		this.LeftArmGem_r1.resetPose();
		this.LeftLegLayer_r1.resetPose();
		KeyframeAnimations.animate(this, ConvertedModelArmorPlasmythicAnimation.ConvertedModelArmorPlasmythicIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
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
