#![allow(dead_code, non_camel_case_types, clippy::upper_case_acronyms)]

use core::ffi::c_void;

pub type EfiHandle = *mut c_void;
pub type EfiStatus = usize;

pub const EFI_SUCCESS: EfiStatus = 0;
pub const EFI_ERR_BIT: EfiStatus = 1usize << (usize::BITS - 1);
pub const EFI_LOAD_ERROR: EfiStatus = EFI_ERR_BIT | 1;
pub const EFI_INVALID_PARAMETER: EfiStatus = EFI_ERR_BIT | 2;
pub const EFI_UNSUPPORTED: EfiStatus = EFI_ERR_BIT | 3;
pub const EFI_BUFFER_TOO_SMALL: EfiStatus = EFI_ERR_BIT | 5;
pub const EFI_NOT_FOUND: EfiStatus = EFI_ERR_BIT | 14;

pub const EFI_FILE_MODE_READ: u64 = 0x0000_0000_0000_0001;
pub const EFI_LOADER_DATA: u32 = 2;
pub const EFI_NATIVE_INTERFACE: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EfiGuid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const EFI_LOADED_IMAGE_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data1: 0x5b1b_31a1,
    data2: 0x9562,
    data3: 0x11d2,
    data4: [0x8e, 0x3f, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

pub const EFI_SIMPLE_FILE_SYSTEM_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data1: 0x964e_5b22,
    data2: 0x6459,
    data3: 0x11d2,
    data4: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

pub const EFI_FILE_INFO_GUID: EfiGuid = EfiGuid {
    data1: 0x0957_6e92,
    data2: 0x6d3f,
    data3: 0x11d2,
    data4: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

pub const EFI_DEVICE_PATH_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data1: 0x0957_6e91,
    data2: 0x6d3f,
    data3: 0x11d2,
    data4: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

pub const EFI_LOAD_FILE2_PROTOCOL_GUID: EfiGuid = EfiGuid {
    data1: 0x4006_c0c1,
    data2: 0xfcb3,
    data3: 0x403e,
    data4: [0x99, 0x6d, 0x4a, 0x6c, 0x87, 0x24, 0xe0, 0x6d],
};

#[repr(C)]
pub struct EfiTableHeader {
    pub signature: u64,
    pub revision: u32,
    pub header_size: u32,
    pub crc32: u32,
    pub reserved: u32,
}

#[repr(C)]
pub struct EfiSimpleTextOutputProtocol {
    pub reset: extern "efiapi" fn(*mut Self, bool) -> EfiStatus,
    pub output_string: extern "efiapi" fn(*mut Self, *const u16) -> EfiStatus,
}

#[repr(C)]
pub struct EfiSystemTable {
    pub hdr: EfiTableHeader,
    pub firmware_vendor: *const u16,
    pub firmware_revision: u32,
    pub console_in_handle: EfiHandle,
    pub con_in: *mut c_void,
    pub console_out_handle: EfiHandle,
    pub con_out: *mut EfiSimpleTextOutputProtocol,
    pub standard_error_handle: EfiHandle,
    pub std_err: *mut EfiSimpleTextOutputProtocol,
    pub runtime_services: *mut c_void,
    pub boot_services: *mut EfiBootServices,
}

#[repr(C)]
pub struct EfiBootServices {
    pub hdr: EfiTableHeader,
    // Task Priority Services (2)
    pub _tpl: [usize; 2],
    // Memory Services (5): AllocatePages, FreePages, GetMemoryMap, AllocatePool, FreePool
    pub _alloc_pages: usize,
    pub _free_pages: usize,
    pub _get_memory_map: usize,
    pub allocate_pool: extern "efiapi" fn(u32, usize, *mut *mut u8) -> EfiStatus,
    pub free_pool: extern "efiapi" fn(*mut u8) -> EfiStatus,
    // Event & Timer Services (6)
    pub _events: [usize; 6],
    // Protocol Handler Services (9):
    // InstallProtocolInterface, Reinstall, Uninstall, HandleProtocol, Reserved,
    // RegisterProtocolNotify, LocateHandle, LocateDevicePath, InstallConfigurationTable
    pub install_protocol_interface:
        extern "efiapi" fn(*mut EfiHandle, *const EfiGuid, u32, *mut c_void) -> EfiStatus,
    pub _reinstall_protocol_interface: usize,
    pub uninstall_protocol_interface:
        extern "efiapi" fn(EfiHandle, *const EfiGuid, *mut c_void) -> EfiStatus,
    pub handle_protocol: extern "efiapi" fn(EfiHandle, *const EfiGuid, *mut *mut c_void) -> EfiStatus,
    pub _reserved: usize,
    pub _register_protocol_notify: usize,
    pub _locate_handle: usize,
    pub _locate_device_path: usize,
    pub _install_configuration_table: usize,
    // Image Services (5): LoadImage, StartImage, Exit, UnloadImage, ExitBootServices
    pub load_image: extern "efiapi" fn(
        bool,
        EfiHandle,
        *const c_void,
        *const c_void,
        usize,
        *mut EfiHandle,
    ) -> EfiStatus,
    pub start_image: extern "efiapi" fn(EfiHandle, *mut usize, *mut *mut u16) -> EfiStatus,
    pub _exit: usize,
    pub unload_image: extern "efiapi" fn(EfiHandle) -> EfiStatus,
    pub _exit_boot_services: usize,
    // Misc Services (3): GetNextMonotonicCount, Stall, SetWatchdogTimer
    pub _get_next_monotonic_count: usize,
    pub stall: extern "efiapi" fn(usize) -> EfiStatus,
}

#[repr(C)]
pub struct EfiLoadedImageProtocol {
    pub revision: u32,
    pub parent_handle: EfiHandle,
    pub system_table: *mut EfiSystemTable,
    pub device_handle: EfiHandle,
    pub file_path: *const c_void,
    pub reserved: *mut c_void,
    pub load_options_size: u32,
    pub load_options: *const c_void,
}

#[repr(C)]
pub struct EfiSimpleFileSystemProtocol {
    pub revision: u64,
    pub open_volume: extern "efiapi" fn(*mut Self, *mut *mut EfiFileProtocol) -> EfiStatus,
}

#[repr(C)]
pub struct EfiFileProtocol {
    pub revision: u64,
    pub open: extern "efiapi" fn(*mut Self, *mut *mut Self, *const u16, u64, u64) -> EfiStatus,
    pub close: extern "efiapi" fn(*mut Self) -> EfiStatus,
    pub _delete: usize,
    pub read: extern "efiapi" fn(*mut Self, *mut usize, *mut c_void) -> EfiStatus,
    pub _write: usize,
    pub _get_position: usize,
    pub _set_position: usize,
    pub get_info: extern "efiapi" fn(*mut Self, *const EfiGuid, *mut usize, *mut c_void) -> EfiStatus,
}

#[repr(C)]
pub struct EfiFileInfoHeader {
    pub size: u64,
    pub file_size: u64,
    pub physical_size: u64,
    pub create_time: [u8; 16],
    pub last_access_time: [u8; 16],
    pub modification_time: [u8; 16],
    pub attribute: u64,
}

#[repr(C)]
pub struct EfiLoadFile2Protocol {
    pub load_file: extern "efiapi" fn(
        *mut Self,
        *const c_void,
        bool,
        *mut usize,
        *mut c_void,
    ) -> EfiStatus,
}

// Compile-time UEFI 2.10 x86_64 ABI layout verification
const _: () = {
    use core::mem::offset_of;
    assert!(offset_of!(EfiSystemTable, con_out) == 64);
    assert!(offset_of!(EfiSystemTable, boot_services) == 96);
    assert!(offset_of!(EfiBootServices, allocate_pool) == 24 + 5 * 8);
    assert!(offset_of!(EfiBootServices, free_pool) == 24 + 6 * 8);
    assert!(offset_of!(EfiBootServices, install_protocol_interface) == 24 + 13 * 8);
    assert!(offset_of!(EfiBootServices, uninstall_protocol_interface) == 24 + 15 * 8);
    assert!(offset_of!(EfiBootServices, handle_protocol) == 24 + 16 * 8);
    assert!(offset_of!(EfiBootServices, load_image) == 24 + 22 * 8);
    assert!(offset_of!(EfiBootServices, start_image) == 24 + 23 * 8);
    assert!(offset_of!(EfiBootServices, unload_image) == 24 + 25 * 8);
    assert!(offset_of!(EfiBootServices, stall) == 24 + 28 * 8);
    assert!(offset_of!(EfiLoadedImageProtocol, device_handle) == 24);
    assert!(offset_of!(EfiLoadedImageProtocol, load_options_size) == 48);
    assert!(offset_of!(EfiLoadedImageProtocol, load_options) == 56);
    assert!(offset_of!(EfiFileProtocol, get_info) == 8 * 8);
    assert!(offset_of!(EfiFileInfoHeader, file_size) == 8);
    assert!(offset_of!(EfiFileInfoHeader, attribute) == 72);
};
