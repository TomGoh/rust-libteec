#ifndef TEE_CLIENT_API_EXTENSIONS_H
#define TEE_CLIENT_API_EXTENSIONS_H

#include <tee_client_api.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * TEEC_RegisterMemoryFileDescriptor() - 将一段现有内存注册为指定上下文范围内的共享内存块。
 *
 * @param context 已初始化的TEE上下文结构，用于界定会话范围。
 * @param sharedMem 指向待注册共享内存结构的指针。
 * @param fd 目标内存的文件描述符。
 *
 * @return TEEC_SUCCESS 注册成功。
 * @return TEEC_ERROR_OUT_OF_MEMORY 内存耗尽。
 * @return TEEC_Result 其他执行失败情况。
*/
TEEC_Result TEEC_RegisterSharedMemoryFileDescriptor(TEEC_Context *context,
                                                    TEEC_SharedMemory *sharedMem,
                                                    int fd);

#ifdef __cplusplus
}
#endif

#endif
