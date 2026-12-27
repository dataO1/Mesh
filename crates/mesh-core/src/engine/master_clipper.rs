//! Master safety clipper
//!
//! Last stage of the master chain, after the limiter. The limiter keeps the
//! signal below its ceiling, so this never acts in normal use. It guarantees
//! that nothing above full scale (or not a number) reaches the sound card.

use crate::types::StereoBuffer;

/// Hard clamp at 0 dBFS
#[derive(Debug, Default)]
pub struct MasterClipper;

impl MasterClipper {
    pub fn new() -> Self {
        Self
    }

    /// Process a stereo buffer in place
    pub fn process(&mut self, buffer: &mut StereoBuffer) {
        let clamp = |s: f32| if s.is_nan() { 0.0 } else { s.clamp(-1.0, 1.0) };
        for sample in buffer.iter_mut() {
            sample.left = clamp(sample.left);
            sample.right = clamp(sample.right);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::StereoSample;

    #[test]
    fn passes_up_to_full_scale_and_clamps_the_rest() {
        let mut buf = StereoBuffer::from_vec(vec![
            StereoSample::new(1.0, -1.0),
            StereoSample::new(0.3, -0.7),
            StereoSample::new(1.5, -9.0),
            StereoSample::new(f32::NAN, f32::INFINITY),
        ]);
        MasterClipper::new().process(&mut buf);
        let out: Vec<_> = buf.iter().map(|s| (s.left, s.right)).collect();
        assert_eq!(out, [(1.0, -1.0), (0.3, -0.7), (1.0, -1.0), (0.0, 1.0)]);
    }
}
