use std::os::raw::{c_int, c_void};

/// 定义在打开会话或调用命令的操作负载中可用的内存引用数量。
pub const TEEC_CONFIG_PAYLOAD_REF_COUNT: usize = 4;

/// 定义单个数据内存块（包括 API 分配和 API 注册内存）的最大字节大小。
/// 这里没有一个通用的合理值（限制取决于具体配置），因此在本实现中
/// 不会强制任何限制。
pub const TEEC_CONFIG_SHAREDMEM_MAX_SIZE: u64 = u64::MAX;

/// 标志常量，指示编码在操作负载（TEEC_Operation）中的参数类型，类型为 * uint32_t。
/// TEEC_NONE                   未使用该参数。
///
/// TEEC_VALUE_INPUT            参数为 TEEC_Value，作为输入传递。
///
/// TEEC_VALUE_OUTPUT           参数为 TEEC_Value，作为输出传递。
///
/// TEEC_VALUE_INOUT            参数为 TEEC_Value，既作为输入又作为输出，
///                             同时具备 TEEC_VALUE_INPUT 和 TEEC_VALUE_OUTPUT 的语义。
///
/// TEEC_MEMREF_TEMP_INPUT      参数为 TEEC_TempMemoryReference，描述一段在
///                             操作期间需要临时注册的内存区域，且为输入。
///
/// TEEC_MEMREF_TEMP_OUTPUT     与 TEEC_MEMREF_TEMP_INPUT 类似，但内存引用为
///                             输出。实现可以在某些用例中更新 size 字段以
///                             反映所需的输出大小。
///
/// TEEC_MEMREF_TEMP_INOUT      临时内存引用，同时作为输入和输出。
///
/// TEEC_MEMREF_WHOLE           参数为已注册的内存引用，指向其父内存块的
///                             整个区域。该参数结构为 TEEC_RegisteredMemoryReference，
///                             实现必须只读取 parent 字段，并且在操作完成后
///                             可选择更新 size 字段。
///
/// TEEC_MEMREF_PARTIAL_INPUT   已注册内存引用，指向父内存块的部分区域，
///                             且为输入。
///
/// TEEC_MEMREF_PARTIAL_OUTPUT  已注册内存引用，指向父内存块的部分区域，
///                             且为输出。
///
/// TEEC_MEMREF_PARTIAL_INOUT   已注册内存引用，指向父内存块的部分区域，
///                             同时作为输入和输出。
pub const TEEC_NONE: u32 = 0x00000000;
pub const TEEC_VALUE_INPUT: u32 = 0x00000001;
pub const TEEC_VALUE_OUTPUT: u32 = 0x00000002;
pub const TEEC_VALUE_INOUT: u32 = 0x00000003;
pub const TEEC_MEMREF_TEMP_INPUT: u32 = 0x00000005;
pub const TEEC_MEMREF_TEMP_OUTPUT: u32 = 0x00000006;
pub const TEEC_MEMREF_TEMP_INOUT: u32 = 0x00000007;
pub const TEEC_MEMREF_WHOLE: u32 = 0x0000000C;
pub const TEEC_MEMREF_PARTIAL_INPUT: u32 = 0x0000000D;
pub const TEEC_MEMREF_PARTIAL_OUTPUT: u32 = 0x0000000E;
pub const TEEC_MEMREF_PARTIAL_INOUT: u32 = 0x0000000F;

/// 标志常量，表示 TEEC_Parameter 中内存的数据传输方向。
/// TEEC_MEM_INPUT 表示数据从客户端应用传向 TEE；
/// TEEC_MEM_OUTPUT 表示数据从 TEE 传回客户端应用。类型为 uint32_t。
///
/// TEEC_MEM_INPUT   内存可用于将数据从客户端应用传递给受信任应用（TA）。
/// TEEC_MEM_OUTPUT  内存可用于将数据从受信任应用（TA）传回客户端应用。
pub const TEEC_MEM_INPUT: u32 = 0x00000001;
pub const TEEC_MEM_OUTPUT: u32 = 0x00000002;

