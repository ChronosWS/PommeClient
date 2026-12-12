use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleView, QuadParticleRenderState};
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, extract_quantized_camera_quad, quad_impl, randomized_quad_size,
};
use super::super::types::{ParticleType, SimpleParticleType};
use crate::position::BlockPos;
use crate::renderer::chunk::atlas::AtlasRegion;
use crate::world::block::FluidKind;
use crate::world::level::LevelContext;

pub struct DripstoneFallAndLandParticle {
    state: ParticleState,
    quad: QuadState,
    land_particle: SimpleParticleType,
    fluid_kind: FluidKind,
    random: fastrand::Rng,
}

impl DripstoneFallAndLandParticle {
    fn new(
        position: DVec3,
        sprite: AtlasRegion,
        land_particle: SimpleParticleType,
        fluid_kind: FluidKind,
    ) -> Self {
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let quad_size = randomized_quad_size(&mut random);
        let lifetime = (64.0_f64 / (f64::from(random.f32()) * 0.8_f64 + 0.2_f64)) as u32;
        let mut state = ParticleState::new(position);
        state.set_size(0.01_f32, 0.01_f32);
        state.lifetime = lifetime;
        state.gravity = 0.06_f32;
        Self {
            state,
            quad: QuadState::new(sprite, quad_size),
            land_particle,
            fluid_kind,
            random,
        }
    }
}

impl Particle for DripstoneFallAndLandParticle {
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
            context.add_particle(&self.land_particle, self.state.position, DVec3::ZERO);
            // COMPAT: playback is deferred, but Source's post-child OWN volume
            // and LEVEL sound seed draws remain. BLOCKS, pitch=1f,
            // distanceDelay=false.
            let _sound = if self.fluid_kind == FluidKind::Lava {
                "minecraft:block.pointed_dripstone.drip_lava"
            } else {
                "minecraft:block.pointed_dripstone.drip_water"
            };
            let _volume = self.random.f32() * (1.0_f32 - 0.3_f32) + 0.3_f32;
            let _sound_seed = context.get_random().next_long();
            return;
        }
        if !self.state.removed {
            self.state.velocity *= f64::from(0.98_f32);
            let pos = BlockPos::containing(self.state.position);
            let fluid = context
                .block_state_table()
                .block_state_data(context.get_block_state(pos))
                .fluid();
            // FluidState.is compares WATER/LAVA identity, excluding FLOWING_*.
            if fluid.kind == self.fluid_kind && fluid.amount == 8 && !fluid.falling {
                let height = context.get_fluid_height(pos) as f32;
                let surface = f64::from(pos.y as f32 + height);
                if height > 0.0 && self.state.position.y < surface {
                    self.remove();
                }
            }
        }
    }
}

impl SingleQuadParticle for DripstoneFallAndLandParticle {
    quad_impl!();

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }

    fn extract(
        &self,
        world: &LevelContext<'_>,
        view: &ParticleView<'_>,
        output: &mut Vec<QuadParticleRenderState>,
    ) {
        extract_quantized_camera_quad(self, self.quad.previous_roll, world, view, output);
    }
}

pub(in crate::particles) fn dripstone_fall_lava(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, DripstoneFallAndLandParticle> {
    dripstone_fall(land_particle, FluidKind::Lava)
}

pub(in crate::particles) fn dripstone_fall_water(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
) -> SpriteRegistration<SimpleParticleType, DripstoneFallAndLandParticle> {
    dripstone_fall(land_particle, FluidKind::Water)
}

fn dripstone_fall(
    land_particle: Rc<ParticleType<SimpleParticleType>>,
    fluid_kind: FluidKind,
) -> SpriteRegistration<SimpleParticleType, DripstoneFallAndLandParticle> {
    SpriteRegistration::capturing(move |sprites, _, _, position, _, random| {
        let sprite = sprites.get_random(random);
        let mut particle = DripstoneFallAndLandParticle::new(
            position,
            sprite,
            SimpleParticleType::new(Rc::clone(&land_particle)),
            fluid_kind,
        );
        particle.set_color(if fluid_kind == FluidKind::Lava {
            [1.0, 0.2857143, 0.083333336]
        } else {
            [0.2, 0.3, 1.0]
        });
        particle
    })
}
