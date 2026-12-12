//! Source nested FireworkParticles.SparkParticle, as reached by SPARK.
//! That provider never enables trail, twinkle or either hidden/parent fade
//! flag. Starter-configured fireworks, child sparks and their engine dependency
//! are not this route.

use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleLight, ParticleView, QuadParticleRenderState};
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, extract_quantized_camera_quad, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::world::level::LevelContext;

pub struct SparkParticle {
    state: ParticleState,
    quad: QuadState,
    sprites: Rc<dyn SpriteSet>,
}

impl SparkParticle {
    fn new(position: DVec3, auxiliary: DVec3, sprites: Rc<dyn SpriteSet>) -> Self {
        let sprite = sprites.first();
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as i32;
        let quad_size = randomized_quad_size(&mut random) * 0.75_f32;
        let lifetime = (48 + random.i32(0..12)) as u32;
        let mut state = ParticleState::new(position);
        state.velocity = auxiliary;
        state.lifetime = lifetime;
        state.gravity = 0.1;
        state.friction = 0.91;
        let mut particle = Self {
            state,
            quad: QuadState::new(sprite, quad_size),
            sprites: Rc::clone(&sprites),
        };
        particle.set_sprite_from_age(sprites.as_ref());
        particle
    }
}

impl Particle for SparkParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.super_tick(context);
        self.set_sprite_from_age(&*Rc::clone(&self.sprites));
        // SimpleAnimatedParticle continues even on the base removal tick.
        if self.state.age > self.state.lifetime / 2 {
            self.quad.alpha = 1.0_f32
                - (self.state.age as f32 - (self.state.lifetime / 2) as f32)
                    / self.state.lifetime as f32;
        }
    }

    fn get_light_coords(&self, _world: &LevelContext<'_>, _partial_tick: f32) -> ParticleLight {
        ParticleLight {
            block: 240,
            sky: 240,
        }
    }
}

impl SingleQuadParticle for SparkParticle {
    quad_impl!();

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Translucent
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

pub(in crate::particles) const SPARK: SpriteRegistration<SimpleParticleType, SparkParticle> =
    SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
        let mut particle = SparkParticle::new(position, auxiliary, Rc::clone(sprites));
        particle.set_alpha(0.99_f32);
        particle
    });
