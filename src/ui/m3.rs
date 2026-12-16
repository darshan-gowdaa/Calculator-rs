//! Material 3 Expressive motion curves, shape tokens, state layers, and
//! Orion Store-inspired organic shape-morphing canvas geometry.
use gpui::{Animation, Bounds, PathBuilder, Pixels, RenderImage, Rgba, Styled, Window, point, px};
use image::{Frame, RgbaImage};
use std::{sync::Arc, time::Duration};

/// Sampled CSS `linear()` spring curve matching Material 3 Expressive specs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampledSpring {
    pub duration: Duration,
    samples: [f32; 25],
}

impl SampledSpring {
    /// Linearly interpolates uniformly spaced samples; non-finite values clamp to 0.
    pub fn position(self, progress: f32) -> f32 {
        if !progress.is_finite() {
            return 0.;
        }
        let progress = progress.clamp(0., 1.);
        if progress >= 1. {
            return 1.;
        }
        let position = progress * 24.;
        let index = position.floor() as usize;
        let fraction = position - index as f32;
        self.samples[index] + (self.samples[index + 1] - self.samples[index]) * fraction
    }

    /// Linear GPUI animation spanning `self.duration`. Evaluate `self.position(t)`
    /// inside the animator closure so spatial overshoot (> 1.0) never triggers
    /// GPUI's `debug_assert!((0.0..=1.0).contains(&delta))` in `with_easing`.
    pub fn animation(self) -> Animation {
        Animation::new(self.duration)
    }
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "complete M3 Expressive motion token set")
)]
pub const FAST_SPATIAL: SampledSpring = SampledSpring {
    duration: Duration::from_millis(425),
    samples: [
        0.0, 0.102, 0.323, 0.57, 0.784, 0.942, 1.039, 1.085, 1.094, 1.082, 1.06, 1.037, 1.018,
        1.004, 0.995, 0.992, 0.991, 0.992, 0.995, 0.997, 0.999, 1.0, 1.001, 1.001, 1.0,
    ],
};

pub const DEFAULT_SPATIAL: SampledSpring = SampledSpring {
    duration: Duration::from_millis(450),
    samples: [
        0.0, 0.055, 0.18, 0.332, 0.483, 0.619, 0.733, 0.823, 0.891, 0.94, 0.973, 0.994, 1.007,
        1.013, 1.015, 1.015, 1.013, 1.011, 1.009, 1.006, 1.005, 1.003, 1.002, 1.001, 1.0,
    ],
};

pub const SLOW_SPATIAL: SampledSpring = SampledSpring {
    duration: Duration::from_millis(625),
    samples: [
        0.0, 0.056, 0.182, 0.335, 0.488, 0.624, 0.738, 0.827, 0.895, 0.943, 0.975, 0.996, 1.007,
        1.013, 1.015, 1.015, 1.013, 1.011, 1.008, 1.006, 1.004, 1.003, 1.002, 1.001, 1.0,
    ],
};

#[expect(dead_code, reason = "complete M3 Expressive motion token set")]
pub const FAST_EFFECTS: SampledSpring = SampledSpring {
    duration: Duration::from_millis(175),
    samples: [
        0.0, 0.075, 0.227, 0.39, 0.537, 0.657, 0.751, 0.822, 0.874, 0.912, 0.939, 0.958, 0.971,
        0.98, 0.987, 0.991, 0.994, 0.996, 0.997, 0.998, 0.999, 0.999, 0.999, 1.0, 1.0,
    ],
};

#[expect(dead_code, reason = "complete M3 Expressive motion token set")]
pub const DEFAULT_EFFECTS: SampledSpring = SampledSpring {
    duration: Duration::from_millis(250),
    samples: [
        0.0, 0.066, 0.203, 0.355, 0.496, 0.616, 0.713, 0.788, 0.845, 0.888, 0.92, 0.943, 0.96,
        0.971, 0.98, 0.986, 0.99, 0.993, 0.995, 0.997, 0.998, 0.998, 0.999, 0.999, 1.0,
    ],
};

#[expect(dead_code, reason = "complete M3 Expressive motion token set")]
pub const SLOW_EFFECTS: SampledSpring = SampledSpring {
    duration: Duration::from_millis(350),
    samples: [
        0.0, 0.065, 0.2, 0.351, 0.491, 0.611, 0.708, 0.783, 0.841, 0.885, 0.917, 0.941, 0.958,
        0.97, 0.979, 0.985, 0.99, 0.993, 0.995, 0.997, 0.998, 0.998, 0.999, 0.999, 1.0,
    ],
};

