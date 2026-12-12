use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleLight};
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, quad_impl, randomized_quad_size,
};
use super::super::types::{ParticleType, SimpleParticleType};
use crate::position::BlockPos;
use crate::renderer::chunk::atlas::AtlasRegion;
use crate::util::random_source::RandomSource;
use crate::world::block::FluidKind;
use crate::world::level::LevelContext;

pub struct DripHangParticle {
    state: ParticleState,
    quad: QuadState,
    falling_particle: SimpleParticleType,
    fluid_kind: FluidKind,
    cooling: bool,
    is_glowing: bool,
}

impl DripHangParticle {
    fn new(
        position: DVec3,
        sprite: AtlasRegion,
        falling_particle: SimpleParticleType,
        fluid_kind: FluidKind,
        color: [f32; 3],
        cooling: bool,
    ) -> Self {
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let quad_size = randomized_quad_size(&mut random);
        let mut state = ParticleState::new(position);
        state.set_size(0.01, 0.01);
        state.lifetime = 40;
        state.gravity = 0.06_f32 * 0.02_f32;
        let mut quad = QuadState::new(sprite, quad_size);
        quad.color = color;
        Self {
            state,
            quad,
            falling_particle,
            fluid_kind,
            cooling,
            is_glowing: false,
        }
    }
}

impl Particle for DripHangParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        if self.state.removed {
            return;
        }
        self.state.previous_position = self.state.position;
        if self.cooling {
            let elapsed = 40_i64 - i64::from(self.state.lifetime);
            self.quad.color = [
                1.0,
                16.0_f32 / (elapsed + 16) as f32,
                4.0_f32 / (elapsed + 8) as f32,
            ];
        }
        if self.state.lifetime == 0 {
            self.remove();
            context.add_particle(
                &self.falling_particle,
                self.state.position,
                self.state.velocity,
            );
            return;
        }
        self.state.lifetime -= 1;
        self.state.velocity.y -= f64::from(self.state.gravity);
        self.move_by(context, self.state.velocity);
        self.state.velocity *= 0.02_f64;
        self.state.velocity *= f64::from(0.98_f32);
        if self.fluid_kind != FluidKind::Empty
            && touches_source_fluid(context, self.state.position, self.fluid_kind)
        {
            self.remove();
        }
    }

    fn get_light_coords(&self, world: &LevelContext<'_>, _partial_tick: f32) -> ParticleLight {
        let mut light = world.get_light_coords(self.state.position);
        if self.is_glowing {
            light.block = 240;
        }
        light
    }
}

impl SingleQuadParticle for DripHangParticle {
    quad_impl!();

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

// COMPAT: Vanilla FallingParticle/FallAndLandParticle share this owned stage;
// an optional landing child represents their difference without an inheritance
// port.
pub struct FallingParticle {
    state: ParticleState,
    quad: QuadState,
    land_particle: Option<SimpleParticleType>,
    fluid_kind: FluidKind,
    is_glowing: bool,
}

impl FallingParticle {
    fn new(
        position: DVec3,
        sprite: AtlasRegion,
        land_particle: Option<SimpleParticleType>,
        fluid_kind: FluidKind,
        color: [f32; 3],
        lifetime_recipe: LifetimeRecipe,
    ) -> Self {
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let quad_size = randomized_quad_size(&mut random);
        let lifetime = match lifetime_recipe {
            LifetimeRecipe::FallAndLand => {
                (64.0_f64 / (f64::from(random.f32()) * 0.8_f64 + 0.2_f64)) as u32
            }
            LifetimeRecipe::SporeBlossom => {
                (64.0_f32 / (0.1_f32 + random.f32() * (0.9_f32 - 0.1_f32))) as u32
            }
        };
        let mut state = ParticleState::new(position);
        state.set_size(0.01, 0.01);
        state.lifetime = lifetime;
        state.gravity = 0.06_f32;
        let mut quad = QuadState::new(sprite, quad_size);
        quad.color = color;
        Self {
            state,
            quad,
            land_particle,
            fluid_kind,
            is_glowing: false,
        }
    }
}

impl Particle for FallingParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        if self.state.removed {
            return;
        }
        self.state.previous_position = self.state.position;
        if self.state.lifetime == 0 {
            self.remove();
            return;
        }
        self.state.lifetime -= 1;
        self.state.velocity.y -= f64::from(self.state.gravity);
        self.move_by(context, self.state.velocity);
        if self.state.on_ground {
            self.remove();
            if let Some(land_particle) = &self.land_particle {
                context.add_particle(land_particle, self.state.position, DVec3::ZERO);
            }
            return;
        }
        self.state.velocity *= f64::from(0.98_f32);
        if self.fluid_kind != FluidKind::Empty
            && touches_source_fluid(context, self.state.position, self.fluid_kind)
        {
            self.remove();
        }
    }

    fn get_light_coords(&self, world: &LevelContext<'_>, _partial_tick: f32) -> ParticleLight {
        let mut light = world.get_light_coords(self.state.position);
        if self.is_glowing {
            light.block = 240;
        }
        light
    }
}

