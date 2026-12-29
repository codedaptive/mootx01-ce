/// Physical capacity for default model selection. Unknown capacity is explicit;
/// callers must not interpret a guessed admission budget as installed RAM.
pub(crate) fn physical_memory_bytes()->Option<u64> {
    #[cfg(any(target_os="macos",target_os="ios"))]
    {
        use std::ffi::CString;
        extern "C" {fn sysctlbyname(name:*const i8,oldp:*mut std::ffi::c_void,
            oldlenp:*mut usize,newp:*mut std::ffi::c_void,newlen:usize)->i32;}
        let mut bytes=0u64;let mut length=std::mem::size_of::<u64>();
        let name=CString::new("hw.memsize").unwrap();
        let status=unsafe {sysctlbyname(name.as_ptr(),(&mut bytes as *mut u64).cast(),
            &mut length,std::ptr::null_mut(),0)};
        if status==0 && length==std::mem::size_of::<u64>() && bytes>0 { return Some(bytes); }
    }
    #[cfg(target_os="linux")]
    if let Ok(contents)=std::fs::read_to_string("/proc/meminfo") {
        if let Some(bytes)=contents.lines().find(|line|line.starts_with("MemTotal:"))
            .and_then(|line|line.split_whitespace().nth(1)).and_then(|v|v.parse::<u64>().ok())
            .and_then(|kib|kib.checked_mul(1024)).filter(|bytes|*bytes>0) {
            return Some(bytes);
        }
    }
    #[cfg(target_os="windows")]
    {
        #[repr(C)]
        struct MemoryStatusEx {
            length:u32,load:u32,total_physical:u64,available_physical:u64,
            total_page_file:u64,available_page_file:u64,total_virtual:u64,
            available_virtual:u64,available_extended_virtual:u64,
        }
        #[link(name="kernel32")]
        extern "system" {fn GlobalMemoryStatusEx(status:*mut MemoryStatusEx)->i32;}
        let mut status=MemoryStatusEx {length:std::mem::size_of::<MemoryStatusEx>() as u32,
            load:0,total_physical:0,available_physical:0,total_page_file:0,
            available_page_file:0,total_virtual:0,available_virtual:0,available_extended_virtual:0};
        if unsafe {GlobalMemoryStatusEx(&mut status)}!=0 && status.total_physical>0 {
            return Some(status.total_physical);
        }
    }
    None
}
