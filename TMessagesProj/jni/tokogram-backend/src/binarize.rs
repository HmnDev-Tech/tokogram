//! Adaptive thresholding for document character extraction.

const TILE_SIZE: usize = 120;

pub(crate) fn required_len(
    width: usize,
    height: usize,
    stride: usize,
    bpp: usize,
) -> Option<usize> {
    let row_bytes = width.checked_mul(bpp)?;
    if row_bytes == 0 || stride < row_bytes {
        return None;
    }
    let len = height
        .checked_sub(1)?
        .checked_mul(stride)?
        .checked_add(row_bytes)?;
    (len <= isize::MAX as usize).then_some(len)
}

pub(crate) fn binarize(
    rgba: &[u8],
    alpha: &mut [u8],
    width: usize,
    height: usize,
    rgba_stride: usize,
    alpha_stride: usize,
) {
    for top in (0..height).step_by(TILE_SIZE) {
        let bottom = (top + TILE_SIZE).min(height);
        for left in (0..width).step_by(TILE_SIZE) {
            let right = (left + TILE_SIZE).min(width);
            let mut histogram = [0_u32; 256];
            let mut intensity_sum = 0;
            for y in top..bottom {
                let start = y * rgba_stride;
                let row = &rgba[start + left * 4..start + right * 4];
                for pixel in row.chunks_exact(4) {
                    let gray =
                        (u32::from(pixel[0]) + u32::from(pixel[1]) + u32::from(pixel[2])) / 3;
                    histogram[gray as usize] += 1;
                    intensity_sum += gray;
                }
            }
            let limit = threshold(
                &histogram,
                ((right - left) * (bottom - top)) as u32,
                intensity_sum,
            );
            for y in top..bottom {
                let src = &rgba[y * rgba_stride + left * 4..y * rgba_stride + right * 4];
                let dst = &mut alpha[y * alpha_stride + left..y * alpha_stride + right];
                for (pixel, out) in src.chunks_exact(4).zip(dst) {
                    *out = if pixel[0] < limit && pixel[1] < limit && pixel[2] < limit {
                        255
                    } else {
                        0
                    };
                }
            }
        }
    }
}

fn threshold(histogram: &[u32; 256], total: u32, intensity_sum: u32) -> u8 {
    let mut threshold = 0;
    let mut best = 0.0;
    let mut count = 0;
    let mut sum = 0;
    for (level, &frequency) in histogram[..255].iter().enumerate() {
        count += frequency;
        sum += level as u32 * frequency;
        if count == 0 || count == total {
            continue;
        }
        let p = f64::from(count) / f64::from(total);
        let difference = f64::from(sum) / f64::from(count)
            - f64::from(intensity_sum - sum) / f64::from(total - count);
        let variance = p * (1.0 - p) * difference * difference;
        if variance > best {
            best = variance;
            threshold = level as u8;
        }
    }
    threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tile_uses_its_own_histogram() {
        let width = 124;
        let mut src = vec![0; width * 4];
        for (x, pixel) in src.chunks_exact_mut(4).enumerate() {
            let intensity = match x {
                0 => 10,
                1..=39 => 30,
                40..=119 => 230,
                120 => 90,
                121 => 110,
                _ => 240,
            };
            pixel.copy_from_slice(&[intensity, intensity, intensity, 255]);
        }
        let mut dst = vec![0; width];
        binarize(&src, &mut dst, width, 1, width * 4, width);
        assert_eq!(
            dst.iter()
                .enumerate()
                .filter_map(|(x, &alpha)| (alpha == 255).then_some(x))
                .collect::<Vec<_>>(),
            [0, 120]
        );
    }

    #[test]
    fn keeps_stride_padding_and_ignores_source_alpha() {
        let row = [
            10, 10, 10, 0, 25, 25, 25, 255, 220, 220, 220, 20, 1, 2, 3, 4,
        ];
        let input = [row, row].concat();
        let mut output = [71; 8];
        binarize(&input, &mut output, 3, 2, 16, 4);
        assert_eq!(output, [255, 0, 0, 71, 255, 0, 0, 71]);
    }

    #[test]
    fn requires_all_three_channels_to_be_below_threshold() {
        let src = [
            10, 10, 10, 255, 40, 0, 0, 255, 30, 30, 30, 255, 220, 220, 220, 255,
        ];
        let mut output = [0; 4];
        binarize(&src, &mut output, 4, 1, 16, 4);
        assert_eq!(output, [255, 0, 0, 0]);
    }

    #[test]
    fn uniform_tiles_have_no_foreground_pixels() {
        let mut output = [255; 16];
        binarize(&[95; 64], &mut output, 4, 4, 16, 4);
        assert_eq!(output, [0; 16]);
    }

    #[test]
    fn stride_bounds_exclude_unused_final_padding() {
        assert_eq!(required_len(3, 2, 16, 4), Some(28));
        assert_eq!(required_len(3, 2, 11, 4), None);
        assert_eq!(required_len(3, 0, 16, 4), None);
        assert_eq!(required_len(usize::MAX, 2, 16, 4), None);
    }
}
