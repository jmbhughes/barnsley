//! a struct and associated methods for animations
//! 
//! An animation sequence takes `n` iterated function systems and `n-1` step counts.
//! Step counts indicate how many interpolations happen between a pair of IFSes. 
//! For example, if the `ifs_vec = vec![a, b, c];`
//! and `step_counts=vec![100, 200];` It would take 100 steps interpolating between `a` and `b` 
//! and `200` steps between `b` and `c`. 
//! 
use std::time::Duration;

use image::{codecs::gif::{GifEncoder, Repeat}, Delay, Frame, ImageError, RgbImage, buffer::ConvertBuffer};

use crate::{ifs::IFS, image::Image};

/// Representation of animation.
pub struct AnimationSequence {
    pub ifs_vec: Vec<IFS>,
    pub step_counts: Vec<usize>
}

impl AnimationSequence {
    fn determine_current_pair_index(&self, current_step: usize) -> usize {
        if current_step == 0 {
            return 0;
        }
        let mut pair_index = 0;
        let mut accumulator = 0;
        while accumulator < current_step {
            accumulator += self.step_counts.get(pair_index).expect("current_step exceeds total step count.");
            pair_index += 1;
        }
        pair_index - 1
    }

    fn determine_current_pct(&self, current_step: usize, pair_index: usize) -> f32{
        let mut current_pair = 0;
        let mut accumulator = 0;
        while current_pair < pair_index {
            accumulator += self.step_counts.get(current_pair).expect("current_step exceeds total step count.");
            current_pair += 1;
        }
        let this_pair_steps = current_step - accumulator;
        this_pair_steps as f32 / *self.step_counts.get(pair_index).unwrap() as f32
    }

    /// Total number of steps across every pair of IFSes.
    pub fn total_steps(&self) -> usize {
        self.step_counts.iter().sum()
    }

    /// The interpolated IFS at `current_step`, from `0` (the first IFS)
    /// to [`AnimationSequence::total_steps`] (the last IFS).
    /// ```rust
    /// use barnsley::{transform::AffineTransform, ifs::IFS, animation::AnimationSequence};
    ///
    /// let mut start = IFS::new();
    /// start.add_transform(AffineTransform::random().into());
    /// let mut end = IFS::new();
    /// end.add_transform(AffineTransform::random().into());
    ///
    /// let animation = AnimationSequence{ifs_vec: vec![start, end], step_counts: vec![10]};
    /// let halfway = animation.ifs_at_step(5);
    /// ```
    pub fn ifs_at_step(&self, current_step: usize) -> IFS {
        let pair_index = self.determine_current_pair_index(current_step);
        let start = self.ifs_vec.get(pair_index).unwrap();
        let end = self.ifs_vec.get(pair_index + 1).unwrap();
        start.morph(end, self.determine_current_pct(current_step, pair_index))
    }

    /// Animate to return only one image at a given `current_step`.
    /// ```rust
    /// use barnsley::{transform::AffineTransform, ifs::IFS, animation::AnimationSequence};
    /// 
    /// let mut start = IFS::new();
    /// start.add_transform(AffineTransform::random().into());
    /// 
    /// let mut middle = IFS::new();
    /// middle.add_transform(AffineTransform::random().into());
    /// 
    /// let mut end = IFS::new();
    /// end.add_transform(AffineTransform::random().into());
    /// 
    /// let animation = AnimationSequence{ifs_vec: vec![start, middle, end], step_counts: vec![10, 20]};
    /// let result = animation.animate_single_step(100, 100, 100, 100, 11);
    /// ```
    pub fn animate_single_step(&self, width: usize, height: usize, 
        num_iterations: usize, num_points: usize, current_step: usize) -> Image {
            let this_ifs = self.ifs_at_step(current_step);

            let mut this_image = Image::new(width, height);
            this_ifs.evaluate(&mut this_image, num_points, num_iterations);
            this_image
    }

    /// Animate all steps in an IFS to get a `Vec<Image>`.
    /// ```rust
    /// use barnsley::{transform::AffineTransform, ifs::IFS, animation::AnimationSequence};
    /// 
    /// let mut start = IFS::new();
    /// start.add_transform(AffineTransform::random().into());
    /// 
    /// let mut middle = IFS::new();
    /// middle.add_transform(AffineTransform::random().into());
    /// 
    /// let mut end = IFS::new();
    /// end.add_transform(AffineTransform::random().into());
    /// 
    /// let animation = AnimationSequence{ifs_vec: vec![start, middle, end], step_counts: vec![2, 3]};
    /// let movie = animation.animate(100, 100, 100, 100);
    /// ```
    pub fn animate(&self, width: usize, height: usize, num_iterations: usize, num_points: usize) -> Vec<Image> {
        let mut images = vec![];

        for pair_index in 0..self.ifs_vec.len()-1 {
            let num_steps_for_pair = *self.step_counts.get(pair_index).unwrap();

            let start = self.ifs_vec.get(pair_index).unwrap();
            let end = self.ifs_vec.get(pair_index + 1).unwrap();
            for step in 0..num_steps_for_pair{

                let this_ifs = start.morph(end, step as f32 / num_steps_for_pair as f32);

                let mut this_image = Image::new(width, height);
                this_ifs.evaluate(&mut this_image, num_points, num_iterations);

                images.insert(images.len(), this_image);
            }
        }
        images
    }
}

