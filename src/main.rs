#![no_std]
#![no_main]

mod uefi_abi;

use core::ffi::c_void;
use core::panic::PanicInfo;
use core::ptr;
use uefi_abi::*;
use ux581_efi_core::{BootConfig, build_linux_initrd_device_path, encode_utf16_nul};

struct InitrdState {
    ptr: *const u8,
    len: usize,
}

static mut INITRD_STATE: InitrdState = InitrdState {
    ptr: ptr::null(),
    len: 0,
};

static INITRD_DP: [u8; 24] = build_linux_initrd_device_path();

extern "efiapi" fn initrd_load_file(
    _this: *mut EfiLoadFile2Protocol,
    _file_path: *const c_void,
    boot_policy: bool,
    buffer_size: *mut usize,
    buffer: *mut c_void,
) -> EfiStatus {
    if boot_policy {
        return EFI_UNSUPPORTED;
    }
    if buffer_size.is_null() {
        return EFI_INVALID_PARAMETER;
    }
    let (src, len) = unsafe { (INITRD_STATE.ptr, INITRD_STATE.len) };
    if src.is_null() || len == 0 {
        return EFI_NOT_FOUND;
    }
    let cap = unsafe { *buffer_size };
    if buffer.is_null() || cap < len {
        unsafe { *buffer_size = len };
        return EFI_BUFFER_TOO_SMALL;
    }
    unsafe {
        ptr::copy_nonoverlapping(src, buffer as *mut u8, len);
        *buffer_size = len;
    }
    EFI_SUCCESS
}

static mut INITRD_LOAD_FILE2: EfiLoadFile2Protocol = EfiLoadFile2Protocol {
    load_file: initrd_load_file,
};

fn con_print(st: *mut EfiSystemTable, msg: &str) {
    let con = unsafe { (*st).con_out };
    if con.is_null() {
        return;
    }
    let mut buf = [0u16; 256];
    let _ = encode_utf16_nul(msg, &mut buf);
    unsafe {
        ((*con).output_string)(con, buf.as_ptr());
    }
}

fn con_print_hex(st: *mut EfiSystemTable, val: usize) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = [0u8; 20];
    out[0] = b'0';
    out[1] = b'x';
    let mut i = 0usize;
    while i < 16 {
        let shift = (15 - i) * 4;
        out[2 + i] = HEX[(val >> shift) & 0xF];
        i += 1;
    }
    out[18] = b'\r';
    out[19] = b'\n';
    if let Ok(s) = core::str::from_utf8(&out) {
        con_print(st, s);
    }
}

