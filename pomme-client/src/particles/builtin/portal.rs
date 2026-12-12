use glam::DVec3;

use super::super::particle::{Particle, ParticleState, move_without_collision, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleLight};
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::renderer::chunk::atlas::AtlasRegion;
use crate::world::level::LevelContext;

pub struct PortalParticle {
    state: ParticleState,
    quad: QuadState,
    anchor: DVec3,
}

impl PortalParticle {
    fn new(position: DVec3, auxiliary: DVec3, sprite: AtlasRegion) -> Self {
        // Separate from sprite selection: preserve draw purposes, not Java
        // seeds.
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let _base_quad_size = randomized_quad_size(&mut random);
        let quad_size = 0.1_f32 * (random.f32() * 0.2_f32 + 0.5_f32);
        let brightness = random.f32() * 0.6_f32 + 0.4_f32;
        let mut state = ParticleState::new(position);
        state.velocity = auxiliary;
        state.lifetime = (random.f32() * 10.0_f32) as u32 + 40;
        let mut quad = QuadState::new(sprite, quad_size);
        quad.color = [brightness * 0.9, brightness * 0.3, brightness];
        Self {
            state,
            quad,
            anchor: position,
        }
    }
}

impl Particle for PortalParticle {
    particle_impl!(quad);

    fn tick(&mut self, _context: &mut LevelContext<'_>) {
        self.state.previous_position = self.state.position;
        let age = self.state.age;
        self.state.age += 1;
        if age >= self.state.lifetime {
            self.remove();
        } else {
            let mut pos = self.state.age as f32 / self.state.lifetime as f32;
            let a = pos;
            pos = -pos + pos * pos * 2.0;
            pos = 1.0 - pos;
            // Vanilla assigns coordinates directly, leaving bounds unchanged.
            self.state.position = DVec3::new(
                self.anchor.x + self.state.velocity.x * f64::from(pos),
                self.anchor.y + self.state.velocity.y * f64::from(pos) + f64::from(1.0 - a),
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
        let mut brightness = self.state.age as f32 / self.state.lifetime as f32;
        brightness *= brightness;
        brightness *= brightness;
        let emitted = (brightness.clamp(0.0, 1.0) * 240.0) as u16;
        ParticleLight {
            block: (u16::from(base.block) + emitted).min(240) as u8,
            sky: base.sky,
        }
    }
}

impl SingleQuadParticle for PortalParticle {
    quad_impl!();

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        let mut s = (self.state.age as f32 + partial_tick) / self.state.lifetime as f32;
        s = 1.0 - s;
        s *= s;
        s = 1.0 - s;
        self.quad.quad_size * s
    }

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

pub(in crate::particles) const PORTAL: SpriteRegistration<SimpleParticleType, PortalParticle> =
    SpriteRegistration::new(|sprites, _, _, position, auxiliary, random| {
        PortalParticle::new(position, auxiliary, sprites.get_random(random))
    });
