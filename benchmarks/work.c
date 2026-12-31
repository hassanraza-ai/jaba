/* Fixed, bounded input supplied by run.py. */
#include <assert.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int64_t loop(int64_t x) {
    for (int i = 0; i < 10000; ++i) x = (x * 17 + 3) % 1000003;
    return x;
}
static void *job(void *arg) {
    int64_t *value = arg;
    *value = loop(*value);
    return NULL;
}
static int64_t parallel(int64_t n) {
    pthread_t ids[4];
    int64_t items[4], sum = 0;
    for (int i = 0; i < 4; ++i) {
        items[i] = n + i;
        assert(!pthread_create(&ids[i], NULL, job, &items[i]));
    }
    for (int i = 0; i < 4; ++i) {
        assert(!pthread_join(ids[i], NULL));
        sum += items[i];
    }
    return sum;
}
static int64_t array(int64_t n) {
    int64_t items[1024], sum = 0;
    for (int i = 0; i < 1024; ++i) items[i] = (i * 37 + n) % 101;
    for (int i = 0; i < 512; ++i) {
        int64_t swap = items[i];
        items[i] = items[1023-i];
        items[1023-i] = swap;
    }
    for (int i = 0; i < 1024; ++i) sum += items[i] * (i+1);
    return sum;
}
static int64_t file_sum(void) {
    FILE *f = fopen("scores.txt", "r");
    assert(f);
    int x;
    int64_t total = 0;
    while (fscanf(f, "%d", &x) == 1) total += x;
    fclose(f);
    return total;
}
static void report(void) {
    struct Pupil { int id; char name[64]; int mark; } pupils[256];
    FILE *f = fopen("school.txt", "r");
    assert(f);
    for (int i = 0; i < 256; ++i) {
        struct Pupil *p = &pupils[i];
        assert(fscanf(f, "%d,%63[^,],%d", &p->id, p->name, &p->mark) == 3);
    }
    fclose(f);
    int graded = 0, absent = 0, missing = 0, total = 0;
    for (int i = 0; i < 256; ++i) {
        int mark = pupils[i].mark;
        if (mark == -1) ++absent;
        else if (mark == -2) ++missing;
        else { ++graded; total += mark; }
    }
    printf("%d %d %d %d\n", graded, absent, missing, total);
}
int main(void) {
    char line[32768];
    while (fgets(line, sizeof line, stdin)) {
        char *text = strchr(line, '|');
        if (text) {
            int count = 0;
            for (++text; *text && *text != '\n'; ++text)
                if ((*text & 0xc0) != 0x80) ++count;
            printf("%d\n", count);
        } else {
            int n = atoi(line);
            if (n == 5000) report();
            else {
                int64_t value = n == 0 ? 0 : n < 2000 ? loop(n) : n < 3000 ? array(n)
                                : n == 3000 ? file_sum() : parallel(n);
                printf("%lld\n", (long long)value);
            }
        }
        fflush(stdout);
    }
}
