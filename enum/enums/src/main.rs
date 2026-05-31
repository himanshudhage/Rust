enum IpAddrKind {
    V4,
    V6,
}

struct IpAddr {
    kind: IpAddrKind,
    address: String,
}

fn route(ip: &IpAddr) {
    match ip.kind {
        IpAddrKind::V4 => {
            println!("Routing IPv4 address: {}", ip.address);
        }
        IpAddrKind::V6 => {
            println!("Routing IPv6 address: {}", ip.address);
        }
    }
}

fn main() {
    let home = IpAddr {
        kind: IpAddrKind::V4,
        address: String::from("127.0.0.1"),
    };

    let loopback = IpAddr {
        kind: IpAddrKind::V6,
        address: String::from("::1"),
    };

    route(&home);
    route(&loopback);
}