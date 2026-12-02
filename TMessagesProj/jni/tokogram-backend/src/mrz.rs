//! Inference for the existing fixed MRZ model, adapted from Genann.

use std::sync::OnceLock;

pub(crate) const GLYPH_WIDTH: usize = 10;
pub(crate) const GLYPH_HEIGHT: usize = 15;
const INPUTS: usize = GLYPH_WIDTH * GLYPH_HEIGHT;
const HIDDEN: usize = 90;
const ALPHABET: &[u8; 37] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890<";
const OUTPUTS: usize = ALPHABET.len();
const HIDDEN_WEIGHTS: usize = (INPUTS + 1) * HIDDEN;
const MODEL_BYTES: usize = (HIDDEN_WEIGHTS + (HIDDEN + 1) * OUTPUTS) * 8;
const WEIGHTS: &[u8; MODEL_BYTES] = include_bytes!("secureid_ocr_nn.dat");
const LOOKUP_SIZE: usize = 4096;
const SIGMOID_MIN: f64 = -15.0;
const SIGMOID_INTERVAL: f64 = 30.0 / LOOKUP_SIZE as f64;

struct Model {
    weights: Vec<f64>,
    sigmoid: [f64; LOOKUP_SIZE],
}

static MODEL: OnceLock<Model> = OnceLock::new();

impl Model {
    fn from_embedded_weights() -> Self {
        let weights = WEIGHTS
            .chunks_exact(8)
            .map(|b| f64::from_le_bytes(b.try_into().expect("eight-byte weight")))
            .collect();
        let sigmoid = std::array::from_fn(|i| {
            let value = SIGMOID_MIN + SIGMOID_INTERVAL * i as f64;
            1.0 / (1.0 + (-value).exp())
        });
        Self { weights, sigmoid }
    }

    fn activation(&self, value: f64) -> f64 {
        let index = ((value - SIGMOID_MIN) / SIGMOID_INTERVAL + 0.5) as usize;
        self.sigmoid[index.min(LOOKUP_SIZE - 1)]
    }

    fn classify(&self, glyph: &[f64; INPUTS]) -> u8 {
        let (hidden_weights, output_weights) = self.weights.split_at(HIDDEN_WEIGHTS);
        let mut hidden = [0.0; HIDDEN];
        for (value, weights) in hidden
            .iter_mut()
            .zip(hidden_weights.chunks_exact(INPUTS + 1))
        {
            *value = self.activation(weighted_sum(weights, glyph));
        }

        let mut best_value = f64::NEG_INFINITY;
        let mut best_symbol = ALPHABET[0];
        for (&symbol, weights) in ALPHABET.iter().zip(output_weights.chunks_exact(HIDDEN + 1)) {
            let value = self.activation(weighted_sum(weights, &hidden));
            // A quantized sigmoid can tie. Keep the first symbol, as in Genann.
            if value > best_value {
                best_value = value;
                best_symbol = symbol;
            }
        }
        best_symbol
    }
}

fn weighted_sum(weights: &[f64], inputs: &[f64]) -> f64 {
    weights[1..]
        .iter()
        .zip(inputs)
        .fold(-weights[0], |sum, (&weight, &input)| sum + weight * input)
}

pub(crate) fn output_len(rows: usize, cols: usize) -> Option<usize> {
    rows.checked_mul(cols)?.checked_add(rows.checked_sub(1)?)
}

pub(crate) fn image_len(stride: usize, rows: usize, cols: usize) -> Option<usize> {
    let width = cols.checked_mul(GLYPH_WIDTH)?;
    if width == 0 || stride < width {
        return None;
    }
    let height = rows.checked_mul(GLYPH_HEIGHT)?;
    height
        .checked_sub(1)?
        .checked_mul(stride)?
        .checked_add(width)
}

pub(crate) fn recognize(
    pixels: &[u8],
    stride: usize,
    rows: usize,
    cols: usize,
    output: &mut [u8],
) -> bool {
    if !matches!(image_len(stride, rows, cols), Some(required) if pixels.len() >= required)
        || output_len(rows, cols) != Some(output.len())
    {
        return false;
    }

    let model = MODEL.get_or_init(Model::from_embedded_weights);
    let mut glyph = [0.0; INPUTS];
    for (row, output_row) in output.chunks_mut(cols + 1).enumerate() {
        let top = row * GLYPH_HEIGHT * stride;
        for (col, symbol) in output_row[..cols].iter_mut().enumerate() {
            let left = col * GLYPH_WIDTH;
            for (y, values) in glyph.chunks_exact_mut(GLYPH_WIDTH).enumerate() {
                let start = top + y * stride + left;
                for (value, &pixel) in values.iter_mut().zip(&pixels[start..start + GLYPH_WIDTH]) {
                    *value = f64::from(pixel) / 255.0;
                }
            }
            *symbol = model.classify(&glyph);
        }
        if output_row.len() > cols {
            output_row[cols] = b'\n';
        }
    }
    true
}

