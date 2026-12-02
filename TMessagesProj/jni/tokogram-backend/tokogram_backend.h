#pragma once

#include <stddef.h>
#include <stdint.h>

extern "C" {
struct TokogramMrzLine {
    double theta;
    double r;
};

using TokogramMrzLinesCallback = void (*)(void *, const TokogramMrzLine *, size_t);

void tokogram_mrz_find_lines(const uint8_t *gray, size_t width, size_t height,
                            uint32_t threshold, void *context, TokogramMrzLinesCallback callback);

bool tokogram_mrz_binarize(const uint8_t *rgba, uint8_t *alpha, size_t width, size_t height,
                           size_t rgba_stride, size_t alpha_stride);

bool tokogram_mrz_recognize(const uint8_t *pixels, size_t pixels_len, size_t stride,
                            size_t rows, size_t cols, uint8_t *output, size_t output_len);

int32_t tokogram_mrz_checksum(const uint16_t *text, size_t len);
}