unsafe fn read_esp_file(
    bs: *mut EfiBootServices,
    root: *mut EfiFileProtocol,
    path_utf8: &str,
) -> Result<(*mut u8, usize), EfiStatus> {
    let mut path_u16 = [0u16; 260];
    let _ = encode_utf16_nul(path_utf8, &mut path_u16);

    let mut file: *mut EfiFileProtocol = ptr::null_mut();
    let st = unsafe { ((*root).open)(root, &mut file, path_u16.as_ptr(), EFI_FILE_MODE_READ, 0) };
    if st != EFI_SUCCESS || file.is_null() {
        return Err(st);
    }

    let mut info_buf = [0u8; 512];
    let mut info_sz = info_buf.len();
    let st_info = unsafe {
        ((*file).get_info)(
            file,
            &EFI_FILE_INFO_GUID,
            &mut info_sz,
            info_buf.as_mut_ptr() as *mut c_void,
        )
    };
    if st_info != EFI_SUCCESS {
        unsafe { ((*file).close)(file) };
        return Err(st_info);
    }
    let file_size = unsafe { (*(info_buf.as_ptr() as *const EfiFileInfoHeader)).file_size as usize };
    if file_size == 0 || file_size > 256 * 1024 * 1024 {
        unsafe { ((*file).close)(file) };
        return Err(EFI_LOAD_ERROR);
    }

    let mut pool: *mut u8 = ptr::null_mut();
    let st_alloc = unsafe { ((*bs).allocate_pool)(EFI_LOADER_DATA, file_size, &mut pool) };
    if st_alloc != EFI_SUCCESS || pool.is_null() {
        unsafe { ((*file).close)(file) };
        return Err(st_alloc);
    }

    let mut done = 0usize;
    while done < file_size {
        let mut chunk = file_size - done;
        let st_rd = unsafe {
            ((*file).read)(file, &mut chunk, pool.add(done) as *mut c_void)
        };
        if st_rd != EFI_SUCCESS || chunk == 0 {
            unsafe {
                ((*bs).free_pool)(pool);
                ((*file).close)(file);
            }
            return Err(if st_rd != EFI_SUCCESS { st_rd } else { EFI_LOAD_ERROR });
        }
        done += chunk;
    }

    unsafe { ((*file).close)(file) };
    Ok((pool, file_size))
}

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(image_handle: EfiHandle, st: *mut EfiSystemTable) -> EfiStatus {
    let bs = unsafe { (*st).boot_services };
    con_print(st, "ux581-efi v0.1.0 (no_std Rust UEFI loader)\r\n");

    let mut loaded_img_ptr: *mut c_void = ptr::null_mut();
    let rc = unsafe {
        ((*bs).handle_protocol)(image_handle, &EFI_LOADED_IMAGE_PROTOCOL_GUID, &mut loaded_img_ptr)
    };
    if rc != EFI_SUCCESS || loaded_img_ptr.is_null() {
        con_print(st, "ERR: LoadedImage protocol failed: ");
        con_print_hex(st, rc);
        return rc;
    }
    let loaded_img = loaded_img_ptr as *mut EfiLoadedImageProtocol;

    let mut sfs_ptr: *mut c_void = ptr::null_mut();
    let rc = unsafe {
        ((*bs).handle_protocol)(
            (*loaded_img).device_handle,
            &EFI_SIMPLE_FILE_SYSTEM_PROTOCOL_GUID,
            &mut sfs_ptr,
        )
    };
    if rc != EFI_SUCCESS || sfs_ptr.is_null() {
        con_print(st, "ERR: SimpleFileSystem protocol failed: ");
        con_print_hex(st, rc);
        return rc;
    }
    let sfs = sfs_ptr as *mut EfiSimpleFileSystemProtocol;

    let mut root: *mut EfiFileProtocol = ptr::null_mut();
    let rc = unsafe { ((*sfs).open_volume)(sfs, &mut root) };
    if rc != EFI_SUCCESS || root.is_null() {
        con_print(st, "ERR: OpenVolume failed: ");
        con_print_hex(st, rc);
        return rc;
    }

    let cfg = match unsafe { read_esp_file(bs, root, "\\ux581-efi.cfg") } {
        Ok((buf, len)) => {
            let parsed = unsafe {
                let slice = core::slice::from_raw_parts(buf, len);
                match core::str::from_utf8(slice) {
                    Ok(txt) => BootConfig::parse(txt),
                    Err(_) => BootConfig::defaults(),
                }
            };
            unsafe { ((*bs).free_pool)(buf) };
            parsed
        }
        Err(_) => {
            con_print(st, "WARN: \\ux581-efi.cfg missing, using defaults\r\n");
            BootConfig::defaults()
        }
    };

    con_print(st, "Loading kernel: ");
    con_print(st, cfg.kernel.as_str());
    con_print(st, "\r\n");
    let (kern_buf, kern_len) = match unsafe { read_esp_file(bs, root, cfg.kernel.as_str()) } {
        Ok(v) => v,
        Err(e) => {
            con_print(st, "ERR: kernel read failed: ");
            con_print_hex(st, e);
            unsafe { ((*root).close)(root) };
            return e;
        }
    };

    let mut initrd_buf: *mut u8 = ptr::null_mut();
    let mut initrd_handle: EfiHandle = ptr::null_mut();
    if !cfg.initrd.is_empty() {
        con_print(st, "Loading initrd: ");
        con_print(st, cfg.initrd.as_str());
        con_print(st, "\r\n");
        match unsafe { read_esp_file(bs, root, cfg.initrd.as_str()) } {
            Ok((ibuf, ilen)) => {
                initrd_buf = ibuf;
                unsafe {
                    INITRD_STATE.ptr = ibuf;
                    INITRD_STATE.len = ilen;
                    let r1 = ((*bs).install_protocol_interface)(
                        &mut initrd_handle,
                        &EFI_DEVICE_PATH_PROTOCOL_GUID,
                        EFI_NATIVE_INTERFACE,
                        INITRD_DP.as_ptr() as *mut c_void,
                    );
                    let r2 = if r1 == EFI_SUCCESS {
                        ((*bs).install_protocol_interface)(
                            &mut initrd_handle,
                            &EFI_LOAD_FILE2_PROTOCOL_GUID,
                            EFI_NATIVE_INTERFACE,
                            ptr::addr_of_mut!(INITRD_LOAD_FILE2) as *mut c_void,
                        )
                    } else {
                        r1
                    };
                    if r2 != EFI_SUCCESS {
                        con_print(st, "WARN: LoadFile2 install failed: ");
                        con_print_hex(st, r2);
                    }
                }
            }
            Err(e) => {
                con_print(st, "WARN: initrd missing, booting without initrd: ");
                con_print_hex(st, e);
            }
        }
    }

    unsafe { ((*root).close)(root) };

    let mut child: EfiHandle = ptr::null_mut();
    let rc = unsafe {
        ((*bs).load_image)(
            false,
            image_handle,
            ptr::null(),
            kern_buf as *const c_void,
            kern_len,
            &mut child,
        )
    };
    if rc != EFI_SUCCESS || child.is_null() {
        con_print(st, "ERR: LoadImage(kernel) failed: ");
        con_print_hex(st, rc);
        unsafe { cleanup_failed_boot(bs, initrd_handle, initrd_buf, kern_buf) };
        return rc;
    }

    let mut opts_u16 = [0u16; 1028];
    let opts_units = encode_utf16_nul(cfg.options.as_str(), &mut opts_u16);
    let mut child_img_ptr: *mut c_void = ptr::null_mut();
    let rc_img = unsafe {
        ((*bs).handle_protocol)(child, &EFI_LOADED_IMAGE_PROTOCOL_GUID, &mut child_img_ptr)
    };
    if rc_img == EFI_SUCCESS && !child_img_ptr.is_null() {
        let child_img = child_img_ptr as *mut EfiLoadedImageProtocol;
        unsafe {
            (*child_img).load_options = opts_u16.as_ptr() as *const c_void;
            (*child_img).load_options_size = (opts_units * 2) as u32;
        }
    }

    con_print(st, "Handing off to Linux EFISTUB...\r\n");
    let rc_start = unsafe { ((*bs).start_image)(child, ptr::null_mut(), ptr::null_mut()) };

    // Only reached if kernel fails to start
    con_print(st, "ERR: StartImage returned: ");
    con_print_hex(st, rc_start);
    unsafe { cleanup_failed_boot(bs, initrd_handle, initrd_buf, kern_buf) };
    rc_start
}

// Firmware unloads this image after we return, so the initrd handle must not outlive it.
unsafe fn cleanup_failed_boot(
    bs: *mut EfiBootServices,
    initrd_handle: EfiHandle,
    initrd_buf: *mut u8,
    kern_buf: *mut u8,
) {
    unsafe {
        if !initrd_handle.is_null() {
            let _ = ((*bs).uninstall_protocol_interface)(
                initrd_handle,
                &EFI_LOAD_FILE2_PROTOCOL_GUID,
                ptr::addr_of_mut!(INITRD_LOAD_FILE2) as *mut c_void,
            );
            let _ = ((*bs).uninstall_protocol_interface)(
                initrd_handle,
                &EFI_DEVICE_PATH_PROTOCOL_GUID,
                INITRD_DP.as_ptr() as *mut c_void,
            );
        }
        if !initrd_buf.is_null() {
            ((*bs).free_pool)(initrd_buf);
        }
        ((*bs).free_pool)(kern_buf);
        ((*bs).stall)(5_000_000);
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
