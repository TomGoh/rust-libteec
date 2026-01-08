#ifndef TEE_CLIENT_API_H
#define TEE_CLIENT_API_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <limits.h>

/*
 * 定义在打开会话或调用命令的操作负载中可用的内存引用数量。
 */
#define TEEC_CONFIG_PAYLOAD_REF_COUNT 4

/**
 * 定义单个共享内存块（包括 API 分配和 API 注册内存）的最大字节大小。
 * 这里没有一个通用的合理值（限制取决于具体配置），因此在本实现中
 * 不会强制任何限制。
 */
#define TEEC_CONFIG_SHAREDMEM_MAX_SIZE ULONG_MAX

/**
 * 标志常量，指示编码在操作负载（TEEC_Operation）中的参数类型，类型为 * uint32_t。
 *
 * TEEC_NONE                   未使用该参数。
 *
 * TEEC_VALUE_INPUT            参数为 TEEC_Value，作为输入传递。
 *
 * TEEC_VALUE_OUTPUT           参数为 TEEC_Value，作为输出传递。
 *
 * TEEC_VALUE_INOUT            参数为 TEEC_Value，既作为输入又作为输出，
 *                             同时具备 TEEC_VALUE_INPUT 和 TEEC_VALUE_OUTPUT 的语义。
 *
 * TEEC_MEMREF_TEMP_INPUT      参数为 TEEC_TempMemoryReference，描述一段在
 *                             操作期间需要临时注册的内存区域，且为输入。
 *
 * TEEC_MEMREF_TEMP_OUTPUT     与 TEEC_MEMREF_TEMP_INPUT 类似，但内存引用为
 *                             输出。实现可以在某些用例中更新 size 字段以
 *                             反映所需的输出大小。
 *
 * TEEC_MEMREF_TEMP_INOUT      临时内存引用，同时作为输入和输出。
 *
 * TEEC_MEMREF_WHOLE           参数为已注册的内存引用，指向其父内存块的
 *                             整个区域。该参数结构为 TEEC_RegisteredMemoryReference，
 *                             实现必须只读取 parent 字段，并且在操作完成后
 *                             可选择更新 size 字段。
 *
 * TEEC_MEMREF_PARTIAL_INPUT   已注册内存引用，指向父内存块的部分区域，
 *                             且为输入。
 *
 * TEEC_MEMREF_PARTIAL_OUTPUT  已注册内存引用，指向父内存块的部分区域，
 *                             且为输出。
 *
 * TEEC_MEMREF_PARTIAL_INOUT   已注册内存引用，指向父内存块的部分区域，
 *                             同时作为输入和输出。
 */
#define TEEC_NONE                   0x00000000
#define TEEC_VALUE_INPUT            0x00000001
#define TEEC_VALUE_OUTPUT           0x00000002
#define TEEC_VALUE_INOUT            0x00000003
#define TEEC_MEMREF_TEMP_INPUT      0x00000005
#define TEEC_MEMREF_TEMP_OUTPUT     0x00000006
#define TEEC_MEMREF_TEMP_INOUT      0x00000007
#define TEEC_MEMREF_WHOLE           0x0000000C
#define TEEC_MEMREF_PARTIAL_INPUT   0x0000000D
#define TEEC_MEMREF_PARTIAL_OUTPUT  0x0000000E
#define TEEC_MEMREF_PARTIAL_INOUT   0x0000000F

/**
 * 标志常量，表示 TEEC_Parameter 中内存的数据传输方向。
 * TEEC_MEM_INPUT 表示数据从客户端应用传向 TEE；
 * TEEC_MEM_OUTPUT 表示数据从 TEE 传回客户端应用。类型为 uint32_t。
 *
 * TEEC_MEM_INPUT   内存可用于将数据从客户端应用传递给受信任应用（TA）。
 * TEEC_MEM_OUTPUT  内存可用于将数据从受信任应用（TA）传回客户端应用。
 */
