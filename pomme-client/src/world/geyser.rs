//! The client-read geyser queries of vanilla `PotentSulfurBlockEntity`.

use glam::DVec3;

use super::block::FluidKind;
use super::level::LevelContext;
use crate::physics::block_shape::CollisionContext;
use crate::physics::collision::{CollisionWorld, clip_blocks};
use crate::position::BlockPos;

const NOXIOUS_GAS_REACH_SQUARED: f64 = 9.0;

pub(crate) fn can_be_reached_by_noxious_gas(
    level: &LevelContext<'_>,
    source_block: BlockPos,
    pos: DVec3,
) -> bool {
    let block_pos = BlockPos::containing(pos);
    let collision = CollisionWorld::new(level.chunks(), level.block_state_table());
    let geyser_position_context = CollisionContext::position(f64::from(block_pos.y - 1));
    if !is_geyser_passable_block(level, &collision, block_pos, &geyser_position_context) {
        return false;
    }
    if pos.distance_squared(source_block.center()) > NOXIOUS_GAS_REACH_SQUARED {
        return false;
    }
    let below_source = BlockPos::new(source_block.x, source_block.y - 1, source_block.z).center();
    let below_pos = DVec3::new(pos.x, pos.y - 1.0, pos.z);
    is_water(level, below_pos) && have_line_of_sight(&collision, below_source, below_pos)
}

fn is_geyser_passable_block(
    level: &LevelContext<'_>,
    collision: &CollisionWorld<'_>,
    pos: BlockPos,
    context: &CollisionContext,
) -> bool {
    let state = level.get_block_state(pos);
    let data = level.block_state_table().block_state_data(state);
    data.is_air() || data.id() == "water" || collision.block_boxes(pos, context).is_empty()
}

fn is_water(level: &LevelContext<'_>, pos: DVec3) -> bool {
    let state = level.get_block_state(BlockPos::containing(pos));
    level
        .block_state_table()
        .block_state_data(state)
        .fluid()
        .is_source_of(FluidKind::Water)
}

fn have_line_of_sight(collision: &CollisionWorld<'_>, a: DVec3, b: DVec3) -> bool {
    clip_blocks(collision, a, b, &CollisionContext::EMPTY).is_none()
}
