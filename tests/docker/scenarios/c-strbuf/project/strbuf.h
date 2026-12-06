#ifndef STRBUF_H
#define STRBUF_H
#include <stddef.h>

typedef struct {
    char *data;   /* always NUL-terminated once anything was appended; NULL when empty */
    size_t len;   /* bytes in use, without the terminator */
    size_t cap;   /* bytes allocated */
} strbuf;

void strbuf_init(strbuf *b);
void strbuf_free(strbuf *b);
/* Appends n bytes of s. Returns 0, or -1 when memory cannot be allocated. */
int strbuf_append(strbuf *b, const char *s, size_t n);
/* The contents as a C string; "" for an empty buffer. */
const char *strbuf_str(const strbuf *b);

#endif
