#include "asm.S"

# size_t gtmd_rgba_to_rgb_filter(const uint8_t* input, size_t pixel_count, uint8_t* out, uint8_t min_alpha)
# rdi=input, rsi=pixel_count, rdx=out, ecx=min_alpha
function gtmd_rgba_to_rgb_filter
    xor     %rax, %rax
    test    %rsi, %rsi
    je      2f
1:
    movzbl  3(%rdi), %r8d
    cmp     %ecx, %r8d
    jbe     3f
    movzbl  (%rdi), %r8d
    movb    %r8b, (%rdx)
    movzbl  1(%rdi), %r8d
    movb    %r8b, 1(%rdx)
    movzbl  2(%rdi), %r8d
    movb    %r8b, 2(%rdx)
    add     $3, %rdx
    inc     %rax
3:
    add     $4, %rdi
    dec     %rsi
    jne     1b
2:
    ret
endfunc gtmd_rgba_to_rgb_filter

# void gtmd_rgb_to_hsv(float r, float g, float b, float* out)
# xmm0=r, xmm1=g, xmm2=b (0..1), rdi=out
function gtmd_rgb_to_hsv
    movaps  %xmm0, %xmm3
    maxss   %xmm1, %xmm3
    maxss   %xmm2, %xmm3        # max
    movaps  %xmm0, %xmm4
    minss   %xmm1, %xmm4
    minss   %xmm2, %xmm4        # min
    movaps  %xmm3, %xmm5
    subss   %xmm4, %xmm5        # d
    movss   %xmm3, 8(%rdi)      # v=max
    xorps   %xmm6, %xmm6
    ucomiss %xmm6, %xmm3
    je      .Lsat0
    movaps  %xmm5, %xmm7
    divss   %xmm3, %xmm7
    movss   %xmm7, 4(%rdi)
    jmp     .Lhue
.Lsat0:
    movss   %xmm6, 4(%rdi)
.Lhue:
    ucomiss %xmm6, %xmm5
    jbe     .Lh0
    ucomiss %xmm3, %xmm0
    jne     .Lnotr
    # (g-b)/d mod6
    movaps  %xmm1, %xmm7
    subss   %xmm2, %xmm7
    divss   %xmm5, %xmm7
    mov     $6, %eax
    cvtsi2ss %eax, %xmm8
.Lmod6a:
    ucomiss %xmm6, %xmm7
    jae     .Lmod6b
    addss   %xmm8, %xmm7
    jmp     .Lmod6a
.Lmod6b:
    ucomiss %xmm8, %xmm7
    jb      .Lmod6c
    subss   %xmm8, %xmm7
    jmp     .Lmod6b
.Lmod6c:
    mov     $60, %eax
    cvtsi2ss %eax, %xmm8
    mulss   %xmm8, %xmm7
    movss   %xmm7, (%rdi)
    ret
.Lnotr:
    ucomiss %xmm3, %xmm1
    jne     .Lblue
    movaps  %xmm2, %xmm7
    subss   %xmm0, %xmm7
    divss   %xmm5, %xmm7
    mov     $0x40000000, %eax
    movd    %eax, %xmm8        # 2.0
    addss   %xmm8, %xmm7
    mov     $60, %eax
    cvtsi2ss %eax, %xmm8
    mulss   %xmm8, %xmm7
    movss   %xmm7, (%rdi)
    ret
.Lblue:
    movaps  %xmm0, %xmm7
    subss   %xmm1, %xmm7
    divss   %xmm5, %xmm7
    mov     $0x40800000, %eax
    movd    %eax, %xmm8        # 4.0
    addss   %xmm8, %xmm7
    mov     $60, %eax
    cvtsi2ss %eax, %xmm8
    mulss   %xmm8, %xmm7
    movss   %xmm7, (%rdi)
    ret
.Lh0:
    movss   %xmm6, (%rdi)
    ret
endfunc gtmd_rgb_to_hsv

# void gtmd_hsv_to_rgb(float h, float s, float v, uint8_t* out)
# xmm0=h, xmm1=s, xmm2=v, rdi=out
function gtmd_hsv_to_rgb
    # normalize h to [0,360)
    xorps   %xmm7, %xmm7
    mov     $360, %eax
    cvtsi2ss %eax, %xmm6
.Lhn1:
    ucomiss %xmm7, %xmm0
    jae     .Lhn2
    addss   %xmm6, %xmm0
    jmp     .Lhn1
.Lhn2:
    ucomiss %xmm6, %xmm0
    jb      .Lhn3
    subss   %xmm6, %xmm0
    jmp     .Lhn2
