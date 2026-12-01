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

public class ConvertedEntityDeviantLlamaModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_llama_model"), "main");
	private final ModelPart neck2;
	private final ModelPart nose;
	private final ModelPart mouth1;
	private final ModelPart legfl;
	private final ModelPart ear2p2;
	private final ModelPart ear1p2;
	private final ModelPart neck;
	private final ModelPart legfr;
	private final ModelPart flapr;
	private final ModelPart legbr;
	private final ModelPart ear2;
	private final ModelPart mouth2;
	private final ModelPart body;
	private final ModelPart legbl;
	private final ModelPart ear1;
	private final ModelPart flapl;

	public ConvertedEntityDeviantLlamaModel(ModelPart root) {
		this.root = root;
		this.neck2 = root.getChild("neck2");
		this.nose = root.getChild("nose");
		this.mouth1 = this.nose.getChild("mouth1");
		this.legfl = root.getChild("legfl");
		this.ear2p2 = root.getChild("ear2p2");
		this.ear1p2 = root.getChild("ear1p2");
		this.neck = root.getChild("neck");
		this.legfr = root.getChild("legfr");
		this.flapr = root.getChild("flapr");
		this.legbr = root.getChild("legbr");
		this.ear2 = root.getChild("ear2");
		this.mouth2 = this.nose.getChild("mouth2");
		this.body = root.getChild("body");
		this.legbl = root.getChild("legbl");
		this.ear1 = root.getChild("ear1");
		this.flapl = root.getChild("flapl");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(75, 2).addBox(-1.0F, -16.0F, 0.0F, 1.0F, 18.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -14.0F, -10.0F, 4.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition mouth1 = nose.addOrReplaceChild("mouth1",
				CubeListBuilder.create().texOffs(0, 40).addBox(-2.0F, 0.0F, -5.0F, 4.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, -5.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(29, 29).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 10.0F, -5.0F));

		PartDefinition ear2p2 = partdefinition.addOrReplaceChild("ear2p2",
				CubeListBuilder.create().texOffs(17, 47).addBox(1.0F, -21.0F, -4.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition ear1p2 = partdefinition.addOrReplaceChild("ear1p2",
				CubeListBuilder.create().texOffs(17, 47).mirror().addBox(-4.0F, -21.0F, -4.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(0, 14).addBox(-4.0F, -16.0F, -6.0F, 8.0F, 18.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(29, 29).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 10.0F, -5.0F));

		PartDefinition flapr = partdefinition.addOrReplaceChild("flapr",
				CubeListBuilder.create().texOffs(50, 32).addBox(-1.0F, -4.0F, 0.0F, 1.0F, 8.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 6.5F, -7.0F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(29, 29).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.5F, 10.0F, 6.0F));

		PartDefinition ear2 = partdefinition.addOrReplaceChild("ear2",
				CubeListBuilder.create().texOffs(0, 57).mirror().addBox(1.0F, -19.0F, -4.0F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition mouth2 = nose.addOrReplaceChild("mouth2",
				CubeListBuilder.create().texOffs(0, 49).addBox(-1.5F, -2.0F, -4.8000002F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, -5.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(29, 0).addBox(-6.0F, -10.0F, -7.0F, 12.0F, 18.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 2.0F, 1.5707964F, 0.0F, 0.0F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(29, 29).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.5F, 10.0F, 6.0F));

		PartDefinition ear1 = partdefinition.addOrReplaceChild("ear1",
				CubeListBuilder.create().texOffs(0, 57).addBox(-4.0F, -19.0F, -4.0F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition flapl = partdefinition.addOrReplaceChild("flapl",
				CubeListBuilder.create().texOffs(50, 32).mirror().addBox(0.0F, -4.0F, 0.0F, 1.0F, 8.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(6.0F, 6.5F, -7.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantLlamaModelAnimation.ConvertedEntityDeviantLlamaModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantLlamaModelAnimation.ConvertedEntityDeviantLlamaModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ear2p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ear1p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flapr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ear2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ear1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flapl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
