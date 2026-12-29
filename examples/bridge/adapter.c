#include "jaba.h"
#include <stdlib.h>
#include <string.h>

static int32_t text(const void *src,size_t n,JabaValue *out){
    void *p=n?malloc(n):NULL;
    if(n && !p)return 5007;
    if(n)memcpy(p,src,n);
    *out=(JabaValue){.tag=JABA_TEXT,.data=p,.len=n};
    return 0;
}
int32_t repeat_text(const JabaValue *args,size_t n,JabaValue *out){
    if(n!=1 || args->tag!=JABA_TEXT)return 2;
    return text(args->data,args->len,out);
}
int32_t class_mean(const JabaValue *args,size_t n,JabaValue *out){
    if(n!=1 || args->tag!=JABA_INTS)return 2;
    if(!args->len){
        text("empty",5,out);
        return 10;
    }
    const int64_t *xs=args->data;
    int64_t total=0;
    for(size_t i=0;i<args->len;i++){
        if(xs[i]<0 || xs[i]>100)return 10;
        total+=xs[i];
    }
    *out=(JabaValue){.tag=JABA_DECIMAL,.number=total*1000000/(int64_t)args->len};
    return 0;
}
void jaba_v1_release(JabaValue *out){
    free((void *)out->data);
    *out=(JabaValue){0};
}