.Lhn3:
    movaps  %xmm2, %xmm3
    mulss   %xmm1, %xmm3         # c = v*s
    mov     $60, %eax
    cvtsi2ss %eax, %xmm4
    movaps  %xmm0, %xmm5
    divss   %xmm4, %xmm5         # h'
    mov     $0x40000000, %eax
    movd    %eax, %xmm4          # 2.0
    movaps  %xmm5, %xmm6
    divss   %xmm4, %xmm6
    roundss $1, %xmm6, %xmm6     # floor(h'/2)
    mulss   %xmm4, %xmm6
    movaps  %xmm5, %xmm7
    subss   %xmm6, %xmm7         # mod2
    mov     $0x3f800000, %eax
    movd    %eax, %xmm6          # 1.0
    subss   %xmm6, %xmm7
    mov     $0x7fffffff, %eax
    movd    %eax, %xmm8
    andps   %xmm8, %xmm7         # abs
    movaps  %xmm6, %xmm8
    subss   %xmm7, %xmm8         # 1-abs
    movaps  %xmm3, %xmm4
    mulss   %xmm8, %xmm4         # x
    movaps  %xmm2, %xmm5
    subss   %xmm3, %xmm5         # m
    xorps   %xmm8, %xmm8
    # sector select by h
    mov     $60, %eax
    cvtsi2ss %eax, %xmm6
    ucomiss %xmm6, %xmm0
    jb      .Lsec0
    mov     $120, %eax
    cvtsi2ss %eax, %xmm6
    ucomiss %xmm6, %xmm0
    jb      .Lsec1
    mov     $180, %eax
    cvtsi2ss %eax, %xmm6
    ucomiss %xmm6, %xmm0
    jb      .Lsec2
    mov     $240, %eax
    cvtsi2ss %eax, %xmm6
    ucomiss %xmm6, %xmm0
    jb      .Lsec3
    mov     $300, %eax
    cvtsi2ss %eax, %xmm6
    ucomiss %xmm6, %xmm0
    jb      .Lsec4
    # 300-360 (c,0,x)
    movaps  %xmm3, %xmm9
    xorps   %xmm10, %xmm10
    movaps  %xmm4, %xmm11
    jmp     .Lsec_done
.Lsec0:
    movaps  %xmm3, %xmm9
    movaps  %xmm4, %xmm10
    xorps   %xmm11, %xmm11
    jmp     .Lsec_done
.Lsec1:
    movaps  %xmm4, %xmm9
    movaps  %xmm3, %xmm10
    xorps   %xmm11, %xmm11
    jmp     .Lsec_done
.Lsec2:
    xorps   %xmm9, %xmm9
    movaps  %xmm3, %xmm10
    movaps  %xmm4, %xmm11
    jmp     .Lsec_done
.Lsec3:
    xorps   %xmm9, %xmm9
    movaps  %xmm4, %xmm10
    movaps  %xmm3, %xmm11
    jmp     .Lsec_done
.Lsec4:
    movaps  %xmm4, %xmm9
    xorps   %xmm10, %xmm10
    movaps  %xmm3, %xmm11
.Lsec_done:
    addss   %xmm5, %xmm9
    addss   %xmm5, %xmm10
    addss   %xmm5, %xmm11
    # clamp 0..1
    xorps   %xmm6, %xmm6
    mov     $0x3f800000, %eax
    movd    %eax, %xmm7
    maxss   %xmm6, %xmm9
    minss   %xmm7, %xmm9
    maxss   %xmm6, %xmm10
    minss   %xmm7, %xmm10
    maxss   %xmm6, %xmm11
    minss   %xmm7, %xmm11
    mov     $255, %eax
    cvtsi2ss %eax, %xmm6
    mulss   %xmm6, %xmm9
    mulss   %xmm6, %xmm10
    mulss   %xmm6, %xmm11
    cvttss2si %xmm9, %eax
    movb    %al, (%rdi)
    cvttss2si %xmm10, %eax
    movb    %al, 1(%rdi)
    cvttss2si %xmm11, %eax
    movb    %al, 2(%rdi)
    ret
endfunc gtmd_hsv_to_rgb

# float gtmd_hue_distance(float a, float b)
# xmm0=a, xmm1=b
function gtmd_hue_distance
    subss   %xmm1, %xmm0
    mov     $0x7fffffff, %eax
    movd    %eax, %xmm2
    andps   %xmm2, %xmm0
    mov     $360, %eax
    cvtsi2ss %eax, %xmm2
.Lhd1:
    ucomiss %xmm2, %xmm0
    jb      .Lhd2
    subss   %xmm2, %xmm0
    jmp     .Lhd1
