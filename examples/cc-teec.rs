// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2025-2026 KylinSoft Co., Ltd. <https://www.kylinos.cn/>
// See LICENSES for license details.

//! 机密通信 TEE 客户端库示例代码
//!
//! 展示如何使用 KYBOX TA 和 DICE TA 进行安全密钥管理和加密操作

use std::{env, ffi::CString, mem};
use uuid::Uuid;

use cc_teec::{
    Error, ErrorKind, Result, TEEC_CloseSession, TEEC_FinalizeContext, TEEC_InitializeContext,
    TEEC_InvokeCommand, TEEC_OpenSession, raw,
};

const BOX_GLOBAL_KEY: &str = "box_global.key";
const TEST_DATA: &str = "Hello, Encryption Test!";
const KEY_AUTH_SIZE: usize = 32;

const KYBOX_UUID: &str = "600bcc19-bb0d-4ced-ad48-848dad7e6656";
const TA_KYBOX_GENERATE_BOX_KEY: u32 = 0;
const TA_KYBOX_DESTROY_BOX_KEY: u32 = 1;
const TA_KYBOX_BOX_KEY_IS_EXIST: u32 = 2;
const TA_KYBOX_ENCRYPT: u32 = 3;
const TA_KYBOX_DECRYPT: u32 = 4;
const TA_KYBOX_VERIFY_BOX_KEY: u32 = 5;

const DICE_UUID: &str = "aeb76e6e-1194-4135-a67f-95ca87d0a08c";
const TA_DICE_GET_CHAIN: u32 = 0;

fn main() {
    if let Err(e) = handle_client() {
        eprintln!("客户端错误：{e}");
    }
}

fn handle_client() -> Result<()> {
    match env::args().nth(1) {
        None => test_key_operations(),
        Some(option) => match option.as_str() {
            "dice" => get_and_print_dice_chain(),
            _ => {
                eprintln!("未知参数: {option}");
                Ok(())
            }
        },
    }
}

struct TeeSession {
    ctx: raw::TEEC_Context,
    session: raw::TEEC_Session,
}

impl TeeSession {
    fn new(uuid: &raw::TEEC_UUID) -> Result<Self> {
        let mut ctx: raw::TEEC_Context = unsafe { mem::zeroed() };
        let mut session: raw::TEEC_Session = unsafe { mem::zeroed() };
        let mut origin = 0_u32;

        let res = TEEC_InitializeContext(std::ptr::null(), &mut ctx);
        if res != raw::TEEC_SUCCESS {
            return Err(Error::from_raw_error(res));
        }

        let res = TEEC_OpenSession(
            &mut ctx,
            &mut session,
            uuid,
            raw::TEEC_LOGIN_PUBLIC,
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut origin,
        );

        if res != raw::TEEC_SUCCESS {
            TEEC_FinalizeContext(&mut ctx);
            return Err(Error::from_raw_error(res));
        }

        Ok(Self { ctx, session })
    }

    fn invoke_command(&self, cmd_id: u32, operation: &mut raw::TEEC_Operation) -> Result<()> {
        let mut origin = 0_u32;

        let res = TEEC_InvokeCommand(
            &self.session as *const _ as *mut _,
            cmd_id,
            operation,
            &mut origin,
        );

        if res != raw::TEEC_SUCCESS {
            return Err(Error::from_raw_error(res));
        }

        Ok(())
    }
}

impl Drop for TeeSession {
    fn drop(&mut self) {
        TEEC_CloseSession(&mut self.session);
        TEEC_FinalizeContext(&mut self.ctx);
    }
}

/// 解析 UUID 字符串为 TEEC_UUID 结构
fn parse_uuid_str(uuid_str: &str) -> Result<raw::TEEC_UUID> {
    Uuid::parse_str(uuid_str)
        .map(|uuid| {
            let (time_low, time_mid, time_hi_and_version, clock_seq_and_node) = uuid.as_fields();
            raw::TEEC_UUID {
                timeLow: time_low,
                timeMid: time_mid,
                timeHiAndVersion: time_hi_and_version,
                clockSeqAndNode: *clock_seq_and_node,
            }
        })
        .map_err(|_| Error::new(ErrorKind::BadParameters))
}