impl SingleQuadParticle for FallingParticle {
    quad_impl!();

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

pub struct DripLandParticle {
    state: ParticleState,
    quad: QuadState,
    fluid_kind: FluidKind,
    is_glowing: bool,
}

impl DripLandParticle {
    fn new(position: DVec3, sprite: AtlasRegion) -> Self {
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let quad_size = randomized_quad_size(&mut random);
        let lifetime = (16.0_f64 / (f64::from(random.f32()) * 0.8_f64 + 0.2_f64)) as u32;
        let mut state = ParticleState::new(position);
        state.set_size(0.01, 0.01);
        state.lifetime = lifetime;
        let mut quad = QuadState::new(sprite, quad_size);
        quad.color = [1.0, 0.2857143, 0.083333336];
        Self {
            state,
            quad,
            fluid_kind: FluidKind::Lava,
            is_glowing: false,
        }
    }
}

impl Particle for DripLandParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        if self.state.removed {
            return;
        }
        self.state.previous_position = self.state.position;
        if self.state.lifetime == 0 {
            self.remove();
            return;
        }
        self.state.lifetime -= 1;
        self.state.velocity.y -= f64::from(0.06_f32);
        self.move_by(context, self.state.velocity);
        self.state.velocity *= f64::from(0.98_f32);
        if self.fluid_kind != FluidKind::Empty
            && touches_source_fluid(context, self.state.position, self.fluid_kind)
        {
            self.remove();
        }
    }

    fn get_light_coords(&self, world: &LevelContext<'_>, _partial_tick: f32) -> ParticleLight {
        let mut light = world.get_light_coords(self.state.position);
        if self.is_glowing {
            light.block = 240;
        }
        light
    }
}

impl SingleQuadParticle for DripLandParticle {
    quad_impl!();

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

fn touches_source_fluid(
    context: &LevelContext<'_>,
    position: DVec3,
    fluid_kind: FluidKind,
) -> bool {
    let pos = BlockPos::containing(position);
    let fluid = context
        .block_state_table()
        .block_state_data(context.get_block_state(pos))
        .fluid();
    fluid.kind == fluid_kind
        && fluid.amount == 8
        && !fluid.falling
        && position.y < f64::from(pos.y) + context.get_fluid_height(pos)
}

#[derive(Clone, Copy)]
struct DripHangSettings {
    fluid_kind: FluidKind,
    color: [f32; 3],
    cooling: bool,
    gravity_multiplier: Option<f32>,
    lifetime_override: Option<u32>,
    is_glowing: bool,
}

fn drip_hang(
    falling_particle: Rc<ParticleType<SimpleParticleType>>,
    settings: DripHangSettings,
) -> SpriteRegistration<SimpleParticleType, DripHangParticle> {
    SpriteRegistration::capturing(move |sprites, _, _, position, _, random| {
        let sprite = sprites.get_random(random);
        let mut particle = DripHangParticle::new(
            position,
            sprite,
            SimpleParticleType::new(Rc::clone(&falling_particle)),
            settings.fluid_kind,
            settings.color,
            settings.cooling,
        );
        particle.is_glowing = settings.is_glowing;
        if let Some(multiplier) = settings.gravity_multiplier {
            particle.state.gravity *= multiplier;
        }
        if let Some(lifetime) = settings.lifetime_override {
            particle.state.lifetime = lifetime;
        }
        particle
    })
}

pub(in crate::particles) fn drip_hang_water(
    falling_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, DripHangParticle> {
    drip_hang(
        falling_particle,
        DripHangSettings {
            fluid_kind: FluidKind::Water,
            color: [0.2, 0.3, 1.0],
            cooling: false,
            gravity_multiplier: None,
            lifetime_override: None,
            is_glowing: false,
        },
    )
}

pub(in crate::particles) fn drip_hang_lava(
    falling_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, DripHangParticle> {
    drip_hang(
        falling_particle,
        DripHangSettings {
            fluid_kind: FluidKind::Lava,
            color: [1.0, 1.0, 1.0],
            cooling: true,
            gravity_multiplier: None,
            lifetime_override: None,
            is_glowing: false,
        },
    )
}

pub(in crate::particles) fn drip_hang_obsidian_tear(
    falling_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, DripHangParticle> {
    drip_hang(
        falling_particle,
        DripHangSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.51171875, 0.03125, 0.890625],
            cooling: false,
            gravity_multiplier: Some(0.01_f32),
            lifetime_override: Some(100),
            is_glowing: true,
        },
    )
}

pub(in crate::particles) fn drip_hang_honey(
    falling_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, DripHangParticle> {
    drip_hang(
        falling_particle,
        DripHangSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.622, 0.508, 0.082],
            cooling: false,
            gravity_multiplier: Some(0.01_f32),
            lifetime_override: Some(100),
            is_glowing: false,
        },
    )
}

#[derive(Clone, Copy)]
enum LifetimeRecipe {
    FallAndLand,
    SporeBlossom,
}

#[derive(Clone, Copy)]
struct DripFallSettings {
    fluid_kind: FluidKind,
    color: [f32; 3],
    gravity_override: Option<f32>,
    is_glowing: bool,
    lifetime_recipe: LifetimeRecipe,
}

fn create_falling_particle(
    sprites: &Rc<dyn SpriteSet>,
    position: DVec3,
    random: &RandomSource,
    land_particle: Option<SimpleParticleType>,
    settings: DripFallSettings,
) -> FallingParticle {
    let sprite = sprites.get_random(random);
    let mut particle = FallingParticle::new(
        position,
        sprite,
        land_particle,
        settings.fluid_kind,
        settings.color,
        settings.lifetime_recipe,
    );
    particle.is_glowing = settings.is_glowing;
    if let Some(gravity) = settings.gravity_override {
        particle.state.gravity = gravity;
    }
    particle
}

fn drip_fall(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
    settings: DripFallSettings,
) -> SpriteRegistration<SimpleParticleType, FallingParticle> {
    SpriteRegistration::capturing(move |sprites, _, _, position, _, random| {
        create_falling_particle(
            sprites,
            position,
            random,
            Some(SimpleParticleType::new(Rc::clone(&land_particle))),
            settings,
        )
    })
}

pub(in crate::particles) fn drip_fall_water(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, FallingParticle> {
    drip_fall(
        land_particle,
        DripFallSettings {
            fluid_kind: FluidKind::Water,
            color: [0.2, 0.3, 1.0],
            gravity_override: None,
            is_glowing: false,
            lifetime_recipe: LifetimeRecipe::FallAndLand,
        },
    )
}

pub(in crate::particles) fn drip_fall_lava(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, FallingParticle> {
    drip_fall(
        land_particle,
        DripFallSettings {
            fluid_kind: FluidKind::Lava,
            color: [1.0, 0.2857143, 0.083333336],
            gravity_override: None,
            is_glowing: false,
            lifetime_recipe: LifetimeRecipe::FallAndLand,
        },
    )
}

pub(in crate::particles) fn drip_fall_obsidian_tear(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, FallingParticle> {
    drip_fall(
        land_particle,
        DripFallSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.51171875, 0.03125, 0.890625],
            gravity_override: Some(0.01_f32),
            is_glowing: true,
            lifetime_recipe: LifetimeRecipe::FallAndLand,
        },
    )
}

// COMPAT: Vanilla HoneyFallAndLandParticle's landing sound is deferred;
// ordinary FallingParticle provides particle-only, not audiovisual parity.
pub(in crate::particles) fn drip_fall_honey(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, FallingParticle> {
    drip_fall(
        land_particle,
        DripFallSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.582, 0.448, 0.082],
            gravity_override: Some(0.01_f32),
            is_glowing: false,
            lifetime_recipe: LifetimeRecipe::FallAndLand,
        },
    )
}

pub(in crate::particles) const DRIP_FALL_SPORE_BLOSSOM: SpriteRegistration<
    SimpleParticleType,
    FallingParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    create_falling_particle(
        sprites,
        position,
        random,
        None,
        DripFallSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.32, 0.5, 0.22],
            gravity_override: Some(0.005_f32),
            is_glowing: false,
            lifetime_recipe: LifetimeRecipe::SporeBlossom,
        },
    )
});

