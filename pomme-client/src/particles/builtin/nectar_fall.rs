use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleView, QuadParticleRenderState};
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, extract_quantized_camera_quad, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::renderer::chunk::atlas::AtlasRegion;
use crate::world::level::LevelContext;

// Source FallingParticle configured by NECTAR_FALL, not a separate Java
// class.
pub struct NectarFallParticle {
    state: ParticleState,
    quad: QuadState,
}

impl NectarFallParticle {
    fn new(position: DVec3, sprite: AtlasRegion) -> Self {
        let mut random = fastrand::Rng::new();
        let mut state = ParticleState::new(position);
        state.lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let quad_size = randomized_quad_size(&mut random);
        state.set_size(0.01, 0.01);
        state.gravity = 0.06_f32;
        Self {
            state,
            quad: QuadState::new(sprite, quad_size),
        }
    }
}

impl Particle for NectarFallParticle {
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
        }
        if !self.state.removed {
            self.state.velocity *= f64::from(0.98_f32);
        }
    }
}

impl SingleQuadParticle for NectarFallParticle {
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

pub(in crate::particles) const NECTAR_FALL: SpriteRegistration<
    SimpleParticleType,
    NectarFallParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    let sprite = sprites.get_random(random);
    let mut particle = NectarFallParticle::new(position, sprite);
    particle.set_lifetime((16.0_f64 / (f64::from(random.next_float()) * 0.8 + 0.2)) as u32);
    particle.state.gravity = 0.007_f32;
    particle.set_color([0.92, 0.782, 0.72]);
    particle
});
