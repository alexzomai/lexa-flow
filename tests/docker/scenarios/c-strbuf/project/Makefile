CFLAGS = -std=c11 -Wall -Wextra -Werror -O1 -g

build/test_strbuf: strbuf.c strbuf.h tests/test_strbuf.c
	mkdir -p build
	$(CC) $(CFLAGS) -I. -o $@ strbuf.c tests/test_strbuf.c

test: build/test_strbuf
	./build/test_strbuf

clean:
	rm -rf build

.PHONY: test clean
