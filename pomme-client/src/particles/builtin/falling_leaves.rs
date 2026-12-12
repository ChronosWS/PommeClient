//! Source FallingLeavesParticle / FallingParticle, Cherry and Pale Oak
//! providers only.

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{ParticleLayer, ParticleView, QuadParticleRenderState};
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, extract_quantized_camera_quad, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::renderer::chunk::atlas::AtlasRegion;
use crate::world::level::LevelContext;

pub struct FallingLeavesParticle {
    state: ParticleState,
    quad: QuadState,
    remaining: i32,
    rot_speed: f32,
    spin_acceleration: f32,
    wind_big: f32,
    swirl: bool,
    flow_away: bool,
    xa_flow_scale: f64,
    za_flow_scale: f64,
    swirl_period: f64,
}

impl FallingLeavesParticle {
    #[allow(
        clippy::too_many_arguments,
        reason = "keep Vanilla's distinct Cherry and Pale Oak constructor parameters"
    )]
    fn new(
        position: DVec3,
        sprite: AtlasRegion,
        fall_acceleration: f32,
        side_acceleration: f32,
        swirl: bool,
        flow_away: bool,
        scale: f32,
        start_velocity: f32,
    ) -> Self {
        let mut random = fastrand::Rng::new();
        // Retain both overwritten parent draws before FallingParticle's fields.
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as i32;
        let _base_quad_size = randomized_quad_size(&mut random);
        let rot_speed = (if random.bool() { -30.0_f64 } else { 30.0_f64 }).to_radians() as f32;
        let spin_acceleration =
            (if random.bool() { -5.0_f64 } else { 5.0_f64 }).to_radians() as f32;
        let size = scale * if random.bool() { 0.05_f32 } else { 0.075_f32 };
        let particle_random = random.f32();
        let flow_angle = f64::from(particle_random * 60.0_f32).to_radians();
        let mut state = ParticleState {
            velocity: DVec3::new(0.0, f64::from(-start_velocity), 0.0),
            gravity: fall_acceleration * 1.2_f32 * 0.0025_f32,
            friction: 1.0,
            ..ParticleState::new(position)
        };
        state.set_size(size, size);
        Self {
            state,
            quad: QuadState::new(sprite, size),
            remaining: 300,
            rot_speed,
            spin_acceleration,
            wind_big: side_acceleration,
            swirl,
            flow_away,
            xa_flow_scale: flow_angle.cos() * f64::from(side_acceleration),
            za_flow_scale: flow_angle.sin() * f64::from(side_acceleration),
            swirl_period: f64::from(1000.0_f32 + particle_random * 3000.0_f32).to_radians(),
        }
    }
}

impl Particle for FallingLeavesParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.state.previous_position = self.state.position;
        let remaining = self.remaining;
        self.remaining = self.remaining.wrapping_sub(1);
        if remaining <= 0 {
            self.remove();
        }
        if self.state.removed {
            return;
        }
        let alive_ticks = (300 - self.remaining) as f32;
        let relative_age = (alive_ticks / 300.0_f32).min(1.0_f32);
        let mut xa = 0.0;
        let mut za = 0.0;
        if self.flow_away {
            xa += self.xa_flow_scale * f64::from(relative_age).powf(1.25);
            za += self.za_flow_scale * f64::from(relative_age).powf(1.25);
        }
        if self.swirl {
            xa += f64::from(relative_age)
                * (f64::from(relative_age) * self.swirl_period).cos()
                * f64::from(self.wind_big);
            za += f64::from(relative_age)
                * (f64::from(relative_age) * self.swirl_period).sin()
                * f64::from(self.wind_big);
        }
        self.state.velocity.x += xa * f64::from(0.0025_f32);
        self.state.velocity.z += za * f64::from(0.0025_f32);
        self.state.velocity.y -= f64::from(self.state.gravity);
        self.rot_speed += self.spin_acceleration / 20.0_f32;
        self.quad.previous_roll = self.quad.roll;
        self.quad.roll += self.rot_speed / 20.0_f32;
        self.move_by(context, self.state.velocity);
        if self.state.on_ground
            || (self.remaining < 299
                && (self.state.velocity.x == 0.0 || self.state.velocity.z == 0.0))
        {
            self.remove();
        }
        if !self.state.removed {
            self.state.velocity *= f64::from(self.state.friction);
        }
    }

    // The trait is unsigned; keep Source's signed countdown (including terminal
    // -1) locally.
    fn get_lifetime(&self) -> u32 {
        self.remaining.max(0) as u32
    }
    fn set_lifetime(&mut self, lifetime: u32) {
        self.remaining = lifetime.min(i32::MAX as u32) as i32;
    }
}

impl SingleQuadParticle for FallingLeavesParticle {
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

pub(in crate::particles) const CHERRY: SpriteRegistration<
    SimpleParticleType,
    FallingLeavesParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    let sprite = sprites.get_random(random);
    FallingLeavesParticle::new(position, sprite, 0.25, 2.0, false, true, 1.0, 0.0)
});

pub(in crate::particles) const PALE_OAK: SpriteRegistration<
    SimpleParticleType,
    FallingLeavesParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    let sprite = sprites.get_random(random);
    FallingLeavesParticle::new(position, sprite, 0.07, 10.0, true, false, 2.0, 0.021)
});
