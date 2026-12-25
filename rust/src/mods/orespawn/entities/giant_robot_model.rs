//! OreSpawn Jeffery (GiantRobot): the generated model replay lost the walk-cycle info object (inlined as zeros),
//! so legs sat at rest and clipped into the ground. This swaps in a hand port of `ModelGiantRobot.func_78088_a`.

use anyhow::Result;
use std::fs;
use std::path::Path;

const BODY: &str = r#"
	private void lm_giantDraw(Entity entity, float f, float f1, float f2, float f3, float f4, float f5) {
		float ws = this.lm_wingspeed;
		float movescale = Math.min(f1 * 0.65F, 1.0F);
		float hipx = (float) (Math.cos((double) (-f2 * ws)) * Math.PI * 0.1D * (double) movescale);
		float hipyA = (float) (Math.sin((double) (-f2 * ws)) * Math.PI * 0.1D * (double) movescale);
		float[] thigh = new float[2];
		float[] shin = new float[2];
		thigh[0] = (float) (Math.cos((double) (-f2 * ws) + (Math.PI / 2D)) * Math.PI * 0.15D * (double) movescale) - (float) (0.19634954084936207D * (double) movescale);
		thigh[1] = (float) (Math.cos((double) (-f2 * ws) + Math.PI + (Math.PI / 2D)) * Math.PI * 0.15D * (double) movescale) - (float) (0.19634954084936207D * (double) movescale);
		shin[0] = (float) ((double) ((float) (Math.cos((double) (-f2 * ws) + Math.PI) * Math.PI * 0.2D * (double) movescale)) + 0.6283185400806344D * (double) movescale);
		shin[1] = (float) ((double) ((float) (Math.cos((double) (-f2 * ws)) * Math.PI * 0.2D * (double) movescale)) + 0.6283185400806344D * (double) movescale);
		float newangle = (float) (Math.cos((double) (-f2 * ws * 2.0F)) * (double) movescale);
		this.Hip.y = this.lm_hipy + newangle * 4.0F;
		this.Hip.xRot = hipx;
		this.Hip.yRot = (float) ((double) hipyA + (Math.PI / 2D));
		this.lm_draw(this.Hip);
		for (int side = 0; side < 2; side++) {
			float sg = side == 0 ? 1.0F : -1.0F;
			float tx = (float) Math.cos((double) this.Hip.xRot);
			for (ModelPart t : new ModelPart[] { this.Thigh, this.Thigh2, this.Thigh3 }) {
				t.xRot = thigh[side];
				t.y = this.Hip.y - sg * (float) Math.sin((double) this.Hip.xRot) * 13.0F;
				t.z = this.Hip.z + sg * tx * (float) Math.cos((double) this.Hip.yRot) * 13.0F;
				t.x = this.Hip.x + sg * tx * (float) Math.sin((double) this.Hip.yRot) * 13.0F;
				this.lm_draw(t);
			}
			this.Shin.xRot = shin[side];
			this.Shin.y = this.Thigh.y + (float) Math.cos((double) this.Thigh.xRot) * 40.0F;
			this.Shin.z = this.Thigh.z + (float) Math.sin((double) this.Thigh.xRot) * 40.0F;
			this.Shin.x = this.Thigh.x;
			this.lm_draw(this.Shin);
			for (ModelPart ft : new ModelPart[] { this.Foot1, this.Foot2, this.Foot3 }) {
				ft.xRot = shin[side];
				ft.y = this.Shin.y;
				ft.z = this.Shin.z;
				ft.x = this.Shin.x;
				this.lm_draw(ft);
			}
		}
		float shoulderangle = -hipyA;
		float a1 = thigh[1], a2 = thigh[1], b1 = thigh[0], b2 = thigh[0];
		boolean attacking = entity instanceof net.minecraft.world.entity.Mob m && m.isAggressive();
		if (attacking) {
			double s = Math.sin((double) (f2 * ws * 2.0F));
			shoulderangle = (float) (-(s * Math.PI * 0.2D));
			a1 = (float) ((double) ((float) (s * Math.PI / 5.0D)) - (Math.PI / 4D));
			a2 = (float) ((double) (-a1) + Math.PI);
			a1 = (float) ((double) a1 + (Math.PI / 5D));
			a2 = (float) ((double) a2 + (Math.PI / 5D));
			b1 = (float) ((double) ((float) (-(s * Math.PI / 5.0D))) - (Math.PI / 4D));
			b2 = (float) ((double) (-b1) + Math.PI);
			b1 = (float) ((double) b1 + (Math.PI / 5D));
			b2 = (float) ((double) b2 + (Math.PI / 5D));
		}
		this.Back3.yRot = shoulderangle / 2.0F;
		this.Shoulders.yRot = shoulderangle;
		for (int side = 0; side < 2; side++) {
			float xo = side == 0 ? 26.0F : -26.0F;
			float ang = side == 0 ? a1 : b1;
			float ang2 = side == 0 ? a2 : b2;
			this.Arm1.y = this.Arm2.y = this.Hip.y - 60.0F;
			this.Arm1.x = this.Arm2.x = this.Hip.x + xo;
			this.Arm1.z = this.Arm2.z = this.Shoulders.z - (side == 0 ? 1.0F : -1.0F) * (float) Math.sin((double) this.Shoulders.yRot) * 26.0F;
			this.Arm1.xRot = this.Arm2.xRot = ang;
			this.lm_draw(this.Arm1);
			this.lm_draw(this.Arm2);
			this.Arm3.xRot = this.Knuckles.xRot = (float) ((double) ang2 - 0.19634954084936207D);
			this.Arm3.y = this.Knuckles.y = this.Arm1.y + (float) Math.cos((double) this.Arm1.xRot) * 41.0F;
			this.Arm3.z = this.Knuckles.z = this.Arm1.z + (float) Math.sin((double) this.Arm1.xRot) * 41.0F;
			this.Arm3.x = this.Knuckles.x = this.Arm1.x;
			this.lm_draw(this.Arm3);
			this.lm_draw(this.Knuckles);
		}
		this.Back1.y = this.Back2.y = this.Back3.y = this.Hip.y;
		this.Shoulders.y = this.Neck.y = this.Head.y = this.Hip.y;
		this.Head.yRot = (float) Math.toRadians((double) f3);
		this.Head.xRot = (float) Math.toRadians((double) f4) / 3.0F;
		this.lm_draw(this.Back1);
		this.lm_draw(this.Back2);
		this.lm_draw(this.Back3);
		this.lm_draw(this.Shoulders);
		this.lm_draw(this.Neck);
		this.lm_draw(this.Head);
	}
"#;

pub fn write(output_root: &Path, package: &str, _mod_id: &str) -> Result<usize> {
    let path = output_root
        .join("src/main/java")
        .join(package.replace('.', "/"))
        .join("client/model/ConvertedGiantRobotModel.java");
    let Ok(mut model) = fs::read_to_string(&path) else { return Ok(0) };
    if model.contains("lm_giantDraw") {
        return Ok(0);
    }
    let call = "this.lm_func_78088_a_0(entity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch, 0.0625F);";
    if !model.contains(call) {
        return Ok(0);
    }
    model = model.replace(call, "this.lm_giantDraw(entity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch, 0.0625F);");
    let body = BODY.replace("float f4, float f5)", "float f4, float f5)");
    let Some(close) = model.rfind('}') else { return Ok(0) };
    model.insert_str(close, &body);
    fs::write(&path, model)?;
    Ok(1)
}
