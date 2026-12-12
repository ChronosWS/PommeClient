//! Concrete Vanilla DustPlumeParticle with its inherited BaseAshSmoke behavior.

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

pub struct DustPlumeParticle {
    state: ParticleState,
    quad: QuadState,
    sprites: Rc<dyn SpriteSet>,
}

impl DustPlumeParticle {
    fn new(position: DVec3, auxiliary: DVec3, sprites: Rc<dyn SpriteSet>) -> Self {
        let auxiliary = DVec3::new(auxiliary.x, auxiliary.y + f64::from(0.15_f32), auxiliary.z);
        let sprite = sprites.first();
        // OWN10: full-motion parent7, gray, parent lifetime, shared color
        // shift.
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9 + 0.1)) as u32;
        let mut velocity = randomized_motion(&mut random, DVec3::ZERO);
        let mut quad_size = randomized_quad_size(&mut random);
        velocity.x *= f64::from(0.7_f32);
        velocity.y *= f64::from(0.6_f32);
        velocity.z *= f64::from(0.7_f32);
        velocity += auxiliary;
        let gray = random.f32() * 0.5;
        quad_size *= 0.75_f32 * 1.0_f32;
        let lifetime = ((7.0_f64 / (f64::from(random.f32()) * 0.8 + 0.2) * 1.0_f64) as u32).max(1);
        let mut state = ParticleState::new(position);
        state.velocity = velocity;
        state.lifetime = lifetime;
        state.gravity = 0.5;
        state.friction = 0.96;
        state.speed_up_when_y_motion_is_blocked = true;
        state.has_physics = false;
        let mut quad = QuadState::new(sprite, quad_size);
        quad.color = [gray; 3];
        let mut particle = Self {
            state,
            quad,
            sprites,
        };
        if !particle.state.removed {
            particle.quad.sprite = particle
                .sprites
                .get(particle.state.age, particle.state.lifetime);
        }
        let color_shift = random.f32() * 0.2;
        particle.quad.color = [
            186.0_f32 / 255.0 - color_shift,
            177.0_f32 / 255.0 - color_shift,
            194.0_f32 / 255.0 - color_shift,
        ];
        particle
    }
}

impl Particle for DustPlumeParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.state.gravity *= 0.88_f32;
        self.state.friction *= 0.92_f32;
        self.super_tick(context);
        self.set_sprite_from_age(&*Rc::clone(&self.sprites));
    }
}

impl SingleQuadParticle for DustPlumeParticle {
    quad_impl!();

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        let age_fraction = (self.state.age as f32 + partial_tick) / self.state.lifetime as f32;
        self.quad.quad_size * (age_fraction * 32.0).clamp(0.0, 1.0)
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

pub(in crate::particles) const DUST_PLUME: SpriteRegistration<
    SimpleParticleType,
    DustPlumeParticle,
> = SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
    DustPlumeParticle::new(position, auxiliary, Rc::clone(sprites))
});
