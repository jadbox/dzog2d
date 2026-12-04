//! C7.25 oracle: the documented energy threshold for a full cleave.
//!
//! The doc says `energy >= 1.8`; the body currently says `>= 1.75`. This test
//! is red before the body edit and green after it. It is the authoritative
//! side chosen by the covering test, not a guessed threshold.

use dzog_core::*;

const GRID: f32 = 64.0;

fn fresh() -> CohesiveBody {
    CohesiveBody::new_asteroid(1, 32.0, 32.0, 6.5, 7, 42, MineralClass::PiezoQuartz)
}

#[test]
fn the_documented_energy_threshold_is_1_8() {
    let mut below = fresh();
    assert!(
        !below.carve_cleavage_fissure(32.0, 32.0, 1.0, 0.0, 1.79, Some((GRID, GRID))),
        "1.79 is below the documented 1.8 threshold and must not fully cleave"
    );
    let mut at = fresh();
    assert!(
        at.carve_cleavage_fissure(32.0, 32.0, 1.0, 0.0, 1.8, Some((GRID, GRID))),
        "1.8 meets the documented threshold and must fully cleave"
    );
}
