CC := gcc

DEBUG ?= 0

BOX_TARGET := box_test
CA_TARGET := ca_test
TARGETS := $(BOX_TARGET) $(CA_TARGET)

TEE_CLIENT_SRC := tee_client.c
BOX_SRCS := box_test.c $(TEE_CLIENT_SRC)
CA_SRCS := ca_test.c $(TEE_CLIENT_SRC)
ALL_SRCS := $(BOX_SRCS) $(CA_SRCS)

INC_DIR := include

# 尝试查找 Rust 库
RUST_LIB_PATH := $(shell find $(RUST_TARGET_BUILD_DIR) -name "$(RUST_LIB_FILE)" 2>/dev/null | sort -r | head -1)

# 如果没找到，使用对应构建模式的目录
ifeq ($(RUST_LIB_PATH),)
$(error not found $(RUST_LIB_PATH))
endif

RUST_LIB_DIR := $(shell dirname $(RUST_LIB_PATH))

BASE_CFLAGS := \
	-I$(INC_DIR) \
	-D_GNU_SOURCE \
	-DBINARY_PREFIX=\"TEEC\" \
	-std=gnu11

# 安全编译选项
SECURITY_CFLAGS := \
	-Wall \
	-Werror \
	-Wextra \
	-Wformat-security \
	-Wstrict-prototypes \
	-Wshadow \
	-Wunused \
	-Wcast-align \
	-Wpointer-arith
	#-Wmissing-prototypes
	#-Wmissing-declarations

# 安全链接选项
SECURITY_LDFLAGS := \
	-Wl,--as-needed \
	-Wl,-z,relro \
	-Wl,-z,now \
	-Wl,-z,noexecstack \
	-Wl,--no-undefined \
	-Wl,--fatal-warnings

# 位置无关代码
PIE_CFLAGS := -fPIE -fpie
PIE_LDFLAGS := -pie

# 栈保护
STACK_PROTECTOR := -fstack-protector-strong

# 优化选项
ifeq ($(BUILD_MODE), release)
	OPTIMIZE_CFLAGS := -O2
	OPTIMIZE_LDFLAGS := -s
else
	OPTIMIZE_CFLAGS := -O0 -ggdb3
	OPTIMIZE_LDFLAGS := -g
endif

# 调试选项
ifeq ($(DEBUG), 1)
	DEBUG_CFLAGS := -g3
	DEBUG_LDFLAGS := -g
else
	DEBUG_CFLAGS :=
	DEBUG_LDFLAGS :=
endif

CFLAGS := \
	$(BASE_CFLAGS) \
	$(SECURITY_CFLAGS) \
	$(PIE_CFLAGS) \
	$(STACK_PROTECTOR) \
	$(OPTIMIZE_CFLAGS) \
	$(DEBUG_CFLAGS)

LDFLAGS := \
	$(PIE_LDFLAGS) \
	$(SECURITY_LDFLAGS) \
	$(OPTIMIZE_LDFLAGS) \
	$(DEBUG_LDFLAGS)

LIB_DIRS := -L$(RUST_LIB_DIR) $(RUST_LIB_PATH)
LIBS := -l$(RUST_LIB_NAME)

.PHONY: all
all:
	$(CC) $(CFLAGS) $(LDFLAGS) -o $(BOX_TARGET) $(BOX_SRCS) $(LIB_DIRS) $(LIBS)
	$(CC) $(CFLAGS) $(LDFLAGS) -o $(CA_TARGET) $(CA_SRCS) $(LIB_DIRS) $(LIBS)

.PHONY: clean
clean:
	rm -rf $(TARGETS)

.SECONDARY:
.SUFFIXES:
.PHONY: all clean