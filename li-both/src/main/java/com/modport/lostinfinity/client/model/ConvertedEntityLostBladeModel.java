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

public class ConvertedEntityLostBladeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_lost_blade_model"), "main");
	private final ModelPart lostBlade;
	private final ModelPart lostBladeParts;

	public ConvertedEntityLostBladeModel(ModelPart root) {
		this.root = root;
		this.lostBlade = root.getChild("lostBlade");
		this.lostBladeParts = this.lostBlade.getChild("lostBladeParts");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lostBlade = partdefinition.addOrReplaceChild("lostBlade",
				CubeListBuilder.create(), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition lostBladeParts = lostBlade.addOrReplaceChild("lostBladeParts",
				CubeListBuilder.create().texOffs(8, 3).addBox(12.0F, -0.5F, 31.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(8, 7).addBox(29.0F, -0.5F, 31.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(11.0F, -0.5F, 29.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 3).addBox(31.0F, -0.5F, 29.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 22).addBox(12.0F, -0.5F, 28.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(19, 24).addBox(28.0F, -0.5F, 28.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 16).addBox(19.0F, -0.5F, 26.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(19, 16).addBox(11.0F, -0.5F, 25.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(17, 2).addBox(22.0F, -0.5F, 25.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(19, 20).addBox(28.0F, -0.5F, 25.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(25, 93).addBox(15.0F, -0.5F, 24.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(93, 57).addBox(27.0F, -0.5F, 24.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(85, 84).addBox(16.0F, -0.5F, 23.0F, 1.0F, 1.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(91, 26).addBox(26.0F, -0.5F, 23.0F, 1.0F, 1.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(17, 4).addBox(0.0F, -0.5F, 22.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(72, 11).addBox(25.0F, -0.5F, 22.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(17, 8).addBox(-2.0F, -0.5F, 20.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 10).addBox(25.0F, -0.5F, 20.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(8, 9).addBox(-3.0F, -0.5F, 19.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 10).addBox(25.0F, -0.5F, 19.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 12).addBox(-5.0F, -0.5F, 17.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 26).addBox(-4.0F, -0.5F, 17.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 92).addBox(21.0F, -0.5F, 17.0F, 2.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(0, 65).addBox(19.0F, -0.5F, 16.0F, 2.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(62, 35).addBox(23.0F, -0.5F, 16.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(25, 8).addBox(9.0F, -0.5F, 15.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 18).addBox(11.0F, -0.5F, 15.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 35).addBox(18.0F, -0.5F, 15.0F, 1.0F, 1.0F, 13.0F, new CubeDeformation(0.0F)).texOffs(31, 35).addBox(24.0F, -0.5F, 15.0F, 1.0F, 1.0F, 13.0F, new CubeDeformation(0.0F)).texOffs(26, 0).addBox(31.0F, -0.5F, 15.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(12, 30).addBox(-10.0F, -0.5F, 14.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(8, 11).addBox(10.0F, -0.5F, 14.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(93, 108).addBox(17.0F, -0.5F, 13.0F, 1.0F, 1.0F, 19.0F, new CubeDeformation(0.0F)).texOffs(0, 16).addBox(-9.0F, -0.5F, 12.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(30, 66).addBox(-1.0F, -0.5F, 12.0F, 2.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(91, 36).addBox(16.0F, -0.5F, 12.0F, 1.0F, 1.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(28.0F, -0.5F, 12.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 7).addBox(31.0F, -0.5F, 12.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(62, 57).addBox(-8.0F, -0.5F, 11.0F, 7.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(93, 66).addBox(15.0F, -0.5F, 11.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(30, 77).addBox(25.0F, -0.5F, 11.0F, 3.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(58, 84).addBox(29.0F, -0.5F, 11.0F, 2.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(85, 94).addBox(14.0F, -0.5F, 10.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(7, 16).addBox(15.0F, -0.5F, 9.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 35).addBox(-8.0F, -0.5F, 2.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 16).addBox(9.0F, -0.5F, 1.0F, 3.0F, 1.0F, 13.0F, new CubeDeformation(0.0F)).texOffs(99, 0).addBox(8.0F, -0.5F, 0.0F, 1.0F, 1.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(0, 7).addBox(22.0F, -0.5F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(61, 84).addBox(7.0F, -0.5F, -1.0F, 1.0F, 1.0F, 22.0F, new CubeDeformation(0.0F)).texOffs(99, 0).addBox(21.0F, -0.5F, -1.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(0, 76).addBox(20.0F, -0.5F, -2.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(31, 67).addBox(6.0F, -0.5F, -3.0F, 1.0F, 1.0F, 25.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(19.0F, -0.5F, -3.0F, 1.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(18.0F, -0.5F, -4.0F, 1.0F, 1.0F, 13.0F, new CubeDeformation(0.0F)).texOffs(7, 18).addBox(-10.0F, -0.5F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(17.0F, -0.5F, -5.0F, 1.0F, 1.0F, 15.0F, new CubeDeformation(0.0F)).texOffs(20, 3).addBox(-12.0F, -0.5F, -6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 35).addBox(5.0F, -0.5F, -6.0F, 1.0F, 1.0F, 29.0F, new CubeDeformation(0.0F)).texOffs(17, 0).addBox(11.0F, -0.5F, -8.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 65).addBox(12.0F, -0.5F, -9.0F, 2.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)).texOffs(15, 35).addBox(-15.0F, -0.5F, -10.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(93, 57).addBox(14.0F, -0.5F, -10.0F, 3.0F, 1.0F, 19.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(1.0F, -0.5F, -11.0F, 4.0F, 1.0F, 34.0F, new CubeDeformation(0.0F)).texOffs(17, 8).addBox(-14.0F, -0.5F, -12.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(49, 107).addBox(0.0F, -0.5F, -12.0F, 1.0F, 1.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(71, 108).addBox(-1.0F, -0.5F, -13.0F, 1.0F, 1.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(17, 30).addBox(-27.0F, -0.5F, -15.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(85, 85).addBox(-2.0F, -0.5F, -15.0F, 1.0F, 1.0F, 22.0F, new CubeDeformation(0.0F)).texOffs(72, 0).addBox(-13.0F, -0.5F, -16.0F, 2.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(17, 0).addBox(-22.0F, -0.5F, -17.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(72, 0).addBox(-3.0F, -0.5F, -18.0F, 1.0F, 1.0F, 25.0F, new CubeDeformation(0.0F)).texOffs(65, 57).addBox(-4.0F, -0.5F, -20.0F, 1.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)).texOffs(62, 29).addBox(-5.0F, -0.5F, -21.0F, 1.0F, 1.0F, 27.0F, new CubeDeformation(0.0F)).texOffs(42, 0).addBox(-6.0F, -0.5F, -22.0F, 1.0F, 1.0F, 28.0F, new CubeDeformation(0.0F)).texOffs(8, 0).addBox(-28.0F, -0.5F, -23.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(62, 47).addBox(-27.0F, -0.5F, -23.0F, 5.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(31, 36).addBox(-7.0F, -0.5F, -23.0F, 1.0F, 1.0F, 29.0F, new CubeDeformation(0.0F)).texOffs(25, 93).addBox(-8.0F, -0.5F, -24.0F, 1.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)).texOffs(91, 26).addBox(-9.0F, -0.5F, -25.0F, 1.0F, 1.0F, 22.0F, new CubeDeformation(0.0F)).texOffs(20, 5).addBox(-30.0F, -0.5F, -26.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 92).addBox(-11.0F, -0.5F, -26.0F, 2.0F, 1.0F, 21.0F, new CubeDeformation(0.0F)).texOffs(42, 14).addBox(-14.0F, -0.5F, -27.0F, 3.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(26, 4).addBox(-31.0F, -0.5F, -28.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(31, 49).addBox(-16.0F, -0.5F, -28.0F, 2.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(48, 93).addBox(-19.0F, -0.5F, -29.0F, 3.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(58, 66).addBox(-22.0F, -0.5F, -30.0F, 3.0F, 1.0F, 13.0F, new CubeDeformation(0.0F)).texOffs(0, 30).addBox(-32.0F, -0.5F, -31.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(109, 84).addBox(-29.0F, -0.5F, -31.0F, 7.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, -0.7854F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lostBlade.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
