#include "strbuf.h"
#include <stdlib.h>
#include <string.h>

void strbuf_init(strbuf *b) {
    b->data = NULL;
    b->len = 0;
    b->cap = 0;
}

void strbuf_free(strbuf *b) {
    free(b->data);
    strbuf_init(b);
}

static int reserve(strbuf *b, size_t extra) {
    size_t need = b->len + extra + 1;
    if (need <= b->cap) return 0;
    size_t cap = b->cap ? b->cap : 16;
    while (cap < need) cap *= 2;
    char *data = realloc(b->data, cap);
    if (!data) return -1;
    b->data = data;
    b->cap = cap;
    return 0;
}

int strbuf_append(strbuf *b, const char *s, size_t n) {
    if (reserve(b, n) != 0) return -1;
    memcpy(b->data + b->len, s, n);
    b->len += n;
    b->data[b->len] = 0;
    return 0;
}

const char *strbuf_str(const strbuf *b) {
    return b->data ? b->data : "";
}