fn create_temp_memref_param(data: &[u8]) -> raw::TEEC_TempMemoryReference {
    raw::TEEC_TempMemoryReference {
        buffer: data.as_ptr() as *mut _,
        size: data.len(),
    }
}

#[derive(Debug, Clone)]
struct KyboxData {
    key_id: String,
    key_auth: Vec<u8>,
    plaintext: Option<Vec<u8>>,
    ciphertext: Option<Vec<u8>>,
    result: u32,
}

impl KyboxData {
    fn new(key_id: &str) -> Self {
        Self {
            key_id: key_id.to_string(),
            key_auth: vec![0; KEY_AUTH_SIZE],
            plaintext: None,
            ciphertext: None,
            result: 0,
        }
    }

    fn key_id_cstring(&self) -> Result<CString> {
        CString::new(self.key_id.clone()).map_err(|_| Error::new(ErrorKind::BadParameters))
    }
}

struct KyboxOperator {
    uuid: raw::TEEC_UUID,
}

impl KyboxOperator {
    fn new() -> Result<Self> {
        let uuid = parse_uuid_str(KYBOX_UUID)?;
        Ok(Self { uuid })
    }

    fn execute_key_operation(&self, cmd_id: u32, data: &mut KyboxData) -> Result<()> {
        let key_id = data.key_id_cstring()?;
        let mut op: raw::TEEC_Operation = unsafe { mem::zeroed() };

        match cmd_id {
            TA_KYBOX_GENERATE_BOX_KEY => {
                op.paramTypes = raw::TEEC_PARAM_TYPES(
                    raw::TEEC_MEMREF_TEMP_INPUT,
                    raw::TEEC_MEMREF_TEMP_OUTPUT,
                    raw::TEEC_NONE,
                    raw::TEEC_NONE,
                );
                op.params[0].tmpref = create_temp_memref_param(key_id.as_bytes());
                op.params[1].tmpref.buffer = data.key_auth.as_mut_ptr() as *mut _;
                op.params[1].tmpref.size = data.key_auth.len();
            }
            TA_KYBOX_DESTROY_BOX_KEY | TA_KYBOX_BOX_KEY_IS_EXIST => {
                op.paramTypes = raw::TEEC_PARAM_TYPES(
                    raw::TEEC_MEMREF_TEMP_INPUT,
                    raw::TEEC_VALUE_OUTPUT,
                    raw::TEEC_NONE,
                    raw::TEEC_NONE,
                );
                op.params[0].tmpref = create_temp_memref_param(key_id.as_bytes());
            }
            TA_KYBOX_VERIFY_BOX_KEY => {
                op.paramTypes = raw::TEEC_PARAM_TYPES(
                    raw::TEEC_MEMREF_TEMP_INPUT,
                    raw::TEEC_MEMREF_TEMP_INPUT,
                    raw::TEEC_VALUE_OUTPUT,
                    raw::TEEC_NONE,
                );
                op.params[0].tmpref = create_temp_memref_param(key_id.as_bytes());
                op.params[1].tmpref.buffer = data.key_auth.as_ptr() as *mut _;
                op.params[1].tmpref.size = data.key_auth.len();
            }
            _ => return Err(Error::new(ErrorKind::BadParameters)),
        }

        let session = TeeSession::new(&self.uuid)?;
        session.invoke_command(cmd_id, &mut op)?;

        data.result = unsafe {
            match cmd_id {
                TA_KYBOX_VERIFY_BOX_KEY => op.params[2].value.a,
                TA_KYBOX_DESTROY_BOX_KEY | TA_KYBOX_BOX_KEY_IS_EXIST => op.params[1].value.a,
                _ => 0,
            }
        };

        Ok(())
    }

