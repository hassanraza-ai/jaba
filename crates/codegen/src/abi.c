extern int32_t jb_from_v1(const JabaValue *,int64_t,V *);
extern int32_t jb_to_v1(V,int32_t,JabaValue *);
extern void jb_release_v1(JabaValue *);
void jaba_v1_release(JabaValue *out){jb_release_v1(out);}
static int32_t jaba_call(V (*fn)(V *),const int64_t *expected,size_t n,
    const JabaValue *argv,size_t argc,JabaValue *out,int32_t wrapped){
    if(!out) return 1;
    *out=(JabaValue){0};
    if(argc!=n || (argc && !argv)) return 1;
    V *input=calloc(n?n:1,sizeof(V));
    if(!input)return 5007;
    size_t i=0;
    int32_t status=0;
    for(;i<n;i++){
        status=jb_from_v1(&argv[i],expected[i],&input[i]);
        if(status)goto cleanup;
    }
    trace_count=0;
    fault_line=fault_col=0;
    fault_file=NULL;
    V result=fn(input);
    if(result.tag==6)status=5000+(int32_t)result.n;
    else status=jb_to_v1(result,wrapped,out);
    jb_drop(result);
cleanup:
    while(i)jb_drop(input[--i]);
    free(input);
    return status;
}
