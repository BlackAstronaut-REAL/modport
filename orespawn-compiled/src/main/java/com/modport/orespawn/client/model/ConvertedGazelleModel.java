package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedGazelleModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_gazelle_model"), "main");
	private final ModelPart Chest;
	private final ModelPart lfleg1;
	private final ModelPart lrleg2;
	private final ModelPart lrleg1;
	private final ModelPart rfleg3;
	private final ModelPart rrleg2;
	private final ModelPart rrleg3;
	private final ModelPart rfleg2;
	private final ModelPart lrleg4;
	private final ModelPart tail;
	private final ModelPart lear;
	private final ModelPart rrleg1;
	private final ModelPart rfleg1;
	private final ModelPart lrleg3;
	private final ModelPart lfleg2;
	private final ModelPart rrleg5;
	private final ModelPart rrleg4;
	private final ModelPart lfleg3;
	private final ModelPart rfleg4;
	private final ModelPart lfleg4;
	private final ModelPart lrleg5;
	private final ModelPart Body;
	private final ModelPart neck;
	private final ModelPart la3;
	private final ModelPart throatfluff;
	private final ModelPart rear;
	private final ModelPart head;
	private final ModelPart ra1;
	private final ModelPart la1;
	private final ModelPart la2;
	private final ModelPart ra2;
	private final ModelPart ra3;
	private final ModelPart nose;
	private final ModelPart mouth;

	public ConvertedGazelleModel(ModelPart root) {
		this.root = root;
		this.Chest = root.getChild("Chest");
		this.lfleg1 = root.getChild("lfleg1");
		this.lrleg2 = root.getChild("lrleg2");
		this.lrleg1 = root.getChild("lrleg1");
		this.rfleg3 = root.getChild("rfleg3");
		this.rrleg2 = root.getChild("rrleg2");
		this.rrleg3 = root.getChild("rrleg3");
		this.rfleg2 = root.getChild("rfleg2");
		this.lrleg4 = root.getChild("lrleg4");
		this.tail = root.getChild("tail");
		this.lear = root.getChild("lear");
		this.rrleg1 = root.getChild("rrleg1");
		this.rfleg1 = root.getChild("rfleg1");
		this.lrleg3 = root.getChild("lrleg3");
		this.lfleg2 = root.getChild("lfleg2");
		this.rrleg5 = root.getChild("rrleg5");
		this.rrleg4 = root.getChild("rrleg4");
		this.lfleg3 = root.getChild("lfleg3");
		this.rfleg4 = root.getChild("rfleg4");
		this.lfleg4 = root.getChild("lfleg4");
		this.lrleg5 = root.getChild("lrleg5");
		this.Body = root.getChild("Body");
		this.neck = root.getChild("neck");
		this.la3 = root.getChild("la3");
		this.throatfluff = root.getChild("throatfluff");
		this.rear = root.getChild("rear");
		this.head = root.getChild("head");
		this.ra1 = root.getChild("ra1");
		this.la1 = root.getChild("la1");
		this.la2 = root.getChild("la2");
		this.ra2 = root.getChild("ra2");
		this.ra3 = root.getChild("ra3");
		this.nose = root.getChild("nose");
		this.mouth = root.getChild("mouth");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Chest = partdefinition.addOrReplaceChild("Chest",
				CubeListBuilder.create().texOffs(12, 57).addBox(0.0F, 0.0F, 0.0F, 5.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 8.0F, -6.0F, 2.342252F, 0.0F, 0.0F));

		PartDefinition lfleg1 = partdefinition.addOrReplaceChild("lfleg1",
				CubeListBuilder.create().texOffs(0, 31).addBox(0.0F, 0.0F, 0.0F, 2.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 6.0F, -6.0F, 0.2974289F, 0.0F, 0.0F));

		PartDefinition lrleg2 = partdefinition.addOrReplaceChild("lrleg2",
				CubeListBuilder.create().texOffs(16, 49).addBox(0.0F, 5.0F, -1.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 4.0F, 3.0F, 0.1858931F, 0.0F, 0.0F));

		PartDefinition lrleg1 = partdefinition.addOrReplaceChild("lrleg1",
				CubeListBuilder.create().texOffs(23, 31).addBox(0.0F, 0.0F, 0.0F, 2.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 4.0F, 3.0F));

		PartDefinition rfleg3 = partdefinition.addOrReplaceChild("rfleg3",
				CubeListBuilder.create().texOffs(40, 49).addBox(0.0F, 10.0F, 6.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 5.9666672F, -6.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition rrleg2 = partdefinition.addOrReplaceChild("rrleg2",
				CubeListBuilder.create().texOffs(16, 49).addBox(0.0F, 5.0F, -1.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 4.0F, 3.0F, 0.1858931F, 0.0F, 0.0F));

		PartDefinition rrleg3 = partdefinition.addOrReplaceChild("rrleg3",
				CubeListBuilder.create().texOffs(32, 11).addBox(0.0F, 4.0F, 5.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.9666669F, 3.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition rfleg2 = partdefinition.addOrReplaceChild("rfleg2",
				CubeListBuilder.create().texOffs(24, 11).addBox(0.0F, 2.0F, 2.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 5.9666672F, -6.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition lrleg4 = partdefinition.addOrReplaceChild("lrleg4",
				CubeListBuilder.create().texOffs(32, 49).addBox(0.0F, 11.0F, 9.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 4.0F, 3.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(0, 49).addBox(0.0F, 0.0F, 0.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 4.0F, 0.9666439F, 0.0F, 0.0F));

		PartDefinition lear = partdefinition.addOrReplaceChild("lear",
				CubeListBuilder.create().texOffs(18, 0).addBox(-5.0F, -3.0F, 2.0F, 3.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -0.1047198F, 1.570796F, 0.0F));

		PartDefinition rrleg1 = partdefinition.addOrReplaceChild("rrleg1",
				CubeListBuilder.create().texOffs(23, 31).addBox(0.0F, 0.0F, 0.0F, 2.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 4.0F, 3.0F));

		PartDefinition rfleg1 = partdefinition.addOrReplaceChild("rfleg1",
				CubeListBuilder.create().texOffs(0, 31).addBox(0.0F, 0.0F, 0.0F, 2.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 6.0F, -6.0F, 0.2974289F, 0.0F, 0.0F));

		PartDefinition lrleg3 = partdefinition.addOrReplaceChild("lrleg3",
				CubeListBuilder.create().texOffs(32, 11).addBox(0.0F, 4.0F, 5.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 3.9666669F, 3.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition lfleg2 = partdefinition.addOrReplaceChild("lfleg2",
				CubeListBuilder.create().texOffs(24, 11).addBox(0.0F, 2.0F, 2.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 5.9666672F, -6.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition rrleg5 = partdefinition.addOrReplaceChild("rrleg5",
				CubeListBuilder.create().texOffs(0, 58).addBox(-0.5F, 17.0F, 2.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 4.0F, 3.0F));

		PartDefinition rrleg4 = partdefinition.addOrReplaceChild("rrleg4",
				CubeListBuilder.create().texOffs(32, 49).addBox(0.0F, 11.0F, 9.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.9666669F, 3.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition lfleg3 = partdefinition.addOrReplaceChild("lfleg3",
				CubeListBuilder.create().texOffs(40, 49).addBox(0.0F, 10.0F, 6.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 5.9666672F, -6.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition rfleg4 = partdefinition.addOrReplaceChild("rfleg4",
				CubeListBuilder.create().texOffs(0, 58).addBox(-0.5F, 15.0F, -1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 6.0F, -6.0F));

		PartDefinition lfleg4 = partdefinition.addOrReplaceChild("lfleg4",
				CubeListBuilder.create().texOffs(0, 58).addBox(-0.5F, 15.0F, -1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 6.0F, -6.0F));

		PartDefinition lrleg5 = partdefinition.addOrReplaceChild("lrleg5",
				CubeListBuilder.create().texOffs(0, 58).addBox(-0.5F, 17.0F, 2.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 4.0F, 3.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 2.0F, -7.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(0, 31).addBox(0.0F, 0.0F, 0.0F, 5.0F, 5.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 6.0F, -8.0F, 1.524323F, 0.0F, 0.0F));

		PartDefinition la3 = partdefinition.addOrReplaceChild("la3",
				CubeListBuilder.create().texOffs(4, 12).addBox(0.5F, -12.5F, 3.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -0.3346075F, 0.0F, 0.0F));

		PartDefinition throatfluff = partdefinition.addOrReplaceChild("throatfluff",
				CubeListBuilder.create().texOffs(36, 41).addBox(0.0F, -2.0F, 0.0F, 4.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 0.0F, -8.0F, 1.07818F, 0.0F, 0.0F));

		PartDefinition rear = partdefinition.addOrReplaceChild("rear",
				CubeListBuilder.create().texOffs(18, 0).addBox(-5.0F, -3.0F, -3.0F, 3.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, 0.1047198F, 1.570796F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -9.0F, -6.0F));

		PartDefinition ra1 = partdefinition.addOrReplaceChild("ra1",
				CubeListBuilder.create().texOffs(0, 12).addBox(-1.5F, -5.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -0.3717861F, 0.0F, 0.0F));

		PartDefinition la1 = partdefinition.addOrReplaceChild("la1",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.5F, -5.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -0.3717861F, 0.0F, 0.0F));

		PartDefinition la2 = partdefinition.addOrReplaceChild("la2",
				CubeListBuilder.create().texOffs(0, 17).addBox(0.5F, -8.5F, -3.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -1.041001F, 0.0F, 0.0F));

		PartDefinition ra2 = partdefinition.addOrReplaceChild("ra2",
				CubeListBuilder.create().texOffs(0, 17).addBox(-1.5F, -8.5F, -3.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -1.041001F, 0.0F, 0.0F));

		PartDefinition ra3 = partdefinition.addOrReplaceChild("ra3",
				CubeListBuilder.create().texOffs(4, 12).addBox(-1.5F, -12.5F, 3.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -6.0F, -0.3346075F, 0.0F, 0.0F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(24, 0).addBox(-2.5F, 0.0F, -7.0F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -9.0F, -6.0F));

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(28, 57).addBox(-2.0F, 2.0F, -6.0F, 4.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -9.0F, -6.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedGazelleModelAnimation.ConvertedGazelleModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedGazelleModelAnimation.ConvertedGazelleModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.la3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.throatfluff.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ra1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.la1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.la2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ra2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ra3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
