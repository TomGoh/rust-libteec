// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2025-2026 KylinSoft Co., Ltd. <https://www.kylinos.cn/>
// See LICENSES for license details.

#include <stdio.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>

#include "tee_client_api.h"
#include "teec_trace.h"

#define ARRAY_SIZE(array)    (sizeof(array) / sizeof(array[0]))

#define MEM_TEST_UUID \
{ 0x9b28392f, 0x39d2, 0x497d, { \
    0x91, 0xaf, 0xb6, 0x60, 0x0e, 0x3d, 0x6a, 0x3e } }

/* TA 命令定义 */
#define TA_TEST_CMD_MEM_ACCESS_WHOLE    0
#define TA_TEST_CMD_MEM_ACCESS_PARTIAL  1

extern TEEC_Result init_tee_context(TEEC_Context *ctx);
extern TEEC_Result open_tee_session(TEEC_Context *ctx, TEEC_Session *session,
                                    TEEC_UUID *uuid, uint32_t *ret_orig);

static TEEC_UUID uuid = MEM_TEST_UUID;
TEEC_Context test_ctx = { };

/**
 * @brief 检查缓冲区指定范围内的所有字节是否都是指定值
 *
 * @param buffer 待检查的缓冲区
 * @param start 起始位置
 * @param end 结束位置（包含）
 * @param value 期望的值
 * @return true 范围内所有字节都等于 value
 * @return false 范围内有字节不等于 value 或参数无效
 */
static bool is_buffer_range_constant(const uint8_t *buffer, size_t start, size_t end, uint8_t value)
{
    if (buffer == NULL || start > end) {
        return false;
    }

    size_t length = end - start + 1;

    if (length <= 8) {
        for (size_t i = start; i <= end; i++) {
            if (buffer[i] != value) {
                return false;
            }
        }
        return true;
    }

    uint8_t *temp = (uint8_t*)malloc(length);
    if (temp == NULL) {
        for (size_t i = start; i <= end; i++) {
            if (buffer[i] != value) {
                return false;
            }
        }
        return true;
    }
    
    memset(temp, value, length);
    bool result = (memcmp(buffer + start, temp, length) == 0);
    free(temp);

    return result;
}

/**
 * @brief 执行 WHOLE 内存引用测试
 *
 * @param session 已打开的会话
 * @param shm 共享内存指针
 * @param n 测试模式标识符，用于数据验证
 * @param size 共享内存大小
 * @param ret_orig 错误起源指针
 * @return TEEC_Result 操作结果
 */
static TEEC_Result execute_whole_test(TEEC_Session *session,
                                      TEEC_SharedMemory *shm,
                                      unsigned int n,
                                      size_t size,
                                      uint32_t *ret_orig)
{
    TEEC_Result res;
    TEEC_Operation op = { };

    /* 设置操作参数并调用命令 */
    memset(&op, 0, sizeof(op));
    op.paramTypes = TEEC_PARAM_TYPES(TEEC_VALUE_INPUT, TEEC_MEMREF_WHOLE,
                                     TEEC_NONE, TEEC_NONE);
    op.params[0].value.a = (uint32_t)n;
    op.params[1].memref.parent = shm;
    op.params[1].memref.size = size;

    res = TEEC_InvokeCommand(session, TA_TEST_CMD_MEM_ACCESS_WHOLE, &op,
                             ret_orig);
    if (res != TEEC_SUCCESS) {
        EMSG("TEEC_InvokeCommand failed with code 0x%x origin 0x%x",
             res, *ret_orig);
    } else {
        printf("TEEC_InvokeCommand success: ");
        if (is_buffer_range_constant((uint8_t *)shm->buffer, 0, size - 1, (uint8_t)n))
            printf("buffer data is valid\n");
        else
            printf("buffer data is invalid\n");
    }

    return res;
}

/**
 * @brief 执行 WHOLE 内存引用测试（包含分配和注册两种方式）
 *
 * @param n 测试模式标识符，用于数据验证
 * @param size 共享内存大小
 * @return TEEC_Result 操作结果
 */
