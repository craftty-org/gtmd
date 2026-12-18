#include "asm.S"

function gtmd_rgba_to_rgb_filter, export=1
    mov     x4, #0              // out count
    cbz     x1, 2f
1:
    cbz     x1, 2f
    ldrb    w5, [x0, #3]        // alpha
    cmp     w5, w3
    b.ls    3f
    ldrb    w6, [x0]
    ldrb    w7, [x0, #1]
    ldrb    w8, [x0, #2]
    strb    w6, [x2]
    strb    w7, [x2, #1]
    strb    w8, [x2, #2]
    add     x2, x2, #3
    add     x4, x4, #1
3:
    add     x0, x0, #4
    subs    x1, x1, #1
    b.ne    1b
2:
    mov     x0, x4
    ret
endfunc

function gtmd_rgb_to_hsv, export=1
    // max = max(r,g,b), min = min(r,g,b)
    fmax    s3, s0, s1
    fmax    s3, s3, s2          // max
    fmin    s4, s0, s1
    fmin    s4, s4, s2          // min
    fsub    s5, s3, s4          // d = max-min
    // v = max
    str     s3, [x0, #8]
    // s = d/max or 0
    fcmp    s3, #0.0
    b.eq    1f
    fdiv    s6, s5, s3
    str     s6, [x0, #4]
    b       2f
1:
    str     wzr, [x0, #4]
2:
    // h
    fcmp    s5, #0.0
    b.gt    3f
    str     wzr, [x0]
    ret
3:
    fcmp    s3, s0
    b.ne    4f
    // (g-b)/d mod 6
    fsub    s6, s1, s2
    fdiv    s6, s6, s5
    // mod6: if negative add 6 repeatedly (simple)
    mov     w1, #6
    scvtf   s7, w1
5:
    fcmp    s6, #0.0
    b.ge    6f
    fadd    s6, s6, s7
    b       5b
6:
    fcmp    s6, s7
    b.lt    7f
    fsub    s6, s6, s7
    b       6b
7:
    mov     w1, #60
    scvtf   s7, w1
    fmul    s6, s6, s7
    str     s6, [x0]
    ret
4:
    fcmp    s3, s1
    b.ne    8f
    // (b-r)/d + 2
    fsub    s6, s2, s0
    fdiv    s6, s6, s5
    fmov    s7, #2.0
    fadd    s6, s6, s7
    mov     w1, #60
    scvtf   s7, w1
    fmul    s6, s6, s7
    str     s6, [x0]
    ret
8:
    // (r-g)/d + 4
    fsub    s6, s0, s1
    fdiv    s6, s6, s5
    fmov    s7, #4.0
    fadd    s6, s6, s7
    mov     w1, #60
    scvtf   s7, w1
    fmul    s6, s6, s7
    str     s6, [x0]
    ret
endfunc

function gtmd_hsv_to_rgb, export=1
    // normalize h to [0,360)
    mov     w1, #360
    scvtf   s7, w1
1:
    fcmp    s0, #0.0
    b.ge    2f
    fadd    s0, s0, s7
    b       1b
2:
    fcmp    s0, s7
    b.lt    3f
    fsub    s0, s0, s7
    b       2b
3:
    fmul    s3, s2, s1          // c = v*s
    mov     w1, #60
    scvtf   s4, w1
    fdiv    s5, s0, s4          // h'
    fmov    s6, #2.0
    fdiv    s7, s5, s6
    frintm  s7, s7              // floor(h'/2)
    fmul    s7, s7, s6
    fsub    s7, s5, s7          // h' mod 2
    fmov    s6, #1.0
    fsub    s7, s7, s6
    fabs    s7, s7
    fsub    s7, s6, s7          // 1 - abs(mod2-1)
    fmul    s4, s3, s7          // x
    fsub    s5, s2, s3          // m
    // sector
    mov     w1, #60
    scvtf   s6, w1
    fcmp    s0, s6
    b.lt    10f
    mov     w1, #120
    scvtf   s6, w1
    fcmp    s0, s6
    b.lt    11f
    mov     w1, #180
    scvtf   s6, w1
    fcmp    s0, s6
    b.lt    12f
    mov     w1, #240
    scvtf   s6, w1
    fcmp    s0, s6
    b.lt    13f
    mov     w1, #300
    scvtf   s6, w1
    fcmp    s0, s6
    b.lt    14f
    // 300-360: (c,0,x)
    fmov    s16, s3
    movi    d17, #0
    fmov    s18, s4
    b       20f
10: // 0-60 (c,x,0)
    fmov    s16, s3
    fmov    s17, s4
    movi    d18, #0
    b       20f
11: // 60-120 (x,c,0)
    fmov    s16, s4
    fmov    s17, s3
    movi    d18, #0
    b       20f
12: // 120-180 (0,c,x)
    movi    d16, #0
    fmov    s17, s3
    fmov    s18, s4
    b       20f
13: // 180-240 (0,x,c)
    movi    d16, #0
    fmov    s17, s4
    fmov    s18, s3
    b       20f
14: // 240-300 (x,0,c)
    fmov    s16, s4
    movi    d17, #0
    fmov    s18, s3
20:
    fadd    s16, s16, s5
    fadd    s17, s17, s5
    fadd    s18, s18, s5
    // clamp 0..1
    fmov    s6, #1.0
    movi    d7, #0
    fmax    s16, s16, s7
    fmin    s16, s16, s6
    fmax    s17, s17, s7
    fmin    s17, s17, s6
    fmax    s18, s18, s7
    fmin    s18, s18, s6
    // *255
    mov     w1, #255
    scvtf   s6, w1
    fmul    s16, s16, s6
    fmul    s17, s17, s6
    fmul    s18, s18, s6
    fcvtzu  w1, s16
    fcvtzu  w2, s17
    fcvtzu  w3, s18
    strb    w1, [x0]
    strb    w2, [x0, #1]
    strb    w3, [x0, #2]
    ret
endfunc

function gtmd_hue_distance, export=1
    fsub    s0, s0, s1
    fabs    s0, s0
    // mod 360
    mov     w0, #360
    scvtf   s2, w0
1:
    fcmp    s0, s2
    b.lt    2f
    fsub    s0, s0, s2
    b       1b
2:
    mov     w0, #180
    scvtf   s3, w0
    fcmp    s0, s3
    b.le    3f
    fsub    s0, s2, s0
3:
    ret
endfunc


    #ifdef __ELF__
.section .note.GNU-stack,"",%progbits
#endif

function gtmd_rgb_bucket_avg, export=1
    // x0=rgb, x1=count, x2=out
    mov     x3, #0
    mov     x4, #0
    mov     x5, #0
    mov     x6, x1
    cbz     x1, 2f
1:
    ldrb    w7, [x0]
    ldrb    w8, [x0, #1]
    ldrb    w9, [x0, #2]
    add     x3, x3, x7
    add     x4, x4, x8
    add     x5, x5, x9
    add     x0, x0, #3
    subs    x1, x1, #1
    b.ne    1b
    udiv    x3, x3, x6
    udiv    x4, x4, x6
    udiv    x5, x5, x6
2:
    strb    w3, [x2]
    strb    w4, [x2, #1]
    strb    w5, [x2, #2]
    ret
endfunc

function gtmd_rgb_channel_range, export=1
    // x0=rgb, x1=count, x2=out_min, x3=out_max
    mov     w4, #255
    mov     w5, #255
    mov     w6, #255
    mov     w7, #0
    mov     w8, #0
    mov     w9, #0
    cbz     x1, 2f
1:
    ldrb    w10, [x0]
    ldrb    w11, [x0, #1]
    ldrb    w12, [x0, #2]
    cmp     w10, w4
    csel    w4, w10, w4, lo
    cmp     w11, w5
    csel    w5, w11, w5, lo
    cmp     w12, w6
    csel    w6, w12, w6, lo
    cmp     w10, w7
    csel    w7, w10, w7, hi
    cmp     w11, w8
    csel    w8, w11, w8, hi
    cmp     w12, w9
    csel    w9, w12, w9, hi
    add     x0, x0, #3
    subs    x1, x1, #1
    b.ne    1b
2:
    strb    w4, [x2]
    strb    w5, [x2, #1]
    strb    w6, [x2, #2]
    strb    w7, [x3]
    strb    w8, [x3, #1]
    strb    w9, [x3, #2]
    ret
endfunc

function gtmd_color_dist2_u8, export=1
    // w0=r1,w1=g1,w2=b1,w3=r2,w4=g2,w5=b2
    sub     w0, w0, w3
    sub     w1, w1, w4
    sub     w2, w2, w5
    mul     w0, w0, w0
    mul     w1, w1, w1
    mul     w2, w2, w2
    add     w0, w0, w1
    add     w0, w0, w2
    ret
endfunc
