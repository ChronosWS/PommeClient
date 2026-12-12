//! Concrete Vanilla BubblePop behavior, with its own simulation state.

use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::ParticleLayer;
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{QuadState, SingleQuadParticle, quad_impl};
use super::super::types::SimpleParticleType;
use crate::world::level::LevelContext;

pub struct BubblePopParticle {
    state: ParticleState,
    quad: QuadState,
    sprites: Rc<dyn SpriteSet>,
}

impl BubblePopParticle {
    fn new(position: DVec3, auxiliary: DVec3, sprites: Rc<dyn SpriteSet>) -> Self {
        let sprite = sprites.first();
        // Own stream: preserve Java draw purposes/order, not seeded bit
        // sequences.
        let mut random = fastrand::Rng::new();
        // Position-only ancestry consumes base life even though Pop replaces
        // it.
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9 + 0.1)) as u32;
        let quad_size = 0.1_f32 * (random.f32() * 0.5 + 0.5) * 2.0;
        let mut state = ParticleState::new(position);
        state.velocity = auxiliary;
        state.lifetime = 4;
        state.gravity = 0.008;
        let mut particle = Self {
            state,
            quad: QuadState::new(sprite, quad_size),
            sprites,
        };
        particle.update_sprite_from_age();
        particle
    }

    fn update_sprite_from_age(&mut self) {
        let sprites = Rc::clone(&self.sprites);
        self.set_sprite_from_age(sprites.as_ref());
    }
}

impl Particle for BubblePopParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.state.previous_position = self.state.position;
        let age = self.state.age;
        self.state.age += 1;
        if age >= self.state.lifetime {
            self.remove();
        } else {
            self.state.velocity.y -= f64::from(self.state.gravity);
            self.move_by(context, self.state.velocity);
            self.update_sprite_from_age();
        }
    }
}

impl SingleQuadParticle for BubblePopParticle {
    quad_impl!();

    fn set_sprite_from_age(&mut self, sprites: &dyn SpriteSet) {
        if !self.state.removed && self.state.lifetime > 0 {
            self.quad.sprite = sprites.get(self.state.age, self.state.lifetime);
        }
    }

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

pub(in crate::particles) const BUBBLE_POP: SpriteRegistration<
    SimpleParticleType,
    BubblePopParticle,
> = SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
    BubblePopParticle::new(position, auxiliary, Rc::clone(sprites))
});