    fn generate_key(&self, data: &mut KyboxData) -> Result<()> {
        self.execute_key_operation(TA_KYBOX_GENERATE_BOX_KEY, data)
    }

    fn destroy_key(&self, data: &mut KyboxData) -> Result<()> {
        self.execute_key_operation(TA_KYBOX_DESTROY_BOX_KEY, data)
    }

    fn key_exists(&self, data: &mut KyboxData) -> Result<()> {
        self.execute_key_operation(TA_KYBOX_BOX_KEY_IS_EXIST, data)
    }

    fn verify_key(&self, data: &mut KyboxData) -> Result<()> {
        self.execute_key_operation(TA_KYBOX_VERIFY_BOX_KEY, data)
    }

    fn encrypt(&self, data: &mut KyboxData) -> Result<()> {
        let key_id = data.key_id_cstring()?;
        let plaintext = data
            .plaintext
            .as_ref()
            .ok_or_else(|| Error::new(ErrorKind::BadParameters))?;
        let ciphertext = data
            .ciphertext
            .as_mut()
            .ok_or_else(|| Error::new(ErrorKind::BadParameters))?;

        let mut op: raw::TEEC_Operation = unsafe { mem::zeroed() };
        op.paramTypes = raw::TEEC_PARAM_TYPES(
            raw::TEEC_MEMREF_TEMP_INPUT,
            raw::TEEC_MEMREF_TEMP_INPUT,
            raw::TEEC_MEMREF_TEMP_OUTPUT,
            raw::TEEC_NONE,
        );

        op.params[0].tmpref = create_temp_memref_param(key_id.as_bytes());
        op.params[1].tmpref = create_temp_memref_param(plaintext);
        op.params[2].tmpref.buffer = ciphertext.as_mut_ptr() as *mut _;
        op.params[2].tmpref.size = ciphertext.len();

        let session = TeeSession::new(&self.uuid)?;
        session.invoke_command(TA_KYBOX_ENCRYPT, &mut op)?;

        ciphertext.resize(unsafe { op.params[2].tmpref.size }, 0);
        Ok(())
    }

    fn decrypt(&self, data: &mut KyboxData) -> Result<()> {
        let key_id = data.key_id_cstring()?;
        let ciphertext = data
            .ciphertext
            .as_ref()
            .ok_or_else(|| Error::new(ErrorKind::BadParameters))?;
        let plaintext = data
            .plaintext
            .as_mut()
            .ok_or_else(|| Error::new(ErrorKind::BadParameters))?;

        let mut op: raw::TEEC_Operation = unsafe { mem::zeroed() };
        op.paramTypes = raw::TEEC_PARAM_TYPES(
            raw::TEEC_MEMREF_TEMP_INPUT,
            raw::TEEC_MEMREF_TEMP_INPUT,
            raw::TEEC_MEMREF_TEMP_INPUT,
            raw::TEEC_MEMREF_TEMP_OUTPUT,
        );

        op.params[0].tmpref = create_temp_memref_param(key_id.as_bytes());
        op.params[1].tmpref.buffer = data.key_auth.as_ptr() as *mut _;
        op.params[1].tmpref.size = data.key_auth.len();
        op.params[2].tmpref = create_temp_memref_param(ciphertext);
        op.params[3].tmpref.buffer = plaintext.as_mut_ptr() as *mut _;
        op.params[3].tmpref.size = plaintext.len();

        let session = TeeSession::new(&self.uuid)?;
        session.invoke_command(TA_KYBOX_DECRYPT, &mut op)?;

        plaintext.resize(unsafe { op.params[3].tmpref.size }, 0);
        Ok(())
    }
}