/// Encode `frames` as an animated GIF that loops forever, shown at `fps` frames per second.
///
/// All frames must be the same size. Returns the bytes of the GIF file.
/// ```rust
/// use barnsley::{transform::AffineTransform, ifs::IFS, animation::{AnimationSequence, encode_gif}};
///
/// let mut start = IFS::new();
/// start.add_transform(AffineTransform::random().into());
/// let mut end = IFS::new();
/// end.add_transform(AffineTransform::random().into());
///
/// let animation = AnimationSequence{ifs_vec: vec![start, end], step_counts: vec![4]};
/// let frames: Vec<_> = animation.animate(32, 32, 100, 100)
///     .iter()
///     .map(|image| image.to_rgb_image(1))
///     .collect();
/// let gif_bytes = encode_gif(&frames, 10.0).unwrap();
/// ```
pub fn encode_gif(frames: &[RgbImage], fps: f32) -> Result<Vec<u8>, ImageError> {
    let mut bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new_with_speed(&mut bytes, 10);
        encoder.set_repeat(Repeat::Infinite)?;
        let frame_ms = (1000.0 / fps.max(0.1)).round() as u64;
        let delay = Delay::from_saturating_duration(Duration::from_millis(frame_ms));
        for frame in frames {
            encoder.encode_frame(Frame::from_parts(frame.convert(), 0, 0, delay))?;
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use crate::{ifs::IFS, animation::{AnimationSequence, encode_gif}, transform::{AffineTransform, InverseJuliaTransform, LinearTransform, MoebiusTransform, Transform}};

    #[test]
    fn test_determine_current_pair_index() {
        let ifs1: IFS = IFS::new();
        let ifs2: IFS = IFS::new();
        let ifs3: IFS = IFS::new();
        let ifs4: IFS = IFS::new();

        let seq = AnimationSequence{ifs_vec: vec![ifs1, ifs2, ifs3, ifs4], 
            step_counts: vec![100, 200, 300]};

        assert_eq!(seq.determine_current_pair_index(30), 0);
        assert_eq!(seq.determine_current_pair_index(100), 0);
        assert_eq!(seq.determine_current_pair_index(101), 1);
        assert_eq!(seq.determine_current_pair_index(101), 1);
        assert_eq!(seq.determine_current_pair_index(305), 2);
    }

    #[test]
    fn test_determine_current_pct() {
        let ifs1: IFS = IFS::new();
        let ifs2: IFS = IFS::new();
        let ifs3: IFS = IFS::new();
        let ifs4: IFS = IFS::new();

        let seq = AnimationSequence{ifs_vec: vec![ifs1, ifs2, ifs3, ifs4], 
            step_counts: vec![100, 200, 300]};

        assert!((seq.determine_current_pct(30, 0) - 0.3).abs() < 0.01);
        assert!((seq.determine_current_pct(101, 1) - 1.0/200.0).abs() < 0.01);
        assert!((seq.determine_current_pct(201, 1) - 101.0/200.0).abs() < 0.01);
    }

    fn every_transform_ifs() -> IFS {
        let mut ifs = IFS::new();
        ifs.add_transform(LinearTransform::random().into());
        ifs.add_transform(AffineTransform::random().into());
        ifs.add_transform(MoebiusTransform::random().into());
        ifs.add_transform(InverseJuliaTransform::random().into());
        ifs
    }

    #[test]
    fn test_step_zero_is_start() {
        let start = every_transform_ifs();
        let end = every_transform_ifs();
        let seq = AnimationSequence{ifs_vec: vec![start.clone(), end.clone()], step_counts: vec![10]};
        assert_eq!(seq.total_steps(), 10);
        assert!(seq.ifs_at_step(0).transforms == start.transforms);
        assert!(seq.ifs_at_step(10).transforms == end.transforms);
    }

    #[test]
    fn test_morph_every_transform_type_halfway() {
        let start = every_transform_ifs();
        let end = every_transform_ifs();
        let mid = start.morph(&end, 0.5);
        assert_eq!(mid.len(), 4);
        for i in 0..4 {
            let (a, b, m) = (start.get_transform(i), end.get_transform(i), mid.get_transform(i));
            assert_eq!(a.index(), m.index());
            let close = |x: f32, y: f32, z: f32| ((x + y) / 2.0 - z).abs() < 1e-4;
            match (a, b, m) {
                (Transform::LinearTransform(a), Transform::LinearTransform(b), Transform::LinearTransform(m)) =>
                    assert!(close(a.a, b.a, m.a) && close(a.d, b.d, m.d) && close(a.weight, b.weight, m.weight)),
                (Transform::AffineTransform(a), Transform::AffineTransform(b), Transform::AffineTransform(m)) =>
                    assert!(close(a.a, b.a, m.a) && close(a.x_shift, b.x_shift, m.x_shift)),
                (Transform::MoebiusTransform(a), Transform::MoebiusTransform(b), Transform::MoebiusTransform(m)) =>
                    assert!(close(a.a.re, b.a.re, m.a.re) && close(a.d.im, b.d.im, m.d.im)),
                (Transform::InverseJuliaTransform(a), Transform::InverseJuliaTransform(b), Transform::InverseJuliaTransform(m)) =>
                    assert!(close(a.r, b.r, m.r) && close(a.theta, b.theta, m.theta)),
                _ => panic!("transform type changed during morph"),
            }
        }
    }

    #[test]
    fn test_encode_gif() {
        let seq = AnimationSequence{ifs_vec: vec![every_transform_ifs(), every_transform_ifs()], step_counts: vec![3]};
        let frames: Vec<_> = seq.animate(16, 16, 50, 50).iter().map(|image| image.to_rgb_image(1)).collect();
        assert_eq!(frames.len(), 3);
        let bytes = encode_gif(&frames, 12.0).unwrap();
        assert_eq!(&bytes[..6], b"GIF89a");
    }
}
