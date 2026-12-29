#include <stdint.h>
#include <stdio.h>
#include <time.h>

#ifdef JABA_PRODUCTION
#include "jaba.h"
int kernel(int64_t x, int64_t y, int64_t *out) {
    JabaValue args[2]={{.tag=1,.number=x},{.tag=1,.number=y}};
    JabaValue answer={0};
    int status=jaba_v1_f0(args,2,&answer);
    if (!status) *out=answer.number;
    jaba_v1_release(&answer);
    return status;
}
#else
extern int kernel(int64_t,int64_t,int64_t *);
#endif

int main(void) {
    for (int round=0;round<8;round++) {
        int64_t total=0;
        clock_t start=clock();
        for (int64_t x=0;x<1000000;x++) {
            int64_t answer=0;
            if (kernel(x,5,&answer)) return 1;
            total+=answer;
        }
        if (total!=3499998500000LL) return 2;
        if (round) printf("%.3f\n",(double)(clock()-start)*1000000000/CLOCKS_PER_SEC/1000000);
    }
    return 0;
}
