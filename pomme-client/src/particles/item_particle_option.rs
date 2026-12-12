use std::rc::Rc;

use pomme_registry::builtin::ItemKind;

use super::types::{ParticleType, TypedParticleOptions};

// TODO: `ItemStackTemplate` also carries a count and a component patch (item
// model, custom model data) that pick the particle sprite.
pub(crate) struct ItemParticleOption {
    particle_type: Rc<ParticleType<Self>>,
    item: ItemKind,
}

impl ItemParticleOption {
    pub(crate) fn new(particle_type: Rc<ParticleType<Self>>, item: ItemKind) -> Self {
        Self {
            particle_type,
            item,
        }
    }

    pub(crate) fn get_item(&self) -> ItemKind {
        self.item
    }
}

impl TypedParticleOptions for ItemParticleOption {
    fn particle_type(&self) -> &ParticleType<Self> {
        &self.particle_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::resource_id;

    #[test]
    fn option_keeps_its_type_and_item() {
        let option = ItemParticleOption::new(
            Rc::new(ParticleType::new(resource_id!("minecraft:item"), false)),
            ItemKind::Snowball,
        );
        assert_eq!(option.get_item(), ItemKind::Snowball);
        assert_eq!(
            option.particle_type().info().name(),
            &resource_id!("minecraft:item")
        );
    }
}