#[derive(Clone, Copy)]
struct DripLandSettings {
    fluid_kind: FluidKind,
    color: [f32; 3],
    is_glowing: bool,
    engine_lifetime_numerator: Option<f64>,
}

fn create_drip_land(
    sprites: &Rc<dyn SpriteSet>,
    position: DVec3,
    random: &RandomSource,
    settings: DripLandSettings,
) -> DripLandParticle {
    let sprite = sprites.get_random(random);
    let mut particle = DripLandParticle::new(position, sprite);
    particle.fluid_kind = settings.fluid_kind;
    particle.is_glowing = settings.is_glowing;
    if let Some(numerator) = settings.engine_lifetime_numerator {
        particle.state.lifetime =
            (numerator / (f64::from(random.next_float()) * 0.8_f64 + 0.2_f64)) as u32;
    }
    particle.quad.color = settings.color;
    particle
}

pub(in crate::particles) const DRIP_LAND_LAVA: SpriteRegistration<
    SimpleParticleType,
    DripLandParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    create_drip_land(
        sprites,
        position,
        random,
        DripLandSettings {
            fluid_kind: FluidKind::Lava,
            color: [1.0, 0.2857143, 0.083333336],
            is_glowing: false,
            engine_lifetime_numerator: None,
        },
    )
});

pub(in crate::particles) const DRIP_LAND_OBSIDIAN_TEAR: SpriteRegistration<
    SimpleParticleType,
    DripLandParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    create_drip_land(
        sprites,
        position,
        random,
        DripLandSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.51171875, 0.03125, 0.890625],
            is_glowing: true,
            engine_lifetime_numerator: Some(28.0_f64),
        },
    )
});

pub(in crate::particles) const DRIP_LAND_HONEY: SpriteRegistration<
    SimpleParticleType,
    DripLandParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    create_drip_land(
        sprites,
        position,
        random,
        DripLandSettings {
            fluid_kind: FluidKind::Empty,
            color: [0.522, 0.408, 0.082],
            is_glowing: false,
            engine_lifetime_numerator: Some(128.0_f64),
        },
    )
});
