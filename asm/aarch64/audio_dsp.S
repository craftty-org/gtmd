#include "asm.S"

function gtmd_apply_gain_f32, export=1
    cbz     x1, 1f
    dup     v1.4s, v0.s[0]
2:
    cmp     x1, #4
    b.lt    3f
    ld1     {v0.4s}, [x0]
    fmul    v0.4s, v0.4s, v1.4s
    st1     {v0.4s}, [x0], #16
    sub     x1, x1, #4
    b       2b
3:
    cbz     x1, 1f
4:
    ldr     s0, [x0]
    fmul    s0, s0, s1
    str     s0, [x0], #4
    subs    x1, x1, #1
    b.ne    4b
1:
    ret
endfunc

function gtmd_soft_clip_f32, export=1
    cbz     x1, .Lsc_done
    // constants
    movz    w2, #0x0000
    movk    w2, #0x3f40, lsl #16   // 0.75f
    fmov    s16, w2
    movz    w2, #0x0000
    movk    w2, #0x3fc0, lsl #16   // 1.5f
    fmov    s17, w2
    movz    w2, #0x0000
    movk    w2, #0x3f80, lsl #16   // 1.0f
    fmov    s18, w2
    movz    w2, #0xaaab
    movk    w2, #0x3eaa, lsl #16   // 1/3 approx 0.33333334f
    fmov    s19, w2
.Lsc_loop:
    cbz     x1, .Lsc_done
    ldr     s0, [x0]
    fabs    s1, s0
    fcmp    s1, s16
    b.gt    .Lsc_gt_thr
    str     s0, [x0], #4
    subs    x1, x1, #1
    b.ne    .Lsc_loop
    b       .Lsc_done
.Lsc_gt_thr:
    fcmp    s1, s17
    b.lt    .Lsc_soft
    fcmp    s0, #0.0
    b.lt    .Lsc_neg_one
    str     s18, [x0], #4
    subs    x1, x1, #1
    b.ne    .Lsc_loop
    b       .Lsc_done
.Lsc_neg_one:
    fneg    s2, s18
    str     s2, [x0], #4
    subs    x1, x1, #1
    b.ne    .Lsc_loop
    b       .Lsc_done
.Lsc_soft:
    fsub    s2, s1, s16
    fmul    s3, s2, s2
    fmul    s3, s3, s19
    fadd    s4, s16, s2
    fsub    s4, s4, s3
    fcmp    s4, s18
    b.le    .Lsc_apply_sign
    fmov    s4, s18
.Lsc_apply_sign:
    fcmp    s0, #0.0
    b.ge    .Lsc_store
    fneg    s4, s4
.Lsc_store:
    str     s4, [x0], #4
    subs    x1, x1, #1
    b.ne    .Lsc_loop
.Lsc_done:
    ret
endfunc

function gtmd_peak_f32, export=1
    movi    v0.4s, #0
    cbz     x1, 2f
3:
    cmp     x1, #4
    b.lt    4f
    ld1     {v1.4s}, [x0], #16
    fabs    v1.4s, v1.4s
    fmax    v0.4s, v0.4s, v1.4s
    sub     x1, x1, #4
    b       3b
4:
    fmaxv   s0, v0.4s
5:
    cbz     x1, 2f
    ldr     s1, [x0], #4
    fabs    s1, s1
    fmax    s0, s0, s1
    subs    x1, x1, #1
    b.ne    5b
2:
    ret
endfunc

    #ifdef __ELF__
.section .note.GNU-stack,"",%progbits
#endif

function gtmd_mix_scaled_f32, export=1
    cbz     x2, 1f
    dup     v2.4s, v0.s[0]
2:
    cmp     x2, #4
    b.lt    3f
    ld1     {v0.4s}, [x0]
    ld1     {v1.4s}, [x1], #16
    fmla    v0.4s, v1.4s, v2.4s
    st1     {v0.4s}, [x0], #16
    sub     x2, x2, #4
    b       2b
3:
    cbz     x2, 1f
4:
    ldr     s0, [x0]
    ldr     s1, [x1], #4
    fmadd   s0, s1, s2, s0
    str     s0, [x0], #4
    subs    x2, x2, #1
    b.ne    4b
1:
    ret
endfunc

function gtmd_downmix_stereo_f32, export=1
    cbz     x1, 1f
    fmov    s2, #0.5
2:
    cbz     x1, 1f
    ldp     s0, s1, [x0], #8
    fadd    s0, s0, s1
    fmul    s0, s0, s2
    str     s0, [x2], #4
    subs    x1, x1, #1
    b.ne    2b
1:
    ret
endfunc

function gtmd_apply_fade_f32, export=1
    // x0=buf, x1=frames, x2=channels, s0=gain, s1=step
    cbz     x1, 3f
1:
    mov     x3, x2
    mov     x4, x0
2:
    cbz     x3, 4f
    ldr     s2, [x4]
    fmul    s2, s2, s0
    str     s2, [x4], #4
    subs    x3, x3, #1
    b.ne    2b
4:
    mov     x0, x4
    fadd    s0, s0, s1
    subs    x1, x1, #1
    b.ne    1b
3:
    ret
endfunc
