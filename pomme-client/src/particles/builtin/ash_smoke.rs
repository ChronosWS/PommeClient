//! Vanilla `BaseAshSmokeParticle` and its Ash, WhiteAsh and Smoke variants.

use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{Particle, bounds_at, randomized_motion, set_particle_size};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::{
    ParticleLayer, ParticleRenderType, ParticleView, QuadParticleRenderState,
};
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    SingleQuadParticle, extract_camera_quad, randomized_quad_size,
};
use super::super::types::SimpleParticleType;
use crate::world::level::LevelContext;

#[pomme_particle_macros::particle_accessors(exclude(
    gravity,
    friction,
    speed_up_when_y_motion_is_blocked
))]
#[pomme_particle_macros::quad_accessors]
pub struct BaseAshSmokeParticle {
    sprites: Rc<dyn SpriteSet>,
    gravity: f32,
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
        let sprite = sprites.first();
        let mut random = fastrand::Rng::new();
        // The base lifetime is overwritten, but its draw still precedes motion.
        let _base_lifetime = (4.0 / (random.f32() * 0.9 + 0.1)) as u32;
        let mut velocity = randomized_motion(&mut random, DVec3::ZERO);
        let mut quad_size = randomized_quad_size(&mut random);
        let [x, y, z] = settings.direction.map(f64::from);
        velocity *= DVec3::new(x, y, z);
        velocity += auxiliary;
        let color = [random.f32() * settings.color_random; 3];
        quad_size *= 0.75 * scale;
        // Java promotes the final float draw before the double denominator.
        let lifetime = ((f64::from(settings.max_lifetime) / (f64::from(random.f32()) * 0.8 + 0.2)
            * f64::from(scale)) as u32)
            .max(1);
        let mut particle = Self {
            position,
            previous_position: position,
            velocity,
            bounds: bounds_at(position, 0.2, 0.2),
            width: 0.2,
            height: 0.2,
            removed: false,
            on_ground: false,
            stopped_by_collision: false,
            has_physics: settings.has_physics,
            age: 0,
            lifetime,
            quad_size,
            color,
            alpha: 1.0,
            roll: 0.0,
            previous_roll: 0.0,
            sprites,
            gravity: settings.gravity,
            sprite,
        };
        particle.sprite = particle.sprites.get(particle.age, particle.lifetime);
        particle
    }
}

impl Particle for BaseAshSmokeParticle {
    crate::particles::accessors::forward_particle_accessors!(BaseAshSmokeParticle);

    fn as_single_quad(&self) -> Option<&dyn SingleQuadParticle> {
        Some(self)
    }

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.previous_position = self.position;
        let age = self.age;
        self.age += 1;
        if age >= self.lifetime {
            self.remove();
        } else {
            self.velocity.y -= 0.04 * f64::from(self.gravity);
            self.move_by(context, self.velocity);
            if self.position.y == self.previous_position.y {
                self.velocity.x *= 1.1;
                self.velocity.z *= 1.1;
            }
            self.velocity *= f64::from(0.96_f32);
            if self.on_ground {
                self.velocity.x *= f64::from(0.7_f32);
                self.velocity.z *= f64::from(0.7_f32);
            }
        }
        if !self.removed {
            self.sprite = self.sprites.get(self.age, self.lifetime);
        }
    }

    fn move_by(&mut self, world: &LevelContext<'_>, displacement: DVec3) {
        if self.stopped_by_collision {
            return;
        }
        let allowed = if self.has_physics
            && displacement != DVec3::ZERO
            && displacement.length_squared() < 10000.0
        {
            world.collide(&self.bounds, displacement, self.position.y)
        } else {
            displacement
        };
        if allowed != DVec3::ZERO {
            self.bounds = self.bounds.offset(allowed);
            self.position = DVec3::new(
                (self.bounds.min.x + self.bounds.max.x) / 2.0,
                self.bounds.min.y,
                (self.bounds.min.z + self.bounds.max.z) / 2.0,
            );
        }
        if displacement.y.abs() >= f64::from(1.0e-5_f32) && allowed.y.abs() < f64::from(1.0e-5_f32)
        {
            self.stopped_by_collision = true;
        }
        self.on_ground = displacement.y != allowed.y && displacement.y < 0.0;
        if displacement.x != allowed.x {
            self.velocity.x = 0.0;
        }
        if displacement.z != allowed.z {
            self.velocity.z = 0.0;
        }
    }

    fn get_group(&self) -> ParticleRenderType {
        ParticleRenderType::SingleQuads
    }

    fn set_pos(&mut self, position: DVec3) {
        self.position = position;
        self.bounds = bounds_at(position, self.width, self.height);
    }

    fn set_size(&mut self, width: f32, height: f32) {
        set_particle_size(
            &mut self.width,
            &mut self.height,
            &mut self.bounds,
            width,
            height,
        );
    }

    fn scale(&mut self, factor: f32) {
        self.quad_size *= factor;
        self.set_size(0.2 * factor, 0.2 * factor);
    }
}

impl SingleQuadParticle for BaseAshSmokeParticle {
    crate::particles::accessors::forward_quad_accessors!(BaseAshSmokeParticle);

    fn set_sprite_from_age(&mut self, sprites: &dyn SpriteSet) {
        if !self.removed {
            self.sprite = sprites.get(self.age, self.lifetime);
        }
    }

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        self.quad_size
            * (((self.age as f32 + partial_tick) / self.lifetime as f32) * 32.0).clamp(0.0, 1.0)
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
        extract_camera_quad(self, self.previous_roll, world, view, output);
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
    particle.color = [186.0 / 255.0, 177.0 / 255.0, 194.0 / 255.0];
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