static TEEC_Result test_mem_whole(unsigned int n, size_t size)
{
    uint32_t ret_orig;
    TEEC_Result res;
    TEEC_Session session = { };
    TEEC_SharedMemory shm = { };
    uint8_t buffer[size];

    res = init_tee_context(&test_ctx);
    if (res != TEEC_SUCCESS) {
        return res;
    }

    printf("测试1: 使用分配的共享内存，大小: %zu，测试值: %u\n", size, n);

    shm.size = size;
    shm.flags = TEEC_MEM_INPUT | TEEC_MEM_OUTPUT;

    res = TEEC_AllocateSharedMemory(&test_ctx, &shm);
    if (res != TEEC_SUCCESS) {
        EMSG("TEEC_AllocateSharedMemory failed with code 0x%x", res);
        TEEC_FinalizeContext(&test_ctx);
        return res;
    }

    res = open_tee_session(&test_ctx, &session, &uuid, &ret_orig);
    if (res != TEEC_SUCCESS) {
        goto cleanup_allocated;
    }

    execute_whole_test(&session, &shm, n, size, &ret_orig);

    TEEC_ReleaseSharedMemory(&shm);

    printf("测试2: 使用注册的共享内存，大小: %zu，测试值: %u\n", size, n);

    memset(&shm, 0, sizeof(shm));
    memset(buffer, 0, size);

    shm.flags = TEEC_MEM_INPUT | TEEC_MEM_OUTPUT;
    shm.buffer = buffer;
    shm.size = size;

    res = TEEC_RegisterSharedMemory(&test_ctx, &shm);
    if (res != TEEC_SUCCESS) {
        EMSG("TEEC_RegisterSharedMemory failed with code 0x%x", res);
        TEEC_CloseSession(&session);
        TEEC_FinalizeContext(&test_ctx);
        return res;
    }

    execute_whole_test(&session, &shm, n, size, &ret_orig);

    TEEC_CloseSession(&session);
    TEEC_ReleaseSharedMemory(&shm);
    TEEC_FinalizeContext(&test_ctx);

    return res;

cleanup_allocated:
    TEEC_ReleaseSharedMemory(&shm);
    TEEC_FinalizeContext(&test_ctx);
    return res;
}

/**
 * @brief 执行单个 PARTIAL 内存引用测试
 *
 * @param session 已打开的会话
 * @param shm 共享内存指针
 * @param ret_orig 错误起源指针
 * @return TEEC_Result 操作结果
 */
static TEEC_Result execute_partial_test(TEEC_Session *session,
                                        TEEC_SharedMemory *shm,
                                        uint32_t *ret_orig)
{
    TEEC_Result res;
    TEEC_Operation op = { };
    const size_t page_size = 4096;

    memset(&op, 0, sizeof(op));
    op.paramTypes = TEEC_PARAM_TYPES(TEEC_MEMREF_PARTIAL_INPUT,
                                     TEEC_MEMREF_PARTIAL_INPUT,
                                     TEEC_MEMREF_PARTIAL_OUTPUT,
                                     TEEC_MEMREF_PARTIAL_OUTPUT);

    /* 参数 0: 第 0-1 页作为输入 */
    op.params[0].memref.parent = shm;
    op.params[0].memref.size = page_size;
    op.params[0].memref.offset = 0;

    /* 参数 1: 第 1-2 页作为输入 */
    op.params[1].memref.parent = shm;
    op.params[1].memref.size = page_size;
    op.params[1].memref.offset = page_size;

    /* 参数 2: 第 4-5 页作为输出 */
    op.params[2].memref.parent = shm;
    op.params[2].memref.size = page_size;
    op.params[2].memref.offset = 4 * page_size;

    /* 参数 3: 第 6-8 页作为输出 */
    op.params[3].memref.parent = shm;
    op.params[3].memref.size = 2 * page_size;
    op.params[3].memref.offset = 6 * page_size;

    res = TEEC_InvokeCommand(session, TA_TEST_CMD_MEM_ACCESS_PARTIAL, &op,
                             ret_orig);
    if (res != TEEC_SUCCESS) {
        EMSG("TEEC_InvokeCommand failed with code 0x%x origin 0x%x",
             res, *ret_orig);
    } else {
        printf("TEEC_InvokeCommand success: ");
        /* 验证数据模式 */
        if (is_buffer_range_constant((uint8_t *)shm->buffer, 0, (4 * page_size) - 1, 0) &&
                is_buffer_range_constant((uint8_t *)shm->buffer, 4 *  page_size, (5 * page_size) - 1, 1) &&
                is_buffer_range_constant((uint8_t *)shm->buffer, 5 *  page_size, (6 * page_size) - 1, 0) &&
                is_buffer_range_constant((uint8_t *)shm->buffer, 6 * page_size, (8 * page_size) - 1, 2))
            printf("buffer data is valid\n");
        else
            printf("buffer data is invalid\n");
    }

    return res;
}

