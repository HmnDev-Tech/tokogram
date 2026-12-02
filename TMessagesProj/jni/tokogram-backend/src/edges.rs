//! MRZ edge extraction and line voting. Canny stages adapted from FAST-EDGE.

use std::f64::consts::{PI, SQRT_2};

pub(crate) const MAX_DIMENSION: usize = 512;
const BORDER: usize = 3;
const ANGLES: usize = 180;
const NEIGHBOURHOOD: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Line {
    pub theta: f64,
    pub r: f64,
}

pub(crate) fn find_lines(image: &[u8], width: usize, height: usize, threshold: u32) -> Vec<Line> {
    vote_for_lines(&canny(image, width, height), width, threshold)
}

fn canny(image: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut edges = vec![0; image.len()];
    if width <= BORDER * 2 || height <= BORDER * 2 {
        return edges;
    }

    // Use one word per pixel for the Sobel magnitude and direction.
    let mut gradient = vec![0_u16; image.len()];
    for (y, row) in gradient
        .chunks_exact_mut(width)
        .enumerate()
        .skip(BORDER)
        .take(height - BORDER * 2)
    {
        let above = &image[(y - 1) * width..y * width];
        let current = &image[y * width..(y + 1) * width];
        let below = &image[(y + 1) * width..(y + 2) * width];
        for (x, value) in row
            .iter_mut()
            .enumerate()
            .skip(BORDER)
            .take(width - BORDER * 2)
        {
            let gx = 2 * (i32::from(current[x + 1]) - i32::from(current[x - 1]))
                + i32::from(above[x + 1])
                + i32::from(below[x + 1])
                - i32::from(above[x - 1])
                - i32::from(below[x - 1]);
            let gy = 2 * (i32::from(above[x]) - i32::from(below[x]))
                + i32::from(above[x - 1])
                + i32::from(above[x + 1])
                - i32::from(below[x - 1])
                - i32::from(below[x + 1]);
            let magnitude = f64::from(gx * gx + gy * gy).sqrt() as u16;
            *value = magnitude << 2 | direction(gx, gy);
        }
    }

    let mut histogram = [0_usize; 256];
    for y in BORDER..height - BORDER {
        for x in BORDER..width - BORDER {
            let index = y * width + x;
            let packed = gradient[index];
            let magnitude = packed >> 2;
            let offset = match packed & 3 {
                0 => width,
                1 => width + 1,
                2 => 1,
                _ => width - 1,
            };
            if magnitude > gradient[index - offset] >> 2
                && magnitude > gradient[index + offset] >> 2
            {
                let level = magnitude.min(255) as u8;
                edges[index] = level;
                histogram[usize::from(level)] += 1;
            }
        }
    }
    drop(gradient);

    let Some(first_edge) = (1..256).find(|&level| histogram[level] != 0) else {
        return edges;
    };
    let mut high = 255;
    let mut count = 0;
    let cutoff = histogram.iter().sum::<usize>() / 10;
    while count < cutoff {
        count += histogram[high];
        high -= 1;
    }
    let low = (high + first_edge) * 4 / 5;
    trace_candidates(&edges, width, height, high.max(1), low.max(1))
}

fn direction(gx: i32, gy: i32) -> u16 {
    if gx == 0 {
        return 2;
    }
    // Preserve the original float division and the boundaries between sectors.
    let slope = f64::from(gy as f32 / gx as f32);
    if slope.abs() > 2.41421356237 {
        0
    } else if slope < -0.414213562373 {
        1
    } else if slope > 0.414213562373 {
        3
    } else {
        2
    }
}

fn trace_candidates(edges: &[u8], width: usize, height: usize, high: usize, low: usize) -> Vec<u8> {
    let mut result = vec![0; edges.len()];
    // The original recursive trace followed the first unvisited neighbour.
    // Continue along that same path with constant stack space.
    for (start, &level) in edges.iter().enumerate() {
        if usize::from(level) < high || result[start] != 0 {
            continue;
        }
        let mut current = start;
        loop {
            result[current] = 255;
            let row = current / width;
            let column = current % width;
            let next = (row.saturating_sub(1)..=(row + 1).min(height - 1))
                .flat_map(|y| {
                    (column.saturating_sub(1)..=(column + 1).min(width - 1))
                        .map(move |x| y * width + x)
                })
                .find(|&index| result[index] == 0 && usize::from(edges[index]) >= low);
            let Some(index) = next else {
                break;
            };
            current = index;
        }
    }
    result
}

