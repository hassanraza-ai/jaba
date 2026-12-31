/* Return valid allocations with bad tags or encodings. The host must always
   run this provider's release function, even on rejected output. */
#include "jaba.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

static int reply(JabaValue *out, int64_t tag, int32_t status) {
    unsigned char *p = malloc(1);
    assert(p);
    *p = 0xff;
    *out = (JabaValue){.tag = tag, .data = p, .len = 1};
    return status;
}

int32_t class_mean(const JabaValue *args, size_t n, JabaValue *out) {
    assert(n == 1 && args->tag == JABA_INTS);
    if (args->len == 3) return reply(out, JABA_BYTES, 0);
    return reply(out, JABA_TEXT, 10);
}

int32_t repeat_text(const JabaValue *args, size_t n, JabaValue *out) {
    assert(n == 1 && args->tag == JABA_TEXT);
    return reply(out, JABA_TEXT, 0);
}

void jaba_v1_release(JabaValue *out) {
    assert(out->data && out->len == 1);
    free((void *)out->data);
    *out = (JabaValue){0};
    FILE *log = fopen("released", "a");
    assert(log);
    fputc('x', log);
    assert(fclose(log) == 0);
}