/**
 * @brief 执行 PARTIAL 内存引用测试
 *
 * @return TEEC_Result 操作结果
 */
static TEEC_Result test_mem_partial(void)
{
    uint32_t ret_orig;
    TEEC_Result res;
    TEEC_Session session = { };
    TEEC_SharedMemory shm = { };
    uint8_t buffer[(8 * 4096) + 1];

    res = init_tee_context(&test_ctx);
    if (res != TEEC_SUCCESS) {
        return res;
    }

    printf("测试1: 使用分配的共享内存\n");

    shm.size = 8 * 4096;
    shm.flags = TEEC_MEM_INPUT | TEEC_MEM_OUTPUT;

    res = TEEC_AllocateSharedMemory(&test_ctx, &shm);
    if (res != TEEC_SUCCESS) {
        EMSG("TEEC_AllocateSharedMemory failed with code 0x%x", res);
        TEEC_FinalizeContext(&test_ctx);
        return res;
    }

    res = open_tee_session(&test_ctx, &session, &uuid, &ret_orig);
    if (res != TEEC_SUCCESS) {
        goto cleanup_allocated;
    }

    execute_partial_test(&session, &shm, &ret_orig);

    TEEC_ReleaseSharedMemory(&shm);

    printf("测试2: 使用注册的共享内存\n");

    memset(&shm, 0, sizeof(shm));
    memset(buffer, 0, sizeof(buffer));

    shm.flags = TEEC_MEM_INPUT | TEEC_MEM_OUTPUT;
    shm.buffer = buffer;
    shm.size = sizeof(buffer);

    res = TEEC_RegisterSharedMemory(&test_ctx, &shm);
    if (res != TEEC_SUCCESS) {
        EMSG("TEEC_RegisterSharedMemory failed with code 0x%x", res);
        TEEC_CloseSession(&session);
        TEEC_FinalizeContext(&test_ctx);
        return res;
    }

    execute_partial_test(&session, &shm, &ret_orig);

    TEEC_CloseSession(&session);
    TEEC_ReleaseSharedMemory(&shm);
    TEEC_FinalizeContext(&test_ctx);

    return res;

cleanup_allocated:
    TEEC_ReleaseSharedMemory(&shm);
    TEEC_FinalizeContext(&test_ctx);
    return res;
}

int main(void)
{
    unsigned int idx = 0;
    size_t memref_sz[] = { 1024, 65536 };

    /* 测试不同大小的 WHOLE 内存引用 */
    for (idx = 0; idx < ARRAY_SIZE(memref_sz); idx++) {
        printf("\n=== 测试 TEEC_MEMREF_WHOLE 内存引用，大小: %zu ===\n", memref_sz[idx]);
        test_mem_whole(idx + 1, memref_sz[idx]);
    }

    printf("\n=== 测试 TEEC_MEMREF_PARTIAL 内存引用 ===\n");
    test_mem_partial();

    return 0;
}
