#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include "openjpeg.h"

static OPJ_SIZE_T opj_wfile_write(void* p_buffer, OPJ_SIZE_T p_nb_bytes, void* p_user_data) {
    FILE* fp = (FILE*)p_user_data;
    if (!fp) return (OPJ_SIZE_T)-1;
    size_t written = fwrite(p_buffer, 1, p_nb_bytes, fp);
    return (written == p_nb_bytes) ? written : (OPJ_SIZE_T)-1;
}

static OPJ_OFF_T opj_wfile_skip(OPJ_OFF_T p_nb_bytes, void* p_user_data) {
    FILE* fp = (FILE*)p_user_data;
    if (!fp) return -1;
    if (_fseeki64(fp, p_nb_bytes, SEEK_CUR) != 0) return -1;
    return p_nb_bytes;
}

static OPJ_BOOL opj_wfile_seek(OPJ_OFF_T p_nb_bytes, void* p_user_data) {
    FILE* fp = (FILE*)p_user_data;
    if (!fp) return OPJ_FALSE;
    return (_fseeki64(fp, p_nb_bytes, SEEK_SET) == 0) ? OPJ_TRUE : OPJ_FALSE;
}

/*
 * Encodes an RGB8 buffer (width * height * 3 bytes) to a JPEG 2000 (JP2/JPX) file.
 * out_path_utf16: null-terminated UTF-16LE Windows path.
 * quality: 100 = lossless reversible; 1..99 = high-quality irreversible (PSNR mapped).
 * Returns 0 on success, non-zero error code on failure.
 */
int pdf2img_encode_jpx_rgb8(
    const uint8_t* rgb,
    uint32_t width,
    uint32_t height,
    const wchar_t* out_path_utf16,
    int quality
) {
    if (!rgb || width == 0 || height == 0 || !out_path_utf16) {
        return -1;
    }

    FILE* fp = _wfopen(out_path_utf16, L"wb");
    if (!fp) {
        return -2;
    }

    opj_image_cmptparm_t cmptparm[3];
    memset(cmptparm, 0, sizeof(cmptparm));
    for (int c = 0; c < 3; c++) {
        cmptparm[c].prec = 8;
        cmptparm[c].sgnd = 0;
        cmptparm[c].dx = 1;
        cmptparm[c].dy = 1;
        cmptparm[c].w = width;
        cmptparm[c].h = height;
        cmptparm[c].x0 = 0;
        cmptparm[c].y0 = 0;
    }

    opj_image_t* image = opj_image_create(3, cmptparm, OPJ_CLRSPC_SRGB);
    if (!image) {
        fclose(fp);
        return -3;
    }

    image->x0 = 0;
    image->y0 = 0;
    image->x1 = width;
    image->y1 = height;

    size_t npixels = (size_t)width * (size_t)height;
    OPJ_INT32* r_plane = image->comps[0].data;
    OPJ_INT32* g_plane = image->comps[1].data;
    OPJ_INT32* b_plane = image->comps[2].data;

    for (size_t i = 0; i < npixels; i++) {
        size_t idx = i * 3;
        r_plane[i] = (OPJ_INT32)rgb[idx];
        g_plane[i] = (OPJ_INT32)rgb[idx + 1];
        b_plane[i] = (OPJ_INT32)rgb[idx + 2];
    }

    opj_cparameters_t params;
    opj_set_default_encoder_parameters(&params);
    params.tcp_numlayers = 1;

    /* Clamp wavelet decomposition levels to valid range for small/thin images:
     * OpenJPEG requires min(width, height) >= 2^(numresolution - 1). */
    uint32_t min_dim = width < height ? width : height;
    int max_res = 1;
    while (max_res < 6 && (min_dim >> max_res) >= 1) {
        max_res++;
    }
    params.numresolution = max_res;

    /* For lossless quality or tiny images (< 16 px), use reversible lossless encoding */
    if (quality >= 100 || min_dim < 16) {
        params.irreversible = 0;
        params.cp_disto_alloc = 1;
        params.tcp_rates[0] = 0.0f;
    } else {
        /* Map quality 80..99 to visually transparent PSNR 42..56 dB */
        int q = quality < 50 ? 50 : quality;
        float psnr = 32.0f + ((float)(q - 50) / 49.0f) * 24.0f;
        params.irreversible = 1;
        params.cp_fixed_quality = 1;
        params.cp_disto_alloc = 0;
        params.tcp_distoratio[0] = psnr;
    }

    opj_codec_t* codec = opj_create_compress(OPJ_CODEC_JP2);
    if (!codec) {
        opj_image_destroy(image);
        fclose(fp);
        return -4;
    }

    if (!opj_setup_encoder(codec, &params, image)) {
        opj_destroy_codec(codec);
        opj_image_destroy(image);
        fclose(fp);
        return -5;
    }

    opj_stream_t* stream = opj_stream_create(OPJ_J2K_STREAM_CHUNK_SIZE, OPJ_FALSE);
    if (!stream) {
        opj_destroy_codec(codec);
        opj_image_destroy(image);
        fclose(fp);
        return -6;
    }

    opj_stream_set_user_data(stream, fp, NULL);
    opj_stream_set_write_function(stream, opj_wfile_write);
    opj_stream_set_skip_function(stream, opj_wfile_skip);
    opj_stream_set_seek_function(stream, opj_wfile_seek);

    int rc = 0;
    if (!opj_start_compress(codec, image, stream)) {
        rc = -7;
    } else if (!opj_encode(codec, stream)) {
        rc = -8;
    } else if (!opj_end_compress(codec, stream)) {
        rc = -9;
    }

    opj_stream_destroy(stream);
    opj_destroy_codec(codec);
    opj_image_destroy(image);
    fclose(fp);
    return rc;
}
