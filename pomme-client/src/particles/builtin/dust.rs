use std::rc::Rc;

use glam::DVec3;

use super::super::dust_particle_options::DustParticleOptions;
use super::super::particle::{Particle, ParticleState, particle_impl, randomized_motion};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::ParticleLayer;
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, quad_impl, randomized_quad_size,
};
use crate::world::level::LevelContext;

pub(crate) struct DustParticle {
    state: ParticleState,
    quad: QuadState,
    sprites: Rc<dyn SpriteSet>,
}

impl DustParticle {
    fn new(
        options: &DustParticleOptions,
        position: DVec3,
        auxiliary: DVec3,
        sprites: Rc<dyn SpriteSet>,
    ) -> Self {
        let sprite = sprites.first();
        let mut random = fastrand::Rng::new();
        // The overwritten base lifetime still consumes the first constructor
        // draw.
        let _base_lifetime = (4.0 / (random.f32() * 0.9 + 0.1)) as u32;
        let mut velocity = randomized_motion(&mut random, auxiliary);
        let mut quad_size = randomized_quad_size(&mut random);
        velocity *= f64::from(0.1_f32);
        quad_size *= 0.75 * options.get_scale();
        let base_lifetime = (8.0 / (random.f64() * 0.8 + 0.2)) as u32;
        let lifetime = (base_lifetime as f32 * options.get_scale()).max(1.0) as u32;
        let mut state = ParticleState::new(position);
        state.velocity = velocity;
        state.lifetime = lifetime;
        state.friction = 0.96;
        state.speed_up_when_y_motion_is_blocked = true;
        let mut quad = QuadState::new(sprite, quad_size);
        quad.sprite = sprites.get(state.age, state.lifetime);
        let common = random.f32() * 0.4 + 0.6;
        let color = options.get_color();
        quad.color = [
            (random.f32() * 0.2 + 0.8) * color.x * common,
            (random.f32() * 0.2 + 0.8) * color.y * common,
            (random.f32() * 0.2 + 0.8) * color.z * common,
        ];
        Self {
            state,
            quad,
            sprites,
        }
    }
}

impl Particle for DustParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.super_tick(context);
        self.set_sprite_from_age(&*Rc::clone(&self.sprites));
    }
}

impl SingleQuadParticle for DustParticle {
    quad_impl!();

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        self.quad.quad_size
            * (((self.state.age as f32 + partial_tick) / self.state.lifetime as f32) * 32.0)
                .clamp(0.0, 1.0)
    }

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

pub(in crate::particles) const DUST: SpriteRegistration<DustParticleOptions, DustParticle> =
    SpriteRegistration::new(|sprites, options, _, position, auxiliary, _| {
        DustParticle::new(options, position, auxiliary, Rc::clone(sprites))
    });