#define TEEC_MEM_INPUT   0x00000001
#define TEEC_MEM_OUTPUT  0x00000002

/**
 * 返回值。类型为 TEEC_Result。
 *
 * TEEC_SUCCESS                 操作成功。
 * TEEC_ERROR_GENERIC           一般性错误，原因不明确。
 * TEEC_ERROR_ACCESS_DENIED     访问权限不足。
 * TEEC_ERROR_CANCEL            操作被取消。
 * TEEC_ERROR_ACCESS_CONFLICT   并发访问导致冲突。
 * TEEC_ERROR_EXCESS_DATA       传入的数据超过请求操作允许的大小。
 * TEEC_ERROR_BAD_FORMAT        输入数据格式无效。
 * TEEC_ERROR_BAD_PARAMETERS    输入参数无效。
 * TEEC_ERROR_BAD_STATE         当前状态下不允许执行该操作。
 * TEEC_ERROR_ITEM_NOT_FOUND    未找到请求的数据项。
 * TEEC_ERROR_NOT_IMPLEMENTED   请求的操作应存在但尚未实现。
 * TEEC_ERROR_NOT_SUPPORTED     请求的操作在本实现中不受支持。
 * TEEC_ERROR_NO_DATA           缺少预期的数据。
 * TEEC_ERROR_OUT_OF_MEMORY     系统资源耗尽。
 * TEEC_ERROR_BUSY              系统正忙于处理其他任务。
 * TEEC_ERROR_COMMUNICATION     与远端通信失败。
 * TEEC_ERROR_SECURITY          检测到安全错误。
 * TEEC_ERROR_SHORT_BUFFER      提供的缓冲区太短，无法容纳输出。
 * TEEC_ERROR_EXTERNAL_CANCEL   由 Trusted User Interface 规范定义：外部事件导致。
 *                              用户界面操作被中止。
 * TEEC_ERROR_TARGET_DEAD       TA 已终止。
 */

/**
 *  标准定义的错误码
 */
#define TEEC_SUCCESS                       0x00000000
#define TEEC_ERROR_GENERIC                 0xFFFF0000
#define TEEC_ERROR_ACCESS_DENIED           0xFFFF0001
#define TEEC_ERROR_CANCEL                  0xFFFF0002
#define TEEC_ERROR_ACCESS_CONFLICT         0xFFFF0003
#define TEEC_ERROR_EXCESS_DATA             0xFFFF0004
#define TEEC_ERROR_BAD_FORMAT              0xFFFF0005
#define TEEC_ERROR_BAD_PARAMETERS          0xFFFF0006
#define TEEC_ERROR_BAD_STATE               0xFFFF0007
#define TEEC_ERROR_ITEM_NOT_FOUND          0xFFFF0008
#define TEEC_ERROR_NOT_IMPLEMENTED         0xFFFF0009
#define TEEC_ERROR_NOT_SUPPORTED           0xFFFF000A
#define TEEC_ERROR_NO_DATA                 0xFFFF000B
#define TEEC_ERROR_OUT_OF_MEMORY           0xFFFF000C
#define TEEC_ERROR_BUSY                    0xFFFF000D
#define TEEC_ERROR_COMMUNICATION           0xFFFF000E
#define TEEC_ERROR_SECURITY                0xFFFF000F
#define TEEC_ERROR_SHORT_BUFFER            0xFFFF0010
#define TEEC_ERROR_EXTERNAL_CANCEL          0xFFFF0011
#define TEEC_ERROR_TARGET_DEAD             0xFFFF3024

/**
 * 错误来源（类型为 TEEC_ErrorOrigin），用于指示某个返回值来自软件栈的哪一层。
 *
 * TEEC_ORIGIN_API          错误来源于 TEE 客户端 API 的实现。
 * TEEC_ORIGIN_COMMS        错误来源于底层通信栈（负责连接 rich OS 与 TEE）。
 * TEEC_ORIGIN_TEE          错误来源于通用的 TEE 代码。
 * TEEC_ORIGIN_TRUSTED_APP  错误来源于受信任应用（TA）代码。
 */