.Lhd2:
    mov     $180, %eax
    cvtsi2ss %eax, %xmm3
    ucomiss %xmm3, %xmm0
    jbe     .Lhd3
    movaps  %xmm2, %xmm1
    subss   %xmm0, %xmm1
    movaps  %xmm1, %xmm0
.Lhd3:
    ret
endfunc gtmd_hue_distance

#ifdef __ELF__
.section .note.GNU-stack,"",@progbits
#endif

# void gtmd_rgb_bucket_avg(const uint8_t* rgb, size_t count, uint8_t* out)
# rdi=rgb, rsi=count, rdx=out
function gtmd_rgb_bucket_avg
    mov     %rdx, %rcx          # save out
    xor     %r8, %r8
    xor     %r9, %r9
    xor     %r10, %r10
    mov     %rsi, %r11
    test    %rsi, %rsi
    je      2f
1:
    movzbl  (%rdi), %eax
    add     %rax, %r8
    movzbl  1(%rdi), %eax
    add     %rax, %r9
    movzbl  2(%rdi), %eax
    add     %rax, %r10
    add     $3, %rdi
    dec     %rsi
    jne     1b
    xor     %rdx, %rdx
    mov     %r8, %rax
    div     %r11
    mov     %al, (%rcx)
    xor     %rdx, %rdx
    mov     %r9, %rax
    div     %r11
    mov     %al, 1(%rcx)
    xor     %rdx, %rdx
    mov     %r10, %rax
    div     %r11
    mov     %al, 2(%rcx)
    ret
2:
    movb    $0, (%rcx)
    movb    $0, 1(%rcx)
    movb    $0, 2(%rcx)
    ret
endfunc gtmd_rgb_bucket_avg

# void gtmd_rgb_channel_range(const uint8_t* rgb, size_t count, uint8_t* out_min, uint8_t* out_max)
# rdi=rgb, rsi=count, rdx=out_min, rcx=out_max
function gtmd_rgb_channel_range
    push    %rbx
    mov     $255, %r8d
    mov     $255, %r9d
    mov     $255, %r10d
    xor     %r11d, %r11d
    xor     %ebx, %ebx
    xor     %eax, %eax          # use eax as max2 temp later
    # store max as r11b? easier use stack slots, but keep simple
    # max in r11d(r), ebx(g), eax? no. use fixed regs.
    # r8=minR r9=minG r10=minB r11=maxR ebx=maxG r12? need to save r12
    push    %r12
    xor     %r12d, %r12d         # maxB
    test    %rsi, %rsi
    je      2f
1:
    movzbl  (%rdi), %eax         # r
    cmp     %eax, %r8d
    cmova   %eax, %r8d
    cmp     %r8d, %eax
    # min: if eax < r8d then r8d=eax
    # easier: manual branches
    # restart logic cleanly
    jmp     3f
3:
    # redo iteration properly
    movzbl  (%rdi), %eax
    cmp     %r8d, %eax
    jae     4f
    mov     %eax, %r8d
4:
    cmp     %r11d, %eax
    jbe     5f
    mov     %eax, %r11d
5:
    movzbl  1(%rdi), %eax
    cmp     %r9d, %eax
    jae     6f
    mov     %eax, %r9d
6:
    cmp     %ebx, %eax
    jbe     7f
    mov     %eax, %ebx
7:
    movzbl  2(%rdi), %eax
    cmp     %r10d, %eax
    jae     8f
    mov     %eax, %r10d
8:
    cmp     %r12d, %eax
    jbe     9f
    mov     %eax, %r12d
9:
    add     $3, %rdi
    dec     %rsi
    jne     3b
2:
    movb    %r8b, (%rdx)
    movb    %r9b, 1(%rdx)
    movb    %r10b, 2(%rdx)
    movb    %r11b, (%rcx)
    movb    %bl, 1(%rcx)
    movb    %r12b, 2(%rcx)
    pop     %r12
    pop     %rbx
    ret
endfunc gtmd_rgb_channel_range

# uint32_t gtmd_color_dist2_u8(uint8_t r1,uint8_t g1,uint8_t b1,uint8_t r2,uint8_t g2,uint8_t b2)
# edi,esi,edx,ecx,r8d,r9d -> eax
function gtmd_color_dist2_u8
    sub     %ecx, %edi
    sub     %r8d, %esi
    sub     %r9d, %edx
    imul    %edi, %edi
    imul    %esi, %esi
    imul    %edx, %edx
    lea     (%rdi,%rsi), %eax
    add     %edx, %eax
    ret
endfunc gtmd_color_dist2_u8
