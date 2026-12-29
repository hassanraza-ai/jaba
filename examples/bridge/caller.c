#include "jaba.h"
#include <assert.h>
#include <string.h>

/* Resolve these three names from jaba.json for this specific build. */
int main(void) {
    const char text[] = "پښتو\0!";
    int64_t scores[] = {12,15,12};
    JabaValue out;
    for(int i=0;i<100;i++){
        JabaValue x = {.tag=JABA_INT,.number=i};
        assert(!jaba_v1_f0(&x,1,&out));
        assert(out.tag==JABA_INT && out.number==i+2);
        jaba_v1_release(&out);
        x = (JabaValue){.tag=JABA_TEXT,.data=text,.len=sizeof(text)-1};
        assert(!jaba_v1_f1(&x,1,&out));
        assert(out.tag==JABA_TEXT && out.len==x.len && !memcmp(out.data,text,x.len));
        jaba_v1_release(&out);
        assert(!out.data);
        x = (JabaValue){.tag=JABA_INTS,.data=scores,.len=3};
        assert(!jaba_v1_f2(&x,1,&out));
        assert(out.tag==JABA_DECIMAL && out.number==13000000);
        jaba_v1_release(&out);
        x.len=0;
        x.data=NULL;
        assert(jaba_v1_f2(&x,1,&out)==10);
        assert(out.tag==JABA_TEXT && out.len==5 && !memcmp(out.data,"empty",5));
        jaba_v1_release(&out);
    }
    const unsigned char bytes[]={12,15,12};
    JabaValue x = {.tag=JABA_BYTES,.len=3,.data=bytes};
    assert(!jaba_v1_f2(&x,1,&out) && out.number==13000000);
    jaba_v1_release(&out);
    assert(jaba_v1_f1(&x,1,&out)==2);
    jaba_v1_release(&out);
    x=(JabaValue){.tag=JABA_TEXT,.data="\xff",.len=1};
    assert(jaba_v1_f1(&x,1,&out)==3);
    jaba_v1_release(&out);
    x.len=SIZE_MAX;
    assert(jaba_v1_f1(&x,1,&out)==1);
    jaba_v1_release(&out);
    assert(jaba_v1_f1(NULL,0,&out)==1);
    jaba_v1_release(&out);
    x=(JabaValue){.tag=JABA_INT,.number=INT64_MAX};
    assert(jaba_v1_f0(&x,1,&out)==5001);
    jaba_v1_release(&out);
}
