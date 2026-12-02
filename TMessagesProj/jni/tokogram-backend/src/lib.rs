mod binarize;
mod edges;
mod mrz;

use std::ffi::c_void;
use std::slice;

use edges::Line;

type LinesCallback = unsafe extern "C" fn(*mut c_void, *const Line, usize);

/// # Safety
/// The caller keeps the grayscale image readable for this call. The callback
/// consumes the borrowed line slice before returning.
#[no_mangle]
pub unsafe extern "C" fn tokogram_mrz_find_lines(
    gray: *const u8,
    width: usize,
    height: usize,
    threshold: u32,
    context: *mut c_void,
    callback: Option<LinesCallback>,
) {
    let Some(send) = callback else {
        return;
    };
    if gray.is_null()
        || width == 0
        || height == 0
        || width > edges::MAX_DIMENSION
        || height > edges::MAX_DIMENSION
    {
        return;
    }
    // The dimensions are bounded and the caller supplies width * height bytes.
    let image = unsafe { slice::from_raw_parts(gray, width * height) };
    let lines = edges::find_lines(image, width, height, threshold);
    if !lines.is_empty() {
        unsafe { send(context, lines.as_ptr(), lines.len()) };
    }
}

/// # Safety
/// The caller supplies distinct bitmaps whose rows are valid for the given strides.
#[no_mangle]
pub unsafe extern "C" fn tokogram_mrz_binarize(
    rgba: *const u8,
    alpha: *mut u8,
    width: usize,
    height: usize,
    rgba_stride: usize,
    alpha_stride: usize,
) -> bool {
    let Some(rgba_len) = binarize::required_len(width, height, rgba_stride, 4) else {
        return false;
    };
    let Some(alpha_len) = binarize::required_len(width, height, alpha_stride, 1) else {
        return false;
    };
    if rgba.is_null() || alpha.is_null() {
        return false;
    }
    let rgba = unsafe { slice::from_raw_parts(rgba, rgba_len) };
    let alpha = unsafe { slice::from_raw_parts_mut(alpha, alpha_len) };
    binarize::binarize(rgba, alpha, width, height, rgba_stride, alpha_stride);
    true
}

/// # Safety
/// The input and output pointers refer to separate buffers of the given lengths.
#[no_mangle]
pub unsafe extern "C" fn tokogram_mrz_recognize(
    pixels: *const u8,
    pixels_len: usize,
    stride: usize,
    rows: usize,
    cols: usize,
    output: *mut u8,
    output_len: usize,
) -> bool {
    if pixels.is_null()
        || output.is_null()
        || pixels_len > isize::MAX as usize
        || output_len > isize::MAX as usize
        || mrz::output_len(rows, cols) != Some(output_len)
        || !matches!(mrz::image_len(stride, rows, cols), Some(required) if required <= pixels_len)
    {
        return false;
    }
    let frame = unsafe { slice::from_raw_parts(pixels, pixels_len) };
    let symbols = unsafe { slice::from_raw_parts_mut(output, output_len) };
    mrz::recognize(frame, stride, rows, cols, symbols)
}

/// # Safety
/// A non-empty input must point to `len` readable and aligned UTF-16 code units.
#[no_mangle]
pub unsafe extern "C" fn tokogram_mrz_checksum(text: *const u16, len: usize) -> i32 {
    if text.is_null() || len == 0 || len > isize::MAX as usize / 2 {
        return 0;
    }
    mrz::checksum(unsafe { slice::from_raw_parts(text, len) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_checksum_consumes_utf16_without_a_terminator() {
        let field = [
            b'7' as u16,
            b'4' as u16,
            b'0' as u16,
            b'8' as u16,
            b'1' as u16,
            b'2' as u16,
        ];
        assert_eq!(
            unsafe { tokogram_mrz_checksum(field.as_ptr(), field.len()) },
            2
        );
        assert_eq!(unsafe { tokogram_mrz_checksum(std::ptr::null(), 0) }, 0);
    }

    #[test]
    fn ffi_recognition_writes_a_complete_result() {
        let input = [0; 150];
        let mut output = [0];
        let success = unsafe {
            tokogram_mrz_recognize(
                input.as_ptr(),
                input.len(),
                10,
                1,
                1,
                output.as_mut_ptr(),
                output.len(),
            )
        };
        assert!(success);
        assert_eq!(&output, b"<");
    }

    #[test]
    fn ffi_line_finder_reports_no_result_for_blank_images() {
        unsafe extern "C" fn count_lines(context: *mut c_void, _: *const Line, count: usize) {
            unsafe { *context.cast::<usize>() += count };
        }
        let input = [0; 1024];
        let mut lines = 0_usize;
        unsafe {
            tokogram_mrz_find_lines(
                input.as_ptr(),
                32,
                32,
                1,
                (&mut lines as *mut usize).cast(),
                Some(count_lines),
            );
        }
        assert_eq!(lines, 0);
    }
}