fn get_and_print_dice_chain() -> Result<()> {
    let uuid = parse_uuid_str(DICE_UUID)?;
    let mut op: raw::TEEC_Operation = unsafe { mem::zeroed() };
    let mut dice_chain = vec![0u8; 1024];

    op.paramTypes = raw::TEEC_PARAM_TYPES(
        raw::TEEC_MEMREF_TEMP_OUTPUT,
        raw::TEEC_NONE,
        raw::TEEC_NONE,
        raw::TEEC_NONE,
    );
    op.params[0].tmpref.buffer = dice_chain.as_mut_ptr() as *mut _;
    op.params[0].tmpref.size = dice_chain.len();

    let session = TeeSession::new(&uuid)?;
    session.invoke_command(TA_DICE_GET_CHAIN, &mut op)?;

    dice_chain.truncate(unsafe { op.params[0].tmpref.size });
    println!("DICE 证书链: {dice_chain:x?}");

    Ok(())
}

fn test_key_operations() -> Result<()> {
    let operator = KyboxOperator::new()?;
    let mut key_data = KyboxData::new(BOX_GLOBAL_KEY);

    println!("=== 生成密钥 ===");
    operator.generate_key(&mut key_data)?;
    println!("密钥生成成功");

    println!("\n=== 验证密钥状态 ===");
    operator.key_exists(&mut key_data)?;
    println!(
        "密钥存在: {}",
        if key_data.result != 0 { "是" } else { "否" }
    );

    println!("\n=== 验证密钥正确性 ===");
    operator.verify_key(&mut key_data)?;
    println!(
        "正确密钥验证: {}",
        if key_data.result != 0 {
            "成功"
        } else {
            "失败"
        }
    );

    // 错误密钥验证
    let mut wrong_key = key_data.clone();
    wrong_key.key_auth = vec![1; KEY_AUTH_SIZE];
    operator.verify_key(&mut wrong_key)?;
    println!(
        "错误密钥验证: {}",
        if wrong_key.result != 0 {
            "成功（异常）"
        } else {
            "失败（预期）"
        }
    );

    println!("\n=== 加密解密测试 ===");
    println!("\n[小数据测试]");
    test_data_size(&operator, &mut key_data, TEST_DATA.as_bytes(), 125)?;

    println!("\n[大数据测试]");
    let large_data = vec![0x01u8; 4099];
    test_data_size(&operator, &mut key_data, &large_data, 4199)?;

    println!("\n=== 销毁密钥 ===");
    operator.destroy_key(&mut key_data)?;
    println!("密钥销毁成功");

    operator.key_exists(&mut key_data)?;
    println!(
        "密钥存在: {}",
        if key_data.result != 0 { "是" } else { "否" }
    );

    Ok(())
}

/// 测试特定大小的数据加密解密
fn test_data_size(
    operator: &KyboxOperator,
    key_data: &mut KyboxData,
    plaintext: &[u8],
    ciphertext_size: usize,
) -> Result<()> {
    // 准备测试数据
    let ciphertext = vec![0u8; ciphertext_size];

    let mut encrypt_data = key_data.clone();
    encrypt_data.plaintext = Some(plaintext.to_vec());
    encrypt_data.ciphertext = Some(ciphertext);

    // 加密
    operator.encrypt(&mut encrypt_data)?;
    println!(
        "加密成功，密文长度: {}",
        encrypt_data.ciphertext.as_ref().unwrap().len()
    );

    // 使用正确密钥解密
    let mut decrypt_data = encrypt_data.clone();
    decrypt_data.plaintext = Some(vec![0u8; plaintext.len()]);

    print!("正确密钥解密: ");
    match operator.decrypt(&mut decrypt_data) {
        Ok(_) => println!("成功"),
        Err(e) => println!("失败: {e}"),
    }

    // 使用错误密钥解密
    let mut wrong_decrypt_data = encrypt_data.clone();
    wrong_decrypt_data.key_auth = vec![1; KEY_AUTH_SIZE];
    wrong_decrypt_data.plaintext = Some(vec![0u8; plaintext.len()]);

    print!("错误密钥解密: ");
    match operator.decrypt(&mut wrong_decrypt_data) {
        Ok(_) => println!("成功（异常）"),
        Err(_) => println!("失败（预期）"),
    }

    Ok(())
}
