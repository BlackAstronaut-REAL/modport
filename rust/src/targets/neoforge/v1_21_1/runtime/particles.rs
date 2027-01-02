//! NeoForge 1.21.1 legacy particle registry, client providers, and projectile trails.

use crate::conversion::combat::plan::NativeProjectileTrailRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;

pub fn generate_legacy_particle_registry_java(package: &str, mod_id: &str) -> String {
    generate_legacy_particle_registry_java_with_laser_fizzle(package, mod_id, false)
}

pub fn generate_legacy_particle_registry_java_with_laser_fizzle(
    package: &str, mod_id: &str, include_laser_fizzle: bool
) -> String {
    let gravity_ring = r#"    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> GRAVITY_RING =
        PARTICLES.register("gravity_ring", () -> new SimpleParticleType(true));
"#;
    let laser_fizzle = if include_laser_fizzle {
        r#"    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> LASER_FIZZLE =
        PARTICLES.register("laser_fizzle", () -> new SimpleParticleType(true));
"#
    } else {
        ""
    };
    let miasma = if mod_id == "lostinfinity" {
        r#"    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> MIASMA =
        PARTICLES.register("miasma", () -> new SimpleParticleType(true));
"#
    } else {
        ""
    };
    format!(r#"package {package}.combat;

import net.minecraft.core.particles.ParticleType;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.core.registries.BuiltInRegistries;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** Particle types recovered from legacy custom particle calls. */
public final class LegacyParticleRegistry {{
    private static final DeferredRegister<ParticleType<?>> PARTICLES =
        DeferredRegister.create(BuiltInRegistries.PARTICLE_TYPE, "{mod_id}");
    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> CLAW_MARKS =
        PARTICLES.register("claw_marks", () -> new SimpleParticleType(true));
    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> BLOOD_DROP =
        PARTICLES.register("blood_drop", () -> new SimpleParticleType(true));
    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> QUANTUM_MARK =
        PARTICLES.register("quantum_mark", () -> new SimpleParticleType(true));
{gravity_ring}{laser_fizzle}{miasma}
    private LegacyParticleRegistry() {{}}

    public static void register(IEventBus modEventBus) {{
        PARTICLES.register(modEventBus);
    }}
}}
"#, gravity_ring = gravity_ring, laser_fizzle = laser_fizzle, miasma = miasma)
}

pub fn generate_legacy_claw_marks_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** Client renderer for the legacy CLAW_MARKS sprite particle. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyClawMarksParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyClawMarksParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.CLAW_MARKS.get(), LegacyClawMarksParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new ClawMarks(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class ClawMarks extends TextureSheetParticle {{
        private final SpriteSet sprites;

        private ClawMarks(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = ySpeed;
            this.zd = 0.5D - random.nextDouble();
            this.yd *= 0.2D;
            if (xSpeed == 0.0D && zSpeed == 0.0D) {{
                this.xd *= 0.1D;
                this.zd *= 0.1D;
            }}
            this.quadSize = random.nextFloat() * 0.2F;
            this.lifetime = (int)(14.0D / (random.nextDouble() * 0.8D + 0.2D));
            this.gravity = -0.002F;
            this.friction = 0.96F;
            this.hasPhysics = true;
            this.setSpriteFromAge(sprites);
        }}

        @Override
        public void tick() {{
            if (this.lifetime - this.age < 8) {{
                if (this.quadSize > 0.1F) this.quadSize -= 0.1F;
            }} else if (this.quadSize < 0.6F) {{
                this.quadSize += 0.04F;
            }}
            this.setSpriteFromAge(this.sprites);
            super.tick();
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}



pub fn generate_legacy_blood_drop_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** Client recreation of the legacy expanding/fading BLOOD_DROP particle. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyBloodDropParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyBloodDropParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.BLOOD_DROP.get(), LegacyBloodDropParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new BloodDrop(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class BloodDrop extends TextureSheetParticle {{
        private final SpriteSet sprites;

        private BloodDrop(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = 0.2D;
            this.zd = 0.5D - random.nextDouble();
            this.quadSize = random.nextFloat() * 0.1F;
            this.lifetime = 30 + random.nextInt(20);
            this.gravity = 0.0F;
            this.hasPhysics = true;
            this.setSpriteFromAge(sprites);
        }}

        @Override
        public void tick() {{
            this.xo = this.x;
            this.yo = this.y;
            this.zo = this.z;
            if (this.quadSize < 2.0F) this.quadSize = Math.min(2.0F, this.quadSize + 0.01F);
            if (this.age++ >= this.lifetime) {{
                this.alpha -= 0.05F;
                if (this.alpha <= 0.0F) this.remove();
                this.yd -= 0.02D;
            }} else {{
                this.yd -= 0.01D;
            }}
            this.move(this.xd, this.yd, this.zd);
            if (this.y == this.yo) {{
                this.xd *= 1.1D;
                this.zd *= 1.1D;
            }}
            this.xd *= 0.96D;
            this.zd *= 0.96D;
            if (this.onGround) {{
                this.xd *= 0.7D;
                this.zd *= 0.7D;
            }}
            this.setSpriteFromAge(this.sprites);
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}

pub fn generate_legacy_quantum_mark_particle_java(package: &str) -> String {
    generate_legacy_claw_marks_particle_java(package)
        .replace("LegacyClawMarksParticle", "LegacyQuantumMarkParticle")
        .replace("CLAW_MARKS", "QUANTUM_MARK")
        .replace("ClawMarks", "QuantumMark")
}


pub fn generate_legacy_miasma_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** Client recreation of the Lost Infinity MIASMA sprite: drifting, expanding and fading. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyMiasmaParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyMiasmaParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.MIASMA.get(), LegacyMiasmaParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new Miasma(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class Miasma extends TextureSheetParticle {{
        private final SpriteSet sprites;

        private Miasma(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = ySpeed + random.nextDouble() * 0.3D - 0.15D;
            this.zd = 0.5D - random.nextDouble();
            if (xSpeed == 0.0D && zSpeed == 0.0D) {{
                this.xd *= 0.1D;
                this.zd *= 0.1D;
            }}
            this.roll = random.nextFloat() * ((float)Math.PI * 2.0F);
            this.quadSize = random.nextFloat() * 0.5F;
            this.lifetime = (int)(5.0D / (random.nextFloat() * 0.8D + 0.2D)) + 2;
            this.gravity = 0.0F;
            this.hasPhysics = true;
            this.setSpriteFromAge(sprites);
        }}

        @Override
        public void tick() {{
            this.xo = this.x;
            this.yo = this.y;
            this.zo = this.z;
            if (this.quadSize < 25.0F) {{
                this.quadSize = Math.min(25.0F, this.quadSize + 0.1F);
            }}
            if (this.age++ >= this.lifetime) {{
                this.alpha -= 0.05F;
                if (this.alpha <= 0.0F) {{
                    this.remove();
                    return;
                }}
            }}
            this.yd += 0.002D;
            this.move(this.xd, this.yd, this.zd);
            if (this.y == this.yo) {{
                this.xd *= 1.1D;
                this.zd *= 1.1D;
            }}
            this.xd *= 0.96D;
            this.yd *= 0.96D;
            this.zd *= 0.96D;
            if (this.onGround) {{
                this.xd *= 0.7D;
                this.zd *= 0.7D;
            }}
            this.setSpriteFromAge(this.sprites);
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}

pub fn generate_legacy_laser_fizzle_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** NeoForge recreation of the legacy ParticleLaserFizzle. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyLaserFizzleParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyLaserFizzleParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.LASER_FIZZLE.get(), LegacyLaserFizzleParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new LaserFizzle(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class LaserFizzle extends TextureSheetParticle {{
        private final SpriteSet sprites;

        private LaserFizzle(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = ySpeed * 0.2D;
            this.zd = 0.5D - random.nextDouble();
            if (xSpeed == 0.0D && zSpeed == 0.0D) {{
                this.xd *= 0.1D;
                this.zd *= 0.1D;
            }}
            this.quadSize = random.nextFloat();
            this.lifetime = (int)(14.0D / (random.nextDouble() * 0.8D + 0.2D));
            this.hasPhysics = true;
            this.setSpriteFromAge(sprites);
        }}

        @Override
        public void tick() {{
            this.xo = this.x;
            this.yo = this.y;
            this.zo = this.z;
            if (this.lifetime - this.age < 8) {{
                if (this.quadSize > 0.5F) this.quadSize -= 0.5F;
            }} else if (this.quadSize < 3.0F) {{
                this.quadSize += 0.2F;
            }}
            if (this.age++ >= this.lifetime) this.remove();
            this.yd += 0.002D;
            this.move(this.xd, this.yd, this.zd);
            if (this.y == this.yo) {{
                this.xd *= 1.1D;
                this.zd *= 1.1D;
            }}
            this.xd *= 0.96D;
            this.yd *= 0.96D;
            this.zd *= 0.96D;
            if (this.onGround) {{
                this.xd *= 0.7D;
                this.zd *= 0.7D;
            }}
            this.setSpriteFromAge(this.sprites);
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}

pub fn generate_legacy_projectile_trails_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeProjectileTrailRule],
) -> String {
    let entries = rules.iter()
        .filter(|rule| rule.particle_registry_name == "laser_fizzle")
        .map(|rule| format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.projectile_registry_name),
            rule.particles_per_tick
        ))
        .collect::<Vec<_>>()
        .join(", ");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.entity.Entity;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.tick.EntityTickEvent;
import {package}.NeoForgeMod;

/** Replays source-backed legacy projectile particles on the client. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class LegacyProjectileTrails {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation projectile, int particlesPerTick) {{}}

    private LegacyProjectileTrails() {{}}

    @SubscribeEvent
    public static void onEntityTick(EntityTickEvent.Post event) {{
        Entity entity = event.getEntity();
        if (!(entity.level() instanceof ClientLevel level)) return;
        ResourceLocation entityId = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        if (entityId == null) return;
        for (Rule rule : RULES) {{
            if (!rule.projectile().equals(entityId)) continue;
            RandomSource random = entity.getRandom();
            for (int i = 0; i < rule.particlesPerTick(); i++) {{
                level.addParticle(LegacyParticleRegistry.LASER_FIZZLE.get(),
                    entity.getX() + (random.nextDouble() - 0.5D) * entity.getBbWidth(),
                    entity.getY() + random.nextDouble() * entity.getBbHeight() - 0.25D,
                    entity.getZ() + (random.nextDouble() - 0.5D) * entity.getBbWidth(),
                    (random.nextDouble() - 0.5D) * 2.0D,
                    -random.nextDouble(),
                    (random.nextDouble() - 0.5D) * 2.0D);
            }}
            return;
        }}
    }}
}}
"#, entries = if entries.is_empty() {
        "        // No supported projectile trail rules were recovered.".to_owned()
    } else {
        entries
    })
}


pub fn generate_legacy_gravity_ring_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** Client recreation of legacy ParticleGravityRing. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyGravityRingParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyGravityRingParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.GRAVITY_RING.get(), LegacyGravityRingParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new GravityRing(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class GravityRing extends TextureSheetParticle {{
        private final SpriteSet sprites;
        private final float growSpeed;

        private GravityRing(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = ySpeed * 0.2D;
            this.zd = 0.5D - random.nextDouble();
            if (xSpeed == 0.0D && zSpeed == 0.0D) {{
                this.xd *= 0.1D;
                this.zd *= 0.1D;
            }}
            this.quadSize = random.nextFloat() * 0.5F;
            this.lifetime = (int)(5.0D / (random.nextDouble() * 0.8D + 0.2D)) + 2;
            this.growSpeed = (0.3F + random.nextFloat() / 2.0F) * 9.0F;
            this.hasPhysics = true;
            this.setSpriteFromAge(this.sprites);
        }}

        @Override
        public void tick() {{
            this.xo = this.x;
            this.yo = this.y;
            this.zo = this.z;
            this.quadSize += this.growSpeed;
            if (this.quadSize >= 40.0F) this.age = this.lifetime;
            if (this.age++ >= this.lifetime) {{
                this.remove();
                return;
            }}
            this.yd += 0.002D;
            this.move(this.xd, this.yd, this.zd);
            if (this.y == this.yo) {{
                this.xd *= 1.1D;
                this.zd *= 1.1D;
            }}
            this.xd *= 0.96D;
            this.yd *= 0.96D;
            this.zd *= 0.96D;
            if (this.onGround) {{
                this.xd *= 0.7D;
                this.zd *= 0.7D;
            }}
            this.setSpriteFromAge(this.sprites);
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}


#[cfg(test)]
mod gravity_ring_particle_tests {
    use super::*;

    #[test]
    fn registers_and_generates_lost_infinity_miasma_particle() {
        let registry = generate_legacy_particle_registry_java("xol.lostinfinity", "lostinfinity");
        assert!(registry.contains("MIASMA"));
        assert!(registry.contains("PARTICLES.register(\"miasma\""));

        let other = generate_legacy_particle_registry_java("com.example", "example");
        assert!(!other.contains("MIASMA"));

        let provider = generate_legacy_miasma_particle_java("xol.lostinfinity");
        assert!(provider.contains("LegacyParticleRegistry.MIASMA.get()"));
        assert!(provider.contains("this.quadSize + 0.1F"));
        assert!(provider.contains("this.alpha -= 0.05F"));
        assert!(provider.contains("this.yd += 0.002D"));
        assert!(provider.contains("ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT"));
    }

    #[test]
    fn registers_gravity_ring_and_generates_legacy_particle_motion() {
        let registry = generate_legacy_particle_registry_java_with_laser_fizzle(
            "com.example", "lostinfinity", false
        );
        assert!(registry.contains("GRAVITY_RING"));
        assert!(registry.contains("PARTICLES.register(\"gravity_ring\""));

        let provider = generate_legacy_gravity_ring_particle_java("com.example");
        assert!(provider.contains("LegacyParticleRegistry.GRAVITY_RING.get()"));
        assert!(provider.contains("this.xd = 0.5D - random.nextDouble()"));
        assert!(provider.contains("this.quadSize += this.growSpeed"));
        assert!(provider.contains("this.yd += 0.002D"));
        assert!(provider.contains("this.xd *= 0.96D"));
        assert!(provider.contains("this.onGround"));
    }

    #[test]
    fn vampyreon_prime_hit_particles_are_scaled_to_one_fifth() {
        let claw_marks = generate_legacy_claw_marks_particle_java("xol.lostinfinity");
        assert!(claw_marks.contains("this.quadSize = random.nextFloat() * 0.2F;"));
        assert!(claw_marks.contains("if (this.quadSize > 0.1F) this.quadSize -= 0.1F;"));
        assert!(claw_marks.contains("else if (this.quadSize < 0.6F)"));
        assert!(claw_marks.contains("this.quadSize += 0.04F;"));

        let blood_drop = generate_legacy_blood_drop_particle_java("xol.lostinfinity");
        assert!(blood_drop.contains("this.quadSize = random.nextFloat() * 0.1F;"));
        assert!(blood_drop.contains(
            "if (this.quadSize < 2.0F) this.quadSize = Math.min(2.0F, this.quadSize + 0.01F);"
        ));
    }

}

