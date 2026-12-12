use std::cell::Cell;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, move_without_collision, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleLight, ParticleView, QuadParticleRenderState};
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, extract_quantized_camera_quad, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::renderer::chunk::atlas::AtlasRegion;
use crate::world::level::LevelContext;

pub struct FlyTowardsPositionParticle {
    state: ParticleState,
    quad: QuadState,
    anchor: DVec3,
    alpha: Cell<f32>,
}

impl FlyTowardsPositionParticle {
    fn new(anchor: DVec3, auxiliary: DVec3, sprite: AtlasRegion) -> Self {
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let _base_quad_size = randomized_quad_size(&mut random);
        // Source assigns coordinates directly; the box remains at the anchor.
        let position = anchor + auxiliary;
        let quad_size = 0.1_f32 * (random.f32() * 0.5_f32 + 0.2_f32);
        let brightness = random.f32() * 0.6_f32 + 0.4_f32;
        let lifetime = (random.f32() * 10.0_f32) as u32 + 30;
        Self {
            state: ParticleState {
                position,
                previous_position: position,
                velocity: auxiliary,
                has_physics: false,
                lifetime,
                ..ParticleState::new(anchor)
            },
            quad: QuadState {
                color: [0.9 * brightness, 0.9 * brightness, brightness],
                ..QuadState::new(sprite, quad_size)
            },
            anchor,
            alpha: Cell::new(0.0),
        }
    }
}

impl Particle for FlyTowardsPositionParticle {
    particle_impl!(quad);

    fn tick(&mut self, _context: &mut LevelContext<'_>) {
        self.state.previous_position = self.state.position;
        let age = self.state.age;
        self.state.age += 1;
        if age >= self.state.lifetime {
            self.remove();
        } else {
            let pos = 1.0_f32 - self.state.age as f32 / self.state.lifetime as f32;
            let mut pp = 1.0_f32 - pos;
            pp *= pp;
            pp *= pp;
            self.state.position = DVec3::new(
                self.anchor.x + self.state.velocity.x * f64::from(pos),
                self.anchor.y + self.state.velocity.y * f64::from(pos) - f64::from(pp * 1.2_f32),
                self.anchor.z + self.state.velocity.z * f64::from(pos),
            );
        }
    }

    fn move_by(&mut self, _world: &LevelContext<'_>, displacement: DVec3) {
        move_without_collision(
            &mut self.state.bounds,
            &mut self.state.position,
            displacement,
        );
    }

    fn get_light_coords(&self, world: &LevelContext<'_>, _partial_tick: f32) -> ParticleLight {
        let base = world.get_light_coords(self.state.position);
        ParticleLight {
            block: 240,
            sky: base.sky,
        }
    }
}

impl SingleQuadParticle for FlyTowardsPositionParticle {
    quad_impl!();

    fn get_alpha(&self) -> f32 {
        self.alpha.get()
    }
    fn set_alpha(&mut self, alpha: f32) {
        self.alpha.set(alpha);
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
        let time = ((self.state.age as f32 + view.partial_tick) / self.state.lifetime as f32
            - 0.25_f32)
            / (1.0_f32 - 0.25_f32);
        self.alpha.set(if time < 0.0 {
            0.0
        } else if time > 1.0 {
            0.6
        } else {
            0.0_f32 + time * (0.6_f32 - 0.0_f32)
        });
        // Source ARGB floors channels; the backend rounds submitted floats.
        extract_quantized_camera_quad(self, self.quad.previous_roll, world, view, output);
    }
}

pub(in crate::particles) const VAULT_CONNECTION: SpriteRegistration<
    SimpleParticleType,
    FlyTowardsPositionParticle,
> = SpriteRegistration::new(|sprites, _, _, position, auxiliary, random| {
    let sprite = sprites.get_random(random);
    let mut particle = FlyTowardsPositionParticle::new(position, auxiliary, sprite);
    particle.scale(1.5);
    particle
});
