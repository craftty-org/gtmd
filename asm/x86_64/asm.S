/*
 * Minimal FFmpeg-style x86_64 asm portability macros for gtmd.
 * FFmpeg uses NASM+x86inc.asm for x86; this is a small GAS/SysV backend
 * for the same C ABI, with Rust fallback for unsupported targets.
 */
#ifndef GTMD_X86_64_ASM_S
#define GTMD_X86_64_ASM_S

#ifdef __ELF__
#   define ELF
#else
#   define ELF #
#endif

.macro function name, export=1
    .text
    .globl \name
ELF .type \name, @function
    .align 16
\name:
.endm

.macro endfunc name
ELF .size \name, .-\name
.endm

#endif