/// 返回值。类型为 TEEC_Result。
///
/// TEEC_SUCCESS                 操作成功。
/// TEEC_ERROR_GENERIC           一般性错误，原因不明确。
/// TEEC_ERROR_ACCESS_DENIED     访问权限不足。
/// TEEC_ERROR_CANCEL            操作被取消。
/// TEEC_ERROR_ACCESS_CONFLICT   并发访问导致冲突。
/// TEEC_ERROR_EXCESS_DATA       传入的数据超过请求操作允许的大小。
/// TEEC_ERROR_BAD_FORMAT        输入数据格式无效。
/// TEEC_ERROR_BAD_PARAMETERS    输入参数无效。
/// TEEC_ERROR_BAD_STATE         当前状态下不允许执行该操作。
/// TEEC_ERROR_ITEM_NOT_FOUND    未找到请求的数据项。
/// TEEC_ERROR_NOT_IMPLEMENTED   请求的操作应存在但尚未实现。
/// TEEC_ERROR_NOT_SUPPORTED     请求的操作在本实现中不受支持。
/// TEEC_ERROR_NO_DATA           缺少预期的数据。
/// TEEC_ERROR_OUT_OF_MEMORY     系统资源耗尽。
/// TEEC_ERROR_BUSY              系统正忙于处理其他任务。
/// TEEC_ERROR_COMMUNICATION     与远端通信失败。
/// TEEC_ERROR_SECURITY          检测到安全错误。
/// TEEC_ERROR_SHORT_BUFFER      提供的缓冲区太短，无法容纳输出。
/// TEEC_ERROR_EXTERNAL_CANCEL   由 Trusted User Interface 规范定义：外部事件导致。
///                              用户界面操作被中止。
/// TEEC_ERROR_TARGET_DEAD       TA 已终止。
///  标准定义的错误码
pub const TEEC_SUCCESS: u32 = 0x00000000;
pub const TEEC_ERROR_GENERIC: u32 = 0xFFFF0000;
pub const TEEC_ERROR_ACCESS_DENIED: u32 = 0xFFFF0001;
pub const TEEC_ERROR_CANCEL: u32 = 0xFFFF0002;
pub const TEEC_ERROR_ACCESS_CONFLICT: u32 = 0xFFFF0003;
pub const TEEC_ERROR_EXCESS_DATA: u32 = 0xFFFF0004;
pub const TEEC_ERROR_BAD_FORMAT: u32 = 0xFFFF0005;
pub const TEEC_ERROR_BAD_PARAMETERS: u32 = 0xFFFF0006;
pub const TEEC_ERROR_BAD_STATE: u32 = 0xFFFF0007;
pub const TEEC_ERROR_ITEM_NOT_FOUND: u32 = 0xFFFF0008;
pub const TEEC_ERROR_NOT_IMPLEMENTED: u32 = 0xFFFF0009;
pub const TEEC_ERROR_NOT_SUPPORTED: u32 = 0xFFFF000A;
pub const TEEC_ERROR_NO_DATA: u32 = 0xFFFF000B;
pub const TEEC_ERROR_OUT_OF_MEMORY: u32 = 0xFFFF000C;
pub const TEEC_ERROR_BUSY: u32 = 0xFFFF000D;
pub const TEEC_ERROR_COMMUNICATION: u32 = 0xFFFF000E;
pub const TEEC_ERROR_SECURITY: u32 = 0xFFFF000F;
pub const TEEC_ERROR_SHORT_BUFFER: u32 = 0xFFFF0010;
pub const TEEC_ERROR_EXTERNAL_CANCEL: u32 = 0xFFFF0011;
pub const TEEC_ERROR_TARGET_DEAD: u32 = 0xFFFF3024;

