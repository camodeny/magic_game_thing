//! The walking surface, ported from js/terrain.js: a floating garden sloping onto a walkable sea of mist, with four
//! raised causeways to the outer gardens and Windseed Ridge to the north-east. Play, physics, the ground's mesh and
//! every area's placing use the same one-metre grid of heights.

use super::{RIDGE, glades};
use std::sync::OnceLock;

/// Half the side of the terrain grid (metres); samples every metre from -100 to 100.
pub const HALF: i32 = 100;
const SIDE: usize = (2 * HALF + 1) as usize;

/// three.js `smoothGarden`: smoothstep from a to b.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// js/terrain.js `gardenHeight`, the analytic surface.
pub fn garden_height(x: f32, z: f32) -> f32 {
    let r = (x * x + z * z).sqrt() + 1.6 * (x * 0.34).sin() * (z * 0.45).sin();
    let hills = (x * 0.37 + z * 0.19).sin() * 0.45 + (z * 0.46).cos() * 0.48;
    let mut height = smooth(13.0, 21.0, r) * hills - 4.8 * smooth(23.0, 34.0, r);
    if r < 17.0 {
        return height;
    }
    for site in glades() {
        let (dx, dz) = (site.dir.x, site.dir.y);
        let along = x * dx + z * dz;
        if along < 16.0 {
            continue;
        }
        let distance = (x - site.centre.x).hypot(z - site.centre.y);
        let bank = smooth(6.0, 19.0, distance);
        let garden = 1.1 - bank * 5.9 + bank * (1.0 - bank) * hills * 4.0;
        let across = (x * dz - z * dx).abs();
        let route = smooth(2.0, 7.0, across);
        let trail = (0.15 + 0.75 * smooth(22.0, 41.0, along)) * (1.0 - route) - 4.8 * route;
        height = height.max(garden);
        if along < 46.0 {
            height += (trail - height).max(0.0) * smooth(17.0, 21.0, along);
        }
    }
    let u = x - RIDGE.x;
    let v = z - RIDGE.y;
    let crest = (u * 0.88).hypot(v + 3.0);
    let slope = 8.0 - 0.036 * v - 0.085 * u + 0.24 * (0.38 * u - 0.23 * v).sin() + 0.17 * (0.71 * v + 0.26 * u).sin();
    let t = smooth(9.0, 25.0, crest);
    height.max(slope + (-5.8 - slope) * t)
}

fn grid() -> &'static [f32] {
    static GRID: OnceLock<Vec<f32>> = OnceLock::new();
    GRID.get_or_init(|| {
        let mut g = vec![0.0; SIDE * SIDE];
        for z in -HALF..=HALF {
            for x in -HALF..=HALF {
                g[((z + HALF) as usize) * SIDE + (x + HALF) as usize] = garden_height(x as f32, z as f32);
            }
        }
        g
    })
}

/// js/terrain.js `terrainH`: the cached grid at whole metres, the analytic surface elsewhere.
pub fn terrain_h(x: i32, z: i32) -> f32 {
    if x.abs() <= HALF && z.abs() <= HALF {
        grid()[((z + HALF) as usize) * SIDE + (x + HALF) as usize]
    } else {
        garden_height(x as f32, z as f32)
    }
}

/// Ground height under (x, z): js/terrain.js `surfaceHeight`, the grid's triangles, exactly what the ground mesh
/// shows and the player walks on. Use this for placing anything on the ground.
pub fn height(x: f32, z: f32) -> f32 {
    let (a, b) = (x.floor(), z.floor());
    let (u, v) = (x - a, z - b);
    let (a, b) = (a as i32, b as i32);
    let left = terrain_h(a + 1, b);
    let right = terrain_h(a, b + 1);
    if u + v <= 1.0 {
        terrain_h(a, b) * (1.0 - u - v) + left * u + right * v
    } else {
        terrain_h(a + 1, b + 1) * (u + v - 1.0) + left * (1.0 - v) + right * (1.0 - u)
    }
}

/// The grid, row by row, for the landscape's body.
pub fn samples() -> Vec<f32> {
    grid().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_grid_and_the_surface_agree() {
        for (x, z) in [(0, 0), (12, -31), (-45, 7), (39, -29)] {
            assert!((height(x as f32, z as f32) - garden_height(x as f32, z as f32)).abs() < 1e-4);
        }
        assert!(height(0.0, 0.0).abs() < 1e-4, "the common is level with the origin");
        assert!(height(39.0, -29.0) > 5.0, "the ridge stands above the garden");
    }
}
