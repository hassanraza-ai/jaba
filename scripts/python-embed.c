// Optional comparison only. This program is never linked into Jaba.
#define PY_SSIZE_T_CLEAN
#include <Python.h>
#include <time.h>
#include <stdio.h>
#include <stdlib.h>
static double now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec + t.tv_nsec / 1e9;
}
int main(int argc, char **argv) {
    if(argc != 5)return 2;
    int n=atoi(argv[3]), rounds=atoi(argv[4]);
    if(n<3 || n%3 || rounds<1)return 2;
    PyConfig cfg;
    PyConfig_InitIsolatedConfig(&cfg);
    if(PyStatus_Exception(PyConfig_SetBytesString(&cfg,&cfg.program_name,argv[1])))return 3;
    PyStatus init=Py_InitializeFromConfig(&cfg);
    PyConfig_Clear(&cfg);
    if(PyStatus_Exception(init))return 3;
    FILE *src=fopen(argv[2],"rb");
    if(!src || PyRun_SimpleFileEx(src,argv[2],1)!=0)return 4;
    PyObject *fn=PyObject_GetAttrString(PyImport_AddModule("__main__"),"class_mean");
    if(!fn)return 5;
    double start=now();
    for(int i=0;i<rounds;i++){
        PyObject *scores=PyList_New(n);
        if(!scores)return 6;
        for(int k=0;k<n;k++){
            PyObject *x=PyLong_FromLong(k%3==1?15:12);
            if(!x)return 7;
            PyList_SET_ITEM(scores,k,x);
        }
        PyObject *answer=PyObject_CallOneArg(fn,scores);
        Py_DECREF(scores);
        if(!answer || PyFloat_AsDouble(answer)!=13)return 8;
        Py_DECREF(answer);
    }
    printf("%.9f\n",(now()-start)/rounds);
    Py_DECREF(fn);
    return Py_FinalizeEx()<0?9:0;
}
