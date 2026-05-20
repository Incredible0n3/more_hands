use rand::{prelude::*, 
    SeedableRng,
    distr::{StandardUniform, uniform::{SampleRange, SampleUniform}},
    RngExt,
    rngs::SysRng,
};
use std::sync::Mutex;
use bevy::ecs::prelude::Resource;

#[cfg(all(not(feature = "pcg"), not(feature = "xorshift")))]
type RngCore = rand::prelude::StdRng;

#[cfg(feature = "pcg")]
type RngCore = rand_pcg::Pcg64Mcg;

#[cfg(feature = "xorshift")]
type RngCore = rand_xorshift::XorShiftRng;

// pub fn random_plugin(app: &mut bevy::prelude::App)
// shorthand for: 
//
// pub struct RandomPlugin;
// impl bevy::prelude::Plugin for RandomPlugin {
//     fn build(&self, mut app: &mut bevy::prelude::App) {
//         app.insert_resource(RandomNumberGenerator::new());
//     }
// }

pub fn random_plugin(app: &mut bevy::prelude::App) {
    app.insert_resource(RandomNumberGenerator::new());
}

#[derive(Resource)]
pub struct RandomNumberGenerator {
    rng: Mutex<RngCore>,
}

impl RandomNumberGenerator {
    pub fn new() -> Self {
        Self {
            rng: Mutex::new(RngCore::try_from_rng(&mut SysRng).unwrap()),
        } 
    }
    pub fn seeded(seed: u64) -> Self {
        Self {
            rng: Mutex::new(RngCore::seed_from_u64(seed)),
        }
    }
    pub fn range<T>(&self, range: impl SampleRange<T>) -> T 
    where T: SampleUniform + PartialOrd
    {
        let mut lock = self.rng.lock().unwrap();
        lock.random_range(range)
    }
    pub fn next<T>(&self) -> T
    where StandardUniform:  Distribution<T>
    {
        let mut lock = self.rng.lock().unwrap();
        lock.random()
    }
  
}

impl Default for RandomNumberGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn lock_test_range_bounds() {
        let mut rng = RandomNumberGenerator::new();
        for _ in 0..100000 {
            let n = rng.range(1..10);
            assert!(n >= 1);
            assert!(n < 10);
        }
    }
    
    #[test]
    fn lock_test_reproducibility() {
        let mut rng = (
            RandomNumberGenerator::seeded(1),
            RandomNumberGenerator::seeded(1),
        );
        (0..100000).for_each(|_| {
            assert_eq!(
                rng.0.range(u32::MIN..u32::MAX),
                rng.1.range(u32::MIN..u32::MAX),
            );
        });
    }
    
    #[test]
    fn lock_test_next_types() {
        let mut rng = RandomNumberGenerator::new();
        let _ : i32 = rng.next();
        let _ = rng.next::<f32>();
    }
    
    #[test]
    fn lock_test_float() {
        let mut rng = RandomNumberGenerator::new();
        for _ in 0..100000 {
            let n = rng.range(-5000.0f32..5000.0f32);
            assert!(n.is_finite());
            assert!(n >-5000.0);
            assert!(n < 5000.0);
        }
    }
}