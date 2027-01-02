// Internal ABI shared with jaba-runtime. All user names become numeric IDs.
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <limits.h>
typedef struct {int64_t tag,n;} V;
_Static_assert(sizeof(V)==16, "runtime ABI");
extern V jb_foreign(const char *,uint32_t,const char *,const char *,const char *,const V *,size_t,int64_t);
extern V jb_inspect(V),jb_snapshot(V,V);
extern V jb_apply(V (*)(V *),V,V,V);
extern V jb_apply_bound(V (*)(V *),V,V,V,V,size_t);
extern V jb_standard(V,V,V,V,V),jb_systems(V,V,V,V,V),jb_formats(V,V,V,V,V);
extern V jb_quality(const char*,V,V,V,V,V);
extern V jb_graphics(V,V,V,V,V),jb_sound(V,V,V,V,V);
extern V jb_devices(V,V,V,V,V);
extern V jb_network(V,V,V,V,V),jb_web(V,V,V,V,V),jb_socket(V,V,V,V,V);
extern V jb_binary(V,V,V,V,V),jb_database(V,V,V,V,V);
extern V jb_order(V),jb_sorted(V),jb_reversed(V),jb_append(V,V),jb_maximum(V),jb_minimum(V);
extern V jb_append_mut(V,V);
extern V jb_trim(V),jb_split(V,V),jb_join(V,V),jb_replace_text(V,V,V),jb_parse_int(V);
extern V jb_duplicate(V),jb_copy(V),jb_text(const unsigned char*,size_t),jb_list(const V*,size_t,int32_t);
extern V jb_decimal(V),jb_integer(V,V),jb_round(V,V,V),jb_divide(V,V,V,V),jb_scaled(uint8_t,int64_t,int64_t);
extern V jb_input(void),jb_read_file(V),jb_lines(V),jb_find(V,V);
extern V jb_record(const V*,size_t,int64_t),jb_tag(V),jb_field(V,V);
extern V jb_index(V,V),jb_len(V),jb_sum(V),jb_count(V,V),jb_print(V);
extern int32_t jb_equal(V,V);
extern void jb_drop(V);
extern size_t jb_live(void);
#define ZERO ((V){0,0})
#define NUM(n) ((V){1,(n)})
#define BOOL(n) ((V){2,(n)})
#define FAIL(n) ((V){6,(n)})
// Empty arrays carry no runtime element tag. Use the checked result type.
static V decimal_sum(V v){V n=jb_sum(v);if(n.tag==1)n.tag=8;return n;}
typedef struct {const unsigned char *file;int line,col;} Site;
typedef struct {int calls,line,col;const unsigned char *file;Site frames[32];size_t count;} TaskContext;
static _Thread_local TaskContext initial;
static _Thread_local TaskContext *current;
static TaskContext *context(void){return current?current:&initial;}
static void *swap_context(void *next){TaskContext *prev=current;current=next;return prev;}
#define depth (context()->calls)
#define fault_line (context()->line)
#define fault_col (context()->col)
#define fault_file (context()->file)
#define trace (context()->frames)
#define trace_count (context()->count)
typedef V (*TaskFn)(V*);
static V task_run(TaskFn f,V *args){
    TaskContext state={0};
    void *prev=swap_context(&state);
    V result=f(args);
    swap_context(prev);
    return result;
}
extern V jb_spawn(V*,TaskFn,V(*)(TaskFn,V*),void *(*)(void*),V*,size_t);
extern void jb_group_end(V);
extern int32_t jb_point(void);
extern V jb_lock(V),jb_guard(V),jb_locked_read(V),jb_locked_write(V,V),jb_unlock(V);
extern V jb_channel(V),jb_send(V,V,V),jb_recv(V,V),jb_close(V);
extern V jb_await(V,V),jb_cancel(V),jb_pause(V),jb_worker(void);
static void note_fault(const unsigned char *file,int line,int col){
    if(!fault_line){fault_file=file;fault_line=line;fault_col=col;}
    else if(trace_count<32)trace[trace_count++]=(Site){file,line,col};
}
static void show_trace(void){
    for(size_t i=0;i<trace_count;i++){
        fprintf(stderr,"    ↳ %s:%d:%d\n",trace[i].file,trace[i].line,trace[i].col);
    }
}
static V move_out(V *s){V v=*s; *s=ZERO; return v;}
// Fallible mutation must finish before the original slot can move.
static V append_move(V *root,V item){
    V status=jb_append_mut(*root,item);
    return status.tag==0 ? move_out(root) : status;
}
// Only heap handles require a new slot or a release. Guard by the live
// tag even when a static register type is known (partial paths and faults).
#ifdef JB_FAST_SLOTS
static inline int owns_slot(V v){return v.tag==4 || v.tag==5 || v.tag==7;}
static inline void slot_drop(V v){if(owns_slot(v))jb_drop(v);}
static inline V slot_copy(V v){return owns_slot(v)?jb_copy(v):v;}
#else
#define slot_drop jb_drop
#define slot_copy jb_copy
#endif
static void replace(V *slot,V v){slot_drop(*slot); *slot=v;}
static V calc(char op,int64_t a,int64_t b){
    int64_t n;
    switch(op){
    case '+':return __builtin_add_overflow(a,b,&n)?FAIL(1):NUM(n);
    case '-':return __builtin_sub_overflow(a,b,&n)?FAIL(1):NUM(n);
    case '*':return __builtin_mul_overflow(a,b,&n)?FAIL(1):NUM(n);
    case '/':case '%':
        if(!b)return FAIL(2);
        if(a==INT64_MIN && b==-1)return FAIL(1);
        return NUM(op=='/'?a/b:a%b);
    case '^':
        if(b<0)return FAIL(3);
        n=1;
        while(b){
            if((b&1)&&__builtin_mul_overflow(n,a,&n))return FAIL(1);
            b>>=1;
            if(b&&__builtin_mul_overflow(a,a,&a))return FAIL(1);
        }
        return NUM(n);
    }
    return FAIL(9);
}
static V numeric(unsigned char op,V a,V b){
    return a.tag==8?jb_scaled(op,a.n,b.n):calc(op,a.n,b.n);
}
static const char *message(int n){
 switch(n){
 case 1:return "شمېره د حد نه زياته ده";
 case 2:return "په صفر تقسيم نه کېږي";
 case 3:return "منفي طاقت نه شي کارېدے";
 case 4:return "دا ځای په لړۍ کښې نشته";
 case 5:return "ليکل ناکام شول";
 case 6:return "اعشاري قيمت سم نه دے، د ګردولو طريقه او د شمېرو شمېر وګوره";
 case 7:return "حافظه کمه ده";
 case 8:return "کار ډېر ځله تکرار شو";
 case 10:return "کار پيل نه شو";
 case 12:return "د چينل حد له 1 نه تر 65536 دے";
 case 11:return "کار لغوه شو";
 default:return "دننه غلطي";
 }
}
