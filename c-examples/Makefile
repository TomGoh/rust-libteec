CC = gcc
CFLAGS = -I./include/ -D_GNU_SOURCE -DBINARY_PREFIX=\"TEEC\"

safe_cflags = -Wall -Werror -Wl,--as-needed -Wl,-z,relro -Wl,-z,now -fPIE -pie -fstack-protector-strong -Wl,-z,relro -Wl,-z,now -Wl,-z,noexecstack $(CFLAGS)
safe_procflags = $(safe_cflags) -fPIE -fpie -Os

RUST_LIB_TARGET_PATH = $(CURDIR)/../target/
CC_CLIENT_SO_NAME = cc_teec
CC_CLIENT_SO_PATH = $(shell find $(RUST_LIB_TARGET_PATH) -name lib$(CC_CLIENT_SO_NAME).so | sort -r -V | head -1 | xargs realpath)
CC_CLIENT_SO_DIR = $(shell dirname $(CC_CLIENT_SO_PATH))

BOX_TARGET = box_test
BOX_SRCS = box_test.c tee_client.c

CA_TEST_TARGET = ca_test
CA_TEST_SRCS = ca_test.c tee_client.c

all:
	$(CC) $(BOX_SRCS) -o $(BOX_TARGET) $(safe_procflags) -L$(CC_CLIENT_SO_DIR) $(CC_CLIENT_SO_PATH) -l$(CC_CLIENT_SO_NAME)
	$(CC) $(CA_TEST_SRCS) -o $(CA_TEST_TARGET) $(safe_procflags) -L$(CC_CLIENT_SO_DIR) $(CC_CLIENT_SO_PATH) -l$(CC_CLIENT_SO_NAME)

clean:
	rm -rf $(BOX_TARGET) $(CA_TEST_TARGET)
