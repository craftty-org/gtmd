/*
 * Minimal FFmpeg-style AArch64 asm portability macros for gtmd.
 * Based on the FFmpeg libavutil/aarch64/asm.S approach:
 * - normalizes symbol decoration / ELF attributes
 * - provides function/endfunc/const macros
 * - adds BTI/PAC notes where toolchain supports them
 */

#ifndef GTMD_AARCH64_ASM_S
#define GTMD_AARCH64_ASM_S

#ifdef __ELF__
#   define ELF
#else
#   define ELF #
#endif

#ifndef __has_feature
#   define __has_feature(x) 0
#endif

#if __has_feature(hwaddress_sanitizer)
#   define FUNC
#else
#   define FUNC #
#endif

#if defined(__ARM_FEATURE_BTI_DEFAULT) && (__ARM_FEATURE_BTI_DEFAULT == 1)
#   define AARCH64_VALID_CALL_TARGET hint #34
#   define AARCH64_VALID_JUMP_TARGET hint #38
#else
#   define AARCH64_VALID_CALL_TARGET
#   define AARCH64_VALID_JUMP_TARGET
#endif

#if defined(__ARM_FEATURE_PAC_DEFAULT)
#   if ((__ARM_FEATURE_PAC_DEFAULT & (1 << 0)) != 0)
#       define AARCH64_SIGN_LINK_REGISTER      paciasp
#       define AARCH64_VALIDATE_LINK_REGISTER  autiasp
#   elif ((__ARM_FEATURE_PAC_DEFAULT & (1 << 1)) != 0)
#       define AARCH64_SIGN_LINK_REGISTER      pacibsp
#       define AARCH64_VALIDATE_LINK_REGISTER  autibsp
#   else
#       define AARCH64_SIGN_LINK_REGISTER
#       define AARCH64_VALIDATE_LINK_REGISTER
#   endif
#else
#   define AARCH64_SIGN_LINK_REGISTER
#   define AARCH64_VALIDATE_LINK_REGISTER
#endif

.macro function name, export=1, align=4
    .macro endfunc
ELF     .size   \name, . - \name
FUNC    .endfunc
        .purgem endfunc
    .endm
        .text
        .align  \align
    .if \export
        .global \name
ELF     .type   \name, %function
FUNC    .func   \name
\name:
        AARCH64_VALID_CALL_TARGET
    .else
ELF     .type   \name, %function
FUNC    .func   \name
\name:
    .endif
.endm

#ifdef __APPLE__
/* Mach-O C symbols are prefixed with an underscore. GAS macros are removed
   with .purgem; #undef only drops preprocessor macros and leaves the
   assembler macro defined, so redefining it errors out on Apple clang. */
        .purgem function
.macro function name, export=1, align=4
    .macro endfunc
        .purgem endfunc
    .endm
        .text
        .align  \align
    .if \export
        .globl  _\name
    .endif
_\name:
        AARCH64_VALID_CALL_TARGET
.endm
#endif

.macro const name, align=4
    .macro endconst
ELF     .size   \name, . - \name
        .purgem endconst
    .endm
#if defined(_WIN32)
        .section .rdata
#elif !defined(__MACH__)
        .section .rodata
#else
        .const_data
#endif
        .align  \align
\name:
.endm

#endif /* GTMD_AARCH64_ASM_S */
