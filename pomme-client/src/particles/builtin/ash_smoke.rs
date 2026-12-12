//! Vanilla `BaseAshSmokeParticle` and its Ash, WhiteAsh and Smoke variants.

use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, ParticleState, particle_impl, randomized_motion};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::ParticleLayer;
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, quad_impl, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::world::level::LevelContext;

pub struct BaseAshSmokeParticle {
    state: ParticleState,
    quad: QuadState,
    sprites: Rc<dyn SpriteSet>,
}

struct AshSmokeSettings {
    direction: [f32; 3],
    color_random: f32,
    max_lifetime: u32,
    gravity: f32,
    has_physics: bool,
}

const ASH_SETTINGS: AshSmokeSettings = AshSmokeSettings {
    direction: [0.1, -0.1, 0.1],
    color_random: 0.5,
    max_lifetime: 20,
    gravity: 0.1,
    has_physics: false,
};

const WHITE_ASH_SETTINGS: AshSmokeSettings = AshSmokeSettings {
    color_random: 0.0,
    gravity: 0.0125,
    ..ASH_SETTINGS
};

const SMOKE_SETTINGS: AshSmokeSettings = AshSmokeSettings {
    direction: [0.1, 0.1, 0.1],
    color_random: 0.3,
    max_lifetime: 8,
    gravity: -0.1,
    has_physics: true,
};

impl BaseAshSmokeParticle {
    fn new(
        position: DVec3,
        auxiliary: DVec3,
        scale: f32,
        sprites: Rc<dyn SpriteSet>,
        settings: &AshSmokeSettings,
    ) -> Self {
        let mut random = fastrand::Rng::new();
        let mut state = ParticleState::new(position);
        // The base lifetime is overwritten, but its draw still precedes motion.
        let _base_lifetime = (4.0 / (random.f32() * 0.9 + 0.1)) as u32;
        let mut velocity = randomized_motion(&mut random, DVec3::ZERO);
        let mut quad = QuadState::new(sprites.first(), randomized_quad_size(&mut random));
        let [x, y, z] = settings.direction.map(f64::from);
        velocity *= DVec3::new(x, y, z);
        state.velocity = velocity + auxiliary;
        quad.color = [random.f32() * settings.color_random; 3];
        quad.quad_size *= 0.75 * scale;
        // Java promotes the final float draw before the double denominator.
        state.lifetime = ((f64::from(settings.max_lifetime) / (f64::from(random.f32()) * 0.8 + 0.2)
            * f64::from(scale)) as u32)
            .max(1);
        state.friction = 0.96;
        state.gravity = settings.gravity;
        state.speed_up_when_y_motion_is_blocked = true;
        state.has_physics = settings.has_physics;
        quad.sprite = sprites.get(state.age, state.lifetime);
        Self {
            state,
            quad,
            sprites,
        }
    }
}

impl Particle for BaseAshSmokeParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.super_tick(context);
        self.set_sprite_from_age(&*Rc::clone(&self.sprites));
    }
}

impl SingleQuadParticle for BaseAshSmokeParticle {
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

pub(in crate::particles) const ASH: SpriteRegistration<SimpleParticleType, BaseAshSmokeParticle> =
    SpriteRegistration::new(|sprites, _, _, position, _, _| {
        BaseAshSmokeParticle::new(
            position,
            DVec3::ZERO,
            1.0,
            Rc::clone(sprites),
            &ASH_SETTINGS,
        )
    });

pub(in crate::particles) const WHITE_ASH: SpriteRegistration<
    SimpleParticleType,
    BaseAshSmokeParticle,
> = SpriteRegistration::new(|sprites, _, _, position, _, random| {
    // Six ENGINE floats precede all OWN draws; each product stays double.
    let xa = f64::from(random.next_float()) * -1.9 * f64::from(random.next_float()) * 0.1;
    let ya = f64::from(random.next_float()) * -0.5 * f64::from(random.next_float()) * 0.1 * 5.0;
    let za = f64::from(random.next_float()) * -1.9 * f64::from(random.next_float()) * 0.1;
    let mut particle = BaseAshSmokeParticle::new(
        position,
        DVec3::new(xa, ya, za),
        1.0,
        Rc::clone(sprites),
        &WHITE_ASH_SETTINGS,
    );
    particle.quad.color = [186.0 / 255.0, 177.0 / 255.0, 194.0 / 255.0];
    particle
});

pub(in crate::particles) const SMOKE: SpriteRegistration<SimpleParticleType, BaseAshSmokeParticle> =
    SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
        BaseAshSmokeParticle::new(
            position,
            auxiliary,
            1.0,
            Rc::clone(sprites),
            &SMOKE_SETTINGS,
        )
    });

pub(in crate::particles) const LARGE_SMOKE: SpriteRegistration<
    SimpleParticleType,
    BaseAshSmokeParticle,
> = SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
    BaseAshSmokeParticle::new(
        position,
        auxiliary,
        2.5,
        Rc::clone(sprites),
        &SMOKE_SETTINGS,
    )
});

pub(in crate::particles) const WHITE_SMOKE: SpriteRegistration<
    SimpleParticleType,
    BaseAshSmokeParticle,
> = SpriteRegistration::new(|sprites, _, _, position, auxiliary, _| {
    let mut particle = BaseAshSmokeParticle::new(
        position,
        auxiliary,
        1.0,
        Rc::clone(sprites),
        &SMOKE_SETTINGS,
    );
    particle.set_color([0.7294118, 0.69411767, 0.7607843]);
    particle
});
