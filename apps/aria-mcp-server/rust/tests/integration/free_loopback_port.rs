use std::net::{Ipv4Addr, TcpListener};

pub(crate) fn free_loopback_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .expect("bind ephemeral loopback port")
        .local_addr()
        .expect("read loopback address")
        .port()
}
