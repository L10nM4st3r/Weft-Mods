use weft_sdk::*;

/// Number of blocks in the box spanned by `lo..=hi`, or `None` on overflow.
pub fn checked_volume(lo: BlockPos, hi: BlockPos) -> Option<i64> {
    let sx = hi.x as i64 - lo.x as i64 + 1;
    let sy = hi.y as i64 - lo.y as i64 + 1;
    let sz = hi.z as i64 - lo.z as i64 + 1;
    sx.checked_mul(sy)?.checked_mul(sz)
}

/// Offset that moves a copy of the selection one step along `dir`,
/// leaving `gap` blocks between the copies.
pub fn step_offset(dir: BlockPos, size: BlockPos, gap: i32) -> BlockPos {
    let axis = |d: i32, s: i32| d * (1 + s + gap);
    BlockPos::new(axis(dir.x, size.x), axis(dir.y, size.y), axis(dir.z, size.z))
}

/// Scales a BlockPos.
pub fn scale(v: BlockPos, k: i32) -> BlockPos {
    BlockPos::new(v.x * k, v.y * k, v.z * k)
}

/// Adds two BlockPos objects together.
pub fn pos_translate(p: BlockPos, o: BlockPos) -> BlockPos {
    BlockPos::new(p.x + o.x, p.y + o.y, p.z + o.z)
}

/// Every block position inside `lo..=hi`, iterated in y, z, x order.
pub fn positions(lo: BlockPos, hi: BlockPos) -> impl Iterator<Item = BlockPos> {
    (lo.y..=hi.y).flat_map(move |y| (lo.z..=hi.z).flat_map(move |z| (lo.x..=hi.x).map(move |x| BlockPos::new(x, y, z))))
}

pub fn get_direction_from_yaw(yaw: f32) -> Dir {
    let [x, z] = yaw_dir(yaw);
    let direction = Dir::nearest([x, 0.0, z], Facings::HORIZONTAL);
    direction
}

pub fn get_direction_string_from_yaw(yaw: f32) -> &'static str {
    let [x, z] = yaw_dir(yaw);
    let direction = Dir::nearest([x, 0.0, z], Facings::HORIZONTAL);
    direction.name()
}
