// Internal ABI shared with jaba-runtime. All user names become numeric IDs.
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <limits.h>
typedef struct {int64_t tag,n;} V;
_Static_assert(sizeof(V)==16, "runtime ABI");
extern V jb_copy(V),jb_text(const unsigned char*,size_t),jb_list(const V*,size_t,int32_t);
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
static int depth;
static int fault_line, fault_col;
static V move_out(V *s){V v=*s; *s=ZERO; return v;}
static void replace(V *slot,V v){jb_drop(*slot); *slot=v;}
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
static const char *message(int n){
 switch(n){
 case 1:return "شمېره د حد نه زياته ده";
 case 2:return "په صفر تقسيم نه کېږي";
 case 3:return "منفي طاقت نه شي کارېدے";
 case 4:return "دا ځای په لړۍ کښې نشته";
 case 5:return "ليکل ناکام شول";
 case 7:return "حافظه کمه ده";
 case 8:return "کار ډېر ځله تکرار شو";
 default:return "دننه غلطي";
 }
}