#define TEEC_ORIGIN_API          0x00000001
#define TEEC_ORIGIN_COMMS        0x00000002
#define TEEC_ORIGIN_TEE          0x00000003
#define TEEC_ORIGIN_TRUSTED_APP  0x00000004

/**
 * 会话登录方法，用于作为 `TEEC_OpenSession()` 的 `connectionMethod` 参数，类型为 `uint32_t`。
 *
 * TEEC_LOGIN_PUBLIC    	不提供登录数据。
 * TEEC_LOGIN_USER         	提供关于运行客户端进程的用户的登录数据。
 * TEEC_LOGIN_GROUP        	提供关于运行客户端进程的组的登录数据。
 * TEEC_LOGIN_APPLICATION  	提供关于运行的客户端应用自身的登录数据。
 * TEEC_LOGIN_USER_APPLICATION  提供关于用户和运行的客户端应用自身的登录数据。
 * TEEC_LOGIN_GROUP_APPLICATION 提供关于组和运行的客户端应用自身的登录数据。
 */
#define TEEC_LOGIN_PUBLIC       0x00000000
#define TEEC_LOGIN_USER         0x00000001
#define TEEC_LOGIN_GROUP        0x00000002
#define TEEC_LOGIN_APPLICATION  0x00000004
#define TEEC_LOGIN_USER_APPLICATION  0x00000005
#define TEEC_LOGIN_GROUP_APPLICATION  0x00000006

/**
 * 根据提供的类型对 `paramTypes` 进行编码。
 *
 * @param p0 第一个参数的类型。
 * @param p1 第二个参数的类型。
 * @param p2 第三个参数的类型。
 * @param p3 第四个参数的类型。
 */
#define TEEC_PARAM_TYPES(p0, p1, p2, p3) \
	((p0) | ((p1) << 4) | ((p2) << 8) | ((p3) << 12))

/**
 * 从 `paramType` 中获取第 i 个参数的类型。
 *
 * @param p `paramType` 的值。
 * @param i 要获取类型的第 i 个参数（从 0 开始）。
 */
#define TEEC_PARAM_TYPE_GET(p, i) (((p) >> (i * 4)) & 0xF)

typedef uint32_t TEEC_Result;

/**
 * struct TEEC_Context - 表示客户端应用与 TEE 之间的连接。
 */
typedef struct {
	struct {
		int fd;
		bool reg_mem;
		bool memref_null;
	} imp;
} TEEC_Context;

/**
 * 类型表示按照 RFC4122 定义的全局唯一资源标识符（UUID）。
 * 这些 UUID 用于标识受信任应用（Trusted Applications，TA）。
 */
typedef struct {
	uint32_t timeLow;
	uint16_t timeMid;
	uint16_t timeHiAndVersion;
	uint8_t clockSeqAndNode[8];
} TEEC_UUID;

/**
 * struct TEEC_SharedMemory - 客户端应用和受信任代码之间传输数据的内存。
 *
 * @param buffer      要与 TEE 共享或已共享的内存缓冲区。
 * @param size        缓冲区的字节大小。
 * @param flags       表示缓冲区属性的位向量。
 *                    该位向量可以包含 TEEC_MEM_INPUT 和/或 TEEC_MEM_OUTPUT 标志。
 *
 * 内存块是在客户端应用程序地址空间中分配的一段内存，
 * 可用于在该客户端应用与受信任应用之间传输数据。使用者负责填充 `buffer` 指针。
 */
typedef struct {
	void *buffer;
	size_t size;
	uint32_t flags;
	struct {
		int id;
		size_t alloced_size;
		void *shadow_buffer;
		int registered_fd;
		uint32_t flags;
	} imp;
} TEEC_SharedMemory;