/// 错误来源（类型为 TEEC_ErrorOrigin），用于指示某个返回值来自软件栈的哪一层。
///
/// TEEC_ORIGIN_API          错误来源于 TEE 客户端 API 的实现。
/// TEEC_ORIGIN_COMMS        错误来源于底层通信栈（负责连接 rich OS 与 TEE）。
/// TEEC_ORIGIN_TEE          错误来源于通用的 TEE 代码。
/// TEEC_ORIGIN_TRUSTED_APP  错误来源于受信任应用（TA）代码。
pub const TEEC_ORIGIN_API: u32 = 0x00000001;
pub const TEEC_ORIGIN_COMMS: u32 = 0x00000002;
pub const TEEC_ORIGIN_TEE: u32 = 0x00000003;
pub const TEEC_ORIGIN_TRUSTED_APP: u32 = 0x00000004;

/// 会话登录方法，用于作为 `TEEC_OpenSession()` 的 `connectionMethod` 参数，类型为 `uint32_t`。
///
/// TEEC_LOGIN_PUBLIC         不提供登录数据。
/// TEEC_LOGIN_USER           提供关于运行客户端进程的用户的登录数据。
/// TEEC_LOGIN_GROUP          提供关于运行客户端进程的组的登录数据。
/// TEEC_LOGIN_APPLICATION    提供关于运行的客户端应用自身的登录数据。
/// TEEC_LOGIN_USER_APPLICATION  提供关于用户和运行的客户端应用自身的登录数据。
/// TEEC_LOGIN_GROUP_APPLICATION 提供关于组和运行的客户端应用自身的登录数据。
pub const TEEC_LOGIN_PUBLIC: u32 = 0x00000000;
pub const TEEC_LOGIN_USER: u32 = 0x00000001;
pub const TEEC_LOGIN_GROUP: u32 = 0x00000002;
pub const TEEC_LOGIN_APPLICATION: u32 = 0x00000004;
pub const TEEC_LOGIN_USER_APPLICATION: u32 = 0x00000005;
pub const TEEC_LOGIN_GROUP_APPLICATION: u32 = 0x00000006;

/// 根据提供的类型对 `paramTypes` 进行编码。
///
/// @param p0 第一个参数的类型。
/// @param p1 第二个参数的类型。
/// @param p2 第三个参数的类型。
/// @param p3 第四个参数的类型。
#[inline]
pub fn TEEC_PARAM_TYPES(p0: u32, p1: u32, p2: u32, p3: u32) -> u32 {
    let tmp = p1 << 4 | p2 << 8 | p3 << 12;
    p0 | tmp
}

/// 从 `paramType` 中获取第 i 个参数的类型。
///
/// @param p `paramType` 的值。
/// @param i 要获取类型的第 i 个参数（从 0 开始）。
#[inline]
pub fn TEEC_PARAM_TYPE_GET(p: u32, i: usize) -> u32 {
    (p >> ((i as u32) * 4)) & 0xF
}

#[allow(non_camel_case_types)]
pub type TEEC_Result = u32;

/// struct TEEC_Context - 表示客户端应用与 TEE 之间的连接。
#[derive(Debug)]
#[repr(C)]
pub struct TEEC_Context {
    pub imp: TEEC_Context__Imp,
}

#[derive(Debug)]
#[repr(C)]
pub struct TEEC_Context__Imp {
    pub fd: c_int,
    pub reg_mem: bool,
    pub memref_null: bool,
}

/// 该类型表示按照 RFC4122 定义的全局唯一资源标识符（UUID）。
/// 这些 UUID 用于标识受信任应用（Trusted Applications，TA）。
#[derive(Debug)]
#[repr(C)]
pub struct TEEC_UUID {
    pub timeLow: u32,
    pub timeMid: u16,
    pub timeHiAndVersion: u16,
    pub clockSeqAndNode: [u8; 8usize],
}

/// struct TEEC_SharedMemory - 在客户端应用和受信任代码之间传输数据的内存。
///
/// @param buffer      要与 TEE 共享或已共享的内存缓冲区。
/// @param size        缓冲区的字节大小。
/// @param flags       表示缓冲区属性的位向量。
///                    该位向量可以包含 TEEC_MEM_INPUT 和/或 TEEC_MEM_OUTPUT 标志。
///
/// 共享内存块是在客户端应用程序地址空间中分配的一段内存，
/// 可用于在该客户端应用与受信任应用之间传输数据。使用者负责填充 `buffer` 指针。
#[derive(Debug)]
#[repr(C)]
pub struct TEEC_SharedMemory {
    pub buffer: *mut c_void,
    pub size: usize,
    pub flags: u32,
    pub imp: TEEC_SharedMemory__Imp,
}

