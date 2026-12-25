/*
 * End-to-end strict ISO C11 link-and-run harness for srx-pqc-sys (`G17.3`).
 */

#include "srx_pqc_sys.h"
#include "vectors/slhdsa_192s_vec.h"

#include <stdint.h>
#include <stdio.h>
#include <string.h>

static int assert_zeroed_volatile(const uint8_t *buf, size_t len, const char *label) {
    const volatile uint8_t *v = (const volatile uint8_t *)buf;
    size_t i = 0u;
    for (i = 0u; i < len; ++i) {
        if (v[i] != 0u) {
            fprintf(stderr, "zeroize left non-zero byte in %s at %lu\n", label, (unsigned long)i);
            return 0;
        }
    }
    return 1;
}

static int hex_nibble(char c) {
    if (c >= '0' && c <= '9') {
        return c - '0';
    }
    if (c >= 'a' && c <= 'f') {
        return 10 + (c - 'a');
    }
    if (c >= 'A' && c <= 'F') {
        return 10 + (c - 'A');
    }
    return -1;
}

static int decode_hex_str(const char *hex, uint8_t *out, size_t out_len) {
    size_t i = 0u;
    if (hex == NULL || out == NULL) {
        return 0;
    }
    for (i = 0u; i < out_len; ++i) {
        int hi = hex_nibble(hex[2u * i]);
        int lo = hex_nibble(hex[2u * i + 1u]);
        if (hi < 0 || lo < 0) {
            return 0;
        }
        out[i] = (uint8_t)((hi << 4) | lo);
    }
    return hex[2u * out_len] == '\0';
}

static int decode_hex_lines(const char *const *lines, size_t line_count, uint8_t *out, size_t out_len) {
    size_t idx = 0u;
    size_t offset = 0u;
    if (lines == NULL || out == NULL) {
        return 0;
    }
    for (idx = 0u; idx < line_count; ++idx) {
        const char *line = lines[idx];
        size_t hex_len = 0u;
        size_t chunk_bytes = 0u;
        if (line == NULL) {
            return 0;
        }
        hex_len = strlen(line);
        if ((hex_len % 2u) != 0u) {
            return 0;
        }
        chunk_bytes = hex_len / 2u;
        if (chunk_bytes > out_len - offset) {
            return 0;
        }
        if (!decode_hex_str(line, out + offset, chunk_bytes)) {
            return 0;
        }
        offset += chunk_bytes;
    }
    return offset == out_len;
}

