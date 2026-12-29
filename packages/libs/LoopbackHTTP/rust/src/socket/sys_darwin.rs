pub(crate) type Mode = u16;

pub(crate) const AF_UNIX: u8 = 1;
pub(crate) const AF_INET: u8 = 2;
pub(crate) const SOCK_STREAM: i32 = 1;
pub(crate) const SOL_SOCKET: i32 = 0xffff;
pub(crate) const SO_REUSEADDR: i32 = 0x0004;
pub(crate) const SO_NOSIGPIPE: i32 = 0x1022;
pub(crate) const EINVAL: i32 = 22;
pub(crate) const ENAMETOOLONG: i32 = 63;
pub(crate) const SUN_PATH_LEN: usize = 104;
pub(crate) const SOCKADDR_IN_LEN: u32 = 16;
pub(crate) const SOCKADDR_UN_LEN: u32 = 106;

const _: () = assert!(std::mem::size_of::<SockaddrIn>() == SOCKADDR_IN_LEN as usize);
const _: () = assert!(std::mem::size_of::<SockaddrUn>() == SOCKADDR_UN_LEN as usize);

#[repr(C)]
pub(crate) struct SockaddrIn {
    sin_len: u8,
    sin_family: u8,
    sin_port: u16,
    sin_addr: u32,
    sin_zero: [u8; 8],
}

impl SockaddrIn {
    pub(crate) fn new(port: u16, addr_network_order: u32) -> SockaddrIn {
        SockaddrIn {
            sin_len: 16,
            sin_family: AF_INET,
            sin_port: port.to_be(),
            sin_addr: addr_network_order,
            sin_zero: [0; 8],
        }
    }

    pub(crate) fn port(&self) -> u16 {
        u16::from_be(self.sin_port)
    }
}

#[repr(C)]
pub(crate) struct SockaddrUn {
    sun_len: u8,
    sun_family: u8,
    sun_path: [u8; SUN_PATH_LEN],
}

impl SockaddrUn {
    pub(crate) fn new(path: &[u8]) -> Option<SockaddrUn> {
        if path.len() >= SUN_PATH_LEN {
            return None;
        }
        let mut sun_path = [0; SUN_PATH_LEN];
        sun_path[..path.len()].copy_from_slice(path);
        Some(SockaddrUn { sun_len: 106, sun_family: AF_UNIX, sun_path })
    }
}
