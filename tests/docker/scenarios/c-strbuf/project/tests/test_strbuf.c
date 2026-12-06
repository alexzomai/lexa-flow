#include "strbuf.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

static void test_append(void) {
    strbuf b;
    strbuf_init(&b);
    assert(strcmp(strbuf_str(&b), "") == 0);
    assert(strbuf_append(&b, "hello", 5) == 0);
    assert(strbuf_append(&b, ", world", 7) == 0);
    assert(b.len == 12);
    assert(strcmp(strbuf_str(&b), "hello, world") == 0);
    strbuf_free(&b);
    assert(b.data == NULL && b.len == 0);
}

static void test_growth(void) {
    strbuf b;
    strbuf_init(&b);
    for (int i = 0; i < 1000; i++) assert(strbuf_append(&b, "ab", 2) == 0);
    assert(b.len == 2000 && b.cap > 2000);
    strbuf_free(&b);
}

int main(void) {
    test_append();
    test_growth();
    puts("OK: 2 tests");
    return 0;
}