fn vote_for_lines(edges: &[u8], width: usize, threshold: u32) -> Vec<Line> {
    if edges.iter().all(|&edge| edge == 0) {
        return Vec::new();
    }
    let height = edges.len() / width;
    let radius_origin = (SQRT_2 * height.max(width) as f64) as usize / 2;
    let bins = radius_origin * 2;
    if bins <= NEIGHBOURHOOD * 2 {
        return Vec::new();
    }
    let step = PI / ANGLES as f64;
    let theta: [f64; ANGLES] = std::array::from_fn(|i| i as f64 * step);
    let relevant =
        theta.map(|t| (t > PI * 0.4 && t < PI * 0.6) || !(PI * 0.1..=PI * 0.9).contains(&t));

    // The caller only uses approximately horizontal and vertical lines.
    // Keep neighbouring angle bins too, so local peak selection is identical.
    let angles: Vec<_> = (0..ANGLES)
        .filter(|&angle| {
            (0..=NEIGHBOURHOOD * 2).any(|i| relevant[(angle + ANGLES + i - NEIGHBOURHOOD) % ANGLES])
        })
        .map(|angle| (angle, theta[angle].sin(), theta[angle].cos()))
        .collect();

    let mut accumulator = vec![0_u32; ANGLES * bins];
    let mut y_offsets = vec![0.0; angles.len()];
    for (y, row) in edges.chunks_exact(width).enumerate() {
        if !row.contains(&255) {
            continue;
        }
        let dy = y as f64 - (height / 2) as f64;
        for (value, &(_, sine, _)) in y_offsets.iter_mut().zip(&angles) {
            *value = dy * sine;
        }
        for (x, &edge) in row.iter().enumerate() {
            if edge == 0 {
                continue;
            }
            let dx = x as f64 - (width / 2) as f64;
            for (&(angle, _, cosine), offset) in angles.iter().zip(&y_offsets) {
                let distance = (dx * cosine + offset) as isize + radius_origin as isize;
                if (0..bins as isize).contains(&distance) {
                    accumulator[angle * bins + distance as usize] += 1;
                }
            }
        }
    }

    let mut lines = Vec::new();
    for (angle, &is_relevant) in relevant.iter().enumerate() {
        if !is_relevant {
            continue;
        }
        for r in NEIGHBOURHOOD..bins - NEIGHBOURHOOD {
            let peak = accumulator[angle * bins + r];
            if peak <= threshold {
                continue;
            }
            let local_peak = (0..=NEIGHBOURHOOD * 2).all(|i| {
                let t = (angle + ANGLES + i - NEIGHBOURHOOD) % ANGLES;
                let first = t * bins + r - NEIGHBOURHOOD;
                accumulator[first..=first + NEIGHBOURHOOD * 2]
                    .iter()
                    .all(|&value| value <= peak)
            });
            if local_peak {
                lines.push(Line {
                    theta: theta[angle],
                    r: r as f64 - radius_origin as f64,
                });
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_edges(width: usize, height: usize) -> Vec<u8> {
        let mut image = vec![0; width * height];
        for x in 7..width - 7 {
            image[8 * width + x] = 255;
            image[(height - 7) * width + x] = 255;
        }
        for y in 6..height - 6 {
            image[y * width + 14] = 255;
            image[y * width + width - 11] = 255;
        }
        image
    }

    fn full_angle_vote(edges: &[u8], width: usize, threshold: u32) -> Vec<Line> {
        let height = edges.len() / width;
        let origin = (SQRT_2 * height.max(width) as f64) as usize / 2;
        let bins = 2 * origin;
        let step = PI / ANGLES as f64;
        let angles: [(f64, f64, f64); ANGLES] = std::array::from_fn(|angle| {
            let theta = angle as f64 * step;
            (theta, theta.sin(), theta.cos())
        });
        let mut votes = vec![0_u32; bins * ANGLES];
        for x in 0..width {
            for y in 0..height {
                if edges[y * width + x] == 0 {
                    continue;
                }
                let dx = x as f64 - (width / 2) as f64;
                let dy = y as f64 - (height / 2) as f64;
                for (index, &(_, sine, cosine)) in angles.iter().enumerate() {
                    let r = (dx * cosine + dy * sine) as isize + origin as isize;
                    if (0..bins as isize).contains(&r) {
                        votes[index * bins + r as usize] += 1;
                    }
                }
            }
        }
        let mut result = Vec::new();
        for (angle, &(theta, _, _)) in angles.iter().enumerate() {
            if !((theta > PI * 0.4 && theta < PI * 0.6) || !(PI * 0.1..=PI * 0.9).contains(&theta))
            {
                continue;
            }
            for bin in NEIGHBOURHOOD..bins - NEIGHBOURHOOD {
                let value = votes[angle * bins + bin];
                if value <= threshold {
                    continue;
                }
                let larger_neighbour = (-4..=4).any(|dt| {
                    (-4..=4).any(|dr| {
                        let t = (angle as isize + dt).rem_euclid(ANGLES as isize) as usize;
                        let r = (bin as isize + dr) as usize;
                        votes[t * bins + r] > value
                    })
                });
                if !larger_neighbour {
                    result.push(Line {
                        theta,
                        r: bin as f64 - origin as f64,
                    });
                }
            }
        }
        result
    }

    #[test]
    fn flat_images_have_no_edges_or_lines() {
        for value in [0, 127, 255] {
            let input = vec![value; 32 * 16];
            assert!(canny(&input, 32, 16).iter().all(|&value| value == 0));
            assert!(find_lines(&input, 32, 16, 1).is_empty());
        }
    }

    #[test]
    fn frames_smaller_than_the_gradient_window_are_empty() {
        for (width, height) in [(1, 1), (1, 80), (80, 1), (6, 8), (8, 6)] {
            assert!(find_lines(&vec![255; width * height], width, height, 1).is_empty());
        }
    }

    #[test]
    fn sobel_direction_preserves_original_sectors() {
        assert_eq!(
            [(0, 1), (1, 0), (1, 1), (1, -1), (1, 3), (-1, 3)].map(|(x, y)| direction(x, y)),
            [2, 2, 3, 1, 0, 0]
        );
    }

    #[test]
    fn hysteresis_preserves_first_unvisited_neighbour() {
        let edges = [0, 0, 0, 0, 0, 200, 250, 200, 0, 0, 0, 0];
        let result = trace_candidates(&edges, 4, 3, 245, 199);
        assert_eq!(result, [0, 0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn hysteresis_accepts_thresholds_above_a_byte() {
        let edges = [0, 0, 0, 0, 0, 200, 255, 180, 0, 0, 0, 0];
        let result = trace_candidates(&edges, 4, 3, 254, 407);
        assert_eq!(result, [0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_long_edge_is_traced_without_recursion() {
        let size = 512 * 512;
        let mut edges = vec![16; size];
        edges[size - 1] = 32;
        let result = trace_candidates(&edges, 512, 512, 32, 16);
        assert!(result.iter().filter(|&&value| value != 0).count() > 10_000);
    }

    #[test]
    fn limited_angle_voting_preserves_full_vote_peaks() {
        for (width, height) in [(168, 131), (147, 256), (512, 321)] {
            let image = sample_edges(width, height);
            let optimized = vote_for_lines(&image, width, 90);
            assert!(!optimized.is_empty());
            assert_eq!(optimized, full_angle_vote(&image, width, 90));
        }
    }

    #[test]
    fn threshold_is_strictly_greater_than_the_vote_count() {
        let mut image = vec![0; 128 * 128];
        image[64 * 128..65 * 128].fill(255);
        assert!(vote_for_lines(&image, 128, 128).is_empty());
        assert!(vote_for_lines(&image, 128, 127)
            .iter()
            .any(|line| (line.theta - PI / 2.0).abs() < f64::EPSILON));
    }

    #[test]
    #[ignore = "timing comparison for an idle runner"]
    fn compare_hough_timings() {
        use std::hint::black_box;
        use std::time::Instant;

        let image = sample_edges(512, 384);
        let start = Instant::now();
        for _ in 0..30 {
            black_box(full_angle_vote(black_box(&image), 512, 100));
        }
        let reference = start.elapsed();
        let start = Instant::now();
        for _ in 0..30 {
            black_box(vote_for_lines(black_box(&image), 512, 100));
        }
        eprintln!("512x384 synthetic edge maps, 30 frames: full-angle reference {reference:?}, reduced-angle implementation {:?}", start.elapsed());
    }
}