int main(void) {
    srx_pqc_suite_meta_t meta;
    const uint8_t expected_label[SRX_XWING_LABEL_LEN] = {
        0x5cu, 0x2eu, 0x2fu, 0x2fu, 0x5eu, 0x5cu
    };
    uint8_t secret[64];
    uint8_t a[32];
    uint8_t b[32];

    if (srx_pqc_abi_version() != SRX_PQC_ABI_VERSION) {
        fprintf(stderr, "abi version mismatch\n");
        return 1;
    }
    if (srx_pqc_suite_metadata(NULL) != 0u) {
        fprintf(stderr, "null metadata pointer did not fail closed\n");
        return 1;
    }
    memset(&meta, 0, sizeof(meta));
    if (srx_pqc_suite_metadata(&meta) != 1u ||
        meta.abi_version != 1u ||
        meta.client_share_bytes != 1216u ||
        meta.server_share_bytes != 1120u ||
        meta.xwing_label_len != 6u ||
        memcmp(meta.xwing_label, expected_label, SRX_XWING_LABEL_LEN) != 0) {
        fprintf(stderr, "suite metadata mismatch\n");
        return 1;
    }

    srx_pqc_zeroize(NULL, 16u);
    memset(secret, 0xA5, sizeof(secret));
    srx_pqc_zeroize(secret, sizeof(secret));
    if (!assert_zeroed_volatile(secret, sizeof(secret), "secret")) {
        return 1;
    }

    memset(a, 0x42, sizeof(a));
    memset(b, 0x42, sizeof(b));
    if (srx_pqc_ct_eq(a, b, sizeof(a)) != 1u) {
        fprintf(stderr, "ct_eq rejected equal buffers\n");
        return 1;
    }
    b[31] = 0x43u;
    if (srx_pqc_ct_eq(a, b, sizeof(a)) != 0u) {
        fprintf(stderr, "ct_eq accepted unequal buffers\n");
        return 1;
    }
    if (srx_pqc_ct_eq(NULL, b, sizeof(a)) != 0u || srx_pqc_ct_eq(a, NULL, sizeof(a)) != 0u) {
        fprintf(stderr, "ct_eq accepted null pointer\n");
        return 1;
    }

    {
        uint8_t seed64[SRX_MLKEM768_KEYGEN_SEED_BYTES];
        uint8_t seed32[SRX_MLKEM768_ENCAP_SEED_BYTES];
        uint8_t ek[SRX_MLKEM768_EK_BYTES];
        uint8_t dk[SRX_MLKEM768_DK_BYTES];
        uint8_t ct[SRX_MLKEM768_CT_BYTES];
        uint8_t ss_enc[SRX_MLKEM768_SS_BYTES];
        uint8_t ss_dec[SRX_MLKEM768_SS_BYTES];
        uint8_t ss_bad[SRX_MLKEM768_SS_BYTES];
        uint8_t bad_ek[SRX_MLKEM768_EK_BYTES];

        memset(seed64, 0x11, sizeof(seed64));
        memset(seed32, 0x22, sizeof(seed32));
        memset(bad_ek, 0xFF, sizeof(bad_ek));

        if (srx_pqc_mlkem768_keypair(seed64, ek, dk) != 1u) {
            fprintf(stderr, "mlkem768 keypair failed\n");
            return 1;
        }
        if (srx_pqc_mlkem768_encapsulate(bad_ek, seed32, ct, ss_enc) != 0u) {
            fprintf(stderr, "mlkem768 accepted invalid public key\n");
            return 1;
        }
        if (srx_pqc_mlkem768_encapsulate(ek, seed32, ct, ss_enc) != 1u) {
            fprintf(stderr, "mlkem768 encapsulate failed\n");
            return 1;
        }
        if (srx_pqc_mlkem768_decapsulate(dk, ct, ss_dec) != 1u) {
            fprintf(stderr, "mlkem768 decapsulate failed\n");
            return 1;
        }
        if (srx_pqc_ct_eq(ss_enc, ss_dec, SRX_MLKEM768_SS_BYTES) != 1u) {
            fprintf(stderr, "mlkem768 shared secret mismatch\n");
            return 1;
        }
        ct[0] ^= 0x01u;
        if (srx_pqc_mlkem768_decapsulate(dk, ct, ss_bad) != 1u ||
            srx_pqc_ct_eq(ss_enc, ss_bad, SRX_MLKEM768_SS_BYTES) != 0u) {
            fprintf(stderr, "mlkem768 implicit rejection failed\n");
            return 1;
        }
        srx_pqc_zeroize(seed64, sizeof(seed64));
        srx_pqc_zeroize(seed32, sizeof(seed32));
        srx_pqc_zeroize(dk, sizeof(dk));
        srx_pqc_zeroize(ss_enc, sizeof(ss_enc));
        srx_pqc_zeroize(ss_dec, sizeof(ss_dec));
        srx_pqc_zeroize(ss_bad, sizeof(ss_bad));
        if (!assert_zeroed_volatile(seed64, sizeof(seed64), "mlkem768.seed64") ||
            !assert_zeroed_volatile(seed32, sizeof(seed32), "mlkem768.seed32") ||
            !assert_zeroed_volatile(dk, sizeof(dk), "mlkem768.dk") ||
            !assert_zeroed_volatile(ss_enc, sizeof(ss_enc), "mlkem768.ss_enc") ||
            !assert_zeroed_volatile(ss_dec, sizeof(ss_dec), "mlkem768.ss_dec") ||
            !assert_zeroed_volatile(ss_bad, sizeof(ss_bad), "mlkem768.ss_bad")) {
            return 1;
        }
    }

    {
        uint8_t dsa_seed[SRX_MLDSA65_KEYGEN_SEED_BYTES];
        uint8_t dsa_rand[SRX_MLDSA65_SIGN_RAND_BYTES];
        uint8_t vk[SRX_MLDSA65_VK_BYTES];
        uint8_t sk[SRX_MLDSA65_SK_BYTES];
        uint8_t sig[SRX_MLDSA65_SIG_BYTES];
        const uint8_t msg[] = "sharbh-c11-mldsa65";
        const uint8_t ctx[] = SRX_COMPSIG_MLDSA65_ED25519_LABEL;
        uint8_t ss_m[SRX_XWING_COMPONENT_BYTES];
        uint8_t ss_x[SRX_XWING_COMPONENT_BYTES];
        uint8_t ct_x[SRX_XWING_COMPONENT_BYTES];
        uint8_t pk_x[SRX_XWING_COMPONENT_BYTES];
        uint8_t xwing_a[SRX_XWING_SS_BYTES];
        uint8_t xwing_b[SRX_XWING_SS_BYTES];

        memset(dsa_seed, 0x33, sizeof(dsa_seed));
        memset(dsa_rand, 0x44, sizeof(dsa_rand));
        if (srx_pqc_mldsa65_keypair(dsa_seed, vk, sk) != 1u) {
            fprintf(stderr, "mldsa65 keypair failed\n");
            return 1;
        }
        if (srx_pqc_mldsa65_sign(sk, msg, sizeof(msg) - 1u, ctx, sizeof(ctx) - 1u, dsa_rand, sig) != 1u) {
            fprintf(stderr, "mldsa65 sign failed\n");
            return 1;
        }
        if (srx_pqc_mldsa65_verify(vk, msg, sizeof(msg) - 1u, ctx, sizeof(ctx) - 1u, sig) != 1u) {
            fprintf(stderr, "mldsa65 verify failed\n");
            return 1;
        }
        sig[0] ^= 0x01u;
        if (srx_pqc_mldsa65_verify(vk, msg, sizeof(msg) - 1u, ctx, sizeof(ctx) - 1u, sig) != 0u) {
            fprintf(stderr, "mldsa65 accepted tampered signature\n");
            return 1;
        }

        memset(ss_m, 0x11, sizeof(ss_m));
        memset(ss_x, 0x22, sizeof(ss_x));
        memset(ct_x, 0x33, sizeof(ct_x));
        memset(pk_x, 0x44, sizeof(pk_x));
        if (srx_pqc_xwing_combine(ss_m, ss_x, ct_x, pk_x, xwing_a) != 1u) {
            fprintf(stderr, "xwing combine a failed\n");
            return 1;
        }
        ss_m[0] ^= 0x01u;
        if (srx_pqc_xwing_combine(ss_m, ss_x, ct_x, pk_x, xwing_b) != 1u ||
            srx_pqc_ct_eq(xwing_a, xwing_b, SRX_XWING_SS_BYTES) != 0u) {
            fprintf(stderr, "xwing combine sensitivity failed\n");
            return 1;
        }
        srx_pqc_zeroize(dsa_seed, sizeof(dsa_seed));
        srx_pqc_zeroize(dsa_rand, sizeof(dsa_rand));
        srx_pqc_zeroize(sk, sizeof(sk));
        srx_pqc_zeroize(ss_m, sizeof(ss_m));
        srx_pqc_zeroize(ss_x, sizeof(ss_x));
        srx_pqc_zeroize(xwing_a, sizeof(xwing_a));
        srx_pqc_zeroize(xwing_b, sizeof(xwing_b));
        if (!assert_zeroed_volatile(dsa_seed, sizeof(dsa_seed), "mldsa65.seed") ||
            !assert_zeroed_volatile(dsa_rand, sizeof(dsa_rand), "mldsa65.rand") ||
            !assert_zeroed_volatile(sk, sizeof(sk), "mldsa65.sk") ||
            !assert_zeroed_volatile(ss_m, sizeof(ss_m), "xwing.ss_m") ||
            !assert_zeroed_volatile(ss_x, sizeof(ss_x), "xwing.ss_x") ||
            !assert_zeroed_volatile(xwing_a, sizeof(xwing_a), "xwing.a") ||
            !assert_zeroed_volatile(xwing_b, sizeof(xwing_b), "xwing.b")) {
            return 1;
        }
    }

    srx_pqc_zeroize(a, sizeof(a));
    srx_pqc_zeroize(b, sizeof(b));
    if (!assert_zeroed_volatile(a, sizeof(a), "ct_eq.a") ||
        !assert_zeroed_volatile(b, sizeof(b), "ct_eq.b")) {
        return 1;
    }

    {
        srx_pqc_slab_t *slab = srx_pqc_slab_create(4u);
        uint8_t dk_buf[SRX_MLKEM768_DK_BYTES];
        uint8_t sk_buf[SRX_MLDSA65_SK_BYTES];
        uint8_t other_buf[32];
        uint64_t h_dk = 0u;
        uint64_t h_sk = 0u;
        uint64_t h_other = 0u;

        if (slab == NULL) {
            fprintf(stderr, "slab create failed\n");
            return 1;
        }
        memset(dk_buf, 0x5A, sizeof(dk_buf));
        memset(sk_buf, 0x3C, sizeof(sk_buf));
        memset(other_buf, 0x7E, sizeof(other_buf));

        h_dk = srx_pqc_slab_alloc(slab, 7u, dk_buf, sizeof(dk_buf));
        h_sk = srx_pqc_slab_alloc(slab, 7u, sk_buf, sizeof(sk_buf));
        h_other = srx_pqc_slab_alloc(slab, 9u, other_buf, sizeof(other_buf));
        if (h_dk == 0u || h_sk == 0u || h_other == 0u) {
            fprintf(stderr, "slab alloc failed\n");
            srx_pqc_slab_destroy(slab);
            return 1;
        }
        if (srx_pqc_slab_ct_eq(slab, h_dk, dk_buf, sizeof(dk_buf)) != 1u ||
            srx_pqc_slab_ct_eq(slab, h_sk, sk_buf, sizeof(sk_buf)) != 1u) {
            fprintf(stderr, "slab ct_eq rejected matching secret\n");
            srx_pqc_slab_destroy(slab);
            return 1;
        }
        dk_buf[0] ^= 0x01u;
        if (srx_pqc_slab_ct_eq(slab, h_dk, dk_buf, sizeof(dk_buf)) != 0u) {
            fprintf(stderr, "slab ct_eq accepted flipped secret\n");
            srx_pqc_slab_destroy(slab);
            return 1;
        }
        dk_buf[0] ^= 0x01u;
        if (srx_pqc_slab_revoke_and_zeroize(slab, h_dk) != 1u ||
            srx_pqc_slab_revoke_and_zeroize(slab, h_dk) != 0u ||
            srx_pqc_slab_ct_eq(slab, h_dk, dk_buf, sizeof(dk_buf)) != 0u) {
            fprintf(stderr, "slab revoke/zeroize invariant failed\n");
            srx_pqc_slab_destroy(slab);
            return 1;
        }
        if (srx_pqc_slab_reap_task(slab, 7u) != 1u ||
            srx_pqc_slab_ct_eq(slab, h_other, other_buf, sizeof(other_buf)) != 1u ||
            srx_pqc_slab_reap_task(slab, 9u) != 1u) {
            fprintf(stderr, "slab task reaper mismatch\n");
            srx_pqc_slab_destroy(slab);
            return 1;
        }
        srx_pqc_zeroize(dk_buf, sizeof(dk_buf));
        srx_pqc_zeroize(sk_buf, sizeof(sk_buf));
        srx_pqc_zeroize(other_buf, sizeof(other_buf));
        if (!assert_zeroed_volatile(dk_buf, sizeof(dk_buf), "slab.dk_buf") ||
            !assert_zeroed_volatile(sk_buf, sizeof(sk_buf), "slab.sk_buf") ||
            !assert_zeroed_volatile(other_buf, sizeof(other_buf), "slab.other_buf")) {
            srx_pqc_slab_destroy(slab);
            return 1;
        }
        srx_pqc_slab_destroy(slab);
    }

    {
        uint8_t comp_seed[SRX_COMPSIG_KEYGEN_SEED_BYTES];
        uint8_t comp_rand[SRX_COMPSIG_SIGN_RAND_BYTES];
        uint8_t comp_vk[SRX_COMPSIG_VK_BYTES];
        uint8_t comp_sk[SRX_COMPSIG_SK_BYTES];
        uint8_t comp_sig[SRX_COMPSIG_SIG_BYTES];
        const uint8_t comp_msg[] = "sharbh-g17-5-composite";
        const uint8_t comp_ctx[] = "release-manifest";

        memset(comp_seed, 0x61, sizeof(comp_seed));
        memset(comp_rand, 0x72, sizeof(comp_rand));
        if (srx_pqc_compsig_keypair(comp_seed, comp_vk, comp_sk) != 1u) {
            fprintf(stderr, "compsig keypair failed\n");
            return 1;
        }
        if (srx_pqc_compsig_sign(comp_sk, comp_msg, sizeof(comp_msg) - 1u, comp_ctx, sizeof(comp_ctx) - 1u, comp_rand, comp_sig) != 1u) {
            fprintf(stderr, "compsig sign failed\n");
            return 1;
        }
        if (srx_pqc_compsig_verify(comp_vk, comp_msg, sizeof(comp_msg) - 1u, comp_ctx, sizeof(comp_ctx) - 1u, comp_sig) != 1u) {
            fprintf(stderr, "compsig verify failed\n");
            return 1;
        }
        comp_sig[0] ^= 0x01u;
        if (srx_pqc_compsig_verify(comp_vk, comp_msg, sizeof(comp_msg) - 1u, comp_ctx, sizeof(comp_ctx) - 1u, comp_sig) != 0u) {
            fprintf(stderr, "compsig accepted flipped r\n");
            return 1;
        }
        comp_sig[0] ^= 0x01u;
        comp_sig[32] ^= 0x01u;
        if (srx_pqc_compsig_verify(comp_vk, comp_msg, sizeof(comp_msg) - 1u, comp_ctx, sizeof(comp_ctx) - 1u, comp_sig) != 0u) {
            fprintf(stderr, "compsig accepted flipped mldsa65 byte\n");
            return 1;
        }
        comp_sig[32] ^= 0x01u;
        comp_sig[32u + SRX_MLDSA65_SIG_BYTES] ^= 0x01u;
        if (srx_pqc_compsig_verify(comp_vk, comp_msg, sizeof(comp_msg) - 1u, comp_ctx, sizeof(comp_ctx) - 1u, comp_sig) != 0u) {
            fprintf(stderr, "compsig accepted flipped ed25519 byte\n");
            return 1;
        }
        srx_pqc_zeroize(comp_seed, sizeof(comp_seed));
        srx_pqc_zeroize(comp_rand, sizeof(comp_rand));
        srx_pqc_zeroize(comp_sk, sizeof(comp_sk));
        if (!assert_zeroed_volatile(comp_seed, sizeof(comp_seed), "compsig.seed") ||
            !assert_zeroed_volatile(comp_rand, sizeof(comp_rand), "compsig.rand") ||
            !assert_zeroed_volatile(comp_sk, sizeof(comp_sk), "compsig.sk")) {
            return 1;
        }
    }

    {
        static srx_pqc_mcu_vault_t g_mcu_vault;
        uint8_t mcu_dk[SRX_MLKEM768_DK_BYTES];
        uint8_t mcu_sk[SRX_MLDSA65_SK_BYTES];
        uint64_t h_dk = 0u;
        uint64_t h_sk = 0u;
        uint64_t h_other = 0u;
        const uint8_t other_secret[32] = { 0x42u };

        memset(mcu_dk, 0x31, sizeof(mcu_dk));
        memset(mcu_sk, 0x52, sizeof(mcu_sk));

        if (srx_pqc_mcu_vault_init(&g_mcu_vault, SRX_MCU_ARCH_CORTEX_M33_THUMB2, 0u) != 0u) {
            fprintf(stderr, "mcu vault accepted unlocked init\n");
            return 1;
        }
        if (srx_pqc_mcu_vault_init(&g_mcu_vault, SRX_MCU_ARCH_HAZARD3_RV32IMAC, 1u) != 1u ||
            srx_pqc_mcu_vault_alloc(&g_mcu_vault, 1u, other_secret, sizeof(other_secret)) != 0u) {
            fprintf(stderr, "mcu vault failed RV32IMAC waiver enforcement\n");
            return 1;
        }
        if (srx_pqc_mcu_vault_init(&g_mcu_vault, SRX_MCU_ARCH_CORTEX_M33_THUMB2, 1u) != 1u) {
            fprintf(stderr, "mcu vault Cortex-M33 init failed\n");
            return 1;
        }
        h_dk = srx_pqc_mcu_vault_alloc(&g_mcu_vault, 7u, mcu_dk, sizeof(mcu_dk));
        h_sk = srx_pqc_mcu_vault_alloc(&g_mcu_vault, 7u, mcu_sk, sizeof(mcu_sk));
        h_other = srx_pqc_mcu_vault_alloc(&g_mcu_vault, 9u, other_secret, sizeof(other_secret));
        if (h_dk == 0u || h_sk == 0u || h_other == 0u) {
            fprintf(stderr, "mcu vault alloc failed\n");
            return 1;
        }
        if (srx_pqc_mcu_vault_ct_eq(&g_mcu_vault, h_dk, mcu_dk, sizeof(mcu_dk)) != 1u ||
            srx_pqc_mcu_vault_ct_eq(&g_mcu_vault, h_sk, mcu_sk, sizeof(mcu_sk)) != 1u) {
            fprintf(stderr, "mcu vault ct_eq match failed\n");
            return 1;
        }
        mcu_dk[0] ^= 0x01u;
        if (srx_pqc_mcu_vault_ct_eq(&g_mcu_vault, h_dk, mcu_dk, sizeof(mcu_dk)) != 0u ||
            srx_pqc_mcu_vault_revoke_and_zeroize(&g_mcu_vault, h_dk) != 1u ||
            srx_pqc_mcu_vault_revoke_and_zeroize(&g_mcu_vault, h_dk) != 0u) {
            fprintf(stderr, "mcu vault revoke/zeroize failed\n");
            return 1;
        }
        if (srx_pqc_mcu_vault_reap_task(&g_mcu_vault, 7u) != 1u ||
            srx_pqc_mcu_vault_ct_eq(&g_mcu_vault, h_other, other_secret, sizeof(other_secret)) != 1u) {
            fprintf(stderr, "mcu vault reap_task mismatch\n");
            return 1;
        }
        srx_pqc_mcu_vault_zeroize_all(&g_mcu_vault);
        srx_pqc_zeroize(mcu_dk, sizeof(mcu_dk));
        srx_pqc_zeroize(mcu_sk, sizeof(mcu_sk));
        if (!assert_zeroed_volatile((const uint8_t *)g_mcu_vault.slots, sizeof(g_mcu_vault.slots), "mcu_vault.slots") ||
            !assert_zeroed_volatile(mcu_dk, sizeof(mcu_dk), "mcu_vault.dk") ||
            !assert_zeroed_volatile(mcu_sk, sizeof(mcu_sk), "mcu_vault.sk")) {
            return 1;
        }
    }

    {
        static uint8_t slh_sig[SRX_SLHDSA_SHAKE_192S_SIG_BYTES];
        uint8_t slh_vk[SRX_SLHDSA_SHAKE_192S_PK_BYTES];
        const uint8_t slh_msg[] = "sharbh-c11-slhdsa-192s";
        const uint8_t oracle_msg[] = "shulni-fips205-release-manifest";
        const uint8_t bad_msg[] = "shulni-fips205-release-manifesT";
        const uint8_t slh_ctx[] = "srx.firmware";
        const uint8_t bad_ctx[] = "srx.firmwarE";
        const size_t sig_lines = sizeof(SRX_SLHDSA_SIG_HEX_LINES) / sizeof(SRX_SLHDSA_SIG_HEX_LINES[0]);

        memset(slh_vk, 0, sizeof(slh_vk));
        memset(slh_sig, 0, sizeof(slh_sig));
        if (srx_pqc_slhdsa_shake_192s_verify(NULL, slh_msg, sizeof(slh_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u ||
            srx_pqc_slhdsa_shake_192s_verify(slh_vk, slh_msg, sizeof(slh_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, NULL) != 0u ||
            srx_pqc_slhdsa_shake_192s_verify(slh_vk, slh_msg, sizeof(slh_msg) - 1u, slh_ctx, SRX_SLHDSA_MAX_CTX_BYTES + 1u, slh_sig) != 0u ||
            srx_pqc_slhdsa_shake_192s_verify(slh_vk, slh_msg, sizeof(slh_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted invalid/zero input\n");
            return 1;
        }
        memset(slh_vk, 0xA5, sizeof(slh_vk));
        memset(slh_sig, 0x5A, sizeof(slh_sig));
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, slh_msg, sizeof(slh_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted forged signature\n");
            return 1;
        }

        if (!decode_hex_str(SRX_SLHDSA_PK_HEX, slh_vk, sizeof(slh_vk)) ||
            !decode_hex_lines(SRX_SLHDSA_SIG_HEX_LINES, sig_lines, slh_sig, sizeof(slh_sig))) {
            fprintf(stderr, "slhdsa_shake_192s oracle vector hex decode failed\n");
            return 1;
        }
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 1u) {
            fprintf(stderr, "slhdsa_shake_192s_verify rejected OpenSSL 4.1.1 FIPS 205 oracle vector\n");
            return 1;
        }
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, bad_msg, sizeof(bad_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted tampered message\n");
            return 1;
        }
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, bad_ctx, sizeof(bad_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted tampered context\n");
            return 1;
        }
        slh_vk[0] ^= 0x01u;
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted tampered public key\n");
            return 1;
        }
        slh_vk[0] ^= 0x01u;
        slh_sig[0] ^= 0x01u;
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted tampered randomness R\n");
            return 1;
        }
        slh_sig[0] ^= 0x01u;
        slh_sig[24] ^= 0x01u;
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted tampered FORS byte\n");
            return 1;
        }
        slh_sig[24] ^= 0x01u;
        slh_sig[SRX_SLHDSA_SHAKE_192S_SIG_BYTES - 1u] ^= 0x01u;
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 0u) {
            fprintf(stderr, "slhdsa_shake_192s_verify accepted tampered hypertree byte\n");
            return 1;
        }
        slh_sig[SRX_SLHDSA_SHAKE_192S_SIG_BYTES - 1u] ^= 0x01u;
        if (srx_pqc_slhdsa_shake_192s_verify(slh_vk, oracle_msg, sizeof(oracle_msg) - 1u, slh_ctx, sizeof(slh_ctx) - 1u, slh_sig) != 1u) {
            fprintf(stderr, "slhdsa_shake_192s_verify rejected restored oracle vector\n");
            return 1;
        }
    }

    printf("srx_pqc_sys c_abi_harness ok\n");
    return 0;
}
