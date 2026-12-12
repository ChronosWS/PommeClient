//! Concrete Vanilla GustSeed behavior, using the existing NoRender group.

use std::cell::RefCell;
use std::rc::Rc;

use glam::DVec3;

use super::super::particle::{
    Particle, ParticleRef, ParticleState, particle_impl, randomized_motion,
};
use super::super::particle_provider::ParticleProvider;
use super::super::types::{ParticleType, SimpleParticleType};
use crate::util::random_source::RandomSource;
use crate::world::level::LevelContext;

pub struct GustSeedParticle {
    state: ParticleState,
    random: fastrand::Rng,
    scatter_scale: f64,
    tick_delay: usize,
    gust: SimpleParticleType,
}

impl GustSeedParticle {
    fn new(
        position: DVec3,
        scatter_scale: f64,
        lifetime: usize,
        tick_delay: usize,
        gust: Rc<ParticleType<SimpleParticleType>>,
    ) -> Self {
        // NoRender's full-motion constructor consumes six OWN floats before
        // the same stream supplies child scatter, separate from LEVEL/ENGINE.
        let mut random = fastrand::Rng::new();
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let velocity = randomized_motion(&mut random, DVec3::ZERO);
        let mut state = ParticleState::new(position);
        state.velocity = velocity;
        state.lifetime = lifetime as u32;
        Self {
            state,
            random,
            scatter_scale,
            tick_delay,
            gust: SimpleParticleType::new(gust),
        }
    }
}

impl Particle for GustSeedParticle {
    particle_impl!(no_render);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        if (self.state.age as usize).is_multiple_of(self.tick_delay + 1) {
            for _ in 0..3 {
                let x = self.state.position.x
                    + (self.random.f64() - self.random.f64()) * self.scatter_scale;
                let y = self.state.position.y
                    + (self.random.f64() - self.random.f64()) * self.scatter_scale;
                let z = self.state.position.z
                    + (self.random.f64() - self.random.f64()) * self.scatter_scale;
                context.add_particle(
                    &self.gust,
                    DVec3::new(x, y, z),
                    DVec3::new(
                        f64::from(self.state.age as f32 / self.state.lifetime as f32),
                        0.0,
                        0.0,
                    ),
                );
            }
        }
        let expired = self.state.age == self.state.lifetime;
        self.state.age += 1;
        if expired {
            self.remove();
        }
    }
}

pub struct GustSeedProvider {
    scatter_scale: f64,
    lifetime: usize,
    tick_delay: usize,
    gust: Rc<ParticleType<SimpleParticleType>>,
}

impl GustSeedProvider {
    pub fn new(
        scatter_scale: f64,
        lifetime: usize,
        tick_delay: usize,
        gust: Rc<ParticleType<SimpleParticleType>>,
    ) -> Self {
        Self {
            scatter_scale,
            lifetime,
            tick_delay,
            gust,
        }
    }
}

impl ParticleProvider<SimpleParticleType> for GustSeedProvider {
    fn create_particle(
        &self,
        _options: &SimpleParticleType,
        _world: &mut LevelContext<'_>,
        position: DVec3,
        _auxiliary: DVec3,
        _random: &RandomSource,
    ) -> Option<ParticleRef> {
        Some(Rc::new(RefCell::new(GustSeedParticle::new(
            position,
            self.scatter_scale,
            self.lifetime,
            self.tick_delay,
            Rc::clone(&self.gust),
        ))))
    }
}
