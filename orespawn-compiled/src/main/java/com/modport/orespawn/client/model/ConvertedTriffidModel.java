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

public class ConvertedTriffidModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_triffid_model"), "main");
	private final ModelPart r9;
	private final ModelPart b14;
	private final ModelPart base;
	private final ModelPart b3;
	private final ModelPart l57;
	private final ModelPart l30;
	private final ModelPart b6;
	private final ModelPart b7;
	private final ModelPart b8;
	private final ModelPart b9;
	private final ModelPart b11;
	private final ModelPart b16;
	private final ModelPart h18;
	private final ModelPart b13;
	private final ModelPart b15;
	private final ModelPart h8;
	private final ModelPart h1;
	private final ModelPart h13;
	private final ModelPart h7;
	private final ModelPart h3;
	private final ModelPart h17;
	private final ModelPart h16;
	private final ModelPart h23;
	private final ModelPart h4;
	private final ModelPart h2;
	private final ModelPart h21;
	private final ModelPart h19;
	private final ModelPart h20;
	private final ModelPart b10;
	private final ModelPart b17;
	private final ModelPart h6;
	private final ModelPart h11;
	private final ModelPart h14;
	private final ModelPart h15;
	private final ModelPart h10;
	private final ModelPart h9;
	private final ModelPart h5;
	private final ModelPart h12;
	private final ModelPart c2;
	private final ModelPart c11;
	private final ModelPart c1;
	private final ModelPart c5;
	private final ModelPart c3;
	private final ModelPart c4;
	private final ModelPart c10;
	private final ModelPart c6;
	private final ModelPart c7;
	private final ModelPart c8;
	private final ModelPart c9;
	private final ModelPart b1;
	private final ModelPart l15;
	private final ModelPart b2;
	private final ModelPart l43;
	private final ModelPart l1;
	private final ModelPart l2;
	private final ModelPart l3;
	private final ModelPart leaf3;
	private final ModelPart l4;
	private final ModelPart l5;
	private final ModelPart l6;
	private final ModelPart l7;
	private final ModelPart l8;
	private final ModelPart l9;
	private final ModelPart l10;
	private final ModelPart l11;
	private final ModelPart l12;
	private final ModelPart l13;
	private final ModelPart l14;
	private final ModelPart b4;
	private final ModelPart l31;
	private final ModelPart l32;
	private final ModelPart leaf32;
	private final ModelPart l33;
	private final ModelPart l34;
	private final ModelPart l35;
	private final ModelPart l36;
	private final ModelPart l37;
	private final ModelPart l38;
	private final ModelPart l39;
	private final ModelPart l40;
	private final ModelPart l41;
	private final ModelPart l42;
	private final ModelPart l17;
	private final ModelPart l18;
	private final ModelPart l19;
	private final ModelPart l20;
	private final ModelPart l21;
	private final ModelPart l22;
	private final ModelPart l23;
	private final ModelPart l24;
	private final ModelPart l25;
	private final ModelPart l26;
	private final ModelPart l27;
	private final ModelPart l28;
	private final ModelPart l29;
	private final ModelPart b5;
	private final ModelPart l45;
	private final ModelPart l46;
	private final ModelPart l47;
	private final ModelPart l48;
	private final ModelPart l49;
	private final ModelPart leaf49;
	private final ModelPart l50;
	private final ModelPart l51;
	private final ModelPart l52;
	private final ModelPart l53;
	private final ModelPart l54;
	private final ModelPart l55;
	private final ModelPart l56;
	private final ModelPart h22;
	private final ModelPart t15;
	private final ModelPart t14;
	private final ModelPart t13;
	private final ModelPart t12;
	private final ModelPart t11;
	private final ModelPart t10;
	private final ModelPart t9;
	private final ModelPart t6;
	private final ModelPart t2;
	private final ModelPart t8;
	private final ModelPart t7;
	private final ModelPart t5;
	private final ModelPart t4;
	private final ModelPart t3;
	private final ModelPart t1;
	private final ModelPart r47;
	private final ModelPart r2;
	private final ModelPart r6;
	private final ModelPart r5;
	private final ModelPart r10;
	private final ModelPart r7;
	private final ModelPart r12;
	private final ModelPart r8;
	private final ModelPart r11;
	private final ModelPart r4;
	private final ModelPart r40;
	private final ModelPart r45;
	private final ModelPart r49;
	private final ModelPart r44;
	private final ModelPart root43;
	private final ModelPart r43;
	private final ModelPart r46;
	private final ModelPart r48;
	private final ModelPart r35;
	private final ModelPart r38;
	private final ModelPart r42;
	private final ModelPart r39;
	private final ModelPart r41;
	private final ModelPart r18;
	private final ModelPart r3;
	private final ModelPart r50;
	private final ModelPart r31;
	private final ModelPart r36;
	private final ModelPart r37;
	private final ModelPart r22;
	private final ModelPart r30;
	private final ModelPart r33;
	private final ModelPart r34;
	private final ModelPart r29;
	private final ModelPart r20;
	private final ModelPart r24;
	private final ModelPart r28;
	private final ModelPart r26;
	private final ModelPart r25;
	private final ModelPart r27;
	private final ModelPart r23;
	private final ModelPart r21;
	private final ModelPart r1;
	private final ModelPart r13;
	private final ModelPart r16;
	private final ModelPart r19;
	private final ModelPart r15;
	private final ModelPart r14;
	private final ModelPart r17;
	private final ModelPart r32;
	private final ModelPart l16;
	private final ModelPart l44;
	private final ModelPart root_2;

	public ConvertedTriffidModel(ModelPart root) {
		this.root = root;
		this.r9 = root.getChild("r9");
		this.b14 = root.getChild("b14");
		this.base = root.getChild("base");
		this.b3 = root.getChild("b3");
		this.l57 = root.getChild("l57");
		this.l30 = root.getChild("l30");
		this.b6 = root.getChild("b6");
		this.b7 = root.getChild("b7");
		this.b8 = root.getChild("b8");
		this.b9 = root.getChild("b9");
		this.b11 = root.getChild("b11");
		this.b16 = root.getChild("b16");
		this.h18 = root.getChild("h18");
		this.b13 = root.getChild("b13");
		this.b15 = root.getChild("b15");
		this.h8 = root.getChild("h8");
		this.h1 = root.getChild("h1");
		this.h13 = root.getChild("h13");
		this.h7 = root.getChild("h7");
		this.h3 = root.getChild("h3");
		this.h17 = root.getChild("h17");
		this.h16 = root.getChild("h16");
		this.h23 = root.getChild("h23");
		this.h4 = root.getChild("h4");
		this.h2 = root.getChild("h2");
		this.h21 = root.getChild("h21");
		this.h19 = root.getChild("h19");
		this.h20 = root.getChild("h20");
		this.b10 = root.getChild("b10");
		this.b17 = root.getChild("b17");
		this.h6 = root.getChild("h6");
		this.h11 = root.getChild("h11");
		this.h14 = root.getChild("h14");
		this.h15 = root.getChild("h15");
		this.h10 = root.getChild("h10");
		this.h9 = root.getChild("h9");
		this.h5 = root.getChild("h5");
		this.h12 = root.getChild("h12");
		this.c2 = root.getChild("c2");
		this.c11 = root.getChild("c11");
		this.c1 = root.getChild("c1");
		this.c5 = root.getChild("c5");
		this.c3 = root.getChild("c3");
		this.c4 = root.getChild("c4");
		this.c10 = root.getChild("c10");
		this.c6 = root.getChild("c6");
		this.c7 = root.getChild("c7");
		this.c8 = root.getChild("c8");
		this.c9 = root.getChild("c9");
		this.b1 = root.getChild("b1");
		this.l15 = root.getChild("l15");
		this.b2 = root.getChild("b2");
		this.l43 = root.getChild("l43");
		this.l1 = root.getChild("l1");
		this.l2 = root.getChild("l2");
		this.l3 = root.getChild("l3");
		this.leaf3 = root.getChild("leaf3");
		this.l4 = root.getChild("l4");
		this.l5 = root.getChild("l5");
		this.l6 = root.getChild("l6");
		this.l7 = root.getChild("l7");
		this.l8 = root.getChild("l8");
		this.l9 = root.getChild("l9");
		this.l10 = root.getChild("l10");
		this.l11 = root.getChild("l11");
		this.l12 = root.getChild("l12");
		this.l13 = root.getChild("l13");
		this.l14 = root.getChild("l14");
		this.b4 = root.getChild("b4");
		this.l31 = root.getChild("l31");
		this.l32 = root.getChild("l32");
		this.leaf32 = root.getChild("leaf32");
		this.l33 = root.getChild("l33");
		this.l34 = root.getChild("l34");
		this.l35 = root.getChild("l35");
		this.l36 = root.getChild("l36");
		this.l37 = root.getChild("l37");
		this.l38 = root.getChild("l38");
		this.l39 = root.getChild("l39");
		this.l40 = root.getChild("l40");
		this.l41 = root.getChild("l41");
		this.l42 = root.getChild("l42");
		this.l17 = root.getChild("l17");
		this.l18 = root.getChild("l18");
		this.l19 = root.getChild("l19");
		this.l20 = root.getChild("l20");
		this.l21 = root.getChild("l21");
		this.l22 = root.getChild("l22");
		this.l23 = root.getChild("l23");
		this.l24 = root.getChild("l24");
		this.l25 = root.getChild("l25");
		this.l26 = root.getChild("l26");
		this.l27 = root.getChild("l27");
		this.l28 = root.getChild("l28");
		this.l29 = root.getChild("l29");
		this.b5 = root.getChild("b5");
		this.l45 = root.getChild("l45");
		this.l46 = root.getChild("l46");
		this.l47 = root.getChild("l47");
		this.l48 = root.getChild("l48");
		this.l49 = root.getChild("l49");
		this.leaf49 = root.getChild("leaf49");
		this.l50 = root.getChild("l50");
		this.l51 = root.getChild("l51");
		this.l52 = root.getChild("l52");
		this.l53 = root.getChild("l53");
		this.l54 = root.getChild("l54");
		this.l55 = root.getChild("l55");
		this.l56 = root.getChild("l56");
		this.h22 = root.getChild("h22");
		this.t15 = root.getChild("t15");
		this.t14 = root.getChild("t14");
		this.t13 = root.getChild("t13");
		this.t12 = root.getChild("t12");
		this.t11 = root.getChild("t11");
		this.t10 = root.getChild("t10");
		this.t9 = root.getChild("t9");
		this.t6 = root.getChild("t6");
		this.t2 = root.getChild("t2");
		this.t8 = root.getChild("t8");
		this.t7 = root.getChild("t7");
		this.t5 = root.getChild("t5");
		this.t4 = root.getChild("t4");
		this.t3 = root.getChild("t3");
		this.t1 = root.getChild("t1");
		this.r47 = root.getChild("r47");
		this.r2 = root.getChild("r2");
		this.r6 = root.getChild("r6");
		this.r5 = root.getChild("r5");
		this.r10 = root.getChild("r10");
		this.r7 = root.getChild("r7");
		this.r12 = root.getChild("r12");
		this.r8 = root.getChild("r8");
		this.r11 = root.getChild("r11");
		this.r4 = root.getChild("r4");
		this.r40 = root.getChild("r40");
		this.r45 = root.getChild("r45");
		this.r49 = root.getChild("r49");
		this.r44 = root.getChild("r44");
		this.root43 = root.getChild("root43");
		this.r43 = root.getChild("r43");
		this.r46 = root.getChild("r46");
		this.r48 = root.getChild("r48");
		this.r35 = root.getChild("r35");
		this.r38 = root.getChild("r38");
		this.r42 = root.getChild("r42");
		this.r39 = root.getChild("r39");
		this.r41 = root.getChild("r41");
		this.r18 = root.getChild("r18");
		this.r3 = root.getChild("r3");
		this.r50 = root.getChild("r50");
		this.r31 = root.getChild("r31");
		this.r36 = root.getChild("r36");
		this.r37 = root.getChild("r37");
		this.r22 = root.getChild("r22");
		this.r30 = root.getChild("r30");
		this.r33 = root.getChild("r33");
		this.r34 = root.getChild("r34");
		this.r29 = root.getChild("r29");
		this.r20 = root.getChild("r20");
		this.r24 = root.getChild("r24");
		this.r28 = root.getChild("r28");
		this.r26 = root.getChild("r26");
		this.r25 = root.getChild("r25");
		this.r27 = root.getChild("r27");
		this.r23 = root.getChild("r23");
		this.r21 = root.getChild("r21");
		this.r1 = root.getChild("r1");
		this.r13 = root.getChild("r13");
		this.r16 = root.getChild("r16");
		this.r19 = root.getChild("r19");
		this.r15 = root.getChild("r15");
		this.r14 = root.getChild("r14");
		this.r17 = root.getChild("r17");
		this.r32 = root.getChild("r32");
		this.l16 = root.getChild("l16");
		this.l44 = root.getChild("l44");
		this.root_2 = root.getChild("root");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition r9 = partdefinition.addOrReplaceChild("r9",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.0F, 22.0F, -17.0F, -0.296706F, 1.151917F, 1.708151F));

		PartDefinition b14 = partdefinition.addOrReplaceChild("b14",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 7.0F, 7.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -2.5F, -0.4165037F, 1.689355F, 0.1948779F));

		PartDefinition base = partdefinition.addOrReplaceChild("base",
				CubeListBuilder.create().texOffs(150, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 16.0F, -5.0F));

		PartDefinition b3 = partdefinition.addOrReplaceChild("b3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 7.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 16.0F, -2.0F, 0.0523599F, 0.1745329F, -0.2094395F));

		PartDefinition l57 = partdefinition.addOrReplaceChild("l57",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 6.0F, 2.286381F, 0.0F, 0.0F));

		PartDefinition l30 = partdefinition.addOrReplaceChild("l30",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, -24.5F, -6.0F, -2.2689281F, 0.0F, 0.0F));

		PartDefinition b6 = partdefinition.addOrReplaceChild("b6",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 2.0F, -4.5F, -0.1047198F, -0.1396263F, -0.2617994F));

		PartDefinition b7 = partdefinition.addOrReplaceChild("b7",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 4.0F, -4.5F, 0.4014257F, 0.3490659F, -0.6283185F));

		PartDefinition b8 = partdefinition.addOrReplaceChild("b8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 7.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -5.0F, -4.5F, -0.0818962F, -0.1342561F, -0.8513902F));

		PartDefinition b9 = partdefinition.addOrReplaceChild("b9",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -5.0F, -5.5F, -0.0447176F, 1.208305F, -0.1449966F));

		PartDefinition b11 = partdefinition.addOrReplaceChild("b11",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -12.0F, -5.5F, -0.0447176F, 1.208305F, -0.1449966F));

		PartDefinition b16 = partdefinition.addOrReplaceChild("b16",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 7.0F, 8.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -17.0F, -5.5F, -0.2306107F, 0.8365188F, -0.5911399F));

		PartDefinition h18 = partdefinition.addOrReplaceChild("h18",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -40.5F, -3.0F, 0.0523599F, -0.4537856F, 0.0F));

		PartDefinition b13 = partdefinition.addOrReplaceChild("b13",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -1.5F, 0.3531968F, 1.505734F, -0.3308896F));

		PartDefinition b15 = partdefinition.addOrReplaceChild("b15",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -27.0F, -0.5F, 0.5205006F, 1.412787F, 0.8179294F));

		PartDefinition h8 = partdefinition.addOrReplaceChild("h8",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -35.0F, 0.5F, -0.296706F, 0.1745329F, 0.0F));

		PartDefinition h1 = partdefinition.addOrReplaceChild("h1",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -34.5F, -3.0F, 0.296706F, -0.1745329F, 0.0F));

		PartDefinition h13 = partdefinition.addOrReplaceChild("h13",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -41.0F, -2.5F, 0.5934119F, -0.0174533F, 0.0F));

		PartDefinition h7 = partdefinition.addOrReplaceChild("h7",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -37.5F, 1.0F, -0.1745329F, 0.2094395F, 0.0F));

		PartDefinition h3 = partdefinition.addOrReplaceChild("h3",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -40.5F, -3.5F, -0.0523599F, -0.2094395F, 0.0F));

		PartDefinition h17 = partdefinition.addOrReplaceChild("h17",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -41.7000008F, -2.5F, 0.0F, 0.0F, 0.6806784F));

		PartDefinition h16 = partdefinition.addOrReplaceChild("h16",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -34.5F, -2.5F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition h23 = partdefinition.addOrReplaceChild("h23",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -40.5F, 0.0F, 0.0872665F, 0.7504916F, 0.0F));

		PartDefinition h4 = partdefinition.addOrReplaceChild("h4",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -40.5F, -3.5F, 0.6108652F, -0.0174533F, 0.0F));

		PartDefinition h2 = partdefinition.addOrReplaceChild("h2",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -37.5F, -3.5F, 0.1745329F, -0.2094395F, 0.0F));

		PartDefinition h21 = partdefinition.addOrReplaceChild("h21",
				CubeListBuilder.create().texOffs(80, 0).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -34.5F, -0.5F, 0.1745329F, -0.7853982F, 0.3839724F));

		PartDefinition h19 = partdefinition.addOrReplaceChild("h19",
				CubeListBuilder.create().texOffs(80, 0).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -37.5F, -2.0F, 0.1745329F, -0.7853982F, 0.0F));

		PartDefinition h20 = partdefinition.addOrReplaceChild("h20",
				CubeListBuilder.create().texOffs(80, 0).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -34.5F, -1.5F, 0.5759587F, -0.7853982F, -0.2094395F));

		PartDefinition b10 = partdefinition.addOrReplaceChild("b10",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -12.0F, -6.5F, -0.2677893F, 0.7249829F, -0.4052469F));

		PartDefinition b17 = partdefinition.addOrReplaceChild("b17",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -20.5F, -2.5F, 0.7063936F, 1.896109F, 0.7435722F));

		PartDefinition h6 = partdefinition.addOrReplaceChild("h6",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -40.5F, 1.0F, 0.0523599F, 0.2094395F, 0.0F));

		PartDefinition h11 = partdefinition.addOrReplaceChild("h11",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -40.5F, 0.5F, 0.0523599F, 0.2094395F, 0.0F));

		PartDefinition h14 = partdefinition.addOrReplaceChild("h14",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -40.5F, -3.0F, -0.0349066F, 0.1396263F, 0.0F));

		PartDefinition h15 = partdefinition.addOrReplaceChild("h15",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -37.5F, -3.0F, 0.1919862F, 0.1396263F, 0.0F));

		PartDefinition h10 = partdefinition.addOrReplaceChild("h10",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -37.5F, 0.5F, -0.1919862F, 0.0F, 0.0F));

		PartDefinition h9 = partdefinition.addOrReplaceChild("h9",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -34.5F, -0.5F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition h5 = partdefinition.addOrReplaceChild("h5",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -42.5F, -0.5F, -0.6108652F, 0.296706F, 0.0F));

		PartDefinition h12 = partdefinition.addOrReplaceChild("h12",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -42.0F, -0.5F, -0.6108652F, 0.296706F, 0.0F));

		PartDefinition c2 = partdefinition.addOrReplaceChild("c2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -29.0F, -3.0F, 0.0F, -0.6632251F, 0.2792527F));

		PartDefinition c11 = partdefinition.addOrReplaceChild("c11",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -29.0F, 0.0F, 0.0713623F, 0.5948578F, 0.6335855F));

		PartDefinition c1 = partdefinition.addOrReplaceChild("c1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -29.0F, -2.0F, 0.1745329F, 0.0F, 0.2792527F));

		PartDefinition c5 = partdefinition.addOrReplaceChild("c5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, -29.0F, -2.5F, 0.0F, -2.6179941F, 0.3700098F));

		PartDefinition c3 = partdefinition.addOrReplaceChild("c3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -29.0F, -3.5333331F, 0.0F, -1.32645F, 0.2792527F));

		PartDefinition c4 = partdefinition.addOrReplaceChild("c4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, -29.0F, -4.0F, 0.0F, -1.5533431F, 0.2792527F));

		PartDefinition c10 = partdefinition.addOrReplaceChild("c10",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -30.0F, 2.5F, 0.0F, -2.019315F, -0.5222769F));

		PartDefinition c6 = partdefinition.addOrReplaceChild("c6",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, -29.0F, -0.5F, 0.0F, -2.3736479F, 0.3700098F));

		PartDefinition c7 = partdefinition.addOrReplaceChild("c7",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, -30.0F, -0.5F, 0.0F, -0.1801097F, -0.2992052F));

		PartDefinition c8 = partdefinition.addOrReplaceChild("c8",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -30.0F, 0.5F, 0.1487144F, -0.866778F, -0.6709913F));

		PartDefinition c9 = partdefinition.addOrReplaceChild("c9",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -30.0F, 2.0F, -0.2230717F, -1.573172F, -0.8197058F));

		PartDefinition b1 = partdefinition.addOrReplaceChild("b1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 9.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 13.0F, -5.0F, -0.2268928F, -0.3748843F, 0.3520608F));

		PartDefinition l15 = partdefinition.addOrReplaceChild("l15",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.5F, -31.0F, -5.0F, 0.0204482F, -0.065992F, 0.7831261F));

		PartDefinition b2 = partdefinition.addOrReplaceChild("b2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 9.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, -4.0F, -0.2268928F, -0.3748843F, 0.3520608F));

		PartDefinition l43 = partdefinition.addOrReplaceChild("l43",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.5F, -25.5F, -1.5F, 0.0F, 0.0F, -0.5722408F));

		PartDefinition l1 = partdefinition.addOrReplaceChild("l1",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 10.0F, -4.0F, 0.0F, -0.2230717F, -0.7435722F));

		PartDefinition l2 = partdefinition.addOrReplaceChild("l2",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 8.5F, -5.0F, 0.0698132F, -0.1707118F, -0.9006519F));

		PartDefinition l3 = partdefinition.addOrReplaceChild("l3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 5.5F, -6.0F, 0.0698132F, -0.1532585F, -0.3801513F));

		PartDefinition leaf3 = partdefinition.addOrReplaceChild("leaf3",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 5.5F, -6.0F, 0.0698132F, -0.1532585F, -0.3801513F));

		PartDefinition l4 = partdefinition.addOrReplaceChild("l4",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 1.5F, -7.0F, 0.0698132F, -0.1532585F, -0.1942582F));

		PartDefinition l5 = partdefinition.addOrReplaceChild("l5",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.5F, -2.5F, -8.0F, 0.0698132F, -0.1008986F, -0.1418984F));

		PartDefinition l6 = partdefinition.addOrReplaceChild("l6",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, -7.5F, -9.0F, 0.1047198F, -0.1532585F, -0.176805F));

		PartDefinition l7 = partdefinition.addOrReplaceChild("l7",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -11.5F, -9.0F, 0.0698132F, -0.1532585F, -0.2291648F));

		PartDefinition l8 = partdefinition.addOrReplaceChild("l8",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -15.5F, -8.5F, 0.0204482F, -0.1532585F, -0.0197253F));

		PartDefinition l9 = partdefinition.addOrReplaceChild("l9",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.5F, -19.5F, -8.0F, 0.0204482F, -0.1008986F, 0.1722609F));

		PartDefinition l10 = partdefinition.addOrReplaceChild("l10",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, -23.2999992F, -7.5F, 0.0204482F, -0.065992F, 0.416607F));

		PartDefinition l11 = partdefinition.addOrReplaceChild("l11",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.5F, -26.0F, -7.0F, 0.0204482F, -0.065992F, 0.5038735F));

		PartDefinition l12 = partdefinition.addOrReplaceChild("l12",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.5F, -28.0F, -6.5F, 0.0204482F, -0.065992F, 0.5038735F));

		PartDefinition l13 = partdefinition.addOrReplaceChild("l13",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.5F, -29.0F, -6.0F, 0.0204482F, -0.065992F, 0.7482196F));

		PartDefinition l14 = partdefinition.addOrReplaceChild("l14",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.5F, -30.0F, -5.5F, 0.0204482F, -0.065992F, 0.7831261F));

		PartDefinition b4 = partdefinition.addOrReplaceChild("b4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 9.0F, -4.5F, -0.2617994F, -0.1396263F, -0.2617994F));

		PartDefinition l31 = partdefinition.addOrReplaceChild("l31",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.5F, 9.0F, -3.5F, 0.0F, 0.0F, 0.7086656F));

		PartDefinition l32 = partdefinition.addOrReplaceChild("l32",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 6.5F, -4.0F, 0.0F, 0.0F, 0.5341327F));

		PartDefinition leaf32 = partdefinition.addOrReplaceChild("leaf32",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.5F, 4.5F, -4.5F, 0.0F, 0.0F, 0.5864926F));

		PartDefinition l33 = partdefinition.addOrReplaceChild("l33",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.5F, 4.5F, -4.5F, 0.0F, 0.0F, 0.5864926F));

		PartDefinition l34 = partdefinition.addOrReplaceChild("l34",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.5F, 1.0F, -5.0F, 0.0F, 0.0F, 0.3004238F));

		PartDefinition l35 = partdefinition.addOrReplaceChild("l35",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.5F, -2.5F, -5.5F, 0.0F, 0.0F, 0.248064F));

		PartDefinition l36 = partdefinition.addOrReplaceChild("l36",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.5F, -7.5F, -6.0F, 0.0F, 0.0F, 0.0037179F));

		PartDefinition l37 = partdefinition.addOrReplaceChild("l37",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, -11.5F, -5.5F, 0.0F, 0.0F, -0.1184552F));

		PartDefinition l38 = partdefinition.addOrReplaceChild("l38",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, -15.0F, -5.0F, 0.0F, 0.0F, -0.2755348F));

		PartDefinition l39 = partdefinition.addOrReplaceChild("l39",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.5F, -18.5F, -4.5F, 0.0F, 0.0F, -0.4151612F));

		PartDefinition l40 = partdefinition.addOrReplaceChild("l40",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.5F, -21.0F, -4.0F, 0.0F, 0.0F, -0.4151612F));

		PartDefinition l41 = partdefinition.addOrReplaceChild("l41",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -23.5F, -3.0F, 0.0F, 0.0F, -0.5373342F));

		PartDefinition l42 = partdefinition.addOrReplaceChild("l42",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -25.0F, -2.0F, 0.0F, 0.0F, -0.5722408F));

		PartDefinition l17 = partdefinition.addOrReplaceChild("l17",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 8.5F, -11.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition l18 = partdefinition.addOrReplaceChild("l18",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 7.0F, -13.0F, -0.6457718F, 0.0F, 0.0F));

		PartDefinition l19 = partdefinition.addOrReplaceChild("l19",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, 4.5F, -16.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition l20 = partdefinition.addOrReplaceChild("l20",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 2.0F, -18.0F, -0.9075712F, 0.0F, 0.0F));

		PartDefinition l21 = partdefinition.addOrReplaceChild("l21",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 10.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, -2.0F, -19.0F, -1.291544F, 0.0F, 0.0F));

		PartDefinition l22 = partdefinition.addOrReplaceChild("l22",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -5.5F, -18.5F, -1.64061F, 0.0F, 0.0F));

		PartDefinition l23 = partdefinition.addOrReplaceChild("l23",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -8.5F, -17.5F, -1.850049F, 0.0F, 0.0F));

		PartDefinition l24 = partdefinition.addOrReplaceChild("l24",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, -12.0F, -15.5F, -2.1118481F, 0.0F, 0.0F));

		PartDefinition l25 = partdefinition.addOrReplaceChild("l25",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -15.0F, -13.0F, -2.2340209F, 0.0F, 0.0F));

		PartDefinition l26 = partdefinition.addOrReplaceChild("l26",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, -18.0F, -10.5F, -2.2689281F, 0.0F, 0.0F));

		PartDefinition l27 = partdefinition.addOrReplaceChild("l27",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -20.0F, -9.0F, -2.2689281F, 0.0F, 0.0F));

		PartDefinition l28 = partdefinition.addOrReplaceChild("l28",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -21.5F, -8.0F, -2.2689281F, 0.0F, 0.0F));

		PartDefinition l29 = partdefinition.addOrReplaceChild("l29",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -23.0F, -7.0F, -2.2689281F, 0.0F, 0.0F));

		PartDefinition b5 = partdefinition.addOrReplaceChild("b5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 9.0F, -5.5F, 0.1919862F, -0.1396263F, 0.1745329F));

		PartDefinition l45 = partdefinition.addOrReplaceChild("l45",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 6.0F, 8.5F, 0.8901179F, 0.0F, 0.0F));

		PartDefinition l46 = partdefinition.addOrReplaceChild("l46",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, 3.0F, 11.0F, 1.134464F, 0.0F, 0.0F));

		PartDefinition l47 = partdefinition.addOrReplaceChild("l47",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 1.0F, 12.0F, 1.343904F, 0.0F, 0.0F));

		PartDefinition l48 = partdefinition.addOrReplaceChild("l48",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -3.0F, 13.0F, 1.43117F, 0.0F, 0.0F));

		PartDefinition l49 = partdefinition.addOrReplaceChild("l49",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 10.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, -6.0F, 13.5F, 1.53589F, 0.0F, 0.0F));

		PartDefinition leaf49 = partdefinition.addOrReplaceChild("leaf49",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -11.0F, 13.5F, 1.6580631F, 0.0F, 0.0F));

		PartDefinition l50 = partdefinition.addOrReplaceChild("l50",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -11.0F, 13.5F, 1.6580631F, 0.0F, 0.0F));

		PartDefinition l51 = partdefinition.addOrReplaceChild("l51",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.5F, -14.0F, 13.0F, 1.797689F, 0.0F, 0.0F));

		PartDefinition l52 = partdefinition.addOrReplaceChild("l52",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -16.5F, 12.5F, 2.146755F, 0.0F, 0.0F));

		PartDefinition l53 = partdefinition.addOrReplaceChild("l53",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, -19.0F, 11.0F, 2.286381F, 0.0F, 0.0F));

		PartDefinition l54 = partdefinition.addOrReplaceChild("l54",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -21.0F, 9.0F, 2.286381F, 0.0F, 0.0F));

		PartDefinition l55 = partdefinition.addOrReplaceChild("l55",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, -22.0F, 8.0F, 2.286381F, 0.0F, 0.0F));

		PartDefinition l56 = partdefinition.addOrReplaceChild("l56",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, -23.0F, 7.0F, 2.286381F, 0.0F, 0.0F));

		PartDefinition h22 = partdefinition.addOrReplaceChild("h22",
				CubeListBuilder.create().texOffs(80, 0).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -37.5F, 0.0F, -0.1745329F, 0.6108652F, 0.0F));

		PartDefinition t15 = partdefinition.addOrReplaceChild("t15",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -40.5F, -1.0F, 0.0174533F, 0.0F, 0.0F));

		PartDefinition t14 = partdefinition.addOrReplaceChild("t14",
				CubeListBuilder.create().texOffs(0, 40).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -38.0F, -1.0F, 0.0F, 0.0349066F, -0.2443461F));

		PartDefinition t13 = partdefinition.addOrReplaceChild("t13",
				CubeListBuilder.create().texOffs(0, 40).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.5F, -36.7999992F, -1.0F, 0.0F, -0.1047198F, -0.3141593F));

		PartDefinition t12 = partdefinition.addOrReplaceChild("t12",
				CubeListBuilder.create().texOffs(0, 40).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.5F, -36.0F, -1.0F, 0.0F, -0.1396263F, -0.3665191F));

		PartDefinition t11 = partdefinition.addOrReplaceChild("t11",
				CubeListBuilder.create().texOffs(0, 40).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -35.5F, -1.5F, 0.0F, 0.0698132F, -0.2443461F));

		PartDefinition t10 = partdefinition.addOrReplaceChild("t10",
				CubeListBuilder.create().texOffs(0, 40).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.5F, -35.5F, -1.0F, -0.0174533F, -0.0174533F, -0.0174533F));

		PartDefinition t9 = partdefinition.addOrReplaceChild("t9",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.5F, -35.5F, -1.0F, -0.0174533F, -0.0174533F, -0.0174533F));

		PartDefinition t6 = partdefinition.addOrReplaceChild("t6",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-29.5F, -35.5F, -1.0F, -0.0174533F, -0.1396263F, 0.0872665F));

		PartDefinition t2 = partdefinition.addOrReplaceChild("t2",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-46.5F, -32.0F, -1.5F, 0.0523599F, 0.2792527F, -0.4363323F));

		PartDefinition t8 = partdefinition.addOrReplaceChild("t8",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-19.5F, -35.5F, -1.0F, -0.0174533F, -0.0349066F, 0.1745329F));

		PartDefinition t7 = partdefinition.addOrReplaceChild("t7",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-24.5F, -36.0F, -1.0F, -0.0174533F, 0.2268928F, -0.0523599F));

		PartDefinition t5 = partdefinition.addOrReplaceChild("t5",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-34.5F, -36.0F, -1.0F, -0.0174533F, 0.1396263F, -0.296706F));

		PartDefinition t4 = partdefinition.addOrReplaceChild("t4",
				CubeListBuilder.create().texOffs(0, 40).addBox(-6.0F, 0.0F, 0.0F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-39.5F, -34.0F, -1.0F, -0.0174533F, 0.3839724F, -0.2094395F));

		PartDefinition t3 = partdefinition.addOrReplaceChild("t3",
				CubeListBuilder.create().texOffs(0, 40).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-44.5F, -33.0F, -1.0F, 0.1396263F, 0.122173F, -0.3839724F));

		PartDefinition t1 = partdefinition.addOrReplaceChild("t1",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-46.5F, -32.0F, -0.5F, 0.1396263F, -0.2792527F, -0.4537856F));

		PartDefinition r47 = partdefinition.addOrReplaceChild("r47",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 22.0F, -0.4F, 0.0F, -0.0872665F, -0.2094395F));

		PartDefinition r2 = partdefinition.addOrReplaceChild("r2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 22.0F, -11.0F, 0.418879F, 0.7330383F, 0.3817004F));

		PartDefinition r6 = partdefinition.addOrReplaceChild("r6",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 24.5F, -6.5F, 0.7330383F, 1.797689F, 0.7831261F));

		PartDefinition r5 = partdefinition.addOrReplaceChild("r5",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 22.0F, -11.0F, 0.5061455F, 1.151917F, 1.463804F));

		PartDefinition r10 = partdefinition.addOrReplaceChild("r10",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 24.0F, -13.5F, 0.5992297F, 1.2740901F, 0.5759587F));

		PartDefinition r7 = partdefinition.addOrReplaceChild("r7",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 24.5F, -10.5F, 0.5061455F, 1.186824F, 0.416607F));

		PartDefinition r12 = partdefinition.addOrReplaceChild("r12",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 24.0F, -18.5F, 0.3665191F, 0.2268928F, -0.0349066F));

		PartDefinition r8 = partdefinition.addOrReplaceChild("r8",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-22.0F, 25.0F, -14.5F, 0.1396263F, 0.418879F, 0.0F));

		PartDefinition r11 = partdefinition.addOrReplaceChild("r11",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 24.0F, -19.5F, 0.3665191F, 0.4712389F, -0.0349066F));

		PartDefinition r4 = partdefinition.addOrReplaceChild("r4",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -3.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.5F, 21.5F, -15.0F, 0.0F, -0.0174533F, -0.3665191F));

		PartDefinition r40 = partdefinition.addOrReplaceChild("r40",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 1.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, 21.0F, 14.6000004F, -0.0349066F, 2.5307269F, 0.2268928F));

		PartDefinition r45 = partdefinition.addOrReplaceChild("r45",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 21.5F, -2.9000001F, -0.2443461F, -2.0618639F, 0.122173F));

		PartDefinition r49 = partdefinition.addOrReplaceChild("r49",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 22.0F, 4.5999999F, 0.1919862F, 1.518436F, 0.1919862F));

		PartDefinition r44 = partdefinition.addOrReplaceChild("r44",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 22.0F, 6.5999999F, -0.0174533F, 2.007129F, 0.1396263F));

		PartDefinition root43 = partdefinition.addOrReplaceChild("root43",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 22.0F, 6.5999999F, -0.0174533F, 2.007129F, 0.1396263F));

		PartDefinition r43 = partdefinition.addOrReplaceChild("r43",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-22.0F, 22.5F, 8.1000004F, -0.0174533F, 1.902409F, 0.1396263F));

		PartDefinition r46 = partdefinition.addOrReplaceChild("r46",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 22.5F, 0.1F, 0.0872665F, -2.323663F, -0.0698132F));

		PartDefinition r48 = partdefinition.addOrReplaceChild("r48",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 22.5F, 3.0999999F, -0.296706F, -2.1316769F, 0.1919862F));

		PartDefinition r35 = partdefinition.addOrReplaceChild("r35",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -0.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 21.5F, 12.6000004F, -0.2435199F, 1.963237F, -0.1776311F));

		PartDefinition r38 = partdefinition.addOrReplaceChild("r38",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -1.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 21.5F, 10.6000004F, -0.3665191F, 1.064651F, 0.2443461F));

		PartDefinition r42 = partdefinition.addOrReplaceChild("r42",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 1.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 8.6000004F, 0.0F, 2.199115F, 0.1745329F));

		PartDefinition r39 = partdefinition.addOrReplaceChild("r39",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 8.6000004F, 0.0F, 1.117011F, 0.1570796F));

		PartDefinition r41 = partdefinition.addOrReplaceChild("r41",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 1.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 21.0F, 11.6000004F, 0.0F, 2.3387411F, 0.1745329F));

		PartDefinition r18 = partdefinition.addOrReplaceChild("r18",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -5.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 22.0F, -16.0F, 0.5304149F, -0.3531968F, -0.4848711F));

		PartDefinition r3 = partdefinition.addOrReplaceChild("r3",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, -14.0F, 0.0F, -0.1396263F, 0.0F));

		PartDefinition r50 = partdefinition.addOrReplaceChild("r50",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, 4.5999999F, 0.0F, 1.500983F, 0.1745329F));

		PartDefinition r31 = partdefinition.addOrReplaceChild("r31",
				CubeListBuilder.create().texOffs(111, 0).addBox(2.0F, -2.0F, 0.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.5F, 21.5F, 8.0F, 0.2230717F, 1.580091F, 0.6404016F));

		PartDefinition r36 = partdefinition.addOrReplaceChild("r36",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 21.5F, 8.6000004F, 0.3141593F, -2.0648589F, -0.418879F));

		PartDefinition r37 = partdefinition.addOrReplaceChild("r37",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 21.0F, 4.5999999F, 0.0F, -2.6582711F, 0.1570796F));

		PartDefinition r22 = partdefinition.addOrReplaceChild("r22",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 21.0F, -5.0F, 0.1115358F, 2.1892011F, 0.0F));

		PartDefinition r30 = partdefinition.addOrReplaceChild("r30",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.5F, 20.5F, 5.0F, 0.669215F, -2.212127F, 0.5288657F));

		PartDefinition r33 = partdefinition.addOrReplaceChild("r33",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 21.5F, 8.0F, 0.2230717F, 3.141593F, 0.6404016F));

		PartDefinition r34 = partdefinition.addOrReplaceChild("r34",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 21.0F, 4.5999999F, 0.0F, -2.6582711F, 0.1570796F));

		PartDefinition r29 = partdefinition.addOrReplaceChild("r29",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 21.0F, 2.5999999F, 0.0F, 0.3665191F, 0.0F));

		PartDefinition r20 = partdefinition.addOrReplaceChild("r20",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 21.5F, -10.5F, 2.5095561F, -0.2788396F, 2.6582711F));

		PartDefinition r24 = partdefinition.addOrReplaceChild("r24",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 21.0F, -2.0F, 0.1115358F, 1.07219F, 0.0F));

		PartDefinition r28 = partdefinition.addOrReplaceChild("r28",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 21.0F, 1.0F, 0.0F, 0.1055459F, 0.0F));

		PartDefinition r26 = partdefinition.addOrReplaceChild("r26",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 21.5F, 0.5F, 0.0174533F, -0.4521332F, 0.4363323F));

		PartDefinition r25 = partdefinition.addOrReplaceChild("r25",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, 23.0F, -1.5F, -0.0371786F, 0.3194262F, -0.1532585F));

		PartDefinition r27 = partdefinition.addOrReplaceChild("r27",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, 22.5F, -2.5F, 0.3346075F, -1.019004F, 0.2557062F));

		PartDefinition r23 = partdefinition.addOrReplaceChild("r23",
				CubeListBuilder.create().texOffs(111, 0).addBox(-1.0F, 0.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, 21.5F, -6.5F, 0.3346075F, 0.2078904F, 0.5903137F));

		PartDefinition r21 = partdefinition.addOrReplaceChild("r21",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 21.5F, -10.5F, -3.141593F, -1.691627F, 2.6582711F));

		PartDefinition r1 = partdefinition.addOrReplaceChild("r1",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 21.0F, -8.0F, 0.418879F, 0.6108652F, -0.2617994F));

		PartDefinition r13 = partdefinition.addOrReplaceChild("r13",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -5.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 20.0F, -6.0F, 0.418879F, 0.6108652F, -0.2617994F));

		PartDefinition r16 = partdefinition.addOrReplaceChild("r16",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -5.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 20.0F, -12.0F, 0.418879F, -0.4673145F, -0.2617994F));

		PartDefinition r19 = partdefinition.addOrReplaceChild("r19",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 20.0F, -12.0F, 0.5304149F, -1.508316F, -0.2617994F));

		PartDefinition r15 = partdefinition.addOrReplaceChild("r15",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 20.0F, -12.0F, 0.5304149F, 0.6108652F, -0.2617994F));

		PartDefinition r14 = partdefinition.addOrReplaceChild("r14",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 20.0F, -12.0F, 0.5304149F, 3.141593F, -0.2617994F));

		PartDefinition r17 = partdefinition.addOrReplaceChild("r17",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 22.0F, -16.0F, 0.5304149F, 0.8365188F, -0.4848711F));

		PartDefinition r32 = partdefinition.addOrReplaceChild("r32",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.5F, 21.5F, 8.0F, 0.669215F, -2.212127F, 0.5288657F));

		PartDefinition l16 = partdefinition.addOrReplaceChild("l16",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 10.0F, -9.0F, -0.5585054F, 0.0F, 0.0F));

		PartDefinition l44 = partdefinition.addOrReplaceChild("l44",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 9.0F, 4.5F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition root_2 = partdefinition.addOrReplaceChild("root",
				CubeListBuilder.create().texOffs(111, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, 22.0F, -11.0F, 0.418879F, 0.7330383F, 0.3817004F));

		return LayerDefinition.create(meshdefinition, 532, 715);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedTriffidModelAnimation.ConvertedTriffidModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.r9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.base.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l57.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l30.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.c9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l43.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leaf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l31.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leaf32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l33.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l34.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l35.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l36.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l37.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l38.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l39.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l40.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l41.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l42.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l24.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l25.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l26.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l27.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l28.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l29.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l45.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l46.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l47.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l48.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l49.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leaf49.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l50.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l51.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l52.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l53.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l54.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l55.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l56.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r47.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r40.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r45.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r49.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r44.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.root43.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r43.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r46.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r48.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r35.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r38.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r42.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r39.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r41.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r50.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r31.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r36.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r37.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r30.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r33.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r34.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r29.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r24.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r28.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r26.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r25.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r27.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.r32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.l44.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.root_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
