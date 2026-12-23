#include "asm.S"

# void gtmd_apply_gain_f32(float* buf, size_t len, float gain)
# rdi=buf, rsi=len, xmm0=gain
function gtmd_apply_gain_f32
    test    %rsi, %rsi
    je      2f
    shufps  $0, %xmm0, %xmm0
1:
    cmp     $4, %rsi
    jb      3f
    movups  (%rdi), %xmm1
    mulps   %xmm0, %xmm1
    movups  %xmm1, (%rdi)
    add     $16, %rdi
    sub     $4, %rsi
    jmp     1b
3:
    test    %rsi, %rsi
    je      2f
4:
    movss   (%rdi), %xmm1
    mulss   %xmm0, %xmm1
    movss   %xmm1, (%rdi)
    add     $4, %rdi
    dec     %rsi
    jne     4b
2:
    ret
endfunc gtmd_apply_gain_f32

# void gtmd_soft_clip_f32(float* buf, size_t len)
# rdi=buf, rsi=len
function gtmd_soft_clip_f32
    test    %rsi, %rsi
    je      .Ldone
    mov     $0x3f400000, %eax
    movd    %eax, %xmm8          # 0.75
    mov     $0x3fc00000, %eax
    movd    %eax, %xmm9          # 1.5
    mov     $0x3f800000, %eax
    movd    %eax, %xmm10         # 1.0
    mov     $0x3eaaaaab, %eax
    movd    %eax, %xmm11         # 1/3
    xorps   %xmm12, %xmm12       # 0
    mov     $0x7fffffff, %eax
    movd    %eax, %xmm13
    shufps  $0, %xmm13, %xmm13   # abs mask
.Lloop:
    test    %rsi, %rsi
    je      .Ldone
    movss   (%rdi), %xmm0
    movaps  %xmm0, %xmm1
    andps   %xmm13, %xmm1        # abs(x)
    ucomiss %xmm8, %xmm1
    jbe     .Lstore_linear
    ucomiss %xmm9, %xmm1
    jae     .Lhard
    # soft region
    movaps  %xmm1, %xmm2
    subss   %xmm8, %xmm2         # t
    movaps  %xmm2, %xmm3
    mulss   %xmm2, %xmm3         # t*t
    mulss   %xmm11, %xmm3        # t*t/3
    movaps  %xmm8, %xmm4
    addss   %xmm2, %xmm4         # 0.75+t
    subss   %xmm3, %xmm4         # y
    ucomiss %xmm10, %xmm4
    jbe     .Lsign
    movaps  %xmm10, %xmm4
.Lsign:
    ucomiss %xmm12, %xmm0
    jae     .Lstore_y
    xorps   %xmm5, %xmm5
    subss   %xmm4, %xmm5
    movaps  %xmm5, %xmm4
    jmp     .Lstore_y
.Lhard:
    ucomiss %xmm12, %xmm0
    jb      .Lneg1
    movaps  %xmm10, %xmm4
    jmp     .Lstore_y
.Lneg1:
    xorps   %xmm4, %xmm4
    subss   %xmm10, %xmm4
    jmp     .Lstore_y
.Lstore_linear:
    movaps  %xmm0, %xmm4
.Lstore_y:
    movss   %xmm4, (%rdi)
    add     $4, %rdi
    dec     %rsi
    jmp     .Lloop
.Ldone:
    ret
endfunc gtmd_soft_clip_f32

# float gtmd_peak_f32(const float* buf, size_t len)
# rdi=buf, rsi=len, return xmm0
function gtmd_peak_f32
    xorps   %xmm0, %xmm0
    mov     $0x7fffffff, %eax
    movd    %eax, %xmm2
    shufps  $0, %xmm2, %xmm2
    test    %rsi, %rsi
    je      2f
1:
    cmp     $4, %rsi
    jb      3f
    movups  (%rdi), %xmm1
    andps   %xmm2, %xmm1
    maxps   %xmm1, %xmm0
    add     $16, %rdi
    sub     $4, %rsi
    jmp     1b
3:
    test    %rsi, %rsi
    je      4f
5:
    movss   (%rdi), %xmm1
    andps   %xmm2, %xmm1
    maxss   %xmm1, %xmm0
    add     $4, %rdi
    dec     %rsi
    jne     5b
4:
    movaps  %xmm0, %xmm1
    shufps  $0x55, %xmm0, %xmm1
    maxss   %xmm1, %xmm0
    movaps  %xmm0, %xmm1
    shufps  $0xaa, %xmm0, %xmm1
    maxss   %xmm1, %xmm0
    movaps  %xmm0, %xmm1
    shufps  $0xff, %xmm0, %xmm1
    maxss   %xmm1, %xmm0
2:
    ret
endfunc gtmd_peak_f32

#ifdef __ELF__
.section .note.GNU-stack,"",@progbits
#endif
