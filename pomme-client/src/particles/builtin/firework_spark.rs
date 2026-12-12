//! Source nested FireworkParticles.SparkParticle, as reached by SPARK, and
//! the OverlayParticle of its FlashProvider.
//! That provider never enables trail, twinkle or either hidden/parent fade
//! flag. Starter-configured fireworks, child sparks and their engine dependency
//! are not this route.

use std::rc::Rc;

use glam::DVec3;

use super::super::color_particle_option::ColorParticleOption;
use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleLight};
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::physics::movement::mth_sin;
use crate::renderer::chunk::atlas::AtlasRegion;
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
        self.quad.set_sprite_from_age(&self.state, &*self.sprites);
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
}

pub(in crate::particles) const SPARK: SpriteRegistration<SimpleParticleType, SparkParticle> =
    SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
        let mut particle = SparkParticle::new(position, auxiliary, Rc::clone(sprites));
        particle.set_alpha(0.99_f32);
        particle
    });

const OVERLAY_LIFETIME: u32 = 4;
const OVERLAY_SIZE: f32 = 7.1;
const OVERLAY_BASE_ALPHA: f32 = 0.6;

pub struct OverlayParticle {
    state: ParticleState,
    quad: QuadState,
}

impl OverlayParticle {
    fn new(position: DVec3, sprite: AtlasRegion) -> Self {
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let mut state = ParticleState::new(position);
        state.lifetime = OVERLAY_LIFETIME;
        Self {
            state,
            quad: QuadState::new(sprite, randomized_quad_size(&mut random)),
        }
    }

    fn age_phase(&self, partial_tick: f32) -> f32 {
        self.state.age as f32 + partial_tick - 1.0
    }
}

impl Particle for OverlayParticle {
    particle_impl!(quad);
}

impl SingleQuadParticle for OverlayParticle {
    quad_impl!();

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Translucent
    }

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        OVERLAY_SIZE * mth_sin(self.age_phase(partial_tick) * 0.25_f32 * std::f32::consts::PI)
    }

    fn get_alpha(&self, partial_tick: f32) -> f32 {
        OVERLAY_BASE_ALPHA - self.age_phase(partial_tick) * 0.25_f32 * 0.5_f32
    }
}

pub(in crate::particles) const FLASH: SpriteRegistration<ColorParticleOption, OverlayParticle> =
    SpriteRegistration::new(|sprites, options, _, position, _, random| {
        let mut particle = OverlayParticle::new(position, sprites.get_random(random));
        particle.set_color(options.rgb());
        particle
    });

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_lives_four_ticks_and_peaks_at_the_second() {
        let particle = OverlayParticle::new(DVec3::ZERO, AtlasRegion::UNIT);
        assert_eq!(particle.state.lifetime, 4);
        assert_eq!(particle.get_quad_size(1.0), 0.0);
        assert!(particle.get_quad_size(3.0) > 0.0);
    }

    #[test]
    fn overlay_alpha_fades_by_an_eighth_per_tick() {
        let mut particle = OverlayParticle::new(DVec3::ZERO, AtlasRegion::UNIT);
        particle.state.age = 1;
        assert_eq!(particle.get_alpha(0.0), 0.6);
        particle.state.age = 3;
        assert_eq!(particle.get_alpha(0.0), 0.6 - 2.0 * 0.25 * 0.5);
    }
}
