#ifndef JABA_ABI_V1
#define JABA_ABI_V1 1
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Borrow input buffers until return. Output belongs to the producing
   library. Pass it to that library's jaba_v1_release exactly once. */
enum { JABA_UNIT=0, JABA_INT=1, JABA_BOOL=2, JABA_TEXT=4, JABA_INTS=5,
       JABA_DECIMAL=8, JABA_BYTES=9 };
typedef struct {
    int64_t tag;
    int64_t number;
    const void *data;
    size_t len;
} JabaValue;
typedef int32_t (*JabaFunction)(const JabaValue *,size_t,JabaValue *);
#if defined(_WIN32) && defined(JABA_BUILD)
#define JABA_API __declspec(dllexport)
#else
#define JABA_API
#endif
JABA_API void jaba_v1_release(JabaValue *);
