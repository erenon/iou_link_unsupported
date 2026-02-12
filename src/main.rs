use io_uring::squeue::Flags;

fn main() {
    pub type Ring = io_uring::IoUring<io_uring::squeue::Entry, io_uring::cqueue::Entry>;

    let mut ring = Ring::builder()
        .setup_submit_all()
        .setup_sqpoll(1000)
        .build(16)
        .expect("new ring");

    let socket = io_uring::opcode::Nop::new()
        .build()
        .flags(Flags::IO_LINK | Flags::SKIP_SUCCESS)
        //.flags(Flags::IO_LINK)
        .user_data(1);

    //let mut bind = io_uring::opcode::Nop::new().build().user_data(2);

    let mut bind = io_uring::opcode::Close::new(io_uring::types::Fixed(123)).build().user_data(2);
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