pub(crate) fn checksum(text: &[u16]) -> i32 {
    const WEIGHTS: [i32; 3] = [7, 3, 1];
    let sum = text
        .iter()
        .zip(WEIGHTS.into_iter().cycle())
        .fold(0_i32, |sum, (&c, weight)| {
            let value = match c {
                0x30..=0x39 => i32::from(c - 0x30),
                0x41..=0x5a => i32::from(c - 0x41) + 10,
                _ => 0,
            };
            sum.wrapping_add(value * weight)
        });
    sum % 10
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_glyph(pattern: usize, index: usize) -> u8 {
        let bright = match pattern {
            0 => false,
            1 => true,
            2 => return (index * 13 % 256) as u8,
            3 => [0, 1, 8, 9].contains(&(index % GLYPH_WIDTH)),
            4 => index < 20 || (60..80).contains(&index) || index > 130,
            _ => (index % GLYPH_WIDTH + index / GLYPH_WIDTH) % 2 == 1,
        };
        if bright {
            255
        } else {
            0
        }
    }

    #[test]
    fn embedded_model_has_finite_weights() {
        let model = MODEL.get_or_init(Model::from_embedded_weights);
        assert_eq!(model.weights.len(), MODEL_BYTES / 8);
        assert!(model.weights.iter().all(|weight| weight.is_finite()));
    }

    #[test]
    fn inference_matches_legacy_model_on_synthetic_tiles() {
        let model = MODEL.get_or_init(Model::from_embedded_weights);
        let result: Vec<_> = (0..6)
            .map(|pattern| {
                let glyph =
                    std::array::from_fn(|index| f64::from(sample_glyph(pattern, index)) / 255.0);
                model.classify(&glyph)
            })
            .collect();
        assert_eq!(result, b"<D1UED");
    }

    #[test]
    fn recognizes_two_rows_with_bitmap_padding() {
        let stride = 24;
        let mut frame = vec![73; stride * 2 * GLYPH_HEIGHT];
        for row in 0..2 {
            for col in 0..2 {
                for index in 0..INPUTS {
                    let x = col * GLYPH_WIDTH + index % GLYPH_WIDTH;
                    let y = row * GLYPH_HEIGHT + index / GLYPH_WIDTH;
                    frame[y * stride + x] = sample_glyph(row * 2 + col, index);
                }
            }
        }
        let mut result = [0; 5];
        assert!(recognize(&frame, stride, 2, 2, &mut result));
        assert_eq!(&result, b"<D\n1U");
    }

    #[test]
    fn final_row_does_not_require_trailing_padding() {
        let stride = 16;
        let len = image_len(stride, 1, 1).unwrap();
        let mut result = [0; 1];
        assert!(recognize(&vec![0; len], stride, 1, 1, &mut result));
        assert_eq!(&result, b"<");
    }

    #[test]
    fn mismatched_bitmap_geometry_leaves_output_unmodified() {
        let frame = [0; INPUTS];
        let mut output = [42; 1];
        assert!(!recognize(
            &frame[..INPUTS - 1],
            GLYPH_WIDTH,
            1,
            1,
            &mut output
        ));
        assert!(!recognize(&frame, GLYPH_WIDTH - 1, 1, 1, &mut output));
        assert!(!recognize(&frame, GLYPH_WIDTH, 1, 0, &mut output));
        assert_eq!(output, [42]);
    }

    #[test]
    fn invalid_rows_and_columns_are_rejected() {
        assert_eq!(output_len(0, 1), None);
        assert_eq!(output_len(2, usize::MAX), None);
        assert_eq!(image_len(usize::MAX, 2, 1), None);
        assert_eq!(image_len(usize::MAX, 1, usize::MAX), None);
    }

    #[test]
    fn mrz_check_digits_match_document_number_and_dates() {
        for (field, expected) in [
            ("L898902C3", 6),
            ("740812", 2),
            ("120415", 9),
            ("L898902C<", 3),
        ] {
            assert_eq!(
                checksum(&field.encode_utf16().collect::<Vec<_>>()),
                expected
            );
        }
    }

    #[test]
    fn unrecognized_utf16_units_are_zero_without_shifting_weights() {
        assert_eq!(checksum(&[]), 0);
        assert_eq!(checksum(&"A<1".encode_utf16().collect::<Vec<_>>()), 1);
        assert_eq!(checksum(&"A?1".encode_utf16().collect::<Vec<_>>()), 1);
        assert_eq!(checksum(&"A😀1".encode_utf16().collect::<Vec<_>>()), 7);
    }
}
