//! Source WakeParticle and its Simple fishing provider, without bobber/fluid
//! producers.

use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl, randomized_motion};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleView, QuadParticleRenderState};
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, extract_quantized_camera_quad, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::world::level::LevelContext;

pub struct WakeParticle {
    state: ParticleState,
    quad: QuadState,
    remaining: i32,
    sprites: Rc<dyn SpriteSet>,
}

impl WakeParticle {
    fn new(position: DVec3, auxiliary: DVec3, sprites: Rc<dyn SpriteSet>) -> Self {
        let sprite = sprites.first();
        let mut random = fastrand::Rng::new();
        let remaining = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as i32;
        let mut state = ParticleState::new(position);
        state.velocity = randomized_motion(&mut random, DVec3::ZERO);
        let quad_size = randomized_quad_size(&mut random);
        let mut particle = Self {
            state,
            quad: QuadState::new(sprite, quad_size),
            remaining,
            sprites: Rc::clone(&sprites),
        };
        // Source performs these overwritten parent-motion operations and both
        // final draws.
        particle.state.velocity.x *= f64::from(0.3_f32);
        particle.state.velocity.y = f64::from(random.f32() * 0.2_f32 + 0.1_f32);
        particle.state.velocity.z *= f64::from(0.3_f32);
        particle.set_size(0.01_f32, 0.01_f32);
        particle.remaining = (8.0_f64 / (f64::from(random.f32()) * 0.8_f64 + 0.2_f64)) as i32;
        particle.set_sprite_from_age(sprites.as_ref());
        particle.state.velocity = auxiliary;
        particle
    }
}

impl Particle for WakeParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.state.previous_position = self.state.position;
        let life = 60 - self.remaining;
        let remaining = self.remaining;
        self.remaining = self.remaining.wrapping_sub(1);
        if remaining <= 0 {
            self.remove();
        } else {
            self.state.velocity.y -= f64::from(0.0_f32);
            self.move_by(context, self.state.velocity);
            self.state.velocity *= f64::from(0.98_f32);
            // setSize animates bounds only; SingleQuad's random quad size is
            // unchanged.
            let size = life as f32 * 0.001_f32;
            self.set_size(size, size);
            self.quad.sprite = self.sprites.get((life % 4) as u32, 4);
        }
    }

    fn get_age(&self) -> u32 {
        0
    }
    // Preserve signed constructor-reachable countdowns; arbitrary u32 sprite
    // inputs are not Source parity.
    fn get_lifetime(&self) -> u32 {
        self.remaining.max(0) as u32
    }
    fn set_lifetime(&mut self, lifetime: u32) {
        self.remaining = lifetime.min(i32::MAX as u32) as i32;
    }
}

impl SingleQuadParticle for WakeParticle {
    quad_impl!();

    fn set_sprite_from_age(&mut self, sprites: &dyn SpriteSet) {
        if !self.state.removed {
            self.quad.sprite = sprites.get(0, self.get_lifetime());
        }
    }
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

pub(in crate::particles) const WAKE: SpriteRegistration<SimpleParticleType, WakeParticle> =
    SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
        WakeParticle::new(position, auxiliary, Rc::clone(sprites))
    });
