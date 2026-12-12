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

pub struct NoxiousGasParticle {
    state: ParticleState,
    quad: QuadState,
    fade_out_starting_point: f32,
    sprites: Rc<dyn SpriteSet>,
}

impl NoxiousGasParticle {
    fn new(position: DVec3, auxiliary: DVec3, sprites: Rc<dyn SpriteSet>) -> Self {
        // OWN10 retains both overwritten parent lifetime and grayscale draws.
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9 + 0.1)) as u32;
        let mut velocity = randomized_motion(&mut random, DVec3::ZERO);
        let mut quad_size = randomized_quad_size(&mut random);
        velocity *= f64::from(0.1_f32);
        velocity += auxiliary;
        let _gray = random.f32() * 0.3;
        quad_size *= 0.75_f32 * 3.0_f32;
        let lifetime = ((5.0_f64 / (f64::from(random.f32()) * 0.8 + 0.2) * 3.0_f64) as u32).max(1);
        let mut state = ParticleState::new(position);
        state.velocity = velocity;
        state.lifetime = lifetime;
        state.gravity = -0.02;
        state.friction = 0.96;
        state.speed_up_when_y_motion_is_blocked = true;
        let mut quad = QuadState::new(sprites.first(), quad_size);
        quad.sprite = sprites.get(state.age, state.lifetime);
        state.lifetime = (6.0_f64 / (f64::from(random.f32()) * 0.5 + 0.5) * 3.0_f64) as u32;
        let fade_out_starting_point = state.lifetime as f32 / 2.0;
        Self {
            state,
            quad,
            fade_out_starting_point,
            sprites,
        }
    }
}

impl Particle for NoxiousGasParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.super_tick(context);
        self.set_sprite_from_age(&*Rc::clone(&self.sprites));
        if self.state.age as f32 > self.fade_out_starting_point {
            let frames_since_fade_out_start = self.state.age as f32 - self.fade_out_starting_point;
            self.set_alpha(
                (self.state.lifetime as f32 - frames_since_fade_out_start)
                    / self.state.lifetime as f32,
            );
        }
    }
}

impl SingleQuadParticle for NoxiousGasParticle {
    quad_impl!();

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        self.quad.quad_size
            * (((self.state.age as f32 + partial_tick) / self.state.lifetime as f32) * 32.0)
                .clamp(0.0, 1.0)
    }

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

pub(in crate::particles) const NOXIOUS_GAS: SpriteRegistration<
    SimpleParticleType,
    NoxiousGasParticle,
> = SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
    NoxiousGasParticle::new(position, auxiliary, Rc::clone(sprites))
});