// Material 3 / M3 Expressive corner scale (dp).
#[expect(dead_code, reason = "complete M3 Expressive shape scale")]
pub const RADIUS_SMALL: Pixels = px(8.);
#[expect(dead_code, reason = "complete M3 Expressive shape scale")]
pub const RADIUS_MEDIUM: Pixels = px(12.);
pub const RADIUS_LARGE: Pixels = px(16.);
#[expect(dead_code, reason = "complete M3 Expressive shape scale")]
pub const RADIUS_LARGE_INCREASED: Pixels = px(20.);
pub const RADIUS_EXTRA_LARGE: Pixels = px(28.);
pub const RADIUS_FULL: Pixels = px(1000.);

pub const TILE_RADIUS: Pixels = px(24.);
pub const TILE_INNER_RADIUS: Pixels = px(6.);

/// Outside corners for an item at `index` inside a vertical connected group of `count`.
pub fn list_corners(index: usize, count: usize) -> [bool; 4] {
    let first = index == 0;
    let last = index + 1 >= count;
    [first, first, last, last]
}

/// Outside corners for an item at `index` inside a horizontal segmented group of `count`.
pub fn row_corners(index: usize, count: usize) -> [bool; 4] {
    let first = index == 0;
    let last = index + 1 >= count;
    [first, last, last, first]
}

/// Apply M3 Expressive connected-group corners (24px outer, 6px inner, or pill when `selected`).
pub fn tile_corners<E: Styled>(element: E, outer: [bool; 4], selected: bool) -> E {
    if selected {
        return element.rounded(RADIUS_LARGE);
    }
    let r = |outside: bool| {
        if outside {
            TILE_RADIUS
        } else {
            TILE_INNER_RADIUS
        }
    };
    element
        .rounded_tl(r(outer[0]))
        .rounded_tr(r(outer[1]))
        .rounded_br(r(outer[2]))
        .rounded_bl(r(outer[3]))
}

// M3 state layer opacities.
pub const HOVER: f32 = 0.08;
pub const PRESS: f32 = 0.12;

/// Source-over alpha composite of `content` at `opacity` onto `container`.
pub fn layer(container: Rgba, content: Rgba, opacity: f32) -> Rgba {
    let top = content.a * opacity.clamp(0., 1.);
    let a = top + container.a * (1. - top);
    if a <= 0. {
        return Rgba {
            r: 0.,
            g: 0.,
            b: 0.,
            a: 0.,
        };
    }
    let mix = |x: f32, y: f32| (x * top + y * container.a * (1. - top)) / a;
    Rgba {
        r: mix(content.r, container.r),
        g: mix(content.g, container.g),
        b: mix(content.b, container.b),
        a,
    }
}

pub fn hovered(container: Rgba, content: Rgba) -> Rgba {
    layer(container, content, HOVER)
}

pub fn pressed(container: Rgba, content: Rgba) -> Rgba {
    layer(container, content, PRESS)
}

/// Orion Store `MaterialShapes`-inspired polar shapes for live morphing blobs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlobShape {
    Circle,
    Cookie12,
    SoftBurst,
    Flower,
    Cookie9,
}

impl BlobShape {
    pub const HERO_CYCLE: [Self; 5] = [
        Self::Cookie12,
        Self::SoftBurst,
        Self::Flower,
        Self::Cookie9,
        Self::Circle,
    ];

    fn radius_at(self, theta: f32) -> f32 {
        match self {
            Self::Circle => 0.92,
            Self::Cookie12 => 0.87 + 0.09 * (12.0 * theta).cos(),
            Self::SoftBurst => 0.84 + 0.13 * (8.0 * theta).cos(),
            Self::Flower => 0.83 + 0.14 * (6.0 * theta).cos().abs(),
            Self::Cookie9 => 0.87 + 0.095 * (9.0 * theta).cos(),
        }
    }
}

/// Returns the pair of shapes and local progress `[0.0, 1.0]` for a normalized cycle phase.
pub fn morph_shape_at(phase: f32) -> (BlobShape, BlobShape, f32) {
    let cycle = BlobShape::HERO_CYCLE;
    let wrapped = phase.rem_euclid(1.0);
    let scaled = wrapped * cycle.len() as f32;
    let index = (scaled.floor() as usize) % cycle.len();
    let local = scaled - scaled.floor();
    let from = cycle[index];
    let to = cycle[(index + 1) % cycle.len()];
    let eased = SLOW_SPATIAL.position((local * 1.35).clamp(0.0, 1.0));
    (from, to, eased)
}

