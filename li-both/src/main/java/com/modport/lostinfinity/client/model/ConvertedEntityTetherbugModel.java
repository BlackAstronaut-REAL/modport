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

public class ConvertedEntityTetherbugModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_tetherbug_model"), "main");
	private final ModelPart Body;
	private final ModelPart BackPlate;
	private final ModelPart BellyPlate;
	private final ModelPart Head;
	private final ModelPart Tooth1;
	private final ModelPart Tooth2;
	private final ModelPart Tooth3;
	private final ModelPart Tooth4;
	private final ModelPart Tooth5;
	private final ModelPart Tooth6;
	private final ModelPart Tooth7;
	private final ModelPart Tooth8;
	private final ModelPart Tooth9;
	private final ModelPart Tooth10;
	private final ModelPart Tooth11;
	private final ModelPart Tooth12;
	private final ModelPart Leg2;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Leg1;
	private final ModelPart Body_r3;
	private final ModelPart Body_r4;
	private final ModelPart Leg3;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;
	private final ModelPart Leg4;
	private final ModelPart Body_r7;
	private final ModelPart Body_r8;

	public ConvertedEntityTetherbugModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.BackPlate = root.getChild("BackPlate");
		this.BellyPlate = root.getChild("BellyPlate");
		this.Head = root.getChild("Head");
		this.Tooth1 = this.Head.getChild("Tooth1");
		this.Tooth2 = this.Head.getChild("Tooth2");
		this.Tooth3 = this.Head.getChild("Tooth3");
		this.Tooth4 = this.Head.getChild("Tooth4");
		this.Tooth5 = this.Head.getChild("Tooth5");
		this.Tooth6 = this.Head.getChild("Tooth6");
		this.Tooth7 = this.Head.getChild("Tooth7");
		this.Tooth8 = this.Head.getChild("Tooth8");
		this.Tooth9 = this.Head.getChild("Tooth9");
		this.Tooth10 = this.Head.getChild("Tooth10");
		this.Tooth11 = this.Head.getChild("Tooth11");
		this.Tooth12 = this.Head.getChild("Tooth12");
		this.Leg2 = root.getChild("Leg2");
		this.Body_r1 = this.Leg2.getChild("Body_r1");
		this.Body_r2 = this.Leg2.getChild("Body_r2");
		this.Leg1 = root.getChild("Leg1");
		this.Body_r3 = this.Leg1.getChild("Body_r3");
		this.Body_r4 = this.Leg1.getChild("Body_r4");
		this.Leg3 = root.getChild("Leg3");
		this.Body_r5 = this.Leg3.getChild("Body_r5");
		this.Body_r6 = this.Leg3.getChild("Body_r6");
		this.Leg4 = root.getChild("Leg4");
		this.Body_r7 = this.Leg4.getChild("Body_r7");
		this.Body_r8 = this.Leg4.getChild("Body_r8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(2, 2).addBox(-6.25F, 3.75F, -10.75F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(2, 2).addBox(-6.25F, 3.75F, -10.75F, 12.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.25F, 11.25F, 5.75F));

		PartDefinition BackPlate = partdefinition.addOrReplaceChild("BackPlate",
				CubeListBuilder.create().texOffs(0, 29).addBox(-6.0F, -2.0F, -12.0F, 12.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 31).addBox(3.0F, 0.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 31).addBox(3.0F, 0.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 31).addBox(-5.0F, 0.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 31).addBox(-5.0F, 0.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 31).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 13.0F));

		PartDefinition BellyPlate = partdefinition.addOrReplaceChild("BellyPlate",
				CubeListBuilder.create().texOffs(0, 45).addBox(-6.0F, 0.0F, -12.0F, 12.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 47).addBox(3.0F, -2.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 47).addBox(3.0F, -2.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 47).addBox(-5.0F, -2.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 47).addBox(-5.0F, -2.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 47).addBox(-1.0F, -2.0F, -11.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 13.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(36, 26).addBox(-5.0F, -2.0F, 3.0F, 10.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(51, 0).mirror().addBox(-5.0F, -2.0F, 1.0F, 1.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(51, 0).addBox(4.0F, -2.0F, 1.0F, 1.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(44, 16).addBox(-4.0F, 7.0F, 1.0F, 8.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(44, 12).addBox(-4.0F, -2.0F, 1.0F, 8.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -10.0F));

		PartDefinition Tooth1 = Head.addOrReplaceChild("Tooth1",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 7.0F, 2.0F));

		PartDefinition Tooth2 = Head.addOrReplaceChild("Tooth2",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 2.0F));

		PartDefinition Tooth3 = Head.addOrReplaceChild("Tooth3",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 7.0F, 2.0F));

		PartDefinition Tooth4 = Head.addOrReplaceChild("Tooth4",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 5.0F, 2.0F, 0.0F, 0.0F, 1.5708F));

		PartDefinition Tooth5 = Head.addOrReplaceChild("Tooth5",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.0F, 2.0F, 0.0F, 0.0F, 1.5708F));

		PartDefinition Tooth6 = Head.addOrReplaceChild("Tooth6",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 1.0F, 2.0F, 0.0F, 0.0F, 1.5708F));

		PartDefinition Tooth7 = Head.addOrReplaceChild("Tooth7",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -1.0F, 2.0F, 0.0F, 0.0F, -3.1416F));

		PartDefinition Tooth8 = Head.addOrReplaceChild("Tooth8",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, 2.0F, 0.0F, 0.0F, -3.1416F));

		PartDefinition Tooth9 = Head.addOrReplaceChild("Tooth9",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -1.0F, 2.0F, 0.0F, 0.0F, -3.1416F));

		PartDefinition Tooth10 = Head.addOrReplaceChild("Tooth10",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 1.0F, 2.0F, 0.0F, 0.0F, -1.5708F));

		PartDefinition Tooth11 = Head.addOrReplaceChild("Tooth11",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 3.0F, 2.0F, 0.0F, 0.0F, -1.5708F));

		PartDefinition Tooth12 = Head.addOrReplaceChild("Tooth12",
				CubeListBuilder.create().texOffs(44, 8).addBox(-0.5F, -1.5F, -0.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 5.0F, 2.0F, 0.0F, 0.0F, -1.5708F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 18.5F, 5.0F, 0.0F, 0.4363F, 0.0F));

		PartDefinition Body_r1 = Leg2.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(3, 8).addBox(5.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition Body_r2 = Leg2.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(40, 46).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(13, 8).addBox(5.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 8).addBox(3.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 8).addBox(7.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 1).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, 18.5F, 10.0F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Body_r3 = Leg1.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(3, 8).addBox(5.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition Body_r4 = Leg1.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(40, 46).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(13, 8).addBox(5.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 8).addBox(3.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 8).addBox(7.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 1).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, 18.5F, 10.0F, 0.0F, 0.3491F, 0.0F));

		PartDefinition Body_r5 = Leg3.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(3, 8).mirror().addBox(-7.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.4363F));

		PartDefinition Body_r6 = Leg3.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(40, 46).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 8).mirror().addBox(-6.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 8).mirror().addBox(-4.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 8).mirror().addBox(-8.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 1).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, 18.5F, 5.0F, 0.0F, -0.4363F, 0.0F));

		PartDefinition Body_r7 = Leg4.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(3, 8).mirror().addBox(-7.5F, -4.5F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.4363F));

		PartDefinition Body_r8 = Leg4.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(40, 46).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 8).mirror().addBox(-6.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 8).mirror().addBox(-4.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 8).mirror().addBox(-8.0F, -4.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 1).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityTetherbugModelAnimation.ConvertedEntityTetherbugModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackPlate.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BellyPlate.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
