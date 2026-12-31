TARGET = i686-unknown-linux-gnu
LIB    = target/$(TARGET)/release/libmm.a
CC     = gcc
CFLAGS = -Wall -O2 -m32 -g -Ihandout
LDLIBS = -lgcc_s -lpthread -ldl -lm
CSRC   = $(addprefix handout/,mdriver.c memlib.c fsecs.c fcyc.c clock.c ftimer.c)

.PHONY: lib run test clean

mdriver: $(CSRC) lib
	$(CC) $(CFLAGS) -o $@ $(CSRC) $(LIB) $(LDLIBS)

lib:
	cargo build --release --target $(TARGET)

run: mdriver
	./mdriver -V -f handout/short1-bal.rep

test: lib
	$(CC) $(CFLAGS) tests/stress.c $(LIB) $(LDLIBS) -o target/stress
	./target/stress

clean:
	cargo clean
	rm -f mdriver
