use io_uring::squeue::Flags;

fn main() {
    pub type Ring = io_uring::IoUring<io_uring::squeue::Entry, io_uring::cqueue::Entry>;

    let mut ring = Ring::builder()
        .setup_submit_all()
        .setup_sqpoll(1000)
        .build(16)
        .expect("new ring");

    ring.submitter()
        .register_files_sparse(16)
        .expect("register_files_sparse");

    let slot = io_uring::types::DestinationSlot::try_from_slot_target(1).expect("slot");
    let socket = io_uring::opcode::Socket::new(libc::AF_INET, libc::SOCK_STREAM, 0)
        .file_index(Some(slot))
        .build()
        .flags(Flags::IO_LINK | Flags::SKIP_SUCCESS)
        //.flags(Flags::IO_LINK)
        .user_data(1);

    let fd = io_uring::types::Fixed(1);

    let local_addr = libc::sockaddr_in {
        sin_family: libc::AF_INET as libc::sa_family_t,
        sin_port: 0,
        sin_addr: libc::in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };

    let local_addr_ptr = &local_addr as *const _ as *const libc::sockaddr;
    let local_addr_len = std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t;
    let mut bind = io_uring::opcode::Bind::new(fd, local_addr_ptr, local_addr_len)
        .build()
        .user_data(2);


    // simulate unsupported opcode
    replace_opcode(&mut bind, 99);

    let ops = &[socket, bind];
    let (submitter, mut sq, mut cq) = ring.split();
    unsafe {
        sq.push_multiple(ops).unwrap();
    }
    std::mem::drop(sq);
    submitter.submit().unwrap();

    loop {
        cq.sync();
        for cqe in &mut cq {
            match cqe.user_data() {
                1 => {
                    eprintln!("socket result: {}", cqe.result());
                }
                2 => {
                    eprintln!("bind result: {}", cqe.result());
                    return;
                }
                _ => unreachable!(),
            }
        }
    }
}

fn replace_opcode(obj: &mut io_uring::squeue::Entry, val: u8) {
    let dest_ptr = obj as *mut io_uring::squeue::Entry;
    let byte_ptr = dest_ptr as *mut u8;
    unsafe {
        std::ptr::copy_nonoverlapping(&val, byte_ptr, 1);
    }
}