#[derive(Debug)]
#[repr(C)]
pub struct TEEC_SharedMemory__Imp {
    pub id: c_int,
    pub alloced_size: usize,
    pub shadow_buffer: *mut c_void,
    pub registered_fd: c_int,
    pub flags: u32,
}

/// struct TEEC_TempMemoryReference - 临时内存引用，用于在客户端应用和受信任代码
/// 之间传输数据，仅在单次操作的持续期间有效。
///
/// @param buffer  要传输数据给 TEE 的内存缓冲区。
/// @param size    缓冲区的字节大小。
///
/// 该结构表示在操作期间临时注册的内存缓冲区。
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct TEEC_TempMemoryReference {
    pub buffer: *mut c_void,
    pub size: usize,
}

/// struct TEEC_RegisteredMemoryReference - 使用预先注册或预分配的内存块在
/// 客户端应用和受信任代码之间传输数据。
///
/// @param parent  指向一个 `TEEC_SharedMemory` 结构。该内存引用可以表示整个
///                内存或其中的一部分。不得为 NULL。
///
/// @param size    引用区域的字节大小。
///
/// @param offset  从内存块起始处到被引用区域的字节偏移量。
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct TEEC_RegisteredMemoryReference {
    pub parent: *mut TEEC_SharedMemory,
    pub size: usize,
    pub offset: usize,
}

/// struct TEEC_Value - 小型原始数据容器。
///
/// 此结构可用于在客户端应用与受信任代码之间传递少量原始数据，替代
/// 分配共享内存缓冲区的开销。
///
/// @param a  第一个整数字段。
/// @param b  第二个整数字段。
#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct TEEC_Value {
    pub a: u32,
    pub b: u32,
}

///  union TEEC_Parameter - 传递数据时使用的内存容器，可以包含共享内存引用、
///                         其部分区域或小型原始数据容器。
///
/// @param tmpref  临时内存引用，仅在操作期间有效。
/// @param memref  整个内存或其部分区域的引用。
/// @param value   小型原始数据容器。
#[derive(Copy, Clone)]
#[repr(C)]
pub union TEEC_Parameter {
    pub tmpref: TEEC_TempMemoryReference,
    pub memref: TEEC_RegisteredMemoryReference,
    pub value: TEEC_Value,
}

/// struct TEEC_Session - 表示客户端应用与受信任应用之间的会话连接。
#[derive(Debug)]
#[repr(C)]
pub struct TEEC_Session {
    pub imp: TEEC_Session__Imp,
}

#[derive(Debug)]
#[repr(C)]
pub struct TEEC_Session__Imp {
    pub ctx: *mut TEEC_Context,
    pub session_id: u32,
}

/// struct TEEC_Operation - 保存用于 `TEEC_InvokeCommand()` 的信息和内存引用。
///
/// @param   started     如果客户端希望能够取消即将执行的操作，必须将该字段
///                      初始化为 0。
/// @param   paramTypes  表示传递参数类型。使用 `TEEC_PARAM_TYPES` 来生成
///                      正确的标志。若为 0，则表示所有参数均为 `TEEC_NONE`。
/// @param   params      类型为 `TEEC_Parameter` 的参数数组。
/// @param   imp         实现定义字段。imp 中包含 `session` 字段，表示
///                      与该操作关联的最近一次会话的内部指针。
#[repr(C)]
pub struct TEEC_Operation {
    pub started: u32,
    pub paramTypes: u32,
    pub params: [TEEC_Parameter; TEEC_CONFIG_PAYLOAD_REF_COUNT],
    pub imp: TEEC_Operation__Imp,
}

#[derive(Debug)]
#[repr(C)]
pub struct TEEC_Operation__Imp {
    pub session: *mut TEEC_Session,
}