/// Pre-renders `count` square premultiplied-BGRA avatar frames clipped inside the morphing
/// `HERO_CYCLE` spinner shape while keeping the portrait itself upright.
pub fn bake_morph_avatar_frames(
    source: &RgbaImage,
    count: usize,
    size: u32,
) -> Vec<Arc<RenderImage>> {
    let resized =
        image::imageops::resize(source, size, size, image::imageops::FilterType::CatmullRom);
    let count = count.max(1);
    let half = size as f32 * 0.5;
    let feather = 1.6 / half;
    let raw = resized.as_raw();
    (0..count)
        .map(|k| {
            let phase = k as f32 / count as f32;
            let (from, to, t) = morph_shape_at(phase);
            let rot = phase * std::f32::consts::TAU * 0.5;
            let mut bgra = RgbaImage::new(size, size);
            let out = bgra.as_flat_samples_mut().samples;
            for y in 0..size {
                let dy = (y as f32 + 0.5 - half) / half;
                for x in 0..size {
                    let dx = (x as f32 + 0.5 - half) / half;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let idx = ((y * size + x) * 4) as usize;
                    if dist > 1.0 {
                        continue;
                    }
                    let theta = dy.atan2(dx) - rot;
                    let r0 = from.radius_at(theta);
                    let r1 = to.radius_at(theta);
                    let limit = r0 + (r1 - r0) * t;
                    let edge = ((limit - dist) / feather + 0.5).clamp(0.0, 1.0);
                    if edge <= 0.0 {
                        continue;
                    }
                    let sr = raw[idx] as f32;
                    let sg = raw[idx + 1] as f32;
                    let sb = raw[idx + 2] as f32;
                    let sa = (raw[idx + 3] as f32 / 255.0) * edge;
                    out[idx] = (sb * sa).round() as u8;
                    out[idx + 1] = (sg * sa).round() as u8;
                    out[idx + 2] = (sr * sa).round() as u8;
                    out[idx + 3] = (sa * 255.0).round() as u8;
                }
            }
            Arc::new(RenderImage::new([Frame::new(bgra)]))
        })
        .collect()
}

/// Paint a smoothly morphed organic M3 Expressive blob between `from` and `to` at `progress`.
pub fn paint_morph_blob(
    bounds: Bounds<Pixels>,
    from: BlobShape,
    to: BlobShape,
    progress: f32,
    rotation_rad: f32,
    color: Rgba,
    window: &mut Window,
) {
    const STEPS: usize = 96;
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
    let rx = f32::from(bounds.size.width) * 0.5;
    let ry = f32::from(bounds.size.height) * 0.5;
    let t = progress;
    let mut path = PathBuilder::fill();
    for i in 0..STEPS {
        let theta = (i as f32 / STEPS as f32) * std::f32::consts::TAU;
        let r0 = from.radius_at(theta);
        let r1 = to.radius_at(theta);
        let r = r0 + (r1 - r0) * t;
        let angle = theta + rotation_rad;
        let pt = point(px(cx + rx * r * angle.cos()), px(cy + ry * r * angle.sin()));
        if i == 0 {
            path.move_to(pt);
        } else {
            path.line_to(pt);
        }
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_springs_overshoot_and_settle_at_one() {
        for spring in [FAST_SPATIAL, DEFAULT_SPATIAL, SLOW_SPATIAL] {
            assert_eq!(spring.position(f32::NAN), 0.);
            assert_eq!(spring.position(-0.5), 0.);
            assert_eq!(spring.position(1.), 1.);
            assert_eq!(spring.position(1.5), 1.);
            assert!((0..=100).any(|i| spring.position(i as f32 / 100.) > 1.01));
        }
    }

    #[test]
    fn list_and_row_corners_round_outer_ends() {
        assert_eq!(list_corners(0, 1), [true; 4]);
        assert_eq!(list_corners(0, 3), [true, true, false, false]);
        assert_eq!(list_corners(1, 3), [false; 4]);
        assert_eq!(list_corners(2, 3), [false, false, true, true]);
        assert_eq!(row_corners(0, 2), [true, false, false, true]);
        assert_eq!(row_corners(1, 2), [false, true, true, false]);
    }

    #[test]
    fn morph_avatar_masks_center_opaque_and_corners_transparent() {
        let src = RgbaImage::from_pixel(32, 32, image::Rgba([20, 120, 220, 255]));
        let frames = bake_morph_avatar_frames(&src, 4, 32);
        assert_eq!(frames.len(), 4);
        let bytes = frames[0].as_bytes(0).unwrap();
        let corner_alpha = bytes[3];
        let center_idx = ((16 * 32 + 16) * 4) as usize;
        assert_eq!(corner_alpha, 0);
        assert_eq!(bytes[center_idx + 3], 255);
        assert!(bytes[center_idx] > bytes[center_idx + 2]);
    }
}
