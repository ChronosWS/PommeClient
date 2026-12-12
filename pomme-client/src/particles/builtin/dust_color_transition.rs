use std::rc::Rc;

use glam::{DVec3, Vec3};

use super::super::dust_color_transition_options::DustColorTransitionOptions;
use super::super::particle::{Particle, ParticleState, particle_impl, randomized_motion};
use super::super::particle_provider::SpriteRegistration;
use super::super::render::ParticleLayer;
use super::super::resources::sprite_set::SpriteSet;
use super::super::single_quad_particle::{
    QuadState, SingleQuadParticle, quad_impl, randomized_quad_size,
};
use crate::world::level::LevelContext;

pub(crate) struct DustColorTransitionParticle {
    state: ParticleState,
    quad: QuadState,
    sprites: Rc<dyn SpriteSet>,
    from_color: Vec3,
    to_color: Vec3,
}

impl DustColorTransitionParticle {
    fn new(
        options: &DustColorTransitionOptions,
        position: DVec3,
        auxiliary: DVec3,
        sprites: Rc<dyn SpriteSet>,
    ) -> Self {
        let _initial_sprite = sprites.first();
        let mut random = fastrand::Rng::new();
        // The overwritten base lifetime still consumes the first constructor
        // draw.
        let _base_lifetime = (4.0_f32 / (random.f32() * 0.9_f32 + 0.1_f32)) as u32;
        let mut velocity = randomized_motion(&mut random, auxiliary);
        let mut quad_size = randomized_quad_size(&mut random);
        velocity *= f64::from(0.1_f32);
        quad_size *= 0.75_f32 * options.get_scale();
        let base_lifetime = (8.0_f64 / (random.f64() * 0.8_f64 + 0.2_f64)) as u32;
        let lifetime = (base_lifetime as f32 * options.get_scale()).max(1.0_f32) as u32;
        let sprite = sprites.get(0, lifetime);
        let common = random.f32() * 0.4_f32 + 0.6_f32;
        let from_color = Self::randomize_color(&mut random, options.get_from_color(), common);
        let to_color = Self::randomize_color(&mut random, options.get_to_color(), common);
        let mut state = ParticleState::new(position);
        state.velocity = velocity;
        state.lifetime = lifetime;
        state.friction = 0.96_f32;
        state.speed_up_when_y_motion_is_blocked = true;
        Self {
            state,
            quad: QuadState::new(sprite, quad_size),
            sprites,
            from_color,
            to_color,
        }
    }

    fn randomize_color(random: &mut fastrand::Rng, color: Vec3, common: f32) -> Vec3 {
        Vec3::new(
            (random.f32() * 0.2_f32 + 0.8_f32) * color.x * common,
            (random.f32() * 0.2_f32 + 0.8_f32) * color.y * common,
            (random.f32() * 0.2_f32 + 0.8_f32) * color.z * common,
        )
    }
}

impl Particle for DustColorTransitionParticle {
    particle_impl!(quad);

    fn tick(&mut self, context: &mut LevelContext<'_>) {
        self.super_tick(context);
        self.set_sprite_from_age(&*Rc::clone(&self.sprites));
    }
}

impl SingleQuadParticle for DustColorTransitionParticle {
    quad_impl!();

    fn get_render_color(&self, partial_tick: f32) -> [f32; 3] {
        let amount =
            (self.state.age as f32 + partial_tick) / (self.state.lifetime as f32 + 1.0_f32);
        // Vanilla mutates RGB during extraction; return the same frame color
        // read-only.
        (self.from_color + (self.to_color - self.from_color) * amount).to_array()
    }

    fn get_quad_size(&self, partial_tick: f32) -> f32 {
        self.quad.quad_size
            * (((self.state.age as f32 + partial_tick) / self.state.lifetime as f32) * 32.0)
                .clamp(0.0, 1.0)
    }

    fn get_layer(&self) -> ParticleLayer {
        ParticleLayer::Opaque
    }
}

pub(in crate::particles) const DUST_COLOR_TRANSITION: SpriteRegistration<
    DustColorTransitionOptions,
    DustColorTransitionParticle,
> = SpriteRegistration::new(|sprites, options, _, position, auxiliary, _| {
    DustColorTransitionParticle::new(options, position, auxiliary, Rc::clone(sprites))
});