/**
 * struct TEEC_TempMemoryReference - 临时内存引用，用于在客户端应用和受信任代码
 * 之间传输数据，仅在单次操作的持续期间有效。
 *
 * @param buffer  要传输数据给 TEE 的内存缓冲区。
 * @param size    缓冲区的字节大小。
 *
 * 该结构表示在操作期间临时注册的内存缓冲区。
 */
typedef struct {
	void *buffer;
	size_t size;
} TEEC_TempMemoryReference;

/**
 * struct TEEC_RegisteredMemoryReference - 使用预先注册或预分配的内存块在
/// 客户端应用和受信任代码之间传输数据。
 *
 * @param parent  指向一个 `TEEC_SharedMemory` 结构。该内存引用可以表示整个
 *                内存或其中的一部分。不得为 NULL。
 *
 * @param size    引用区域的字节大小。
 *
 * @param offset  从内存块起始处到被引用区域的字节偏移量。
 *
 */
typedef struct {
	TEEC_SharedMemory *parent;
	size_t size;
	size_t offset;
} TEEC_RegisteredMemoryReference;

/**
 * struct TEEC_Value - 小型原始数据容器。
 *
 * 此结构可用于在客户端应用与受信任代码之间传递少量原始数据，替代
 * 分配共享内存缓冲区的开销。
 *
 * @param a  第一个整数字段。
 *
 * @param b  第二个整数字段。
 */
typedef struct {
	uint32_t a;
	uint32_t b;
} TEEC_Value;

/**
 * union TEEC_Parameter - 传递数据时使用的内存容器，可以包含共享内存引用、
 *                        其部分区域或小型原始数据容器。
 *
 * @param tmpref  临时内存引用，仅在操作期间有效。
 *
 * @param memref  整个内存或其部分区域的引用。
 *
 * @param value   小型原始数据容器。
 */
typedef union {
	TEEC_TempMemoryReference tmpref;
	TEEC_RegisteredMemoryReference memref;
	TEEC_Value value;
} TEEC_Parameter;

/**
 * struct TEEC_Session - 表示客户端应用与受信任应用之间的会话连接。
 */
typedef struct {
	struct {
		TEEC_Context *ctx;
		uint32_t session_id;
	} imp;
} TEEC_Session;

/**
 * struct TEEC_Operation - 保存用于 `TEEC_InvokeCommand()` 的信息和内存引用。
 *
 * @param   started     如果客户端希望能够取消即将执行的操作，必须将该字段
 *                      初始化为 0。
 * @param   paramTypes  表示传递参数类型。使用 `TEEC_PARAM_TYPES` 宏来生成
 *                      正确的标志。若为 0，则表示所有参数均为 `TEEC_NONE`。
 * @param   params      类型为 `TEEC_Parameter` 的参数数组。
 * @param   imp         实现定义字段。imp 中包含 `session` 字段，表示
 *                      与该操作关联的最近一次会话的内部指针。
 *
 */
typedef struct {
	uint32_t started;
	uint32_t paramTypes;
	TEEC_Parameter params[TEEC_CONFIG_PAYLOAD_REF_COUNT];
	struct {
		TEEC_Session *session;
	} imp;
} TEEC_Operation;

/**
 * TEEC_InitializeContext() - 初始化一个上下文，保存与指定 TEE 的连接信息。
 *
 * @param name    指向以 NUL 结尾的字符串，标识要连接的 TEE。如果 `name` 为
 *                NULL，则连接到默认的 TEE。对于本 API 实现，唯一支持的值
 *                是 NULL。
 *
 * @param context 要初始化的上下文结构体指针。
 *
 * @return TEEC_SUCCESS  初始化成功。
 * @return TEEC_Result   出现错误。
 */
TEEC_Result TEEC_InitializeContext(const char *name, TEEC_Context *context);

/**
 * TEEC_FinalizeContext() - 销毁保存连接信息的上下文。
 *
 * 该函数用于销毁已初始化的 TEE 上下文，关闭客户端应用与 TEE 之间的连接。
 * 仅当与该上下文关联的所有会话已关闭且所有共享内存块已释放时才可调用。
 *
 * @param context       要销毁的上下文。
 */
void TEEC_FinalizeContext(TEEC_Context *context);

/**
 * TEEC_OpenSession() - 与指定的受信任应用打开一个新会话。
 *
 * @param context            已初始化的 TEE 上下文，在其作用域内打开会话。
 * @param session            要初始化的会话结构体指针。
 * @param destination        标识要打开会话的受信任应用的 UUID 结构。
 * @param connectionMethod   要使用的连接方法。
 * @param connectionData     与所选连接方法有关的连接数据。本实现不支持，
 *                           应设置为 NULL。
 * @param operation          用于会话的操作结构。若不需要则传入 NULL。
 * @param returnOrigin       若函数返回非 TEEC_SUCCESS，此参数将保存错误来源。
 *
 * @return TEEC_SUCCESS      成功打开会话。
 * @return TEEC_Result       出现错误。
 */
TEEC_Result TEEC_OpenSession(TEEC_Context *context,
			     TEEC_Session *session,
			     const TEEC_UUID *destination,
			     uint32_t connectionMethod,
			     const void *connectionData,
			     TEEC_Operation *operation,
			     uint32_t *returnOrigin);

/**
 * TEEC_CloseSession() - 关闭已与受信任应用打开的会话。
 *
 * @param session 要关闭的会话。
 */
void TEEC_CloseSession(TEEC_Session *session);

/**
 * TEEC_InvokeCommand() - 在指定的受信任应用中执行命令。
 *
 * @param session        已打开的受信任应用会话句柄。
 * @param commandID      要在受信任应用中调用的命令标识符。
 * @param operation      用于调用命令的操作结构；若不需要则传入 NULL。
 * @param returnOrigin   若函数返回非 TEEC_SUCCESS，此参数将保存错误来源。
 *
 * @return TEEC_SUCCESS  操作成功。
 * @return TEEC_Result   出现错误。
 */
TEEC_Result TEEC_InvokeCommand(TEEC_Session *session,
			       uint32_t commandID,
			       TEEC_Operation *operation,
			       uint32_t *returnOrigin);

/**
 * TEEC_RegisterSharedMemory() - 将现有内存块注册为在指定上下文作用域内的
 * 共享内存块。
 *
 * @param context    已初始化的 TEE 上下文。
 * @param sharedMem  要注册的共享内存结构指针。
 *
 * @return TEEC_SUCCESS              注册成功。
 * @return TEEC_ERROR_OUT_OF_MEMORY  内存不足。
 * @return TEEC_Result               其他错误。
 */
TEEC_Result TEEC_RegisterSharedMemory(TEEC_Context *context,
				      TEEC_SharedMemory *sharedMem);

/**
 * TEEC_AllocateSharedMemory() - 为 TEE 分配共享内存。
 *
 * @param context     已初始化的 TEE 上下文。
 * @param sharedMem   指向要分配的共享内存结构的指针（由调用者填写希望的属性）。
 *
 * @return TEEC_SUCCESS              分配/注册成功。
 * @return TEEC_ERROR_OUT_OF_MEMORY  内存不足。
 * @return TEEC_Result               其他错误。
 */
TEEC_Result TEEC_AllocateSharedMemory(TEEC_Context *context,
				      TEEC_SharedMemory *sharedMem);

/**
 * TEEC_ReleaseSharedMemory() - 释放或取消注册共享内存。
 *
 * @param sharedMem  要释放或取消注册的共享内存指针。
 */
void TEEC_ReleaseSharedMemory(TEEC_SharedMemory *sharedMemory);

/**
 * TEEC_RequestCancellation() - 请求取消正在等待的打开会话或命令调用。
 *
 * @param operation 指向先前传递给 open session 或 invoke 的操作结构的指针。
 */
void TEEC_RequestCancellation(TEEC_Operation *operation);

#ifdef __cplusplus
}
#endif

#endif
